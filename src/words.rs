//! Word overlays: replacing text that a shared UI library draws on its own.
//!
//! Some shared libraries declare their texts as keyed words (an id plus the English text). An app
//! can overlay rows on them for the length of one widget; a row is applied only when both the id and
//! the English text are byte-identical to the library's, otherwise it is ignored without notice.
//!
//! This module holds the part that does not depend on any library: a small table of rows with a
//! check that nothing in it is empty and that no replacement still contains a forbidden name.
//! The app turns the table into the library's own overlay type in one line, and wraps the library
//! widget in the library's override scope.
//!
//! ```
//! use waraq_egui_kit::words::Overlay;
//!
//! let overlay = Overlay::new()
//!     .row("agents.off", "Off: turn it on in the launcher.", "Off: turn on AI agents in Settings.");
//! assert!(overlay.check(&["Launcher"]).is_ok());
//! for r in overlay.rows() {
//!     // overlay_into_library(r.id, r.english, r.replacement)
//!     assert!(!r.id.is_empty());
//! }
//! ```

/// One replacement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    /// The library's own English text, byte for byte.
    pub english: String,
    /// What the user should read instead (already in the UI language).
    pub replacement: String,
}

#[derive(Clone, Debug, Default)]
pub struct Overlay {
    rows: Vec<Row>,
}

impl Overlay {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn row(mut self, id: &str, english: &str, replacement: &str) -> Self {
        self.rows.push(Row { id: id.to_owned(), english: english.to_owned(), replacement: replacement.to_owned() });
        self
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn find(&self, id: &str) -> Option<&Row> {
        self.rows.iter().find(|r| r.id == id)
    }

    /// Err with the offending row ids when a row is empty or a replacement still contains one of
    /// the `forbidden` names (case-insensitive).
    pub fn check(&self, forbidden: &[&str]) -> Result<(), Vec<String>> {
        let bad: Vec<String> = self
            .rows
            .iter()
            .filter(|r| {
                let low = r.replacement.to_lowercase();
                r.id.is_empty()
                    || r.english.is_empty()
                    || r.replacement.is_empty()
                    || forbidden.iter().any(|f| !f.is_empty() && low.contains(&f.to_lowercase()))
            })
            .map(|r| r.id.clone())
            .collect();
        if bad.is_empty() { Ok(()) } else { Err(bad) }
    }
}
