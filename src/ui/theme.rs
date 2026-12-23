use egui::{Color32, Margin, Rounding, Style, Vec2, Visuals};

pub fn apply_modern_theme(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();

    visuals.panel_fill = Color32::from_rgb(19, 20, 26);
    visuals.window_fill = Color32::from_rgb(25, 27, 35);
    visuals.extreme_bg_color = Color32::from_rgb(14, 15, 20);

    visuals.widgets.inactive.bg_fill = Color32::from_rgb(33, 36, 46);
    visuals.widgets.inactive.rounding = Rounding::same(5.0);
    visuals.widgets.inactive.fg_stroke.color = Color32::from_rgb(215, 220, 236);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(46, 51, 68);
    visuals.widgets.hovered.rounding = Rounding::same(5.0);
    visuals.widgets.hovered.fg_stroke.color = Color32::WHITE;

    visuals.widgets.active.bg_fill = Color32::from_rgb(88, 101, 242);
    visuals.widgets.active.rounding = Rounding::same(5.0);

    visuals.selection.bg_fill = Color32::from_rgb(88, 101, 242);
    visuals.selection.stroke.color = Color32::WHITE;

    ctx.set_visuals(visuals);

    let mut style: Style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(6.0, 5.0);
    style.spacing.button_padding = Vec2::new(8.0, 4.0);
    style.spacing.window_margin = Margin::same(10.0);
    style.interaction.selectable_labels = false;

    ctx.set_style(style);
}