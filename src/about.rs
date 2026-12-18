//! The About block (460 wide, centred, padding 24, gap 12).
//!
//! Order: app mark 96, name in the UI language (21 semibold), version, one line saying what the
//! app does, credit line, copyright, links (Open-source licences, Privacy, waraqapps.com), Close.
//! There is no upstream-credit line: the block shows the Waraq credit only.

use egui::{Align, Align2, Area, Color32, Context, Frame, Id, Layout, Margin, Order, Rect, Sense, Ui, Vec2, load::SizedTexture};

use crate::{
    SITE_URL,
    fonts::{Weight, rich},
    lang::Lang,
    tokens::Tokens,
    widgets,
};

/// What the user did in the block this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AboutOutcome {
    pub close: bool,
    /// "Open-source licences" was clicked: show the app's own licences page.
    pub open_licences: bool,
    /// "Privacy" was clicked: show the app's own privacy page.
    pub open_privacy: bool,
}

pub struct About<'a> {
    pub lang: Lang,
    pub name_en: &'a str,
    pub name_ar: &'a str,
    pub version: &'a str,
    /// One line saying what the app does, already in the UI language.
    pub description: &'a str,
    /// The product mark (the app's own icon), drawn 96 x 96. `None` draws a neutral square.
    pub mark: Option<SizedTexture>,
}

impl About<'_> {
    pub fn show(&self, ui: &mut Ui) -> AboutOutcome {
        let t = Tokens::of(ui);
        let a = &t.data.about;
        let lang = self.lang;
        let mut out = AboutOutcome::default();

        ui.set_width(a.width - 2.0 * a.padding);
        ui.spacing_mut().item_spacing.y = a.gap;
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            // 1. mark
            let size = Vec2::splat(96.0);
            match self.mark {
                Some(tex) => {
                    ui.add(egui::Image::new(SizedTexture::new(tex.id, size)));
                }
                None => {
                    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                    ui.painter().rect_filled(rect, t.corner("r-lg"), t.color.hover);
                }
            }
            // 2. name in the UI language
            let name = lang.pick(self.name_en, self.name_ar);
            ui.label(rich(name, t.data.text_style["Heading"].size, Weight::SemiBold, t.color.ink));
            // 3. version (left to right, also in Arabic)
            ui.label(rich(self.version, 12.0, Weight::Regular, t.color.mute));
            // 4. what the app does
            ui.label(rich(self.description, 14.0, Weight::Regular, t.color.ink));
            // 5. credit
            ui.label(rich(lang.pick(&a.credit.en, &a.credit.ar), 13.5, Weight::Regular, t.color.ink));
            // 6. copyright
            ui.label(rich(lang.pick(&a.copyright.en, &a.copyright.ar), 12.0, Weight::Regular, t.color.mute));
            // 7. links, three equal cells; the order mirrors in Arabic
            let mut cells: Vec<&str> = vec!["licences", "privacy", "site"];
            if lang.is_rtl() {
                cells.reverse();
            }
            ui.columns(3, |cols| {
                for (i, key) in cells.iter().enumerate() {
                    cols[i].with_layout(Layout::top_down(Align::Center), |ui| match *key {
                        "licences" => {
                            let text = lang.pick("Open-source licences", "تراخيص المصادر المفتوحة");
                            out.open_licences |= ui.link(rich(text, 12.0, Weight::Regular, t.color.blue)).clicked();
                        }
                        "privacy" => {
                            let text = lang.pick("Privacy", "الخصوصية");
                            out.open_privacy |= ui.link(rich(text, 12.0, Weight::Regular, t.color.blue)).clicked();
                        }
                        _ => {
                            ui.hyperlink_to(rich("waraqapps.com", 12.0, Weight::Regular, t.color.blue), SITE_URL);
                        }
                    });
                }
            });
            // 9. Close
            if widgets::primary_button(ui, lang.pick("Close", "إغلاق")).clicked() {
                out.close = true;
            }
        });
        out
    }

    /// The block as a centred modal window with a dimmed backdrop. Returns the outcome; the caller
    /// sets its `open` flag to false when `close` is true (Escape closes it too).
    pub fn show_modal(&self, ctx: &Context) -> AboutOutcome {
        let dark = ctx.global_style().visuals.dark_mode;
        let t = Tokens::get(dark);
        let screen: Rect = ctx.content_rect();
        Area::new(Id::unique("waraq-about-scrim")).order(Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            ui.painter().rect_filled(screen, 0.0, t.color.scrim);
            ui.allocate_rect(screen, Sense::click());
        });
        let mut out = AboutOutcome::default();
        Area::new(Id::unique("waraq-about"))
            .order(Order::Tooltip)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(t.color.panel)
                    .stroke(egui::Stroke::new(1.0, t.color.line))
                    .corner_radius(t.corner("r-lg"))
                    .inner_margin(Margin::same(t.data.about.padding as i8))
                    .shadow(ui.style().visuals.window_shadow)
                    .show(ui, |ui| {
                        crate::lang::root(ui, self.lang, |ui| out = self.show(ui));
                    });
            });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            out.close = true;
        }
        out
    }
}

/// Text colour helper for apps drawing next to the block.
pub fn muted(ui: &Ui) -> Color32 {
    Tokens::of(ui).color.mute
}
