//! Renders a panel in light, dark and Arabic and writes PNGs for a human to check
//! joining and order of Arabic letters. Run with `--features snapshots`; CI uploads the PNGs.
#![cfg(feature = "snapshots")]

use std::path::PathBuf;

use egui::{Align, Layout, RichText, TextEdit, Ui, vec2};
use egui_kittest::Harness;
use waraq_egui_kit::{
    Lang, about::About, apps::{AppsList, Status}, theme, widgets,
};

fn out_dir() -> PathBuf {
    let d = std::env::var("WARAQ_SNAPSHOT_DIR").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("target/snapshots"));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn controls(ui: &mut Ui, lang: Lang) {
    waraq_egui_kit::lang::root(ui, lang, |ui| {
        ui.heading(lang.pick("WriteWaraq", "كتابة ورق"));
        ui.label(lang.pick("Mixed text: WriteWaraq 1.0", "نص مختلط: WriteWaraq 1.0"));
        ui.label("كتابة ورق");
        ui.label("WriteWaraq 1.0");
        ui.label("كتابة ورق WriteWaraq 1.0 جداول ورق");
        ui.small(lang.pick("Small text", "نص صغير"));
        ui.horizontal(|ui| {
            let _ = ui.button(lang.pick("Save as", "حفظ باسم"));
            let _ = widgets::primary_button(ui, lang.pick("Save", "حفظ"));
            let _ = widgets::danger_button(ui, lang.pick("Delete", "حذف"));
            let _ = widgets::quiet_button(ui, lang.pick("Cancel", "إلغاء"));
        });
        ui.horizontal(|ui| {
            let _ = widgets::tab(ui, true, lang.pick("Home", "الرئيسية"));
            let _ = widgets::tab(ui, false, lang.pick("Insert", "إدراج"));
            let _ = widgets::tab(ui, false, lang.pick("View", "عرض"));
        });
        let mut text = String::from("كتابة ورق: النص العربي يجب أن يتصل ويترتب من اليمين إلى اليسار");
        let name = ui.small(lang.pick("Arabic field", "حقل عربي"));
        ui.add(TextEdit::singleline(&mut text).desired_width(440.0)).labelled_by(name.id);
        let mut latin = String::from("Plain English field 12345");
        let name = ui.small(lang.pick("English field", "حقل إنجليزي"));
        ui.add(TextEdit::singleline(&mut latin).desired_width(440.0)).labelled_by(name.id);
        let mut on = true;
        ui.checkbox(&mut on, lang.pick("Keep a backup", "احتفظ بنسخة احتياطية"));
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            ui.label(RichText::new("ABC abc 123").weak());
        });
    });
}

fn about_and_apps(ui: &mut Ui, lang: Lang) {
    waraq_egui_kit::lang::root(ui, lang, |ui| {
        let _ = About {
            lang,
            name_en: "WriteWaraq",
            name_ar: "كتابة ورق",
            version: "1.0.0",
            description: lang.pick("Write and edit documents", "اكتب المستندات وحرّرها"),
            mark: None,
        }
        .show(ui);
        ui.separator();
        let _ = AppsList::new(lang, "write")
            .status("pdf", Status::Installed)
            .status("hub", Status::Released)
            .show(ui);
    });
}

fn render(name: &str, dark: bool, lang: Lang, size: egui::Vec2, draw: fn(&mut Ui, Lang)) {
    let mut harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(1.0)
        .with_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light })
        .with_context_setup(move |ctx| {
            waraq_egui_kit::fonts::install(ctx, lang);
            theme::apply(ctx, dark);
            theme::set_direction(ctx, lang);
        })
        .wgpu()
        .build_ui(move |ui| {
            egui::Frame::new().fill(ui.visuals().panel_fill).inner_margin(16).show(ui, |ui| draw(ui, lang));
        });
    harness.run_steps(3);
    let img = harness.render().expect("render");
    img.save(out_dir().join(format!("{name}.png"))).unwrap();
}

#[test]
fn snapshot_gallery() {
    let s1 = vec2(520.0, 520.0);
    let s2 = vec2(520.0, 860.0);
    for (dark, lang) in [(false, Lang::En), (true, Lang::En), (false, Lang::Ar), (true, Lang::Ar)] {
        let theme_name = if dark { "dark" } else { "light" };
        let lang_name = if lang.is_rtl() { "ar" } else { "en" };
        render(&format!("{theme_name}-{lang_name}-controls"), dark, lang, s1, controls);
        render(&format!("{theme_name}-{lang_name}-about-apps"), dark, lang, s2, about_and_apps);
    }
}
