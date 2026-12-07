//! UI language: one at a time (English or Arabic). Arabic mirrors the layout.

use egui::{Align, Layout, Ui, UiBuilder};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Lang {
    #[default]
    En,
    Ar,
}

impl Lang {
    pub fn is_rtl(self) -> bool {
        self == Lang::Ar
    }

    /// Pick the string of this language.
    pub fn pick<'a>(self, en: &'a str, ar: &'a str) -> &'a str {
        match self {
            Lang::En => en,
            Lang::Ar => ar,
        }
    }

    /// `"ar"`, `"ar-SA"`, `"AR_EG"` give Arabic; everything else English.
    pub fn from_tag(tag: &str) -> Lang {
        let t = tag.trim().to_ascii_lowercase();
        if t == "ar" || t.starts_with("ar-") || t.starts_with("ar_") { Lang::Ar } else { Lang::En }
    }

    /// The side rows start from.
    pub fn start_align(self) -> Align {
        if self.is_rtl() { Align::Max } else { Align::Min }
    }

    /// Top-down column whose rows start at the reading side.
    pub fn column_layout(self) -> Layout {
        Layout::top_down(self.start_align())
    }

    /// Row layout whose first item sits at the reading side.
    pub fn row_layout(self, align: Align) -> Layout {
        if self.is_rtl() { Layout::right_to_left(align) } else { Layout::left_to_right(align) }
    }
}

/// Run a container body (panel, window, popup) in the language's direction. In English this is
/// just `add`. Apps that already have their own direction root should keep using it.
pub fn root<R>(ui: &mut Ui, lang: Lang, add: impl FnOnce(&mut Ui) -> R) -> R {
    if !lang.is_rtl() {
        return add(ui);
    }
    ui.scope_builder(UiBuilder::new().layout(lang.column_layout()), add).inner
}
