//! Fonts: one egui family per weight (egui has no synthetic weights).
//!
//! `wq-regular`, `wq-medium`, `wq-semibold`, `wq-bold`: Inter first and IBM Plex Sans Arabic of the
//! same weight as fallback; with `Lang::Ar` the order flips. SemiBold falls back to Plex 500.
//! Inter is drawn at the token scale (95%) through a per-font tweak.
//!
//! Fonts are the OFL files in `assets/fonts` (licences next to them).

use egui::{Color32, Context, FontData, FontDefinitions, FontFamily, FontId, FontTweak, RichText};

use crate::{lang::Lang, tokens::Tokens};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Regular,
    Medium,
    SemiBold,
    Bold,
}

impl Weight {
    pub const ALL: [Weight; 4] = [Weight::Regular, Weight::Medium, Weight::SemiBold, Weight::Bold];

    pub fn family_name(self) -> &'static str {
        match self {
            Weight::Regular => "wq-regular",
            Weight::Medium => "wq-medium",
            Weight::SemiBold => "wq-semibold",
            Weight::Bold => "wq-bold",
        }
    }

    pub fn family(self) -> FontFamily {
        FontFamily::Name(self.family_name().into())
    }

    fn inter_key(self) -> &'static str {
        match self {
            Weight::Regular => "Inter-Regular",
            Weight::Medium => "Inter-Medium",
            Weight::SemiBold => "Inter-SemiBold",
            Weight::Bold => "Inter-Bold",
        }
    }

    fn plex_key(self) -> &'static str {
        match self {
            Weight::Regular => "IBMPlexSansArabic-Regular",
            Weight::Medium | Weight::SemiBold => "IBMPlexSansArabic-Medium",
            Weight::Bold => "IBMPlexSansArabic-Bold",
        }
    }
}

static INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
static INTER_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
static INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");
static INTER_BOLD: &[u8] = include_bytes!("../assets/fonts/Inter-Bold.ttf");
static PLEX_REGULAR: &[u8] = include_bytes!("../assets/fonts/IBMPlexSansArabic-Regular.ttf");
static PLEX_MEDIUM: &[u8] = include_bytes!("../assets/fonts/IBMPlexSansArabic-Medium.ttf");
static PLEX_BOLD: &[u8] = include_bytes!("../assets/fonts/IBMPlexSansArabic-Bold.ttf");

fn tweak(scale: f32) -> FontTweak {
    FontTweak { scale, ..Default::default() }
}

/// Add the Waraq fonts and families to `base` (usually `FontDefinitions::default()`).
pub fn definitions(lang: Lang, mut base: FontDefinitions) -> FontDefinitions {
    let t = Tokens::get(false).data;
    let latin = t.fonts.latin.size_scale;
    let arabic = t.fonts.arabic.size_scale;

    let inter: [(&str, &'static [u8]); 4] = [
        ("Inter-Regular", INTER_REGULAR),
        ("Inter-Medium", INTER_MEDIUM),
        ("Inter-SemiBold", INTER_SEMIBOLD),
        ("Inter-Bold", INTER_BOLD),
    ];
    let plex: [(&str, &'static [u8]); 3] = [
        ("IBMPlexSansArabic-Regular", PLEX_REGULAR),
        ("IBMPlexSansArabic-Medium", PLEX_MEDIUM),
        ("IBMPlexSansArabic-Bold", PLEX_BOLD),
    ];
    for (key, bytes) in inter {
        base.font_data.insert(key.to_owned(), std::sync::Arc::new(FontData::from_static(bytes).tweak(tweak(latin))));
    }
    for (key, bytes) in plex {
        base.font_data.insert(key.to_owned(), std::sync::Arc::new(FontData::from_static(bytes).tweak(tweak(arabic))));
    }

    for w in Weight::ALL {
        let list = if lang.is_rtl() {
            vec![w.plex_key().to_owned(), w.inter_key().to_owned()]
        } else {
            vec![w.inter_key().to_owned(), w.plex_key().to_owned()]
        };
        base.families.insert(w.family(), list);
    }

    // Plain `Proportional` text (anything that does not name a weight) uses the regular stack first,
    // and keeps the previous fonts behind it for symbols.
    let regular = base.families[&Weight::Regular.family()].clone();
    let prop = base.families.entry(FontFamily::Proportional).or_default();
    for (i, name) in regular.iter().enumerate() {
        prop.insert(i, name.clone());
    }
    // Monospace keeps its own face, with Arabic as a fallback.
    base.families
        .entry(FontFamily::Monospace)
        .or_default()
        .push(Weight::Regular.plex_key().to_owned());
    base
}

/// Install the Waraq fonts on `ctx` for the UI language. Call again when the language changes.
pub fn install(ctx: &Context, lang: Lang) {
    ctx.set_fonts(definitions(lang, FontDefinitions::default()));
}

/// A font id of the given size (in token points, before the Inter scale) and weight.
pub fn font(size: f32, weight: Weight) -> FontId {
    FontId::new(size, weight.family())
}

/// Text in a weight and size, for custom drawing.
pub fn rich(text: impl Into<String>, size: f32, weight: Weight, color: Color32) -> RichText {
    RichText::new(text).font(font(size, weight)).color(color)
}
