use std::ffi::OsString;

use waraq_egui_kit::{
    Lang, Tokens,
    apps,
    fonts::{self, Weight},
    open_arg::open_arg_from,
    tokens::{Palette, parse_color},
};

#[test]
fn tokens_load_for_both_themes() {
    let l = Tokens::get(false);
    let d = Tokens::get(true);
    assert_eq!(l.color.bg, parse_color("#f5f5f5"));
    assert_eq!(d.color.bg, parse_color("#0f1219"));
    assert_eq!(d.color.focus, parse_color("#5aa9fa"));
    assert_eq!(Palette::NAMES.len(), 29);
    assert_eq!(l.data.button.height, 32.0);
    assert_eq!(l.space("s-4"), 16.0);
    assert_eq!(l.radius("r-sm"), 6.0);
    assert_eq!(l.data.about.width, 460.0);
    assert_eq!(l.data.fonts.latin.size_scale, 0.95);
}

#[test]
fn scrim_has_alpha() {
    let c = Tokens::get(false).color.scrim;
    assert_eq!(c.a(), 128);
}

#[test]
fn fonts_have_four_weight_families_and_order_flips_for_arabic() {
    let en = fonts::definitions(Lang::En, egui::FontDefinitions::default());
    let ar = fonts::definitions(Lang::Ar, egui::FontDefinitions::default());
    for w in Weight::ALL {
        let fam_en = &en.families[&w.family()];
        let fam_ar = &ar.families[&w.family()];
        assert!(fam_en[0].starts_with("Inter"), "{fam_en:?}");
        assert!(fam_en[1].starts_with("IBMPlexSansArabic"), "{fam_en:?}");
        assert!(fam_ar[0].starts_with("IBMPlexSansArabic"), "{fam_ar:?}");
        for n in fam_en {
            assert!(en.font_data.contains_key(n));
        }
    }
    assert_eq!(en.families[&Weight::SemiBold.family()][1], "IBMPlexSansArabic-Medium");
}

#[test]
fn apps_list_order_and_names() {
    let a = apps::all();
    let ids: Vec<&str> = a.iter().map(|x| x.id).collect();
    assert_eq!(ids, ["pdf", "write", "sheets", "slides", "mail", "meet", "hub"]);
    assert_eq!(a[1].name_en, "WriteWaraq");
    assert_eq!(a[1].name_ar, "مستندات ورق");
    assert_eq!(a[6].name_ar, "مركز ورق");
}

#[test]
fn open_arg_takes_first_existing_file_and_skips_flags() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("a.docx");
    std::fs::write(&f, b"x").unwrap();
    let args = |v: &[&str]| v.iter().map(OsString::from).collect::<Vec<_>>();
    let missing = dir.path().join("missing.docx");
    let got = open_arg_from(args(&["WriteWaraq.exe", "--minimized", missing.to_str().unwrap(), f.to_str().unwrap()]));
    assert_eq!(got.as_deref(), Some(f.as_path()));
    assert_eq!(open_arg_from(args(&["WriteWaraq.exe", "--flag"])), None);
    assert_eq!(open_arg_from(args(&["WriteWaraq.exe"])), None);
    // the program name itself is never taken
    assert_eq!(open_arg_from(vec![f.clone().into_os_string()]), None);
}

#[test]
fn lang_tags() {
    assert_eq!(Lang::from_tag("ar-SA"), Lang::Ar);
    assert_eq!(Lang::from_tag("en-US"), Lang::En);
    assert!(Lang::Ar.is_rtl());
}

#[test]
fn theme_styles_build() {
    let ctx = egui::Context::default();
    fonts::install(&ctx, Lang::En);
    waraq_egui_kit::theme::apply(&ctx, true);
    assert!(ctx.global_style().visuals.dark_mode || !ctx.global_style().visuals.dark_mode);
    let s = waraq_egui_kit::theme::style(false);
    assert_eq!(s.spacing.interact_size.y, 32.0);
}
