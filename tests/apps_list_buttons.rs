//! The apps list's action buttons keep their label on one line, in both languages at 100% and 150%.

use egui::{Pos2, RawInput, Rect, Shape, vec2};
use waraq_egui_kit::{
    Lang,
    apps::{AppsList, Status},
    fonts, theme,
};

fn collect(shape: &Shape, label: &str, rows: &mut Vec<usize>) {
    match shape {
        Shape::Text(text) if text.galley.text() == label => rows.push(text.galley.rows.len()),
        Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, label, rows)),
        _ => {}
    }
}

/// The line count of every `label` drawn by the list with every app in `status`.
fn label_rows(lang: Lang, zoom: f32, status: Status, label: &str) -> Vec<usize> {
    let ctx = egui::Context::default();
    fonts::install(&ctx, lang);
    theme::apply(&ctx, false);
    theme::set_direction(&ctx, lang);
    ctx.set_zoom_factor(zoom);
    let mut rows = Vec::new();
    // A few frames: the zoom factor and the fonts take effect after the first.
    for _ in 0..3 {
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(520.0, 700.0) / zoom)), ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| {
            let mut list = AppsList::new(lang, "write");
            for id in ["pdf", "sheets", "slides", "mail", "meet", "hub"] {
                list = list.status(id, status);
            }
            let _ = list.show(ui);
        });
        rows.clear();
        out.shapes.iter().for_each(|s| collect(&s.shape, label, &mut rows));
        // Nothing is painted here, so the texture uploads are dropped on purpose.
        out.textures_delta.clear();
    }
    rows
}

#[test]
fn action_buttons_never_wrap() {
    for (lang, open, get) in [(Lang::En, "Open", "Get"), (Lang::Ar, "فتح", "تنزيل")] {
        for zoom in [1.0, 1.5] {
            for (status, label) in [(Status::Installed, open), (Status::Released, get)] {
                let rows = label_rows(lang, zoom, status, label);
                assert_eq!(rows, vec![1; 6], "{label} at {zoom}: lines per button");
            }
        }
    }
}
