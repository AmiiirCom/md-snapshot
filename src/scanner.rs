use crate::boilerplate::strip_boilerplate;
use crate::config::{AppConfig, FileMode};
use crate::formatters::{format_snapshot, SnapshotFile, SnapshotPayload};
use crate::optimizer::{
    collapse_arrays, collapse_newlines, estimate_tokens, extract_leading_header_hash,
    fold_long_literals, minify_json, minify_markup_css, minify_punctuation, normalize_whitespace,
    strip_comments, strip_debug_logs, strip_imports, strip_tests_lang, Language,
};
use crate::skeleton::extract_skeleton;
use crate::tree::SelectedFile;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

const MAX_PREVIEW_LINES: usize = 40_000;
const CACHE_PAYLOAD_MAX_BYTES: usize = 2 * 1024 * 1024;
const RAW_CACHE_MAX_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct FileTokenStat {
    pub rel_path: String,
    pub raw_tokens: usize,
    pub final_tokens: usize,
    pub is_skeleton: bool,
    pub is_duplicate: bool,
}

#[derive(Default)]
pub struct RawFileCache {
    pub entries: HashMap<String, (u64, Arc<String>)>,
    pub total_bytes: usize,
}

impl RawFileCache {
    pub fn retain_selected(&mut self, selected: &[SelectedFile]) {
        let keep: HashSet<&str> = selected.iter().map(|s| s.rel_path.as_str()).collect();
        self.entries.retain(|k, (_, v)| {
            let ok = keep.contains(k.as_str());
            if !ok {
                self.total_bytes = self.total_bytes.saturating_sub(v.len());
            }
            ok
        });
    }

    pub fn merge(&mut self, new_entries: Vec<(String, u64, Arc<String>)>) {
        for (k, size, content) in new_entries {
            if self.total_bytes + content.len() > RAW_CACHE_MAX_BYTES {
                continue;
            }
            if let Some((_, old)) = self.entries.insert(k, (size, content.clone())) {
                self.total_bytes = self.total_bytes.saturating_sub(old.len());
            }
            self.total_bytes += content.len();
        }
    }
}

pub struct ScanResult {
    pub raw_output: String,
    pub preview_lines: Vec<Range<usize>>,
    pub preview_truncated: bool,
    pub pretty_tree: String,
    pub omitted_files: Vec<(String, String)>,
    pub total_files: usize,
    pub full_files: usize,
    pub skeleton_files: usize,
    pub dup_files: usize,
    pub deduped_headers: usize,
    pub deduped_blocks: usize,
    pub raw_bytes: usize,
    pub total_bytes: usize,
    pub raw_tokens: usize,
    pub estimated_tokens: usize,
    pub saved_pct: f32,
    pub top_hogs: Vec<FileTokenStat>,
    pub measured_tokens: HashMap<String, usize>,
    pub processed_by_path: HashMap<String, String>,
    pub new_cache_entries: Vec<(String, u64, Arc<String>)>,
    pub cached_payload: Option<SnapshotPayload>,
    pub elapsed_ms: u128,
}

struct ProcessedItem {
    rel_path: String,
    size_bytes: u64,
    is_skeleton: bool,
    raw_bytes: usize,
    raw_tokens: usize,
    header_info: Option<(usize, String, String)>,
    content: String,
    content_hash: Option<String>,
    skip_reason: Option<String>,
    loaded_raw: Option<Arc<String>>,
}

pub fn execute_scan(
    selected: Vec<SelectedFile>,
    config: AppConfig,
    instruction_paths: Vec<PathBuf>,
    raw_snapshot_cache: HashMap<String, (u64, Arc<String>)>,
    cancel_flag: Arc<AtomicBool>,
) -> Option<ScanResult> {
    let start = Instant::now();

    let mut instructions = Vec::new();
    for doc_path in instruction_paths {
        if let Ok(buf) = read_file_bounded(&doc_path, 512 * 1024) {
            if let Ok(text) = String::from_utf8(buf) {
                let name = doc_path
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "instruction.md".into());
                instructions.push((name, text));
            }
        }
    }

    let max_file_bytes = (config.max_file_size_kb.max(1) as u64) * 1024;
    let max_output_bytes = config.total_output_limit_mb.max(1) * 1024 * 1024;

    let mut processed: Vec<ProcessedItem> = if selected.len() >= 12 {
        let threads = std::thread::available_parallelism()
            .map(|n| n.get().clamp(2, 8))
            .unwrap_or(4);
        let chunk_size = selected.len().div_ceil(threads);
        let mut results = Vec::with_capacity(threads);
        std::thread::scope(|s| {
            let mut handles = Vec::new();
            for chunk in selected.chunks(chunk_size) {
                let cfg = &config;
                let cancel = &cancel_flag;
                let rcache = &raw_snapshot_cache;
                handles.push(s.spawn(move || {
                    let mut local = Vec::with_capacity(chunk.len());
                    for sf in chunk {
                        if cancel.load(Ordering::Relaxed) {
                            break;
                        }
                        let cached = rcache
                            .get(&sf.rel_path)
                            .and_then(|(sz, c)| (*sz == sf.size_bytes).then(|| c.clone()));
                        local.push(process_single_file(sf, cfg, max_file_bytes, cached));
                    }
                    local
                }));
            }
            for h in handles {
                if let Ok(v) = h.join() {
                    results.push(v);
                }
            }
        });
        results.into_iter().flatten().collect()
    } else {
        let mut local = Vec::with_capacity(selected.len());
        for sf in &selected {
            if cancel_flag.load(Ordering::Relaxed) {
                return None;
            }
            let cached = raw_snapshot_cache
                .get(&sf.rel_path)
                .and_then(|(sz, c)| (*sz == sf.size_bytes).then(|| c.clone()));
            local.push(process_single_file(sf, &config, max_file_bytes, cached));
        }
        local
    };

    if cancel_flag.load(Ordering::Relaxed) {
        return None;
    }
    processed.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));

    let mut omitted_files = Vec::new();
    let mut snapshot_files = Vec::new();
    let mut new_cache_entries = Vec::new();
    let mut seen_hashes: HashMap<String, String> = HashMap::new();
    let mut header_counts: HashMap<String, usize> = HashMap::new();

    if config.opt.dedup_license_headers {
        for item in &processed {
            if item.skip_reason.is_none() {
                if let Some((_, ref h, _)) = item.header_info {
                    *header_counts.entry(h.clone()).or_insert(0) += 1;
                }
            }
        }
    }

    let mut header_id_map = HashMap::new();
    let mut license_headers = Vec::new();
    let mut measured_tokens = HashMap::new();
    let mut file_stats = Vec::new();
    let (mut raw_bytes_sum, mut total_bytes_sum, mut raw_tokens_sum) = (0usize, 0usize, 0usize);
    let (mut full_files, mut skeleton_files, mut dup_files, mut deduped_headers) = (0, 0, 0, 0);

    for item in processed {
        if cancel_flag.load(Ordering::Relaxed) {
            return None;
        }
        if let Some(raw_arc) = item.loaded_raw {
            new_cache_entries.push((item.rel_path.clone(), item.size_bytes, raw_arc));
        }
        if let Some(reason) = item.skip_reason {
            omitted_files.push((item.rel_path, reason));
            continue;
        }
        if total_bytes_sum > max_output_bytes {
            omitted_files.push((
                item.rel_path,
                format!("Exceeded total limit ({} MB)", config.total_output_limit_mb),
            ));
            continue;
        }
        raw_bytes_sum += item.raw_bytes;
        raw_tokens_sum += item.raw_tokens;

        let mut content = item.content;
        let mut stripped_header_id = None;
        if config.opt.dedup_license_headers {
            if let Some((body_start, hash, hdr_text)) = item.header_info {
                if header_counts.get(&hash).copied().unwrap_or(0) >= 2 && body_start <= content.len()
                {
                    let id = *header_id_map.entry(hash).or_insert_with(|| {
                        license_headers.push(hdr_text);
                        license_headers.len()
                    });
                    content = content[body_start..].trim_start_matches('\n').to_string();
                    stripped_header_id = Some(id);
                    deduped_headers += 1;
                }
            }
        }

        let hash = if config.opt.deduplication {
            if stripped_header_id.is_some() {
                let mut h = Sha256::new();
                h.update(content.as_bytes());
                Some(format!("{:x}", h.finalize()))
            } else {
                item.content_hash
            }
        } else {
            None
        };

        if let Some(h) = hash {
            if let Some(orig) = seen_hashes.get(&h) {
                dup_files += 1;
                measured_tokens.insert(item.rel_path.clone(), 8);
                file_stats.push(FileTokenStat {
                    rel_path: item.rel_path.clone(),
                    raw_tokens: item.raw_tokens,
                    final_tokens: 8,
                    is_skeleton: item.is_skeleton,
                    is_duplicate: true,
                });
                snapshot_files.push(SnapshotFile {
                    relative_path: item.rel_path,
                    content: String::new(),
                    is_duplicate_of: Some(orig.clone()),
                    is_skeleton: item.is_skeleton,
                    stripped_header_id: None,
                });
                continue;
            }
            seen_hashes.insert(h, item.rel_path.clone());
        }

        let final_tok = estimate_tokens(&content);
        total_bytes_sum += content.len();
        measured_tokens.insert(item.rel_path.clone(), final_tok);
        if item.is_skeleton { skeleton_files += 1; } else { full_files += 1; }
        file_stats.push(FileTokenStat {
            rel_path: item.rel_path.clone(),
            raw_tokens: item.raw_tokens,
            final_tokens: final_tok,
            is_skeleton: item.is_skeleton,
            is_duplicate: false,
        });
        snapshot_files.push(SnapshotFile {
            relative_path: item.rel_path,
            content,
            is_duplicate_of: None,
            is_skeleton: item.is_skeleton,
            stripped_header_id,
        });
    }

    let repeated_blocks = if config.opt.dedup_repeated_blocks && snapshot_files.len() >= 2 {
        dedup_repeated_blocks(&mut snapshot_files)
    } else {
        Vec::new()
    };
    let deduped_blocks = repeated_blocks.len();

    let mut processed_by_path = HashMap::new();
    if total_bytes_sum <= 4 * 1024 * 1024 {
        for f in &snapshot_files {
            if f.is_duplicate_of.is_none() {
                processed_by_path.insert(f.relative_path.clone(), f.content.clone());
            }
        }
    }

    let pretty_tree = build_pretty_tree(&snapshot_files);
    let tree_structure = if config.opt.compact_tree {
        build_compact_tree(&snapshot_files)
    } else {
        pretty_tree.clone()
    };

    let payload = SnapshotPayload {
        tree_structure,
        instruction_docs: instructions,
        license_headers,
        repeated_blocks,
        abbreviate_paths: config.opt.abbreviate_paths,
        files: snapshot_files,
        omitted_files: omitted_files.clone(),
        include_omitted: config.opt.include_omitted_in_output,
    };

    let raw_output = format_snapshot(&payload, config.output_format);
    let estimated_tokens = estimate_tokens(&raw_output);
    let saved_pct = if raw_tokens_sum > 0 {
        ((raw_tokens_sum as f32 - estimated_tokens as f32) / raw_tokens_sum as f32 * 100.0)
            .clamp(-100.0, 99.9)
    } else {
        0.0
    };

    file_stats.sort_by(|a, b| b.final_tokens.cmp(&a.final_tokens));
    file_stats.truncate(60);

    let (preview_lines, preview_truncated) = index_preview_lines(&raw_output, MAX_PREVIEW_LINES);
    let total_files = payload.files.len();
    let cached_payload = (total_bytes_sum <= CACHE_PAYLOAD_MAX_BYTES).then_some(payload);

    Some(ScanResult {
        raw_output,
        preview_lines,
        preview_truncated,
        pretty_tree,
        omitted_files,
        total_files,
        full_files,
        skeleton_files,
        dup_files,
        deduped_headers,
        deduped_blocks,
        raw_bytes: raw_bytes_sum,
        total_bytes: total_bytes_sum,
        raw_tokens: raw_tokens_sum,
        estimated_tokens,
        saved_pct,
        top_hogs: file_stats,
        measured_tokens,
        processed_by_path,
        new_cache_entries,
        cached_payload,
        elapsed_ms: start.elapsed().as_millis(),
    })
}

fn dedup_repeated_blocks(files: &mut [SnapshotFile]) -> Vec<String> {
    const WIN: usize = 4;
    let mut occ: HashMap<String, Vec<(usize, usize)>> = HashMap::new();
    let mut text_by_hash: HashMap<String, String> = HashMap::new();

    for (fi, f) in files.iter().enumerate() {
        if f.is_duplicate_of.is_some() { continue; }
        let lines: Vec<&str> = f.content.lines().collect();
        if lines.len() < WIN { continue; }
        for li in 0..=(lines.len() - WIN) {
            let chunk = lines[li..li + WIN].join("\n");
            if chunk.len() < 120 || chunk.contains("[b") { continue; }
            let mut h = Sha256::new();
            h.update(chunk.as_bytes());
            let key = format!("{:x}", h.finalize());
            let list = occ.entry(key.clone()).or_default();
            if list.last().is_some_and(|&(pfi, pli)| pfi == fi && pli + WIN > li) { continue; }
            list.push((fi, li));
            text_by_hash.entry(key).or_insert(chunk);
        }
    }

    let mut winners: Vec<(String, String, usize)> = occ
        .into_iter()
        .filter_map(|(k, v)| {
            if v.len() < 2 { return None; }
            let txt = text_by_hash.remove(&k)?;
            let net = (v.len() - 1) * txt.len().saturating_sub(6);
            (net > 40).then_some((k, txt, net))
        })
        .collect();
    winners.sort_by(|a, b| b.2.cmp(&a.2));
    winners.truncate(20);

    let mut defs = Vec::new();
    for (_, txt, _) in winners {
        let marker = format!("[b{}]", defs.len() + 1);
        let mut count = 0usize;
        for f in files.iter() {
            if f.is_duplicate_of.is_none() { count += f.content.matches(&txt).count(); }
        }
        if count >= 2 {
            for f in files.iter_mut() {
                if f.is_duplicate_of.is_none() && f.content.contains(&txt) {
                    f.content = f.content.replace(&txt, &marker);
                }
            }
            defs.push(txt);
        }
    }
    defs
}

pub fn index_preview_lines(text: &str, max_lines: usize) -> (Vec<Range<usize>>, bool) {
    let (mut lines, bytes, mut start, mut truncated) = (Vec::new(), text.as_bytes(), 0usize, false);
    for (idx, &b) in bytes.iter().enumerate() {
        if b == b'\n' {
            lines.push(start..idx);
            start = idx + 1;
            if lines.len() >= max_lines {
                truncated = idx + 1 < bytes.len();
                break;
            }
        }
    }
    if !truncated && start < bytes.len() && lines.len() < max_lines {
        lines.push(start..bytes.len());
    }
    (lines, truncated)
}

fn read_file_bounded(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("Stat error: {e}"))?;
    if !meta.is_file() { return Err("Not a regular file".into()); }
    if meta.len() > max_bytes { return Err(format!("Exceeded max file size ({} KB)", meta.len() / 1024)); }
    let file = File::open(path).map_err(|e| format!("Open error: {e}"))?;
    let mut buf = Vec::with_capacity(meta.len().min(max_bytes) as usize);
    file.take(max_bytes + 1).read_to_end(&mut buf).map_err(|e| format!("Read error: {e}"))?;
    if buf.len() as u64 > max_bytes { return Err("File grew past size limit".into()); }
    Ok(buf)
}

fn process_single_file(
    sf: &SelectedFile,
    config: &AppConfig,
    max_file_bytes: u64,
    cached_raw: Option<Arc<String>>,
) -> ProcessedItem {
    let err = |reason: String| ProcessedItem {
        rel_path: sf.rel_path.clone(),
        size_bytes: sf.size_bytes,
        is_skeleton: sf.mode == FileMode::Skeleton,
        raw_bytes: 0,
        raw_tokens: 0,
        header_info: None,
        content: String::new(),
        content_hash: None,
        skip_reason: Some(reason),
        loaded_raw: None,
    };

    let (original_arc, newly_loaded) = match cached_raw {
        Some(arc) => (arc, None),
        None => {
            let buf = match read_file_bounded(&sf.abs_path, max_file_bytes) {
                Ok(b) => b,
                Err(r) => return err(r),
            };
            if buf.iter().take(4096).any(|&b| b == 0) {
                return err("Binary file detected".into());
            }
            let s = match String::from_utf8(buf) {
                Ok(s) => s,
                Err(_) => return err("Non-UTF-8 encoding".into()),
            };
            let arc = Arc::new(s);
            (arc.clone(), Some(arc))
        }
    };

    let original = original_arc.as_str();
    let raw_bytes = original.len();
    let raw_tokens = estimate_tokens(original);
    let lang = Language::from_path(&sf.rel_path);
    let is_skeleton = sf.mode == FileMode::Skeleton;

    let mut content = if is_skeleton {
        extract_skeleton(original, lang, &sf.rel_path, &config.skel)
    } else {
        let mut s = original.to_string();
        if config.opt.strip_test_blocks {
            s = strip_tests_lang(&s, lang);
        }
        if config.opt.strip_comments {
            s = strip_comments(&s, lang, config.opt.keep_doc_comments);
        }
        if config.opt.strip_imports {
            s = strip_imports(&s, lang);
        }
        if config.opt.strip_debug_logs {
            s = strip_debug_logs(&s, lang);
        }
        if config.bp.any_enabled() {
            s = strip_boilerplate(&s, lang, &config.bp);
        }
        s
    };

    if config.opt.fold_long_literals {
        content = fold_long_literals(&content);
    }
    if config.opt.collapse_arrays {
        content = collapse_arrays(&content, lang);
    }

    let header_info = if config.opt.dedup_license_headers && !config.opt.strip_comments && !is_skeleton {
        extract_leading_header_hash(&content, lang)
            .map(|(end, hash)| (end, hash, content[..end].trim().to_string()))
    } else {
        None
    };

    if lang == Language::Json && config.opt.minify_json && !is_skeleton {
        content = minify_json(&content);
    } else if matches!(lang, Language::Css | Language::Markup) && config.opt.minify_markup_css && !is_skeleton {
        content = minify_markup_css(&content, lang);
    } else if config.opt.minify_punctuation {
        content = minify_punctuation(&content, lang);
    }

    content = normalize_whitespace(
        &content,
        config.opt.blank_lines,
        config.opt.indent_mode,
        lang,
        &sf.rel_path,
    );

    if config.opt.collapse_newlines {
        content = collapse_newlines(&content, lang);
    }

    let content_hash = if config.opt.deduplication {
        let mut h = Sha256::new();
        h.update(content.as_bytes());
        Some(format!("{:x}", h.finalize()))
    } else {
        None
    };

    ProcessedItem {
        rel_path: sf.rel_path.clone(),
        size_bytes: sf.size_bytes,
        is_skeleton,
        raw_bytes,
        raw_tokens,
        header_info,
        content,
        content_hash,
        skip_reason: None,
        loaded_raw: newly_loaded,
    }
}

fn build_compact_tree(files: &[SnapshotFile]) -> String {
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for f in files {
        let (dir, name) = match f.relative_path.rsplit_once('/') {
            Some((d, n)) => (d.to_string(), n),
            None => (String::new(), f.relative_path.as_str()),
        };
        let mut label = name.to_string();
        if f.is_skeleton { label.push('*'); }
        groups.entry(dir).or_default().push(label);
    }

    let mut out = String::new();
    for (dir, names) in groups {
        if dir.is_empty() { out.push_str("./: "); }
        else { out.push_str(&dir); out.push_str("/: "); }
        out.push_str(&names.join(", "));
        out.push('\n');
    }
    out
}

fn build_pretty_tree(files: &[SnapshotFile]) -> String {
    #[derive(Default)]
    struct Dir<'a> {
        dirs: BTreeMap<&'a str, Dir<'a>>,
        files: Vec<(&'a str, bool, bool)>,
    }

    fn insert<'a>(node: &mut Dir<'a>, parts: &[&'a str], is_skel: bool, is_dup: bool) {
        if parts.len() == 1 { node.files.push((parts[0], is_skel, is_dup)); }
        else { insert(node.dirs.entry(parts[0]).or_default(), &parts[1..], is_skel, is_dup); }
    }

    fn render<'a>(node: &Dir<'a>, prefix: &str, out: &mut String) {
        let total = node.dirs.len() + node.files.len();
        let mut idx = 0usize;
        for (name, sub) in &node.dirs {
            idx += 1;
            let last = idx == total;
            out.push_str(prefix);
            out.push_str(if last { "└── " } else { "├── " });
            out.push_str(name);
            out.push_str("/\n");
            let next_p = format!("{}{}", prefix, if last { "    " } else { "│   " });
            render(sub, &next_p, out);
        }
        for (name, is_skel, is_dup) in &node.files {
            idx += 1;
            let last = idx == total;
            out.push_str(prefix);
            out.push_str(if last { "└── " } else { "├── " });
            out.push_str(name);
            if *is_skel { out.push_str(" [S]"); }
            if *is_dup { out.push_str(" [dup]"); }
            out.push('\n');
        }
    }

    let mut root = Dir::default();
    for f in files {
        let parts: Vec<&str> = f.relative_path.split('/').collect();
        if !parts.is_empty() {
            insert(&mut root, &parts, f.is_skeleton, f.is_duplicate_of.is_some());
        }
    }
    let mut out = String::new();
    render(&root, "", &mut out);
    out
}