# waraq-egui-kit

The shared egui look of the Waraq apps (PDFWaraq, WriteWaraq, SheetsWaraq, SlidesWaraq, MailWaraq, MeetWaraq, HubWaraq; Arabic: وثائق ورق، مستندات ورق، جداول ورق، عروض ورق، بريد ورق، اجتماعات ورق، مركز ورق). One crate, so every app looks the same and the design numbers live in one place.

Design numbers (colours light and dark, spacing, radius, fonts and sizes, buttons, tabs, ribbon, About block, apps list) come from `tokens/waraq-egui-tokens.json`, embedded with `include_str!` and read with serde. Nothing is retyped in Rust. `tokens/DESIGN.md` is the design note the file belongs to.

## Add it to an app

```toml
[dependencies]
waraq-egui-kit = { git = "https://github.com/waraq-apps/waraq-egui-kit", rev = "<commit>" }
egui = "0.37"
```

The kit takes `egui 0.37` and must resolve to the same egui as the app, so use it in a workspace that already patches egui (the Waraq apps do). The kit's own `[patch.crates-io]` only applies to its own tests.

Start-up:

```rust
use waraq_egui_kit::{Lang, fonts, theme};

fn setup(ctx: &egui::Context, lang: Lang) {
    fonts::install(ctx, lang);        // 1. fonts first (the text styles name them)
    theme::follow_system(ctx);        // 2. or theme::apply(ctx, dark)
    theme::set_direction(ctx, lang);  // 3. egui's own chrome mirrors in Arabic
}
// Same thing in one call: theme::install_all(ctx, lang)
```

Call `fonts::install` again (and `theme::set_direction`) when the user switches language.

## API

| module | what |
|---|---|
| `tokens` | `Tokens::get(dark)`: `color` (all 29 colour tokens), `data` (spacing, radius, text styles, button, tab, ribbon, layout, About, apps list), `space("s-4")`, `radius("r-sm")`, `corner("r-sm")` |
| `theme` | `apply(ctx, dark)`, `follow_system(ctx)`, `style(dark)`, `set_direction(ctx, lang)`, `install_all(ctx, lang)`, `title_style()`. Bg, panel, ink, lines, blue selection and focus (2 px ring), hover, radius, spacing, 32 px buttons with 16 px side padding |
| `fonts` | `install(ctx, lang)`; families `wq-regular`, `wq-medium`, `wq-semibold`, `wq-bold` (Inter first, IBM Plex Sans Arabic of the same weight second; SemiBold falls back to Plex 500; Plex first for `Lang::Ar`). Inter drawn at 95%. `font(size, weight)`, `rich(text, size, weight, colour)` |
| `widgets` | `primary_button`, `danger_button`, `quiet_button`, `tab` |
| `about` | `About { lang, name_en, name_ar, version, description, mark }`: `.show(ui)` or `.show_modal(ctx)`. Returns `AboutOutcome { close, open_licences, open_privacy }`. Shows the Waraq credit only; the block has no upstream-credit line |
| `apps` | `apps::all()` and `AppsList::new(lang, "write").status(id, Status)...show(ui)`: the family list without the running app, "In development" chip unless released, Get only for released apps, links to https://waraqapps.com |
| `words` | `Overlay` table of word replacements for texts a shared UI library draws itself, with a check that no replacement still contains a forbidden name |
| `open_arg` | `open_arg()` / `open_arg_from(args)`: the first command-line argument that is an existing file (`"WriteWaraq.exe" "<path>.docx"`); arguments starting with `-` are ignored |
| `lang` | `Lang::{En, Ar}`, `Lang::from_tag`, `root(ui, lang, ...)` for a mirrored container |

### Open-file hand-off

`open_arg()` only reads the launch argument. Passing a path from a second launch to the window that is already running is specific to each app: the second process writes the path to a named pipe or a lock file in the app data folder and exits.

### Word overlays

When a shared library draws text of its own, wrap its widget in the library's word-override scope and give it rows built from `words::Overlay`. A row applies only when its id and English text are byte-identical to the library's, so keep the table next to a test that fails when the library is updated. Run `Overlay::check` over the table in a test with the names that must never show.

## Arabic status

Plain egui does not join Arabic letters or reorder right-to-left text. The egui build the Waraq apps use does: its text layer (`epaint`) shapes with `harfrust` and reorders with `unicode-bidi`, so labels, buttons, tabs and text fields get joined, correctly ordered Arabic without anything from the kit. The kit deliberately adds no second shaping path.

What the kit adds for Arabic:
- IBM Plex Sans Arabic first in every weight family when `Lang::Ar`;
- `theme::set_direction` (egui's `Style::right_to_left`: check boxes, submenus, scroll bars, title bars);
- `lang::root` and `Lang::row_layout`/`column_layout` for apps without their own direction helper; the About block and the apps list mirror themselves.

Verification: CI renders a gallery in light, dark, English and Arabic with a software GPU and uploads the PNGs (artifact `kit-snapshots`). Check them by eye before shipping an Arabic UI: «مستندات ورق», «حفظ باسم», mixed «WriteWaraq 1.0», and an Arabic text field.

## Fonts and licences

`assets/fonts`: Inter 4.1 (Regular, Medium, SemiBold, Bold) and IBM Plex Sans Arabic 1.1 (Regular, Medium, Bold), all under the SIL Open Font License; the licence texts sit next to the files. The crate itself is MIT OR Apache-2.0.

## CI

`.github/workflows/ci.yml`: `cargo test` and clippy on ubuntu-latest and windows-latest, plus the snapshot gallery on Linux (Mesa software Vulkan). Runs are cancelled when a newer push arrives.
