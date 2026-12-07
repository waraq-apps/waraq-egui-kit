//! Design tokens, loaded from `tokens/waraq-egui-tokens.json` (the file from the design system).

use std::{collections::BTreeMap, sync::OnceLock};

use egui::{Color32, CornerRadius};
use serde::Deserialize;

/// The raw JSON, embedded at build time.
pub const TOKENS_JSON: &str = include_str!("../tokens/waraq-egui-tokens.json");

macro_rules! palette {
    ($($f:ident),* $(,)?) => {
        /// One colour set (light or dark). Field names are the design token names.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Palette { $(pub $f: Color32),* }

        impl Palette {
            /// Every token name, in declaration order.
            pub const NAMES: &'static [&'static str] = &[$(stringify!($f)),*];

            fn from_map(m: &BTreeMap<String, String>) -> Self {
                Self { $($f: parse_color(
                    m.get(stringify!($f)).unwrap_or_else(|| panic!("token colour `{}` missing", stringify!($f))),
                )),* }
            }
        }
    };
}

palette!(
    bg, panel, line, line_strong, ink, mute, brand, brand_hover, brand_ink, hover, viewer, accent,
    accent_text, blue, blue_ink, blue_hover, danger, success, success_bg, warn, warn_bg, info,
    info_bg, header, focus, toast_bg, toast_ink, scrim, viewer_grey,
);

/// `#rrggbb` or `rgba(r,g,b,a)` (a = 0..1, may start with a dot).
pub fn parse_color(s: &str) -> Color32 {
    let s = s.trim();
    if let Some(hex) = s.strip_prefix('#') {
        let v = u32::from_str_radix(hex, 16).unwrap_or_else(|_| panic!("bad colour {s}"));
        return Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
    }
    if let Some(inner) = s.strip_prefix("rgba(").and_then(|r| r.strip_suffix(')')) {
        let p: Vec<&str> = inner.split(',').map(str::trim).collect();
        if p.len() == 4 {
            let n = |i: usize| p[i].parse::<f32>().unwrap_or_else(|_| panic!("bad colour {s}")) as u8;
            let a = p[3].parse::<f32>().unwrap_or_else(|_| panic!("bad colour {s}"));
            return Color32::from_rgba_unmultiplied(n(0), n(1), n(2), (a * 255.0).round() as u8);
        }
    }
    panic!("bad colour {s}");
}

#[derive(Clone, Debug, Deserialize)]
pub struct Pair {
    pub en: String,
    pub ar: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct FontGroup {
    pub size_scale: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Fonts {
    pub latin: FontGroup,
    pub arabic: FontGroup,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TextStyleToken {
    pub size: f32,
    pub weight: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EguiStyle {
    pub item_spacing: [f32; 2],
    pub button_padding: [f32; 2],
    pub interact_size_h: f32,
    pub window_margin: f32,
    pub menu_margin: f32,
    pub indent: f32,
    pub scroll_bar_width: f32,
    pub stroke_width: f32,
    pub focus_stroke_width: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DangerButton {
    pub text: String,
    pub dark_text: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Button {
    pub height: f32,
    pub padding_x: f32,
    pub radius: f32,
    pub disabled_opacity: f32,
    pub danger: DangerButton,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Tab {
    pub padding: [f32; 2],
    pub underline_h: f32,
    pub size: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BigButton {
    pub icon: f32,
    pub label: f32,
    pub height: f32,
    pub min_width: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SmallButton {
    pub icon: f32,
    pub height: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Ribbon {
    pub tab_padding: [f32; 2],
    pub body_padding: [f32; 2],
    pub big_button: BigButton,
    pub small_button: SmallButton,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LayoutTokens {
    pub menubar_h: f32,
    pub toolbar_min_h: f32,
    pub header_h: f32,
    pub rail_w: f32,
    pub side_w: f32,
    pub side_w_titles: f32,
    pub panel_w: f32,
    pub modal_w: f32,
    pub modal_w_wide: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AboutTokens {
    pub width: f32,
    pub gap: f32,
    pub padding: f32,
    pub radius: f32,
    pub credit: Pair,
    pub copyright: Pair,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AppsListTokens {
    pub title: Pair,
    pub row_height: f32,
    pub icon: f32,
    pub gap: f32,
    pub padding: [f32; 2],
    pub radius: f32,
    pub order: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AppName {
    pub id: String,
    pub name_en: String,
    pub name_ar: String,
}

#[derive(Debug, Deserialize)]
struct Colors {
    light: BTreeMap<String, String>,
    dark: BTreeMap<String, String>,
}

/// Everything in the token file except the colours.
#[derive(Clone, Debug, Deserialize)]
pub struct Data {
    pub version: String,
    pub spacing: BTreeMap<String, f32>,
    pub radius: BTreeMap<String, f32>,
    pub fonts: Fonts,
    pub text_style: BTreeMap<String, TextStyleToken>,
    pub egui_style: EguiStyle,
    pub button: Button,
    pub tab: Tab,
    pub ribbon: Ribbon,
    pub layout: LayoutTokens,
    pub about: AboutTokens,
    pub apps_list: AppsListTokens,
    pub apps: Vec<AppName>,
}

struct Loaded {
    data: Data,
    light: Palette,
    dark: Palette,
}

fn loaded() -> &'static Loaded {
    static L: OnceLock<Loaded> = OnceLock::new();
    L.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(TOKENS_JSON).expect("waraq-egui-tokens.json is valid");
        let colors: Colors = serde_json::from_value(v["color"].clone()).expect("colour tokens");
        let data: Data = serde_json::from_value(v).expect("tokens");
        Loaded { light: Palette::from_map(&colors.light), dark: Palette::from_map(&colors.dark), data }
    })
}

/// The tokens of one theme.
#[derive(Debug)]
pub struct Tokens {
    pub dark: bool,
    pub color: Palette,
    pub data: &'static Data,
}

impl Tokens {
    pub fn get(dark: bool) -> &'static Tokens {
        static LIGHT: OnceLock<Tokens> = OnceLock::new();
        static DARK: OnceLock<Tokens> = OnceLock::new();
        let l = loaded();
        if dark {
            DARK.get_or_init(|| Tokens { dark: true, color: l.dark, data: &l.data })
        } else {
            LIGHT.get_or_init(|| Tokens { dark: false, color: l.light, data: &l.data })
        }
    }

    /// The tokens of the theme `ui` is drawn in.
    pub fn of(ui: &egui::Ui) -> &'static Tokens {
        Tokens::get(ui.visuals().dark_mode)
    }

    /// Spacing token by name (`"s-1"` to `"s-7"`).
    pub fn space(&self, key: &str) -> f32 {
        *self.data.spacing.get(key).unwrap_or_else(|| panic!("spacing `{key}` missing"))
    }

    /// Radius token by name (`"r-xs"`, `"r-sm"`, `"r-md"`, `"r-lg"`, `"r-xl"`, `"r-pill"`).
    pub fn radius(&self, key: &str) -> f32 {
        *self.data.radius.get(key).unwrap_or_else(|| panic!("radius `{key}` missing"))
    }

    pub fn corner(&self, key: &str) -> CornerRadius {
        CornerRadius::same(self.radius(key).round().clamp(0.0, 255.0) as u8)
    }

    /// Text colour of the danger button for this theme.
    pub fn danger_text(&self) -> Color32 {
        let b = &self.data.button.danger;
        parse_color(if self.dark { &b.dark_text } else { &b.text })
    }
}
