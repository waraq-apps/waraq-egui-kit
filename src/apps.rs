//! The "Waraq apps" list (برامج ورق): data from the tokens plus a widget.
//!
//! Rows are 56 high, radius 8, hover fill; icon 32, name (14 semibold) over category (12 mute),
//! then at the end a status chip or an Open / Get button. A Get button is shown only for an app
//! that is released: everything else gets the "In development" chip.

use std::collections::HashMap;

use egui::{Align2, Button, Rect, Sense, Stroke, TextWrapMode, Ui, Vec2, load::SizedTexture, pos2, vec2};

use crate::{
    SITE_URL,
    fonts::{Weight, font, rich},
    lang::Lang,
    tokens::{AppName, Tokens},
};

/// The narrowest an Open or Get button is drawn.
const ACTION_MIN_WIDTH: f32 = 64.0;

/// One entry of the family, in display order.
#[derive(Clone, Copy, Debug)]
pub struct App {
    pub id: &'static str,
    pub name_en: &'static str,
    pub name_ar: &'static str,
    pub category_en: &'static str,
    pub category_ar: &'static str,
}

impl App {
    pub fn name(&self, lang: Lang) -> &'static str {
        lang.pick(self.name_en, self.name_ar)
    }
    pub fn category(&self, lang: Lang) -> &'static str {
        lang.pick(self.category_en, self.category_ar)
    }
}

fn categories(id: &str) -> (&'static str, &'static str) {
    match id {
        "pdf" => ("PDF reader and editor", "قارئ ومحرر ملفات PDF"),
        "write" => ("Word processor", "معالج النصوص"),
        "sheets" => ("Spreadsheets", "جداول البيانات"),
        "slides" => ("Presentations", "العروض التقديمية"),
        "mail" => ("Mail and calendar", "البريد والتقويم"),
        "meet" => ("Chat and calls", "المحادثات والاتصالات"),
        "hub" => ("Updates and licence", "التحديثات والترخيص"),
        _ => ("", ""),
    }
}

/// The Waraq apps in the order of the design (names come from the token file).
pub fn all() -> &'static [App] {
    use std::sync::OnceLock;
    static APPS: OnceLock<Vec<App>> = OnceLock::new();
    APPS.get_or_init(|| {
        let d = Tokens::get(false).data;
        let leak = |s: &str| -> &'static str { Box::leak(s.to_owned().into_boxed_str()) };
        d.apps_list
            .order
            .iter()
            .filter_map(|id| d.apps.iter().find(|a: &&AppName| &a.id == id))
            .map(|a| {
                let (ce, ca) = categories(&a.id);
                App { id: leak(&a.id), name_en: leak(&a.name_en), name_ar: leak(&a.name_ar), category_en: ce, category_ar: ca }
            })
            .collect()
    })
}

/// Where an app stands, which decides the control at the end of its row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    /// "In development" chip (the default; never a Get button).
    #[default]
    InDevelopment,
    /// Released and installed here: an Open button.
    Installed,
    /// Released, not installed: a Get button (opens the web site).
    Released,
}

/// What the user clicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// The Open button of an installed app: the app launches it (kit cannot know how).
    Open(&'static str),
    /// A Get button or a row: the site was opened.
    Site(&'static str),
}

pub struct AppsList<'a> {
    pub lang: Lang,
    /// Id of the running app (`"write"`); it is left out of the list.
    pub current: &'a str,
    pub status: HashMap<&'static str, Status>,
    pub icons: HashMap<&'static str, SizedTexture>,
}

impl<'a> AppsList<'a> {
    pub fn new(lang: Lang, current: &'a str) -> Self {
        Self { lang, current, status: HashMap::new(), icons: HashMap::new() }
    }

    pub fn status(mut self, id: &'static str, s: Status) -> Self {
        self.status.insert(id, s);
        self
    }

    pub fn icon(mut self, id: &'static str, tex: SizedTexture) -> Self {
        self.icons.insert(id, tex);
        self
    }

    pub fn show(&self, ui: &mut Ui) -> Option<Action> {
        let t = Tokens::of(ui);
        let l = &t.data.apps_list;
        let lang = self.lang;
        let mut action = None;

        ui.label(rich(lang.pick(&l.title.en, &l.title.ar), 14.0, Weight::SemiBold, t.color.ink));
        for app in all().iter().filter(|a| a.id != self.current) {
            let status = self.status.get(app.id).copied().unwrap_or_default();
            let width = ui.available_width();
            let (rect, resp) = ui.allocate_exact_size(vec2(width, l.row_height), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(rect, egui::CornerRadius::same(l.radius as u8), t.color.hover);
            }
            let inner = rect.shrink2(Vec2::from(l.padding));
            let rtl = lang.is_rtl();
            let cy = inner.center().y;

            // icon at the start side
            let icon_rect = if rtl {
                Rect::from_center_size(pos2(inner.right() - l.icon / 2.0, cy), Vec2::splat(l.icon))
            } else {
                Rect::from_center_size(pos2(inner.left() + l.icon / 2.0, cy), Vec2::splat(l.icon))
            };
            match self.icons.get(app.id) {
                Some(tex) => {
                    egui::Image::new(SizedTexture::new(tex.id, Vec2::splat(l.icon))).paint_at(ui, icon_rect);
                }
                None => {
                    ui.painter().rect_filled(icon_rect, t.corner("r-md"), t.color.line);
                    let initial: String = app.name_en.chars().next().into_iter().collect();
                    ui.painter().text(
                        icon_rect.center(),
                        Align2::CENTER_CENTER,
                        initial,
                        font(14.0, Weight::SemiBold),
                        t.color.mute,
                    );
                }
            }

            // name over category
            let (x, anchor) = if rtl {
                (icon_rect.left() - l.gap, Align2::RIGHT_TOP)
            } else {
                (icon_rect.right() + l.gap, Align2::LEFT_TOP)
            };
            ui.painter().text(pos2(x, cy - 17.0), anchor, app.name(lang), font(14.0, Weight::SemiBold), t.color.ink);
            ui.painter().text(pos2(x, cy + 2.0), anchor, app.category(lang), font(12.0, Weight::Regular), t.color.mute);

            // status chip or button at the end side
            let (label, is_chip) = match status {
                Status::InDevelopment => (lang.pick("In development", "قيد التطوير"), true),
                Status::Installed => (lang.pick("Open", "فتح"), false),
                Status::Released => (lang.pick("Get", "تنزيل"), false),
            };
            let size_of = |ui: &Ui, text: &str, size: f32, w: Weight| {
                ui.painter().layout_no_wrap(text.to_owned(), font(size, w), t.color.ink).size()
            };
            if is_chip {
                let ts = size_of(ui, label, 12.0, Weight::Medium);
                let chip = vec2(ts.x + 20.0, 22.0);
                let c = if rtl {
                    Rect::from_min_size(pos2(inner.left(), cy - 11.0), chip)
                } else {
                    Rect::from_min_size(pos2(inner.right() - chip.x, cy - 11.0), chip)
                };
                ui.painter().rect_filled(c, t.corner("r-pill"), t.color.warn_bg);
                ui.painter().text(c.center(), Align2::CENTER_CENTER, label, font(12.0, Weight::Medium), t.color.warn);
            } else {
                let ts = size_of(ui, label, 14.0, Weight::Medium);
                // The wider of the token's padding and the one the style lays the button out with.
                let pad = t.data.button.padding_x.max(ui.spacing().button_padding.x);
                let bsize = vec2((ts.x + 2.0 * pad).ceil().max(ACTION_MIN_WIDTH), t.data.button.height);
                let b = if rtl {
                    Rect::from_min_size(pos2(inner.left(), cy - bsize.y / 2.0), bsize)
                } else {
                    Rect::from_min_size(pos2(inner.right() - bsize.x, cy - bsize.y / 2.0), bsize)
                };
                let r = ui.put(
                    b,
                    Button::new(rich(label, 14.0, Weight::Medium, t.color.ink))
                        .wrap_mode(TextWrapMode::Extend)
                        .min_size(bsize)
                        .stroke(Stroke::new(1.0, t.color.line_strong))
                        .corner_radius(t.corner("r-sm")),
                );
                if r.clicked() {
                    if status == Status::Installed {
                        action = Some(Action::Open(app.id));
                    } else {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(SITE_URL));
                        action = Some(Action::Site(app.id));
                    }
                }
            }
            if resp.clicked() && action.is_none() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(SITE_URL));
                action = Some(Action::Site(app.id));
            }
        }
        ui.add_space(t.space("s-2"));
        ui.hyperlink_to(rich("waraqapps.com", 12.0, Weight::Regular, t.color.blue), SITE_URL);
        action
    }
}
