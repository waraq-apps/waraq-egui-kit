//! Small widgets for the button kinds and the tab style of the design.

use egui::{Button, Color32, Response, Sense, Stroke, Ui, Vec2, pos2};

use crate::{
    fonts::{Weight, rich},
    tokens::Tokens,
};

fn sized(ui: &Ui, text: egui::RichText, fill: Color32, border: Color32) -> Button<'static> {
    let t = Tokens::of(ui);
    Button::new(text)
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(t.corner("r-sm"))
        .min_size(Vec2::new(0.0, t.data.button.height))
}

/// Primary button: blue fill and border, white text.
pub fn primary_button(ui: &mut Ui, label: impl Into<String>) -> Response {
    let t = Tokens::of(ui);
    let text = rich(label, t.data.text_style["Button"].size, Weight::Medium, t.color.blue_ink);
    ui.add(sized(ui, text, t.color.blue, t.color.blue))
}

/// Danger button.
pub fn danger_button(ui: &mut Ui, label: impl Into<String>) -> Response {
    let t = Tokens::of(ui);
    let text = rich(label, t.data.text_style["Button"].size, Weight::Medium, t.danger_text());
    ui.add(sized(ui, text, t.color.danger, t.color.danger))
}

/// Quiet button: no border or fill until hover.
pub fn quiet_button(ui: &mut Ui, label: impl Into<String>) -> Response {
    let t = Tokens::of(ui);
    let text = rich(label, t.data.text_style["Button"].size, Weight::Medium, t.color.ink);
    ui.add(sized(ui, text, Color32::TRANSPARENT, Color32::TRANSPARENT))
}

/// A tab: text `mute`, selected `ink` with a 2 px blue underline. No filled shape.
pub fn tab(ui: &mut Ui, selected: bool, label: impl Into<String>) -> Response {
    let t = Tokens::of(ui);
    let pad = Vec2::from(t.data.tab.padding);
    let color = if selected { t.color.ink } else { t.color.mute };
    let galley = ui.painter().layout_no_wrap(
        label.into(),
        crate::fonts::font(t.data.tab.size, Weight::Medium),
        color,
    );
    let size = galley.size() + pad * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hovered = response.hovered();
    if hovered && !selected {
        ui.painter().rect_filled(rect, t.corner("r-sm"), t.color.hover);
    }
    ui.painter().galley(pos2(rect.min.x + pad.x, rect.min.y + pad.y), galley, color);
    if selected {
        let h = t.data.tab.underline_h;
        let line = egui::Rect::from_min_max(pos2(rect.min.x, rect.max.y - h), rect.max);
        ui.painter().rect_filled(line, 0.0, t.color.blue);
    }
    response
}
