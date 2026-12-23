use crate::config::{
    AppConfig, BlankLineMode, BodyMode, FileMode, IndentMode, OptimizationOptions, OutputFormat,
    SkeletonOptions, VisibilityFilter,
};
use crate::formatters::format_snapshot;
use crate::optimizer::{estimate_tokens, truncate_chars};
use crate::scanner::{execute_scan, index_preview_lines, RawFileCache, ScanResult};
use crate::tree::{build_file_tree_async, FileTree, TreeBuildResult};
use crate::ui::chips::render_chip_input;
use crate::ui::file_tree::{fmt_compact_num, render_file_tree};
use crate::ui::help::{
    self, help_btn, help_cb, help_cb_enabled, help_radio, help_sel, help_small_btn,
    help_small_btn_en, tip,
};
use egui::{Color32, FontId, LayerId, Order, RichText, Rounding, ScrollArea, Stroke};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

const PREVIEW_ROW_HEIGHT: f32 = 16.5_f32;
const PREVIEW_MAX_LINE_CHARS: usize = 600;
const MAX_PREVIEW_LINES: usize = 40_000;

#[derive(PartialEq, Eq, Clone, Copy)]
enum ViewTab {
    Preview,
    Compressor,
    Tree,
    Stats,
    Skipped,
    Docs,
    Ignores,
}

pub struct MdSnapshotApp {
    root_path: Option<PathBuf>,
    instruction_docs: Vec<PathBuf>,
    config: AppConfig,
    tree: Option<FileTree>,
    tree_warnings: Vec<String>,
    tree_truncated: bool,
    raw_cache: RawFileCache,
    inspect_path: Option<String>,
    split_preview: bool,
    tree_tx: Sender<(u64, TreeBuildResult)>,
    tree_rx: Receiver<(u64, TreeBuildResult)>,
    tree_id: u64,
    tree_cancel: Arc<AtomicBool>,
    is_building_tree: bool,
    pending_restore_modes: Option<HashMap<String, FileMode>>,
    scan_tx: Sender<(u64, ScanResult)>,
    scan_rx: Receiver<(u64, ScanResult)>,
    scan_id: u64,
    scan_cancel: Arc<AtomicBool>,
    is_scanning: bool,
    pending_scan_at: Option<Instant>,
    result: Option<ScanResult>,
    last_selected_count: usize,
    last_token_delta: Option<isize>,
    status_msg: String,
    copied_toast_time: Option<Instant>,
    active_tab: ViewTab,
    last_search_query: String,
}

impl MdSnapshotApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let (tree_tx, tree_rx) = channel();
        let (scan_tx, scan_rx) = channel();
        Self {
            root_path: None,
            instruction_docs: Vec::new(),
            config: AppConfig::load_or_default(),
            tree: None,
            tree_warnings: Vec::new(),
            tree_truncated: false,
            raw_cache: RawFileCache::default(),
            inspect_path: None,
            split_preview: false,
            tree_tx,
            tree_rx,
            tree_id: 0,
            tree_cancel: Arc::new(AtomicBool::new(false)),
            is_building_tree: false,
            pending_restore_modes: None,
            scan_tx,
            scan_rx,
            scan_id: 0,
            scan_cancel: Arc::new(AtomicBool::new(false)),
            is_scanning: false,
            pending_scan_at: None,
            result: None,
            last_selected_count: 0,
            last_token_delta: None,
            status_msg: "Ready. Open a folder or Drag & Drop here.".into(),
            copied_toast_time: None,
            active_tab: ViewTab::Preview,
            last_search_query: String::new(),
        }
    }

    fn open_folder(&mut self, ctx: &egui::Context, folder: PathBuf) {
        self.root_path = Some(folder);
        self.pending_restore_modes = None;
        self.raw_cache = RawFileCache::default();
        self.inspect_path = None;
        self.last_token_delta = None;
        self.last_selected_count = 0;
        self.result = None;
        self.cancel_scan();
        self.start_tree_build(ctx, false);
    }

    fn start_tree_build(&mut self, ctx: &egui::Context, preserve: bool) {
        let Some(root) = self.root_path.clone() else { return; };
        self.pending_restore_modes = if preserve {
            self.tree.as_ref().map(|t| t.snapshot_checked_modes())
        } else {
            None
        };
        self.tree_cancel.store(true, Ordering::Relaxed);
        self.tree_cancel = Arc::new(AtomicBool::new(false));
        self.tree_id = self.tree_id.wrapping_add(1);
        let (id, cancel, cfg, tx, c) = (
            self.tree_id, self.tree_cancel.clone(), self.config.clone(),
            self.tree_tx.clone(), ctx.clone(),
        );
        self.is_building_tree = true;
        self.status_msg = "Indexing folder tree...".into();
        std::thread::spawn(move || {
            if let Some(res) = build_file_tree_async(root, cfg, cancel) {
                let _ = tx.send((id, res));
                c.request_repaint();
            }
        });
    }

    fn cancel_scan(&mut self) {
        self.scan_cancel.store(true, Ordering::Relaxed);
        self.scan_id = self.scan_id.wrapping_add(1);
        self.is_scanning = false;
        self.pending_scan_at = None;
    }

    fn schedule_scan(&mut self, ctx: &egui::Context) {
        let all_cached = self.tree.as_ref().is_some_and(|t| {
            let sel = t.count_selected().0;
            sel > 0 && self.raw_cache.entries.len() >= sel
        });
        let ms = if all_cached { 30 } else { 75 };
        self.pending_scan_at = Some(Instant::now() + Duration::from_millis(ms));
        ctx.request_repaint_after(Duration::from_millis(ms + 10));
    }

    fn trigger_scan_now(&mut self, ctx: &egui::Context) {
        self.pending_scan_at = None;
        let selected = self.tree.as_ref().map(|t| t.collect_selected_files()).unwrap_or_default();
        if selected.is_empty() && self.instruction_docs.is_empty() {
            self.cancel_scan();
            self.result = None;
            self.last_token_delta = None;
            self.last_selected_count = 0;
            self.status_msg = "No files selected.".into();
            return;
        }
        self.raw_cache.retain_selected(&selected);
        let cache_snap = self.raw_cache.entries.clone();

        self.scan_cancel.store(true, Ordering::Relaxed);
        self.scan_cancel = Arc::new(AtomicBool::new(false));
        self.scan_id = self.scan_id.wrapping_add(1);
        let (id, cancel, cfg, docs, tx, c) = (
            self.scan_id, self.scan_cancel.clone(), self.config.clone(),
            self.instruction_docs.clone(), self.scan_tx.clone(), ctx.clone(),
        );
        self.is_scanning = true;
        std::thread::spawn(move || {
            if let Some(res) = execute_scan(selected, cfg, docs, cache_snap, cancel) {
                let _ = tx.send((id, res));
                c.request_repaint();
            }
        });
    }

    fn poll_jobs(&mut self, ctx: &egui::Context) {
        let mut latest_tree = None;
        while let Ok((id, res)) = self.tree_rx.try_recv() {
            if id == self.tree_id { latest_tree = Some(res); }
        }
        if let Some(mut res) = latest_tree {
            self.is_building_tree = false;
            if let Some(saved) = self.pending_restore_modes.take() {
                res.tree.restore_checked_modes(&saved);
            }
            res.tree.rebuild_flat_rows(&self.config.tree_search_query);
            self.last_search_query = self.config.tree_search_query.clone();
            let (_, total_files, _) = res.tree.count_selected();
            let warn_n = res.warnings.len();
            self.tree_warnings = res.warnings;
            self.tree_truncated = res.truncated;
            self.tree = Some(res.tree);
            self.status_msg = format!(
                "Indexed {total_files} files in {}ms{}{}",
                res.elapsed_ms,
                if res.truncated { " (cap)" } else { "" },
                if warn_n > 0 { format!(" ({warn_n} warn)") } else { String::new() }
            );
            if self.tree.as_ref().is_some_and(|t| t.count_selected().0 > 0) || !self.instruction_docs.is_empty() {
                self.schedule_scan(ctx);
            }
        }

        let mut latest_scan = None;
        while let Ok((id, res)) = self.scan_rx.try_recv() {
            if id == self.scan_id { latest_scan = Some(res); }
        }
        if let Some(mut res) = latest_scan {
            self.is_scanning = false;
            self.raw_cache.merge(std::mem::take(&mut res.new_cache_entries));
            if let Some(ref mut tree) = self.tree {
                tree.apply_measured_tokens(&res.measured_tokens);
            }
            if let Some(ref prev) = self.result {
                if self.last_selected_count == res.total_files {
                    self.last_token_delta = Some(res.estimated_tokens as isize - prev.estimated_tokens as isize);
                } else {
                    self.last_token_delta = None;
                }
            }
            self.last_selected_count = res.total_files;
            if self.inspect_path.as_ref().is_none_or(|p| !res.processed_by_path.contains_key(p)) {
                self.inspect_path = res.top_hogs.first().map(|h| h.rel_path.clone());
            }
            self.status_msg = format!(
                "{} file(s) in {}ms ({}F/{}S/{}dup/{}hdr/{}blk)",
                res.total_files, res.elapsed_ms, res.full_files, res.skeleton_files,
                res.dup_files, res.deduped_headers, res.deduped_blocks
            );
            self.result = Some(res);
        }

        if let Some(due) = self.pending_scan_at {
            let now = Instant::now();
            if now >= due { self.trigger_scan_now(ctx); }
            else { ctx.request_repaint_after(due - now); }
        }

        if let Some(t) = self.copied_toast_time {
            if t.elapsed() < Duration::from_millis(2500) {
                ctx.request_repaint_after(Duration::from_millis(250));
            } else {
                self.copied_toast_time = None;
            }
        }
    }

    fn handle_dnd(&mut self, ctx: &egui::Context) {
        let (dropped, hovering) = ctx.input(|i| (i.raw.dropped_files.clone(), !i.raw.hovered_files.is_empty()));
        if hovering {
            let rect = ctx.screen_rect();
            let p = ctx.layer_painter(LayerId::new(Order::Foreground, egui::Id::new("dnd")));
            p.rect_filled(rect, Rounding::ZERO, Color32::from_black_alpha(150));
            p.rect_stroke(
                rect.shrink(28.0_f32),
                Rounding::same(12.0_f32),
                Stroke::new(2.0_f32, Color32::from_rgb(125, 138, 255)),
            );
            p.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Drop project folder or docs",
                FontId::proportional(20.0_f32),
                Color32::WHITE,
            );
        }
        if dropped.is_empty() { return; }
        let (mut new_dir, mut added_doc) = (None, false);
        for f in dropped {
            let Some(path) = f.path else { continue; };
            if path.is_dir() { new_dir = Some(path); }
            else if path.is_file() && !self.instruction_docs.contains(&path) {
                self.instruction_docs.push(path);
                added_doc = true;
            }
        }
        if let Some(d) = new_dir { self.open_folder(ctx, d); }
        else if added_doc { self.schedule_scan(ctx); }
    }

    fn reformat_or_rescan(&mut self, ctx: &egui::Context) {
        let mut ok = false;
        if let Some(ref mut res) = self.result {
            let prev_tok = res.estimated_tokens;
            if let Some(ref mut payload) = res.cached_payload {
                payload.include_omitted = self.config.opt.include_omitted_in_output;
                payload.abbreviate_paths = self.config.opt.abbreviate_paths;
                res.raw_output = format_snapshot(payload, self.config.output_format);
                res.estimated_tokens = estimate_tokens(&res.raw_output);
                self.last_token_delta = Some(res.estimated_tokens as isize - prev_tok as isize);
                res.saved_pct = if res.raw_tokens > 0 {
                    ((res.raw_tokens as f32 - res.estimated_tokens as f32) / res.raw_tokens as f32 * 100.0).clamp(-100.0, 99.9)
                } else { 0.0 };
                let (lines, trunc) = index_preview_lines(&res.raw_output, MAX_PREVIEW_LINES);
                res.preview_lines = lines;
                res.preview_truncated = trunc;
                ok = true;
            }
        }
        if !ok && self.result.is_some() { self.schedule_scan(ctx); }
    }

    fn render_top(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("md-snapshot").size(15.5_f32).strong().color(Color32::from_rgb(130, 148, 255)));
                ui.separator();
                if help_btn(ui, true, "Open Folder", help::OPEN_FOLDER) {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        self.open_folder(ctx, dir);
                    }
                }
                if let Some(ref p) = self.root_path {
                    let s = p.to_string_lossy();
                    let char_count = s.chars().count();
                    let disp = if char_count > 68 {
                        let tail: String = s.chars().skip(char_count - 65).collect();
                        format!("...{tail}")
                    } else {
                        s.as_ref().to_string()
                    };
                    ui.label(RichText::new(disp).size(12.0_f32).strong()).on_hover_text(s.as_ref());
                } else {
                    ui.label(RichText::new("No folder selected").italics().color(Color32::GRAY));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if help_btn(ui, self.root_path.is_some(), "Refresh", help::REFRESH) {
                        self.start_tree_build(ctx, true);
                    }
                    if self.is_building_tree || self.is_scanning {
                        if help_btn(ui, true, "Cancel", help::CANCEL) {
                            self.tree_cancel.store(true, Ordering::Relaxed);
                            self.tree_id = self.tree_id.wrapping_add(1);
                            self.is_building_tree = false;
                            self.cancel_scan();
                            self.status_msg = "Cancelled.".into();
                        }
                        ui.spinner();
                    }
                });
            });
        });
    }

    fn render_bottom(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("bot").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&self.status_msg).size(11.5_f32));
                if let Some(ref res) = self.result {
                    ui.separator();
                    ui.label(RichText::new(format!("~{} tok", fmt_compact_num(res.estimated_tokens))).strong().color(Color32::from_rgb(166, 227, 161)));
                    ui.label(RichText::new(format!("({:.0}% saved vs ~{})", res.saved_pct, fmt_compact_num(res.raw_tokens))).size(11.5_f32).color(Color32::from_rgb(137, 220, 235)));
                    if let Some(d) = self.last_token_delta.filter(|&d| d != 0) {
                        let (txt, col) = if d < 0 {
                            (format!("Δ {d}"), Color32::from_rgb(166, 227, 161))
                        } else {
                            (format!("Δ +{d}"), Color32::from_rgb(249, 226, 175))
                        };
                        ui.label(RichText::new(txt).size(11.5_f32).strong().color(col));
                    }
                    let tok = res.estimated_tokens as f32;
                    ui.separator();
                    ui.label(RichText::new(format!("{:.1}KB | 128k:{:.1}% | 200k:{:.1}%", res.total_bytes as f64 / 1024.0, tok / 1280.0, tok / 2000.0)).size(11.0_f32));
                }
            });
        });
    }

    fn render_left(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("left_tree")
            .default_width(370.0_f32)
            .min_width(290.0_f32)
            .max_width(580.0_f32)
            .resizable(true)
            .show(ctx, |ui| {
                let (sel_n, tot_n, est_tok) = self.tree.as_ref().map(|t| t.count_selected()).unwrap_or((0, 0, 0));
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Files: {sel_n}/{tot_n}")).strong());
                    if est_tok > 0 {
                        ui.label(RichText::new(format!("(est ~{})", fmt_compact_num(est_tok))).size(11.0_f32).color(Color32::from_rgb(166, 227, 161)));
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    let has = self.tree.is_some();
                    if help_small_btn_en(ui, has, "All", help::TREE_ALL) {
                        if let Some(ref mut t) = self.tree { t.set_all_checked(true); }
                        self.schedule_scan(ctx);
                    }
                    if help_small_btn_en(ui, has, "None", help::TREE_NONE) {
                        if let Some(ref mut t) = self.tree { t.set_all_checked(false); }
                        self.schedule_scan(ctx);
                    }
                    if help_small_btn_en(ui, has, "Exp", help::TREE_EXP) {
                        if let Some(ref mut t) = self.tree { t.set_all_expanded(true); t.rebuild_flat_rows(&self.config.tree_search_query); }
                    }
                    if help_small_btn_en(ui, has, "Col", help::TREE_COL) {
                        if let Some(ref mut t) = self.tree { t.set_all_expanded(false); t.rebuild_flat_rows(&self.config.tree_search_query); }
                    }
                    ui.separator();
                    if help_small_btn_en(ui, sel_n > 0, "Sel→F", help::SEL_TO_FULL) {
                        if let Some(ref mut t) = self.tree { t.set_checked_files_mode(FileMode::Full); }
                        self.schedule_scan(ctx);
                    }
                    if help_small_btn_en(ui, sel_n > 0, "Sel→S", help::SEL_TO_SKEL) {
                        if let Some(ref mut t) = self.tree { t.set_checked_files_mode(FileMode::Skeleton); }
                        self.schedule_scan(ctx);
                    }
                });

                let (mut rebuild, mut save) = (false, false);
                ui.horizontal_wrapped(|ui| {
                    if help_cb(ui, &mut self.config.respect_gitignore, ".gitignore", help::GITIGNORE) { rebuild = true; save = true; }
                    if help_cb(ui, &mut self.config.show_ignored, "Show ign", help::SHOW_IGNORED) { rebuild = true; }
                    if help_cb(ui, &mut self.config.ignore_test_files, "Skip tests", help::SKIP_TESTS) { rebuild = true; save = true; }
                });
                ui.horizontal(|ui| {
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut self.config.tree_search_query)
                            .hint_text("Search...")
                            .desired_width(ui.available_width() - 28.0_f32),
                    );
                    let changed = r.changed();
                    tip(r, help::TREE_SEARCH);
                    if changed || self.config.tree_search_query != self.last_search_query {
                        if let Some(ref mut t) = self.tree { t.rebuild_flat_rows(&self.config.tree_search_query); }
                        self.last_search_query = self.config.tree_search_query.clone();
                    }
                    if !self.config.tree_search_query.is_empty() && ui.small_button("x").clicked() {
                        self.config.tree_search_query.clear();
                        if let Some(ref mut t) = self.tree { t.rebuild_flat_rows(""); }
                        self.last_search_query.clear();
                    }
                });
                if rebuild { self.start_tree_build(ctx, true); }
                if save { self.config.save_to_disk(); }

                ui.label(RichText::new("[F] Full  [S] Skeleton  (hover any option for help)").size(10.0_f32).color(Color32::GRAY));
                ui.separator();

                let events = self.tree.as_ref().map(|t| render_file_tree(ui, t, !self.config.tree_search_query.trim().is_empty()));
                if self.tree.is_none() {
                    ui.centered_and_justified(|ui| {
                        ui.label(RichText::new(if self.is_building_tree { "Indexing..." } else { "Open a folder." }).color(Color32::GRAY));
                    });
                }
                if let Some(ev) = events {
                    let mut scan = false;
                    if let Some(id) = ev.toggled_expand {
                        if let Some(ref mut t) = self.tree { t.toggle_expand(id); t.rebuild_flat_rows(&self.config.tree_search_query); }
                    }
                    if let Some(id) = ev.toggled_check {
                        if let Some(ref mut t) = self.tree { t.toggle_check(id); scan = true; }
                    }
                    if let Some(id) = ev.toggled_mode {
                        if let Some(ref mut t) = self.tree { t.toggle_mode(id); scan = true; }
                    }
                    if scan { self.schedule_scan(ctx); }
                }
            });
    }

    fn render_central(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut fmt_changed = false;
            ui.horizontal(|ui| {
                fmt_changed |= help_radio(ui, &mut self.config.output_format, OutputFormat::Compact, OutputFormat::Compact.label(), help::FMT_COMPACT);
                fmt_changed |= help_radio(ui, &mut self.config.output_format, OutputFormat::CompactXml, OutputFormat::CompactXml.label(), help::FMT_XML);
                fmt_changed |= help_radio(ui, &mut self.config.output_format, OutputFormat::Markdown, OutputFormat::Markdown.label(), help::FMT_MARKDOWN);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let has = self.result.is_some();
                    let copy_r = ui.add_enabled(has, egui::Button::new(RichText::new("Copy").strong().color(Color32::WHITE)).fill(Color32::from_rgb(88, 101, 242)));
                    let copy_clicked = copy_r.clicked();
                    tip(copy_r, help::COPY_OUT);
                    if copy_clicked {
                        if let Some(ref r) = self.result {
                            ctx.output_mut(|o| o.copied_text = r.raw_output.clone());
                            self.copied_toast_time = Some(Instant::now());
                            ctx.request_repaint_after(Duration::from_millis(250));
                        }
                    }

                    let save_r = ui.add_enabled(has, egui::Button::new(RichText::new("Save").strong().color(Color32::WHITE)).fill(Color32::from_rgb(46, 128, 82)));
                    let save_clicked = save_r.clicked();
                    tip(save_r, help::SAVE_OUT);
                    if save_clicked {
                        if let Some(ref r) = self.result {
                            let ext = self.config.output_format.extension();
                            if let Some(p) = rfd::FileDialog::new().set_file_name(format!("snapshot.{ext}")).add_filter(self.config.output_format.label(), &[ext]).save_file() {
                                match std::fs::write(&p, &r.raw_output) {
                                    Ok(_) => self.status_msg = format!("Saved: {}", p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()),
                                    Err(e) => self.status_msg = format!("Save failed: {e}"),
                                }
                            }
                        }
                    }
                    if self.copied_toast_time.is_some() {
                        ui.label(RichText::new("Copied!").color(Color32::from_rgb(166, 227, 161)).strong());
                    }
                });
            });
            if fmt_changed {
                self.config.save_to_disk();
                self.reformat_or_rescan(ctx);
            }

            ui.separator();
            let skip_n = self.result.as_ref().map(|r| r.omitted_files.len()).unwrap_or(0)
                + self.tree_warnings.len()
                + usize::from(self.tree_truncated);
            let doc_n = self.instruction_docs.len();
            ui.horizontal_wrapped(|ui| {
                tip(ui.selectable_value(&mut self.active_tab, ViewTab::Preview, "Preview"), help::TAB_PREVIEW);
                tip(ui.selectable_value(&mut self.active_tab, ViewTab::Compressor, "Compressor & Skeleton"), help::TAB_COMPRESSOR);
                tip(ui.selectable_value(&mut self.active_tab, ViewTab::Tree, "Tree"), help::TAB_TREE);
                tip(ui.selectable_value(&mut self.active_tab, ViewTab::Stats, "Stats & Hogs"), help::TAB_STATS);
                tip(ui.selectable_value(&mut self.active_tab, ViewTab::Skipped, format!("Skipped ({skip_n})")), help::TAB_SKIPPED);
                tip(ui.selectable_value(&mut self.active_tab, ViewTab::Docs, format!("Docs ({doc_n})")), help::TAB_DOCS);
                tip(ui.selectable_value(&mut self.active_tab, ViewTab::Ignores, "Ignores"), help::TAB_IGNORES);
            });
            ui.separator();

            match self.active_tab {
                ViewTab::Preview => self.render_preview_tab(ui),
                ViewTab::Compressor => self.render_compressor_tab(ui, ctx),
                ViewTab::Tree => self.render_tree_tab(ui),
                ViewTab::Stats => self.render_stats_tab(ui, ctx),
                ViewTab::Skipped => self.render_skipped_tab(ui),
                ViewTab::Docs => self.render_docs_tab(ui, ctx),
                ViewTab::Ignores => self.render_ignores_tab(ui, ctx),
            }
        });
    }

    fn render_compressor_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let (mut opt_changed, mut only_reformat) = (false, false);

        ScrollArea::vertical().id_salt("compressor_studio").auto_shrink([false, false]).show(ui, |ui| {
            ui.label(
                RichText::new("Hover your mouse over ANY button, dropdown, or checkbox below to see a simple explanation + Before/After example.")
                    .size(11.0_f32)
                    .italics()
                    .color(Color32::from_rgb(249, 226, 175)),
            );

            if let Some(ref res) = self.result {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("Raw ~{}", fmt_compact_num(res.raw_tokens))).strong());
                    ui.label("->");
                    ui.label(RichText::new(format!("~{}", fmt_compact_num(res.estimated_tokens))).strong().color(Color32::from_rgb(166, 227, 161)));
                    ui.label(RichText::new(format!("({:.1}% saved)", res.saved_pct)).strong().color(Color32::from_rgb(137, 220, 235)));
                    if let Some(d) = self.last_token_delta.filter(|&d| d != 0) {
                        ui.label(
                            RichText::new(if d < 0 { format!("Last toggle: {d} tok") } else { format!("Last toggle: +{d} tok") })
                                .color(if d < 0 { Color32::from_rgb(166, 227, 161) } else { Color32::from_rgb(249, 226, 175) }),
                        );
                    }
                });
            }
            ui.separator();

            ui.label(RichText::new("Compression Pipeline (Live — applies instantly from RAM cache)").strong().size(13.5_f32));
            ui.horizontal_wrapped(|ui| {
                if help_small_btn(ui, "Raw", help::OPT_RAW) { self.config.opt = OptimizationOptions::raw(); opt_changed = true; }
                if help_small_btn(ui, "Lean", help::OPT_LEAN) { self.config.opt = OptimizationOptions::lean(); opt_changed = true; }
                if help_small_btn(ui, "Aggressive", help::OPT_AGGRESSIVE) { self.config.opt = OptimizationOptions::aggressive(); opt_changed = true; }
                if help_small_btn(ui, "Extreme", help::OPT_EXTREME) { self.config.opt = OptimizationOptions::extreme(); opt_changed = true; }
                ui.separator();
                ui.label("Blanks:");
                if help_sel(ui, self.config.opt.blank_lines == BlankLineMode::Keep, BlankLineMode::Keep.label(), help::BLANK_KEEP) {
                    self.config.opt.blank_lines = BlankLineMode::Keep; opt_changed = true;
                }
                if help_sel(ui, self.config.opt.blank_lines == BlankLineMode::MaxOne, BlankLineMode::MaxOne.label(), help::BLANK_MAX1) {
                    self.config.opt.blank_lines = BlankLineMode::MaxOne; opt_changed = true;
                }
                if help_sel(ui, self.config.opt.blank_lines == BlankLineMode::RemoveAll, BlankLineMode::RemoveAll.label(), help::BLANK_REMOVE) {
                    self.config.opt.blank_lines = BlankLineMode::RemoveAll; opt_changed = true;
                }
                ui.separator();
                ui.label("Indent:");
                if help_sel(ui, self.config.opt.indent_mode == IndentMode::Keep, IndentMode::Keep.label(), help::INDENT_KEEP) {
                    self.config.opt.indent_mode = IndentMode::Keep; opt_changed = true;
                }
                if help_sel(ui, self.config.opt.indent_mode == IndentMode::TwoSpaces, IndentMode::TwoSpaces.label(), help::INDENT_2SP) {
                    self.config.opt.indent_mode = IndentMode::TwoSpaces; opt_changed = true;
                }
                if help_sel(ui, self.config.opt.indent_mode == IndentMode::Tab, IndentMode::Tab.label(), help::INDENT_TAB) {
                    self.config.opt.indent_mode = IndentMode::Tab; opt_changed = true;
                }
                if help_sel(ui, self.config.opt.indent_mode == IndentMode::StripBraceLangs, IndentMode::StripBraceLangs.label(), help::INDENT_STRIP) {
                    self.config.opt.indent_mode = IndentMode::StripBraceLangs; opt_changed = true;
                }
            });

            egui::Grid::new("opt_grid").num_columns(3).spacing([14.0_f32, 5.0_f32]).show(ui, |ui| {
                opt_changed |= help_cb(ui, &mut self.config.opt.strip_comments, "Strip comments", help::STRIP_COMMENTS);
                opt_changed |= help_cb_enabled(ui, self.config.opt.strip_comments, &mut self.config.opt.keep_doc_comments, "Keep doc comments", help::KEEP_DOC_COMMENTS);
                opt_changed |= help_cb(ui, &mut self.config.opt.strip_imports, "Strip imports/use/#include", help::STRIP_IMPORTS);
                ui.end_row();
                opt_changed |= help_cb(ui, &mut self.config.opt.strip_test_blocks, "Strip test blocks", help::STRIP_TEST_BLOCKS);
                opt_changed |= help_cb(ui, &mut self.config.opt.strip_debug_logs, "Strip debug logs", help::STRIP_DEBUG_LOGS);
                opt_changed |= help_cb(ui, &mut self.config.opt.fold_long_literals, "Fold base64 / SVG blobs", help::FOLD_BLOBS);
                ui.end_row();
                opt_changed |= help_cb(ui, &mut self.config.opt.collapse_arrays, "Collapse long arrays", help::COLLAPSE_ARRAYS);
                opt_changed |= help_cb(ui, &mut self.config.opt.minify_punctuation, "Minify punctuation", help::MINIFY_PUNCT);
                opt_changed |= help_cb(ui, &mut self.config.opt.collapse_newlines, "Join lines (brace langs)", help::JOIN_LINES);
                ui.end_row();
                opt_changed |= help_cb(ui, &mut self.config.opt.minify_json, "Minify JSON", help::MINIFY_JSON);
                opt_changed |= help_cb(ui, &mut self.config.opt.minify_markup_css, "Minify CSS/HTML/XML", help::MINIFY_WEB);
                opt_changed |= help_cb(ui, &mut self.config.opt.deduplication, "SHA-256 file dedup", help::FILE_DEDUP);
                ui.end_row();
                opt_changed |= help_cb(ui, &mut self.config.opt.dedup_license_headers, "Dedup license headers", help::DEDUP_HEADERS);
                opt_changed |= help_cb(ui, &mut self.config.opt.dedup_repeated_blocks, "Dedup repeated blocks", help::DEDUP_BLOCKS);
                if help_cb(ui, &mut self.config.opt.abbreviate_paths, "Abbreviate dir paths", help::ABBR_PATHS) { only_reformat = true; }
                ui.end_row();
                opt_changed |= help_cb(ui, &mut self.config.opt.compact_tree, "Compact grouped tree", help::COMPACT_TREE);
                if help_cb(ui, &mut self.config.opt.include_omitted_in_output, "Include skipped list", help::INCLUDE_OMITTED) { only_reformat = true; }
                ui.label("");
                ui.end_row();
            });

            ui.horizontal(|ui| {
                ui.label("Max file:");
                let r1 = ui.add(egui::DragValue::new(&mut self.config.max_file_size_kb).range(16..=16_384).speed(16.0).suffix(" KB"));
                opt_changed |= r1.changed();
                tip(r1, help::MAX_FILE_KB);
                ui.separator();
                ui.label("Max output:");
                let r2 = ui.add(egui::DragValue::new(&mut self.config.total_output_limit_mb).range(1..=200).speed(0.5).suffix(" MB"));
                opt_changed |= r2.changed();
                tip(r2, help::MAX_OUTPUT_MB);
                ui.separator();
                ui.label("Default new file:");
                if help_sel(ui, self.config.default_check_mode == FileMode::Full, "Full", help::DEFAULT_FULL) {
                    self.config.default_check_mode = FileMode::Full; self.config.save_to_disk();
                }
                if help_sel(ui, self.config.default_check_mode == FileMode::Skeleton, "Skeleton", help::DEFAULT_SKEL) {
                    self.config.default_check_mode = FileMode::Skeleton; self.config.save_to_disk();
                }
            });

            ui.add_space(8.0_f32);
            ui.separator();
            ui.label(RichText::new("Skeleton / Signatures Extractor (Python, Go, Rust, C, C++, C#, JS, TS, PHP, ...)").strong().size(13.5_f32));
            ui.horizontal_wrapped(|ui| {
                if help_small_btn(ui, "Detailed", help::SKEL_DETAILED) { self.config.skel = SkeletonOptions::detailed(); opt_changed = true; }
                if help_small_btn(ui, "API Only", help::SKEL_API_ONLY) { self.config.skel = SkeletonOptions::api_only(); opt_changed = true; }
                if help_small_btn(ui, "Ultra Map", help::SKEL_ULTRA_MAP) { self.config.skel = SkeletonOptions::ultra_map(); opt_changed = true; }
                ui.separator();
                ui.label("Visibility:");
                if help_sel(ui, self.config.skel.visibility == VisibilityFilter::All, VisibilityFilter::All.label(), help::VIS_ALL) {
                    self.config.skel.visibility = VisibilityFilter::All; opt_changed = true;
                }
                if help_sel(ui, self.config.skel.visibility == VisibilityFilter::PublicOnly, VisibilityFilter::PublicOnly.label(), help::VIS_PUBLIC) {
                    self.config.skel.visibility = VisibilityFilter::PublicOnly; opt_changed = true;
                }
                ui.separator();
                ui.label("Body:");
                if help_sel(ui, self.config.skel.body_mode == BodyMode::Drop, BodyMode::Drop.label(), help::BODY_DROP) {
                    self.config.skel.body_mode = BodyMode::Drop; opt_changed = true;
                }
                if help_sel(ui, self.config.skel.body_mode == BodyMode::SignatureOnly, BodyMode::SignatureOnly.label(), help::BODY_ULTRA) {
                    self.config.skel.body_mode = BodyMode::SignatureOnly; opt_changed = true;
                }
                if help_sel(ui, self.config.skel.body_mode == BodyMode::Preview, BodyMode::Preview.label(), help::BODY_PREVIEW) {
                    self.config.skel.body_mode = BodyMode::Preview; opt_changed = true;
                }
                if self.config.skel.body_mode == BodyMode::Preview {
                    let sr = ui.add(egui::Slider::new(&mut self.config.skel.body_preview_lines, 1..=10).suffix("L"));
                    opt_changed |= sr.changed();
                    tip(sr, help::BODY_PREVIEW_N);
                }
            });

            let s = &mut self.config.skel;
            egui::Grid::new("skel_grid").num_columns(3).spacing([14.0_f32, 5.0_f32]).show(ui, |ui| {
                opt_changed |= help_cb(ui, &mut s.keep_types, "Keep types/classes/structs", help::SK_TYPES);
                opt_changed |= help_cb(ui, &mut s.keep_fields, "Keep fields/properties/variants", help::SK_FIELDS);
                opt_changed |= help_cb(ui, &mut s.keep_functions, "Keep functions/methods", help::SK_FNS);
                ui.end_row();
                opt_changed |= help_cb(ui, &mut s.keep_impl_blocks, "Keep impl/extensions", help::SK_IMPLS);
                opt_changed |= help_cb(ui, &mut s.keep_constants, "Keep constants/#define", help::SK_CONSTS);
                opt_changed |= help_cb(ui, &mut s.keep_namespaces, "Keep mod/namespace/pkg", help::SK_NS);
                ui.end_row();
                opt_changed |= help_cb(ui, &mut s.keep_imports, "Keep imports/#include", help::SK_IMPORTS);
                opt_changed |= help_cb(ui, &mut s.keep_macros_attrs, "Keep attrs/decorators", help::SK_ATTRS);
                opt_changed |= help_cb(ui, &mut s.keep_doc_comments, "Keep doc comments", help::SK_DOCS);
                ui.end_row();
                opt_changed |= help_cb(ui, &mut s.keep_tests, "Keep tests in skeleton", help::SK_TESTS);
                opt_changed |= help_cb(ui, &mut s.keep_param_names, "Keep param names", help::SK_PNAMES);
                opt_changed |= help_cb(ui, &mut s.keep_param_types, "Keep param types", help::SK_PTYPES);
                ui.end_row();
                opt_changed |= help_cb(ui, &mut s.keep_return_types, "Keep return types", help::SK_RET);
                opt_changed |= help_cb(ui, &mut s.keep_generics_where, "Keep generics / where", help::SK_GENERICS);
                opt_changed |= help_cb(ui, &mut s.keep_default_values, "Keep default values", help::SK_DEFAULTS);
                ui.end_row();
                opt_changed |= help_cb(ui, &mut s.keep_modifiers, "Keep modifiers (async/virtual)", help::SK_MODS);
                opt_changed |= help_cb(ui, &mut s.keep_control_hints, "Call/err flow hints", help::SK_HINTS);
                opt_changed |= help_cb(ui, &mut s.collapse_signatures_1line, "1-line signatures", help::SK_1LINE);
                ui.end_row();
                opt_changed |= help_cb(ui, &mut s.compact_struct_inline, "Inline structs/classes", help::SK_INLINE_S);
                opt_changed |= help_cb(ui, &mut s.compact_enum_inline, "Inline enums", help::SK_INLINE_E);
                opt_changed |= help_cb(ui, &mut s.strip_empty_containers, "Drop empty impl/ns", help::SK_DROP_EMPTY);
                ui.end_row();
            });

            ui.add_space(8.0_f32);
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Boilerplate Removal (all OFF by default)").strong().size(13.5_f32));
                if help_small_btn(ui, "All OFF", help::BP_ALL_OFF) { self.config.bp.set_all(false); opt_changed = true; }
                if help_small_btn(ui, "All ON", help::BP_ALL_ON) { self.config.bp.set_all(true); opt_changed = true; }
            });
            let bp = &mut self.config.bp;
            egui::Grid::new("bp_grid").num_columns(3).spacing([14.0_f32, 5.0_f32]).show(ui, |ui| {
                opt_changed |= help_cb(ui, &mut bp.divider_lines, "Divider lines (// ===)", help::BP_DIVIDERS);
                opt_changed |= help_cb(ui, &mut bp.cpp_include_guards, "C/C++ include guards", help::BP_CPP_GUARDS);
                opt_changed |= help_cb(ui, &mut bp.go_err_checks, "Go fold if err != nil", help::BP_GO_ERR);
                ui.end_row();
                opt_changed |= help_cb(ui, &mut bp.rust_trivial_impls, "Rust trivial impls", help::BP_RUST_IMPLS);
                opt_changed |= help_cb(ui, &mut bp.rust_extern_crate, "Rust extern crate", help::BP_RUST_EXTERN);
                opt_changed |= help_cb(ui, &mut bp.php_strict_types, "PHP strict_types", help::BP_PHP_STRICT);
                ui.end_row();
                opt_changed |= help_cb(ui, &mut bp.oop_getters_setters, "OOP getters/setters", help::BP_OOP_GS);
                opt_changed |= help_cb(ui, &mut bp.oop_trivial_ctors, "OOP trivial ctors", help::BP_OOP_CTOR);
                opt_changed |= help_cb(ui, &mut bp.js_directives_barrel, "JS directives/barrels", help::BP_JS_BARREL);
                ui.end_row();
                opt_changed |= help_cb(ui, &mut bp.py_main_guard, "Python __main__ guard", help::BP_PY_MAIN);
                opt_changed |= help_cb(ui, &mut bp.py_trivial_init, "Python trivial __init__", help::BP_PY_INIT);
                ui.label("");
                ui.end_row();
            });

            ui.add_space(6.0_f32);
            ui.separator();
            ui.label(RichText::new("Live Single-File Diff (Raw vs Processed)").strong());
            self.render_live_diff_box(ui);
        });

        if only_reformat {
            self.config.save_to_disk();
            self.reformat_or_rescan(ctx);
        } else if opt_changed {
            self.config.save_to_disk();
            self.schedule_scan(ctx);
        }
    }

    fn render_live_diff_box(&mut self, ui: &mut egui::Ui) {
        let Some(ref res) = self.result else {
            ui.label(RichText::new("Check any file on the left to inspect live compression.").color(Color32::GRAY));
            return;
        };
        let mut paths: Vec<String> = res.processed_by_path.keys().cloned().collect();
        paths.sort();
        if paths.is_empty() {
            ui.label(RichText::new("No cached processed files (snapshot > 4MB).").color(Color32::GRAY));
            return;
        }
        let mut current = self.inspect_path.clone().unwrap_or_else(|| paths[0].clone());
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("inspect_file_cb")
                .selected_text(&current)
                .width(340.0_f32)
                .show_ui(ui, |ui| {
                    for p in &paths {
                        ui.selectable_value(&mut current, p.clone(), p);
                    }
                });
            let raw_t = self.raw_cache.entries.get(&current).map(|(_, s)| estimate_tokens(s)).unwrap_or(0);
            let out_t = res.processed_by_path.get(&current).map(|s| estimate_tokens(s)).unwrap_or(0);
            let pct = if raw_t > 0 { (raw_t as f32 - out_t as f32) / raw_t as f32 * 100.0 } else { 0.0 };
            ui.label(RichText::new(format!("~{raw_t} -> ~{out_t} tok ({pct:.0}% saved)")).strong().color(Color32::from_rgb(166, 227, 161)));
        });
        self.inspect_path = Some(current.clone());

        let raw_text = self.raw_cache.entries.get(&current).map(|(_, s)| s.as_str()).unwrap_or("");
        let out_text = res.processed_by_path.get(&current).map(String::as_str).unwrap_or("");

        ui.columns(2, |cols| {
            cols[0].label(RichText::new("RAW").size(10.5_f32).strong().color(Color32::GRAY));
            ScrollArea::both().id_salt("diff_raw").max_height(260.0_f32).show(&mut cols[0], |ui| {
                let (s, cut) = truncate_chars(raw_text, 16_000);
                ui.add(egui::Label::new(RichText::new(if cut { format!("{s}\n...") } else { s.to_string() }).monospace().size(11.0_f32)).selectable(true));
            });
            cols[1].label(RichText::new("COMPRESSED / SKELETON").size(10.5_f32).strong().color(Color32::from_rgb(137, 220, 235)));
            ScrollArea::both().id_salt("diff_out").max_height(260.0_f32).show(&mut cols[1], |ui| {
                let (s, cut) = truncate_chars(out_text, 16_000);
                ui.add(egui::Label::new(RichText::new(if cut { format!("{s}\n...") } else { s.to_string() }).monospace().size(11.0_f32).color(Color32::from_rgb(205, 214, 244))).selectable(true));
            });
        });
    }

    fn render_preview_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            help_cb(ui, &mut self.split_preview, "Split single-file view (Raw | Output)", help::SPLIT_PREVIEW);
        });
        if self.split_preview {
            self.render_live_diff_box(ui);
            return;
        }
        let Some(ref res) = self.result else {
            ui.centered_and_justified(|ui| {
                ui.label(RichText::new("Check files on the left ([S] for Skeleton) or Drop a folder.").color(Color32::GRAY));
            });
            return;
        };
        if res.preview_truncated {
            ui.label(RichText::new("Showing first 40,000 lines. Copy/Save exports full output.").size(11.0_f32).italics().color(Color32::from_rgb(249, 226, 175)));
        }
        let total = res.preview_lines.len();
        ScrollArea::both().id_salt("out_prev").auto_shrink([false, false]).show_rows(ui, PREVIEW_ROW_HEIGHT, total, |ui, range| {
            for i in range {
                let r = &res.preview_lines[i];
                let line = &res.raw_output[r.start..r.end];
                let (shown, cut) = truncate_chars(line, PREVIEW_MAX_LINE_CHARS);
                let col = if line.starts_with('@') || line.starts_with("<f ") || line.starts_with("<d ") || line.starts_with("## `") {
                    Color32::from_rgb(137, 180, 250)
                } else { Color32::from_rgb(205, 214, 244) };
                ui.add(egui::Label::new(RichText::new(if cut { format!("{shown}...") } else { shown.to_string() }).monospace().size(12.0_f32).color(col)).selectable(true));
            }
        });
    }

    fn render_tree_tab(&self, ui: &mut egui::Ui) {
        let Some(ref res) = self.result else {
            ui.label(RichText::new("No files packed yet.").color(Color32::GRAY));
            return;
        };
        ScrollArea::both().id_salt("pretty_tree").auto_shrink([false, false]).show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(&res.pretty_tree).monospace().size(12.0_f32)).selectable(true));
        });
    }

    fn render_stats_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(ref res) = self.result else {
            ui.label(RichText::new("Pack files first.").color(Color32::GRAY));
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!(
                    "Raw ~{} -> Out ~{} ({:.1}% saved) | {:.1}KB -> {:.1}KB",
                    fmt_compact_num(res.raw_tokens),
                    fmt_compact_num(res.estimated_tokens),
                    res.saved_pct,
                    res.raw_bytes as f64 / 1024.0,
                    res.total_bytes as f64 / 1024.0,
                ))
                .strong(),
            );
            ui.separator();
            ui.label(format!("Full:{} Skel:{} Dup:{} Hdr:{} Blk:{}", res.full_files, res.skeleton_files, res.dup_files, res.deduped_headers, res.deduped_blocks));
        });
        let tok = res.estimated_tokens as f32;
        ui.horizontal(|ui| {
            ui.label("128k:"); ui.add(egui::ProgressBar::new((tok / 128_000.0).min(1.0)).desired_width(130.0_f32).show_percentage());
            ui.label("200k:"); ui.add(egui::ProgressBar::new((tok / 200_000.0).min(1.0)).desired_width(130.0_f32).show_percentage());
        });
        ui.separator();

        let (mut mode_act, mut uncheck_act, mut inspect_act) = (None, None, None);
        ScrollArea::vertical().id_salt("hogs").auto_shrink([false, false]).show(ui, |ui| {
            let total_out = res.estimated_tokens.max(1) as f32;
            for st in &res.top_hogs {
                let pct = st.final_tokens as f32 / total_out * 100.0;
                ui.horizontal(|ui| {
                    let next = if st.is_skeleton { FileMode::Full } else { FileMode::Skeleton };
                    if help_small_btn(ui, if st.is_skeleton { "→Full" } else { "→Skel" }, help::STAT_TOGGLE_MODE) {
                        mode_act = Some((st.rel_path.clone(), next));
                    }
                    if help_small_btn(ui, "Diff", help::STAT_DIFF) { inspect_act = Some(st.rel_path.clone()); }
                    if help_small_btn(ui, "x", help::STAT_UNCHECK) { uncheck_act = Some(st.rel_path.clone()); }
                    let col = if pct >= 15.0 { Color32::from_rgb(243, 139, 168) } else if pct >= 5.0 { Color32::from_rgb(249, 226, 175) } else { Color32::from_rgb(166, 227, 161) };
                    ui.label(RichText::new(format!("~{:>6} ({:>4.1}%)", fmt_compact_num(st.final_tokens), pct)).monospace().size(11.5_f32).color(col));
                    let saved = if st.raw_tokens > st.final_tokens {
                        format!(" [-{:.0}%]", (st.raw_tokens - st.final_tokens) as f32 / st.raw_tokens.max(1) as f32 * 100.0)
                    } else { String::new() };
                    ui.label(format!("{}{}{}", st.rel_path, if st.is_duplicate { " [dup]" } else if st.is_skeleton { " [S]" } else { "" }, saved));
                });
            }
        });

        let mut changed = false;
        if let Some((p, m)) = mode_act { if let Some(ref mut t) = self.tree { changed |= t.set_mode_by_path(&p, m); } }
        if let Some(p) = uncheck_act { if let Some(ref mut t) = self.tree { changed |= t.uncheck_path(&p); } }
        if let Some(p) = inspect_act { self.inspect_path = Some(p); self.split_preview = true; self.active_tab = ViewTab::Preview; }
        if changed { self.schedule_scan(ctx); }
    }

    fn render_skipped_tab(&self, ui: &mut egui::Ui) {
        ScrollArea::vertical().id_salt("skipped").auto_shrink([false, false]).show(ui, |ui| {
            if self.tree_truncated {
                ui.label(RichText::new("[warn] Tree node limit reached (200,000 nodes).").size(12.0_f32).color(Color32::from_rgb(243, 139, 168)));
            }
            for w in &self.tree_warnings {
                ui.label(RichText::new(format!("[warn] {w}")).size(12.0_f32).color(Color32::from_rgb(249, 226, 175)));
            }
            if let Some(ref r) = self.result {
                for (p, reason) in &r.omitted_files { ui.label(RichText::new(format!("- {p}: {reason}")).size(12.0_f32)); }
                if r.omitted_files.is_empty() && self.tree_warnings.is_empty() && !self.tree_truncated {
                    ui.label("No skipped files.");
                }
            } else if self.tree_warnings.is_empty() && !self.tree_truncated {
                ui.label("No skipped files.");
            }
        });
    }

    fn render_docs_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Extra Context Docs").strong());
            if help_btn(ui, true, "+ Add Doc", help::ADD_DOC) {
                if let Some(files) = rfd::FileDialog::new().add_filter("Text/MD", &["md", "txt", "prompt"]).pick_files() {
                    let mut added = false;
                    for f in files { if !self.instruction_docs.contains(&f) { self.instruction_docs.push(f); added = true; } }
                    if added { self.schedule_scan(ctx); }
                }
            }
        });
        ui.separator();
        let mut rm = None;
        for (i, d) in self.instruction_docs.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(d.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default());
                if ui.small_button("Remove").clicked() { rm = Some(i); }
            });
        }
        if let Some(i) = rm { self.instruction_docs.remove(i); self.schedule_scan(ctx); }
    }

    fn render_ignores_tab(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut changed = false;
        ScrollArea::vertical().id_salt("ignores").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal(|ui| {
                changed |= help_cb(ui, &mut self.config.skip_binary_extensions, "Fast-skip binary extensions", help::FAST_SKIP_BIN);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if help_btn(ui, true, "Reset Defaults", help::RESET_IGNORES) {
                        self.config.reset_ignore_defaults();
                        changed = true;
                    }
                });
            });
            ui.add_space(6.0_f32);
            tip(ui.label(RichText::new("Ignored Directories / Globs (hover for help)").strong()), help::IGN_DIRS);
            changed |= render_chip_input(ui, &mut self.config.ignored_directories, &mut self.config.ignore_dir_input, "e.g. .next or *.egg-info");
            ui.add_space(10.0_f32);
            tip(ui.label(RichText::new("Ignored Files / Lockfiles / Globs (hover for help)").strong()), help::IGN_FILES);
            changed |= render_chip_input(ui, &mut self.config.ignored_files, &mut self.config.ignore_file_input, "e.g. Cargo.lock or *.min.js");
        });
        if changed {
            self.config.save_to_disk();
            self.start_tree_build(ctx, true);
        }
    }
}

impl eframe::App for MdSnapshotApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_dnd(ctx);
        self.poll_jobs(ctx);
        self.render_top(ctx);
        self.render_bottom(ctx);
        self.render_left(ctx);
        self.render_central(ctx);
    }
}