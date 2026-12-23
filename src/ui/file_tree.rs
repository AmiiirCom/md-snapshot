use crate::config::FileMode;
use crate::tree::{CheckState, FileTree, NodeId};
use egui::{Color32, Pos2, Rect, RichText, Rounding, ScrollArea, Sense, Stroke, Ui, Vec2};

const ROW_HEIGHT: f32 = 22.0;

pub struct TreeEvents {
    pub toggled_expand: Option<NodeId>,
    pub toggled_check: Option<NodeId>,
    pub toggled_mode: Option<NodeId>,
}

pub fn render_file_tree(ui: &mut Ui, tree: &FileTree, search_active: bool) -> TreeEvents {
    let mut events = TreeEvents {
        toggled_expand: None,
        toggled_check: None,
        toggled_mode: None,
    };
    let total_rows = tree.flat_rows.len();

    ScrollArea::vertical()
        .id_salt("virtual_file_tree_main")
        .auto_shrink([false, false])
        .show_rows(ui, ROW_HEIGHT, total_rows, |ui, row_range| {
            for row_idx in row_range {
                let row = tree.flat_rows[row_idx];
                let node = &tree.nodes[row.node_id];

                ui.push_id(row.node_id, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let indent_px = (row.depth as f32) * 14.0;
                        if indent_px > 0.0 {
                            ui.add_space(indent_px);
                        }

                        if node.is_dir {
                            let has_children = !node.children.is_empty();
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                            if has_children {
                                let color = if resp.hovered() {
                                    Color32::WHITE
                                } else {
                                    Color32::from_rgb(155, 162, 184)
                                };
                                draw_triangle(
                                    ui,
                                    rect.center(),
                                    node.is_expanded || search_active,
                                    color,
                                );
                                if resp.clicked() {
                                    events.toggled_expand = Some(row.node_id);
                                }
                            }
                        } else {
                            ui.add_space(16.0);
                        }

                        let can_check = !node.is_dir || !node.children.is_empty();
                        let (cb_rect, cb_resp) =
                            ui.allocate_exact_size(Vec2::splat(15.0), Sense::click());
                        draw_tristate_checkbox(
                            ui,
                            cb_rect.shrink(1.0),
                            node.check_state,
                            can_check,
                            cb_resp.hovered(),
                        );
                        if can_check && cb_resp.clicked() {
                            events.toggled_check = Some(row.node_id);
                        }

                        if can_check {
                            let is_skel = node.mode == FileMode::Skeleton;
                            let pill_text = if is_skel { "S" } else { "F" };
                            let pill_bg = if is_skel {
                                Color32::from_rgb(190, 125, 35)
                            } else {
                                Color32::from_rgb(40, 44, 58)
                            };
                            let pill_fg = if is_skel {
                                Color32::WHITE
                            } else {
                                Color32::from_rgb(145, 154, 180)
                            };
                            let pill = egui::Button::new(
                                RichText::new(pill_text).size(10.0).strong().color(pill_fg),
                            )
                            .fill(pill_bg)
                            .rounding(Rounding::same(3.0))
                            .min_size(Vec2::new(17.0, 16.0));
                            let tip = if is_skel {
                                "Skeleton / Signatures only (click for Full)"
                            } else {
                                "Full content (click for Skeleton / Signatures)"
                            };
                            if ui.add(pill).on_hover_text(tip).clicked() {
                                events.toggled_mode = Some(row.node_id);
                            }
                        } else {
                            ui.add_space(17.0);
                        }

                        let name_color = if node.is_ignored {
                            Color32::from_rgb(122, 126, 142)
                        } else if node.is_dir {
                            Color32::from_rgb(145, 182, 255)
                        } else if node.checked {
                            Color32::from_rgb(235, 240, 255)
                        } else {
                            Color32::from_rgb(188, 196, 218)
                        };

                        let label_text = if node.is_dir {
                            RichText::new(format!("{}/", node.name))
                                .size(12.5)
                                .strong()
                                .color(name_color)
                        } else {
                            RichText::new(&node.name).size(12.5).color(name_color)
                        };

                        let label_resp = ui.add(egui::Label::new(label_text).sense(Sense::click()));
                        if label_resp.clicked() {
                            if node.is_dir && !node.children.is_empty() {
                                events.toggled_expand = Some(row.node_id);
                            } else if !node.is_dir {
                                events.toggled_check = Some(row.node_id);
                            }
                        }
                        if node.is_ignored {
                            label_resp.on_hover_text(format!("Ignored: {}", node.ignore_reason));
                            ui.label(
                                RichText::new(format!("[{}]", node.ignore_reason))
                                    .size(9.5)
                                    .color(Color32::from_rgb(185, 110, 110)),
                            );
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(4.0);
                            if node.est_tokens > 0 && !node.is_ignored {
                                let tok_color = if node.est_tokens >= 5_000 {
                                    Color32::from_rgb(243, 139, 168)
                                } else if node.est_tokens >= 1_500 {
                                    Color32::from_rgb(249, 226, 175)
                                } else {
                                    Color32::from_rgb(120, 128, 148)
                                };
                                ui.label(
                                    RichText::new(format!("~{}", fmt_compact_num(node.est_tokens)))
                                        .size(10.5)
                                        .monospace()
                                        .color(tok_color),
                                );
                            }
                            if !node.is_dir && node.size_bytes > 0 {
                                ui.label(
                                    RichText::new(format!(
                                        "{:.1}K",
                                        node.size_bytes as f64 / 1024.0
                                    ))
                                    .size(10.0)
                                    .color(Color32::from_rgb(95, 102, 120)),
                                );
                            }
                        });
                    });
                });
            }
        });

    events
}

fn draw_triangle(ui: &Ui, center: Pos2, expanded: bool, color: Color32) {
    let pts = if expanded {
        vec![
            Pos2::new(center.x - 4.0, center.y - 2.0),
            Pos2::new(center.x + 4.0, center.y - 2.0),
            Pos2::new(center.x, center.y + 3.0),
        ]
    } else {
        vec![
            Pos2::new(center.x - 2.0, center.y - 4.0),
            Pos2::new(center.x + 3.0, center.y),
            Pos2::new(center.x - 2.0, center.y + 4.0),
        ]
    };
    ui.painter()
        .add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

fn draw_tristate_checkbox(
    ui: &Ui,
    rect: Rect,
    state: CheckState,
    enabled: bool,
    hovered: bool,
) {
    let painter = ui.painter();
    let (bg, border) = match state {
        CheckState::Checked => (
            Color32::from_rgb(88, 101, 242),
            Color32::from_rgb(125, 138, 255),
        ),
        CheckState::Indeterminate => (
            Color32::from_rgb(175, 125, 50),
            Color32::from_rgb(235, 180, 90),
        ),
        CheckState::Unchecked => (
            if hovered && enabled {
                Color32::from_rgb(48, 52, 68)
            } else {
                Color32::from_rgb(28, 30, 40)
            },
            if !enabled {
                Color32::from_rgb(55, 58, 70)
            } else if hovered {
                Color32::from_rgb(130, 140, 170)
            } else {
                Color32::from_rgb(85, 92, 114)
            },
        ),
    };

    painter.rect_filled(rect, Rounding::same(3.0), bg);
    painter.rect_stroke(rect, Rounding::same(3.0), Stroke::new(1.0_f32, border));

    match state {
        CheckState::Checked => {
            let p1 = Pos2::new(rect.left() + 3.0, rect.center().y + 0.2);
            let p2 = Pos2::new(rect.center().x - 0.5, rect.bottom() - 3.0);
            let p3 = Pos2::new(rect.right() - 2.5, rect.top() + 3.2);
            let st = Stroke::new(1.8_f32, Color32::WHITE);
            painter.line_segment([p1, p2], st);
            painter.line_segment([p2, p3], st);
        }
        CheckState::Indeterminate => {
            let p1 = Pos2::new(rect.left() + 3.0, rect.center().y);
            let p2 = Pos2::new(rect.right() - 3.0, rect.center().y);
            painter.line_segment([p1, p2], Stroke::new(1.8_f32, Color32::WHITE));
        }
        CheckState::Unchecked => {}
    }
}

pub fn fmt_compact_num(n: usize) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f32 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f32 / 1_000.0)
    } else {
        n.to_string()
    }
}