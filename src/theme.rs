//! Theme: egui `Style` and `Visuals` built from the tokens, light and dark.
//!
//! Install the fonts first ([`crate::fonts::install`]): the text styles name the Waraq families.

use egui::{
    Color32, Context, FontId, Margin, Stroke, Style, TextStyle, Theme, ThemePreference, Vec2, Visuals,
    epaint::Shadow,
};

use crate::{
    fonts::{Weight, font},
    lang::Lang,
    tokens::Tokens,
};

/// The Title text style (30, semibold). Use with `RichText::text_style` or `ui.style().text_styles`.
pub fn title_style() -> TextStyle {
    TextStyle::Name("Title".into())
}

fn weight_of(w: u32) -> Weight {
    match w {
        0..=450 => Weight::Regular,
        451..=550 => Weight::Medium,
        551..=650 => Weight::SemiBold,
        _ => Weight::Bold,
    }
}

fn stroke(width: f32, c: Color32) -> Stroke {
    Stroke::new(width, c)
}

/// The full style of one theme.
pub fn style(dark: bool) -> Style {
    let t = Tokens::get(dark);
    let c = &t.color;
    let d = t.data;
    let sw = d.egui_style.stroke_width;
    let r_btn = t.corner("r-sm");

    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    v.dark_mode = dark;
    v.override_text_color = None;
    v.weak_text_color = Some(c.mute);
    v.hyperlink_color = c.blue;
    v.error_fg_color = c.danger;
    v.warn_fg_color = c.warn;
    v.panel_fill = c.bg;
    v.window_fill = c.panel;
    v.extreme_bg_color = c.panel;
    v.faint_bg_color = c.hover;
    v.code_bg_color = c.hover;
    v.window_stroke = stroke(sw, c.line);
    v.window_corner_radius = t.corner("r-lg");
    v.menu_corner_radius = t.corner("r-md");
    v.window_shadow = Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(if dark { 140 } else { 48 }) };
    v.popup_shadow = v.window_shadow;
    // Selected text: translucent blue behind, the focus colour for the text (also the focus ring, 2 px).
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(c.blue.r(), c.blue.g(), c.blue.b(), 90);
    v.selection.stroke = stroke(d.egui_style.focus_stroke_width, c.focus);

    let w = &mut v.widgets;
    w.noninteractive.bg_fill = c.panel;
    w.noninteractive.weak_bg_fill = c.panel;
    w.noninteractive.bg_stroke = stroke(sw, c.line);
    w.noninteractive.fg_stroke = stroke(sw, c.ink);
    w.noninteractive.corner_radius = t.corner("r-md");

    w.inactive.bg_fill = c.panel;
    w.inactive.weak_bg_fill = c.panel;
    w.inactive.bg_stroke = stroke(sw, c.line_strong);
    w.inactive.fg_stroke = stroke(sw, c.ink);
    w.inactive.corner_radius = r_btn;

    w.hovered.bg_fill = c.hover;
    w.hovered.weak_bg_fill = c.hover;
    w.hovered.bg_stroke = stroke(sw, c.line_strong);
    w.hovered.fg_stroke = stroke(sw, c.ink);
    w.hovered.corner_radius = r_btn;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = c.hover;
    w.active.weak_bg_fill = c.hover;
    w.active.bg_stroke = stroke(sw, c.blue);
    w.active.fg_stroke = stroke(sw, c.ink);
    w.active.corner_radius = r_btn;
    w.active.expansion = 0.0;

    w.open.bg_fill = c.hover;
    w.open.weak_bg_fill = c.hover;
    w.open.bg_stroke = stroke(sw, c.line_strong);
    w.open.fg_stroke = stroke(sw, c.ink);
    w.open.corner_radius = r_btn;

    let mut s = Style { visuals: v, ..Style::default() };
    let es = &d.egui_style;
    s.spacing.item_spacing = Vec2::from(es.item_spacing);
    s.spacing.button_padding = Vec2::from(es.button_padding);
    s.spacing.interact_size.y = es.interact_size_h;
    s.spacing.window_margin = Margin::same(es.window_margin as i8);
    s.spacing.menu_margin = Margin::same(es.menu_margin as i8);
    s.spacing.indent = es.indent;
    s.spacing.scroll.bar_width = es.scroll_bar_width;

    let ts = |name: &str| {
        let k = &d.text_style[name];
        FontId::new(k.size, weight_of(k.weight).family())
    };
    s.text_styles.insert(TextStyle::Small, ts("Small"));
    s.text_styles.insert(TextStyle::Body, ts("Body"));
    s.text_styles.insert(TextStyle::Button, ts("Button"));
    s.text_styles.insert(TextStyle::Heading, ts("Heading"));
    s.text_styles.insert(title_style(), ts("Title"));
    // Monospace stays on egui's monospace face at the token size.
    s.text_styles.insert(TextStyle::Monospace, FontId::monospace(d.text_style["Monospace"].size));
    s
}

/// Set both themes' styles from the tokens, keeping the current text direction.
fn set_styles(ctx: &Context) {
    let rtl = ctx.global_style().right_to_left;
    for theme in [Theme::Light, Theme::Dark] {
        let mut s = style(theme == Theme::Dark);
        s.right_to_left = rtl;
        ctx.set_style_of(theme, s);
    }
}

/// Apply the Waraq look and switch to the light or dark theme.
pub fn apply(ctx: &Context, dark: bool) {
    set_styles(ctx);
    ctx.set_theme(if dark { ThemePreference::Dark } else { ThemePreference::Light });
}

/// Apply the Waraq look and follow the OS light/dark setting (use on first run).
pub fn follow_system(ctx: &Context) {
    set_styles(ctx);
    ctx.set_theme(ThemePreference::System);
}

/// Tell egui's own chrome (check boxes, submenus, scroll bars, title bars) about the text direction.
pub fn set_direction(ctx: &Context, lang: Lang) {
    ctx.all_styles_mut(|s| s.right_to_left = lang.is_rtl());
}

/// Convenience for start-up: fonts, theme (following the OS) and direction for `lang`.
pub fn install_all(ctx: &Context, lang: Lang) {
    crate::fonts::install(ctx, lang);
    follow_system(ctx);
    set_direction(ctx, lang);
}

/// A font id for custom drawing, in the Waraq weights.
pub fn font_of(size: f32, weight: Weight) -> FontId {
    font(size, weight)
}
