# Waraq look for egui (v0.1, 7 Dec 2026)
For the shared crate `waraq-apps/waraq-egui-kit`. All numbers are in `waraq-egui-tokens.json`; load that file or generate Rust constants from it, do not retype values.

## Rules
- Chrome is neutral grey plus blue. Blue = selection, focus, links, active tab, primary button. The product colour appears only in the icon, splash and product mark.
- Light and dark both ship; follow the OS on first run.
- One UI language at a time. Arabic mirrors the whole layout (rail, panels, button order, arrows). Logos, numbers, paths and code stay left-to-right.
- English names put the function first (PDFWaraq, WriteWaraq...). Arabic names are unchanged.
- No native Windows message boxes: every dialog is drawn by the app (file pickers excepted).

## Colours
| token | light | dark |
|---|---|---|
| bg | #f5f5f5 | #0f1219 |
| panel | #ffffff | #171b26 |
| line | #e1e1e1 | #262c3a |
| line_strong | #8f8f8f | #76809a |
| ink | #2c2c2c | #e6e9f2 |
| mute | #5e5e5e | #a3abc0 |
| brand | #d31510 | #d31510 |
| brand_hover | #b9120e | #e0302b |
| brand_ink | #ffffff | #ffffff |
| hover | #ebebeb | #212736 |
| viewer | #e6e6e6 | #0a0d13 |
| accent | #8f8f8f | #76809a |
| accent_text | #464646 | #c4cada |
| blue | #1473e6 | #1473e6 |
| blue_ink | #ffffff | #ffffff |
| blue_hover | #0d66d0 | #2680eb |
| danger | #b3191f | #ff7b72 |
| success | #1e6b3a | #7fd49a |
| success_bg | #e1f2e6 | #173326 |
| warn | #8a5a00 | #e0b04a |
| warn_bg | #fbefd0 | #33291a |
| info | #0d66d0 | #6cb0f7 |
| info_bg | #e3eefb | #16283f |
| header | #f5f5f5 | #0f1219 |
| focus | #1473e6 | #5aa9fa |
| toast_bg | #2c2c2c | #e6e9f2 |
| toast_ink | #ffffff | #0f1219 |
| scrim | rgba(0,0,0,.5) | rgba(3,5,10,.7) |
| viewer_grey | #525659 | #2f3236 |

## Spacing, radius
Spacing 4 / 8 / 12 / 16 / 24 / 32 / 48. Radius 3 (xs), 6 (buttons, fields), 8 (rows, cards), 12 (dialogs), 999 (pills).

## Fonts
- English UI: Inter (draw at 95% of the listed size). Arabic UI: IBM Plex Sans Arabic at 100%.
- In `FontDefinitions`, one family per weight (egui has no synthetic weights): `wq-regular`, `wq-medium`, `wq-semibold`, `wq-bold`; each lists the Inter file first and the Plex Arabic file of the same weight as fallback (SemiBold falls back to Plex 500). In Arabic UI put Plex first.
- Sizes: Small 12, Body 13.5, Button 14 medium, Heading 21 semibold, Title 30 semibold. Minimum 11.

## Arabic in egui: check this first
Plain egui, as far as I know, does not join Arabic letters or reorder right-to-left text. A font alone is not enough. The kit needs a shaping and bidi step (for example cosmic-text, or rustybuzz plus unicode-bidi) and mirrored layouts. **Not verified against the forks.** No Arabic UI should ship until a screenshot shows joined, correctly ordered text in labels, buttons, tabs and text fields.

## Buttons
Height 32, side padding 16, radius 6, 1 px border `line_strong`, text 14 medium.
Default: fill `panel`, hover `hover`. Primary: fill and border `blue`, text `blue_ink`. Quiet: no border or fill until hover. Danger: fill `danger`. Disabled: 45% opacity. Focus: 2 px `focus` ring, offset 2.

## Tabs and ribbon
- Tabs: text `mute`, selected `ink` with a 2 px `blue` underline. No filled tab shapes.
- Ribbon tab row on `header` with a 1 px `line` under it; the File tab has a `hover` fill and bold text.
- Ribbon body on `panel`: groups divided by 1 px `line`, group name 11 `mute` at the bottom. Big button = 32 icon over a 12 label (68 high). Small button = 16 icon, 24 high.

## About block (460 wide, centred, padding 24, gap 12)
1. App icon 96
2. Name in the UI language, 21 semibold
3. Version, 12 `mute`
4. One line saying what the app does
5. Credit: "Aaref Aburowais, Waraq Smart Solutions" / "عارف أبورويس، شركة ورق للحلول الذكية"
6. Copyright, 12 `mute`
7. Links: Open-source licences · Privacy · waraqapps.com
8. For forks: "Based on <original project>", with its licence text one click away. Keep the original copyright and licence notices.
9. Primary button: Close / إغلاق

## "Waraq apps" list (برامج ورق)
Rows 56 high, radius 8, hover `hover`: icon 32, then name (14 semibold) over category (12 `mute`), then at the end a status chip ("In development / قيد التطوير") or an Open / Get button. Order: PDF, Write, Sheets, Slides, Mail, Meet, Hub. Footer link to waraqapps.com. Never show a Get button for an app that is not released.

## Icons
App icons: `Waraq Design System/app-icons/<key>/` and `logos/`. UI glyphs: `shared/icons/waraq-icons.svg` (do not mix other icon sets).
