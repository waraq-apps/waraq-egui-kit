//! Waraq egui kit: the shared look of the Waraq apps.
//!
//! Start-up order in an app:
//! 1. [`fonts::install`] with the UI language,
//! 2. [`theme::apply`] (or [`theme::follow_system`]),
//! 3. draw with the normal egui widgets; use [`about`], [`apps`] and [`widgets`] for the shared blocks.
//!
//! All numbers come from `tokens/waraq-egui-tokens.json`, embedded with `include_str!`.

pub mod about;
pub mod apps;
pub mod fonts;
pub mod lang;
pub mod open_arg;
pub mod theme;
pub mod tokens;
pub mod widgets;
pub mod words;

pub use lang::Lang;
pub use tokens::Tokens;

/// The Waraq family web site every link in the kit points to.
pub const SITE_URL: &str = "https://waraqapps.com";
