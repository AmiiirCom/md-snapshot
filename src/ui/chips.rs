use egui::{Color32, RichText, Rounding, Ui};
use std::collections::HashSet;

/// Returns `true` if items were added or removed.
/// Preserves leading dots (crucial for `.next`, `.github`, `.venv`!).
pub fn render_chip_input(
    ui: &mut Ui,
    items: &mut HashSet<String>,
    input_buffer: &mut String,
    placeholder: &str,
) -> bool {
    let mut changed = false;
    let mut sorted_items: Vec<String> = items.iter().cloned().collect();
    sorted_items.sort_by(|a, b| a.to_ascii_lowercase().cmp(&b.to_ascii_lowercase()));

    let mut to_remove = None;
    ui.horizontal_wrapped(|ui| {
        for item in &sorted_items {
            let btn = egui::Button::new(
                RichText::new(format!("{item}  x"))
                    .size(11.5)
                    .color(Color32::from_rgb(225, 230, 245)),
            )
            .fill(Color32::from_rgb(38, 42, 56))
            .rounding(Rounding::same(4.0));

            if ui.add(btn).on_hover_text("Click to remove").clicked() {
                to_remove = Some(item.clone());
            }
        }
    });

    if let Some(rem) = to_remove {
        items.remove(&rem);
        changed = true;
    }

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let text_edit = egui::TextEdit::singleline(input_buffer)
            .hint_text(placeholder)
            .desired_width(180.0);

        let res = ui.add(text_edit);
        let enter_pressed = res.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let add_clicked = ui.button("+ Add").clicked();

        if enter_pressed || add_clicked {
            let clean = input_buffer.trim().replace('\\', "/");
            if !clean.is_empty() {
                items.insert(clean);
                input_buffer.clear();
                changed = true;
            }
        }
    });

    changed
}