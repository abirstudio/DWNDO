# DWNDO v2 Phase 2: Design System and Shell Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the v0.1 IDM-style UI with the approved Graphite Drawer shell: design tokens, Geist Mono type scale, window chrome, sidebar and downloads view, details drawer, the other five views, in-app dialogs, the three download actions (open file, show in Explorer, resume) and the keyboard/accessibility layer, measured against the performance budgets.

**Architecture:** A new `crates/app/src/shell/` module tree seeded from the approved `crates/spike` prototype. The shell is a pure projection: `Host` trait implemented by `App` exposes rows, details, counts and preferences, and executes `Action`s against the real engine and store. Each view is a thin painter over a pure state machine (`shell/state.rs`) and pure view models (`shell/view.rs`), so selection, shortcuts, sorting, escape order and action mapping are unit-tested without a window. The legacy UI keeps running behind a temporary `DWNDO_DEV_SHELL=1` switch while views land one at a time; Task 17 flips the default, deletes the legacy UI and the switch.

**Tech Stack:** Rust 2024, egui/eframe 0.37, wgpu DX12, windows-sys, Geist Mono static TTFs (SIL OFL 1.1), Fluent System Icons (MIT), PowerShell 7, Node tooling already in `tools/`.

**Spec:** `docs/superpowers/specs/2026-12-14-v2-design.md` (sections 9, 10, 14, 15 Phase 2)

**Prototype reference:** `docs/superpowers/reports/2026-12-14-shell-prototype.md` and `crates/spike/src/`.

## Global Constraints

- Windows 10 1809+ and Windows 11 x64. One binary plus installer. No WebView2, no .NET, no bundled browser.
- Solid fills ship by default. Real Mica stays an opt-in experiment only (`DWNDO_EXPERIMENT_GLASS=1`); never the default path.
- Rounded window corners: `SetWindowRgn(CreateRoundRectRgn(..., 18px diameter))` on Windows 11 build >= 22000, skipped while maximized, square on Windows 10.
- AA contrast for text and 3:1 for UI boundaries in both themes. Focus ring 2 px with 1 px offset. Minimum hit target 32x32.
- Progress updates at 10 Hz only while something is active. No idle repaint. No 60 fps loop. Reduced motion makes transitions instant.
- Every user-facing string goes through `i18n::t` / `i18n::fmt` / `i18n::mark`. No bare literals in the shell.
- Never delete a user's downloaded files. Missing-file states offer `Redownload`, never auto-delete.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` pass at every commit.
- `.superpowers/` stays out of git.

## Review Focus

1. **Download actions (new requirement).** Open file launches the associated app; Show in Explorer opens the folder with the file selected (`explorer.exe /select,"<path>"`); Open folder opens the folder without selecting; Resume continues a paused/stopped download from saved state; Retry restarts a failed one. Every path is reachable from the row hover action, the drawer, the context menu and the keyboard. A missing file shows an inline error with Redownload and never crashes or opens a wrong folder.
2. **Truthful projection.** Drawer segments, connection table, speed, ETA, error text, resumable flag and aggregate multi-select numbers come from real `Item` and engine `Snapshot` data, not from demo placeholders.
3. **Repaint discipline.** Idle window: zero frames. Active downloads: 10 Hz. Input and transitions: repaint only while a transition is running. Reduced motion and Windows animations-off both give instant state changes.
4. **Accessibility and layout.** Contrast gates pass, keyboard reaches every action, focus ring visible, AccessKit names on custom controls, no clipping at 900/1100/1440 widths and 100/125/150/200% scale, both themes, plus a pseudo-locale stress run.
5. **Migration and cleanup.** v0.1 `downloads.json` and settings still load; removed records stay skipped; no files touched. At cutover no legacy UI module, dead function or `DWNDO_DEV_SHELL` switch remains.

---

## File Structure

New shell modules (all under `crates/app/src/shell/`):

- `mod.rs` — `Host` trait, `show(ui, host)`, frame loop, repaint scheduling, inline error state, install of fonts/theme.
- `theme.rs` — `Theme`, `ThemeMode`, `Palette`, `palette()`, `contrast()`, high-contrast mapping.
- `fonts.rs` — Geist Mono faces, `Weight`, `TextRole`, `font()`, `install()`.
- `layout.rs` — column thresholds, drawer columns, motion durations, easing.
- `paint.rs` — pills, chips, progress bars, hairlines, focus rings, letter chips.
- `icons.rs` — Fluent icon geometry and `icon()` painter.
- `state.rs` — `Nav`, `Filter`, `SortKey`, `SortDir`, `Selection`, `Modal`, `Overlay`, `Shell`, `Intent`, shortcut mapping, escape chain.
- `actions.rs` — `Action`, `RowStatus`, `state_action()`, `OpenError`, `open_file_with()`, `show_in_explorer_with()`, `open_folder()`, `reveal_arg()`, `folder_arg()`.
- `view.rs` — `RowView`, `DetailView`, `SelectedDetail`, `ConnRow`, `SegmentRow`, `QueueView`, `ScheduleView`, `HistoryView`, `Counts`, `ShellPrefs`.
- `win.rs` — hwnd, title-bar hit tests, caption geometry, corner region, reduced-motion query, system dark, backdrop experiment.
- `chrome.rs` — title bar, sidebar, status bar, sparkline, limiter popover.
- `downloads.rs` — downloads view: header, search, chips, column header, rows, hover actions, context menu, empty/error states.
- `drawer.rs` — details drawer: wide/narrow, single/multi, queued/failed/done.
- `dialogs.rs` — modal base, Remove confirmation, Properties (full connection table).
- `add_url.rs` — Add URL modal with validation, batch rows and advanced expander.
- `queues.rs`, `scheduled.rs`, `history.rs`, `settings.rs` — the remaining views.
- `pulse.rs`? No. Demo data stays in the spike; the shell renders only real `Host` data.

Data and helpers added in `crates/app/src/`:

- `history.rs` — durable completed/failed log at `history.json`, 90-day retention.
- `historydlg.rs`? No. History view lives in `shell/history.rs`.
- `assets/fonts/` — Geist Mono TTFs and `OFL.txt`, moved from `crates/spike/assets/fonts/`.
- `assets/icons/FLUENT-LICENSE.txt` — MIT notice for the Fluent System Icons geometry.

Legacy UI removed at cutover (Task 17): `chrome.rs`, `dialogs.rs`, `fileicons.rs`, `find.rs`, `help.rs`, `icons.rs`, `langpick.rs`, `list.rs`, `options.rs`, `palette.rs`, `progress.rs`, `properties.rs`, `scrollbar.rs`, `theme.rs`, `themeicons.rs`, `winui.rs`, `xdgicons.rs` and the UI halves of `app.rs`.

Kept (data and engine): `app.rs` state, `batch.rs`, `categories.rs`, `checksum.rs`, `countries.rs`, `crash.rs`, `crashui.rs`, `derive.rs`, `errors.rs`, `extension.rs`, `i18n.rs`, `launch.rs`, `model.rs`, `native.rs`, `netwatch.rs`, `pacfetch.rs`, `queue.rs`, `quota.rs`, `regional.rs`, `renderer.rs`, `scale.rs`, `scheduler.rs` (trimmed), `schemes.rs`, `secrets.rs`, `settings.rs`, `store.rs`, `transfer.rs`, `tray.rs`, `update.rs`, `wake.rs`, `whereis.rs`, `win32.rs` (window/console/keychain helpers; UI rasterizer code removed), `unix.rs` (non-UI helpers), `main.rs` (trimmed). `selection.rs` is replaced by `shell/state.rs` `Selection` and deleted in Task 17.

Tools added:

- `tools/lab/shell-qa.ps1` — offscreen capture matrix with fixture data, server-driven live rows and pixel probes.
- `tools/lab/fixtures/shell-qa/` — deterministic `downloads.json`, `history.json`, completed sample files.

---

### Task 1: Design tokens and contrast gates

**Files:**
- Create: `crates/app/src/shell/mod.rs` (temporary module root), `crates/app/src/shell/theme.rs`
- Modify: `crates/app/src/main.rs` (add `mod shell;`)

**Interfaces:**
- Produces:
  - `pub enum Theme { Dark, Light }`
  - `#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "lowercase")] pub enum ThemeMode { System, Light, Dark }`
  - `pub struct Palette { pub window, sidebar, content, surface, surface_hover, border, text, text_muted, accent, accent_ink, accent_soft, control, control_ink, success, warning, danger, focus: Color32 }`
  - `pub fn palette(theme: Theme) -> Palette`
  - `pub fn contrast(a: Color32, b: Color32) -> f32`
  - `pub struct SysColors { pub window: Color32, pub window_text: Color32, pub highlight: Color32, pub highlight_text: Color32, pub button_face: Color32, pub gray_text: Color32 }`
  - `pub fn high_contrast_palette(sys: SysColors) -> Palette`

- [ ] **Step 1: Write the failing contrast tests**

In `shell/theme.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn surfaces(p: &Palette) -> [(&'static str, Color32); 5] {
        [
            ("window", p.window),
            ("sidebar", p.sidebar),
            ("content", p.content),
            ("surface", p.surface),
            ("hover", p.surface_hover),
        ]
    }

    #[test]
    fn text_roles_clear_aa_on_every_surface_in_both_themes() {
        for theme in [Theme::Dark, Theme::Light] {
            let p = palette(theme);
            for (name, bg) in surfaces(&p) {
                for (role, fg) in [("text", p.text), ("muted", p.text_muted), ("danger", p.danger)] {
                    let r = contrast(fg, bg);
                    assert!(r >= 4.5, "{theme:?} {role} on {name}: {r:.2}");
                }
            }
        }
    }

    #[test]
    fn accent_and_controls_clear_their_pairs() {
        for theme in [Theme::Dark, Theme::Light] {
            let p = palette(theme);
            assert!(contrast(p.accent_ink, p.accent) >= 4.5);
            assert!(contrast(p.control_ink, p.control) >= 4.5);
            for (name, bg) in surfaces(&p) {
                assert!(contrast(p.text, p.accent_soft) >= 4.5, "{theme:?} selected text on {name}");
                assert!(contrast(p.text_muted, p.accent_soft) >= 4.5, "{theme:?} selected muted on {name}");
                assert!(contrast(p.focus, bg) >= 3.0, "{theme:?} focus ring on {name}");
            }
        }
    }

    #[test]
    fn approved_token_values_are_locked() {
        let d = palette(Theme::Dark);
        assert_eq!(d.text_muted, Color32::from_rgb(0x98, 0x99, 0xA2));
        let l = palette(Theme::Light);
        assert_eq!(l.text_muted, Color32::from_rgb(0x66, 0x67, 0x6F));
        assert_eq!(l.accent, Color32::from_rgb(0x0C, 0x75, 0x69));
    }
}
```

- [ ] **Step 2: Run the tests and watch them fail**

Run: `cargo test -p mdm-app shell::theme`
Expected: FAIL — module and functions missing.

- [ ] **Step 3: Implement `theme.rs`**

Create `shell/mod.rs` with just the module list and `#![allow(dead_code)] // temporary until Task 8 wires the shell; removed in Task 17` at the top (same pattern for modules added in Tasks 2-7).

Port the palette from `crates/spike/src/theme.rs`, rename the mode-enum to `ThemeMode`/`Theme`, and take the dark/light values from spec section 9.1 (dark `text_muted #9899A2`, light `text_muted #66676F`, light `accent`/`focus #0C7569`). `accent_soft` in dark is `Color32::from_rgba_unmultiplied(62, 199, 176, 31)`; in light it is `#E2F3F0`. Add `high_contrast_palette`: map window/text to system colors, accent/focus/highlight to the system highlight, accent_ink to highlight text, and derive hover as `highlight` with alpha; keep every field populated.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p mdm-app shell::theme`
Expected: PASS (3 tests).

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell crates/app/src/main.rs
git commit -m "Add v2 shell color tokens with AA contrast gates"
```

---

### Task 2: Geist Mono typography and text roles

**Files:**
- Create: `crates/app/src/shell/fonts.rs`
- Move: `crates/spike/assets/fonts/GeistMono-{Regular,Medium,SemiBold,Bold}.ttf` and `OFL.txt` to `crates/app/assets/fonts/`
- Create: `docs/licenses/GEIST-MONO-OFL.txt` (copy of `OFL.txt`)

**Interfaces:**
- Produces:
  - `pub enum Weight { Regular, Medium, SemiBold, Bold }`
  - `pub enum TextRole { EmptyTitle, DialogTitle, PageTitle, Brand, Action, Body, BodyStrong, Meta, Micro, Metric }`
  - `pub fn font(role: TextRole, scale: f32) -> FontId`
  - `pub fn weight_of(role: TextRole) -> u16` (400/500/600/700)
  - `pub fn line_height(role: TextRole, scale: f32) -> f32`
  - `pub fn tracking(role: TextRole) -> f32` (em; `PageTitle` = `-0.02`, `Micro` = `0.08`, others `0.0`)
  - `pub fn install(ctx: &egui::Context)`

- [ ] **Step 1: Write the failing type-scale test**

```rust
#[test]
fn type_scale_matches_the_spec_table() {
    let rows = [
        (TextRole::EmptyTitle, 20.0, 26.0, 600),
        (TextRole::DialogTitle, 16.0, 22.0, 600),
        (TextRole::PageTitle, 26.0, 29.0, 600),
        (TextRole::Brand, 13.0, 16.0, 700),
        (TextRole::Action, 12.0, 16.0, 600),
        (TextRole::Body, 12.0, 16.0, 400),
        (TextRole::BodyStrong, 11.0, 16.0, 500),
        (TextRole::Meta, 10.5, 14.0, 400),
        (TextRole::Micro, 10.0, 13.0, 500),
        (TextRole::Metric, 11.5, 14.0, 600),
    ];
    for (role, size, line, weight) in rows {
        assert_eq!(font(role, 1.0).size, size, "{role:?}");
        assert_eq!(line_height(role, 1.0), line, "{role:?}");
        assert_eq!(weight_of(role), weight, "{role:?}");
        assert!(size >= 10.0, "minimum rendered size at 100% DPI");
    }
    assert_eq!(font(TextRole::Body, 1.5).size, 18.0);
    assert_eq!(tracking(TextRole::PageTitle), -0.02);
    assert_eq!(tracking(TextRole::Micro), 0.08);
}
```

- [ ] **Step 2: Run it and watch it fail**

Run: `cargo test -p mdm-app shell::fonts`
Expected: FAIL — module missing.

- [ ] **Step 3: Port `crates/spike/src/fonts.rs` and add the role table**

Seed from the spike file, replacing `font(size, weight)` with `font(role, scale)` / `line_height(role, scale)` / `tracking(role)` / `weight_of(role)`. Fallback chain after Geist Mono: Cascadia Mono, Consolas, monospace, then egui defaults so missing glyphs never turn to tofu. Move the font files with `git mv` so history follows, and copy `OFL.txt` into `docs/licenses/GEIST-MONO-OFL.txt`. Remove `crates/spike/assets` references from the spike Cargo only if the spike no longer builds; the spike crate is deleted in Task 19, so keep a copy in the spike until then (`Copy-Item` before `git mv` instead of moving).

- [ ] **Step 4: Run the tests and check**

Run: `cargo test -p mdm-app shell::fonts`
Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/assets crates/app/src/shell docs/licenses
git commit -m "Bundle Geist Mono and define the v2 text roles"
```

---

### Task 3: Layout thresholds, drawer columns and motion constants

**Files:**
- Create: `crates/app/src/shell/layout.rs`

**Interfaces:**
- Produces:
  - `pub const SIDEBAR_W: f32 = 178.0;`
  - `pub const ETA_MIN: f32 = 800.0; pub const SPEED_MIN: f32 = 660.0; pub const SIZE_MIN: f32 = 580.0;`
  - `pub const WIDE_DRAWER_MIN: f32 = 1100.0;`
  - `pub struct Columns { pub eta: bool, pub speed: bool, pub size: bool }`
  - `pub fn list_columns(content_width: f32) -> Columns` (thresholds are on content width = window - 178)
  - `pub enum DrawerCols { Wide, Narrow }`
  - `pub fn drawer_columns(window_width: f32) -> DrawerCols`
  - `pub struct Motion { pub press_ms: f32, pub hover_ms: f32, pub drawer_ms: f32 }`
  - `pub fn motion(reduced: bool) -> Motion` (90 / 120 / 180 ms; all zero when reduced)
  - `pub fn ease_standard(t: f32) -> f32` (cubic-bezier 0.2, 0, 0, 1)

- [ ] **Step 1: Write the failing threshold tests**

```rust
#[test]
fn columns_hide_in_order_eta_speed_size() {
    assert_eq!(list_columns(900.0), Columns { eta: true, speed: true, size: true });
    assert_eq!(list_columns(800.0), Columns { eta: true, speed: true, size: true });
    assert_eq!(list_columns(799.9), Columns { eta: false, speed: true, size: true });
    assert_eq!(list_columns(660.0), Columns { eta: false, speed: true, size: true });
    assert_eq!(list_columns(659.9), Columns { eta: false, speed: false, size: true });
    assert_eq!(list_columns(580.0), Columns { eta: false, speed: false, size: true });
    assert_eq!(list_columns(579.9), Columns { eta: false, speed: false, size: false });
}

#[test]
fn window_1100_is_the_wide_drawer_boundary() {
    assert!(matches!(drawer_columns(1100.0), DrawerCols::Wide));
    assert!(matches!(drawer_columns(1440.0), DrawerCols::Wide));
    assert!(matches!(drawer_columns(1099.0), DrawerCols::Narrow));
    assert!(matches!(drawer_columns(900.0), DrawerCols::Narrow));
}

#[test]
fn reduced_motion_zeroes_every_transition() {
    let m = motion(false);
    assert_eq!((m.press_ms, m.hover_ms, m.drawer_ms), (90.0, 120.0, 180.0));
    let r = motion(true);
    assert_eq!((r.press_ms, r.hover_ms, r.drawer_ms), (0.0, 0.0, 0.0));
    assert_eq!(ease_standard(0.0), 0.0);
    assert_eq!(ease_standard(1.0), 1.0);
    assert!(ease_standard(0.5) > 0.85);
}
```

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mdm-app shell::layout`
Expected: FAIL.

- [ ] **Step 3: Port `crates/spike/src/layout.rs`**

Keep the spike's threshold logic and tests; rename to the interfaces above. The spec thresholds are on content width (window minus 178): `cols(eta) = content >= 800 - 0` etc., matching the spike tests `list_columns(800.0) == all true` because the spike fed content width. `list_columns` takes content width; callers pass `window_width - SIDEBAR_W`.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p mdm-app shell::layout`
Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell/layout.rs
git commit -m "Add shell layout thresholds and motion constants"
```

---

### Task 4: Paint primitives and Fluent icons

**Files:**
- Create: `crates/app/src/shell/paint.rs`, `crates/app/src/shell/icons.rs`
- Create: `docs/licenses/FLUENT-ICONS-MIT.txt`

**Interfaces:**
- Produces (in `shell/paint.rs`):
  - `pub fn pill(ui: &mut Ui, rect: Rect, label: &str, kind: PillKind, palette: &Palette, state: &mut Interaction, id: Id) -> Response` where `PillKind { Primary, Secondary, Ghost, Danger }`, `Interaction { hover_t: f32, press_t: f32 }`
  - `pub fn letter_chip(painter: &Painter, rect: Rect, label: &str, kind: ChipKind, palette: &Palette)` where `ChipKind { Iso, Zip, Exe, Tar, Other }`; 24 px chip, 9.5 px caps, type ink on 16% tint
  - `pub fn progress_bar(painter: &Painter, rect: Rect, fraction: f32, color: Color32, empty: Color32)`
  - `pub fn focus_ring(painter: &Painter, rect: Rect, color: Color32)` (2 px ring, 1 px offset)
  - `pub fn hairline(painter: &Painter, rect: Rect, color: Color32)`
  - `pub fn hit_rect(visual: Rect) -> Rect` (expands to at least 32x32 around the visual center)
  - `pub fn chip_colors(kind: ChipKind, theme: Theme) -> (Color32, Color32)` (ink, background)
- Produces (in `shell/icons.rs`):
  - `pub enum Icon { Download, Queue, Clock, History, Settings, Search, Plus, Pause, Play, Folder, External, Copy, Trash, Info, Close, ChevronDown, Grip, Error, Check }`
  - `pub fn paint_icon(painter: &Painter, icon: Icon, rect: Rect, color: Color32)` — 16 px nav, 14 px inline, 1.5 px stroke

- [ ] **Step 1: Write the failing primitive tests**

```rust
#[test]
fn letter_chip_inks_clear_aa_on_their_tints() {
    for theme in [Theme::Dark, Theme::Light] {
        for kind in [ChipKind::Iso, ChipKind::Zip, ChipKind::Exe, ChipKind::Tar, ChipKind::Other] {
            let (ink, bg) = chip_colors(kind, theme);
            let r = contrast(ink, bg);
            assert!(r >= 4.5, "{theme:?} {kind:?}: {r:.2}");
        }
    }
    assert_eq!(chip_colors(ChipKind::Iso, Theme::Light).0, Color32::from_rgb(0x7F, 0x52, 0x00));
    assert_eq!(chip_colors(ChipKind::Zip, Theme::Light).0, Color32::from_rgb(0x0A, 0x6B, 0x60));
    assert_eq!(chip_colors(ChipKind::Exe, Theme::Light).0, Color32::from_rgb(0x0C, 0x6E, 0x49));
}

#[test]
fn hit_targets_are_never_smaller_than_32() {
    let r = hit_rect(Rect::from_min_size(pos2(10.0, 10.0), vec2(24.0, 24.0)));
    assert!(r.width() >= 32.0 && r.height() >= 32.0);
    assert_eq!(r.center(), pos2(22.0, 22.0));
}
```

Add a test that every `Icon` variant paints without panicking into a `Painter` backed by `egui::Context::default()` (pattern in `dialogs.rs` tests).

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mdm-app shell::paint shell::icons`
Expected: FAIL.

- [ ] **Step 3: Port `crates/spike/src/paint.rs` and draw the icon set**

Seed from the spike paint helpers, adapting colors to the `Palette` parameter and adding `focus_ring`, `hit_rect`, `chip_colors`. In `icons.rs`, use the Fluent System Icons 16 px geometric paths (MIT) as `egui::Shape::line`/`circle` strokes with 1.5 px width; never mix families and never use emoji. Add `docs/licenses/FLUENT-ICONS-MIT.txt` with the MIT text and source URL.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p mdm-app shell::paint shell::icons`
Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell/paint.rs crates/app/src/shell/icons.rs docs/licenses
git commit -m "Add shell paint primitives and Fluent icon set"
```

---

### Task 5: Shell state, selection, escape chain and shortcuts

**Files:**
- Create: `crates/app/src/shell/state.rs`

**Interfaces:**
- Produces:
  - `pub enum Nav { Downloads, Queues, Scheduled, History, Settings }` (`SettingsSection` separately)
  - `pub enum Filter { All, Active, Queued, Done }`
  - `pub enum SortKey { Default, Name, Size, Progress, Speed, Eta, Added }`; `pub enum SortDir { Asc, Desc }`
  - `pub enum Modal { AddUrl, Properties(u64), Remove { ids: Vec<u64>, delete_file: bool } }` (held as `Option<Modal>`)
  - `pub enum Overlay { None, ContextMenu { at: Pos2, target: u64 }, Limiter { at: Pos2 } }`
  - `pub struct Selection { anchor: Option<u64>, ids: BTreeSet<u64> }` with `set(id)`, `toggle(id)`, `range_to(id, visible: &[u64])`, `clear()`, `contains(id)`, `ids(&self) -> Vec<u64>` (derive `Default`)
  - `pub struct Shell { pub nav, pub filter, pub search_open, pub search: String, pub sort_key, pub sort_dir, pub selection, pub sort_pinned: bool, pub overlay, pub modal: Option<Modal>, pub inline_error: Option<InlineError>, pub hover_move: f32, pub drawer_move: f32, pub toast: Option<String> }` (derive `Default`)
  - `pub struct InlineError { pub id: u64, pub message: String, pub redownload: bool }`
  - `pub enum Intent { OpenFile, ShowInExplorer, OpenFolder, Pause, Resume, Retry, TogglePause, CopyUrl, Remove, ShiftRemove, Redownload, Properties, AddUrl, OpenSearch, CloseSearch, Settings, Go(Nav), Next, Prev, ClearSelection, ContextMenu, Escape, Confirm }`
  - `pub fn shortcut(key: &egui::Key, mods: egui::Modifiers, typing: bool, nav: Nav) -> Option<Intent>` (the caller passes whether a text field has focus as `typing`; `nav` restricts view-specific keys)
  - `impl Shell { pub fn on_escape(&mut self, visible: &[u64]) -> Escape; pub fn filter_rows(&self, rows: &[RowView], query: &str) -> Vec<u64>; pub fn default_order(rows: &[RowView]) -> Vec<u64>; pub fn sorted(&self, rows: &[RowView]) -> Vec<u64>; }`
  - `pub enum Escape { ClosedSearch, ClearedSelection, ClosedOverlay, ClosedModal, LeftSettings, None }` — order: search open → selection non-empty → overlay → modal → leave Settings → `None`

- [ ] **Step 1: Write the failing state tests**

```rust
#[test]
fn ctrl_and_shift_selection_follow_explorer_rules() {
    let visible = [10, 11, 12, 13, 14];
    let mut s = Selection::default();
    s.set(11);
    assert_eq!(s.ids(), vec![11]);
    s.range_to(14, &visible);
    assert_eq!(s.ids(), vec![11, 12, 13, 14]);
    s.toggle(12);
    assert_eq!(s.ids(), vec![11, 13, 14]);
    s.range_to(10, &visible);
    assert_eq!(s.ids(), vec![10, 11, 12, 13, 14]);
    s.clear();
    assert!(s.ids().is_empty());
}

#[test]
fn escape_closes_in_documented_order() {
    let mut s = Shell::default();
    s.search_open = true;
    s.selection.set(1);
    assert_eq!(s.on_escape(&[]), Escape::ClosedSearch);
    assert_eq!(s.on_escape(&[]), Escape::ClearedSelection);
    s.selection.set(1);
    s.overlay = Overlay::ContextMenu { at: Pos2::ZERO, target: 1 };
    assert_eq!(s.on_escape(&[]), Escape::ClearedSelection);
    assert_eq!(s.on_escape(&[]), Escape::ClosedOverlay);
    s.selection.set(1);
    s.modal = Some(Modal::AddUrl);
    assert_eq!(s.on_escape(&[]), Escape::ClearedSelection);
    assert_eq!(s.on_escape(&[]), Escape::ClosedModal);
    assert!(s.modal.is_none());
    s.nav = Nav::Settings;
    assert_eq!(s.on_escape(&[]), Escape::LeftSettings);
    assert_eq!(s.nav, Nav::Downloads);
}

#[test]
fn shortcuts_map_to_intents_and_ignore_typing() {
    use egui::{Key, Modifiers};
    let n = Nav::Downloads;
    assert_eq!(shortcut(&Key::Enter, Modifiers::NONE, false, n), Some(Intent::OpenFile));
    assert_eq!(shortcut(&Key::Enter, Modifiers::CTRL, false, n), Some(Intent::ShowInExplorer));
    assert_eq!(shortcut(&Key::Space, Modifiers::NONE, false, n), Some(Intent::TogglePause));
    assert_eq!(shortcut(&Key::Delete, Modifiers::NONE, false, n), Some(Intent::Remove));
    assert_eq!(shortcut(&Key::Delete, Modifiers::SHIFT, false, n), Some(Intent::ShiftRemove));
    assert_eq!(shortcut(&Key::F10, Modifiers::SHIFT, false, n), Some(Intent::ContextMenu));
    assert_eq!(shortcut(&Key::N, Modifiers::CTRL, false, n), Some(Intent::AddUrl));
    assert_eq!(shortcut(&Key::F, Modifiers::CTRL, false, n), Some(Intent::OpenSearch));
    assert_eq!(shortcut(&Key::Comma, Modifiers::CTRL, false, n), Some(Intent::Settings));
    assert_eq!(shortcut(&Key::Num1, Modifiers::CTRL, false, n), Some(Intent::Go(Nav::Downloads)));
    assert_eq!(shortcut(&Key::Num4, Modifiers::CTRL, false, n), Some(Intent::Go(Nav::History)));
    assert_eq!(shortcut(&Key::Enter, Modifiers::NONE, true, n), None, "typing guard");
    assert_eq!(shortcut(&Key::A, Modifiers::NONE, false, n), None);
}
```

Also test default order: running, queued, paused, done, then added ascending; failed rows stay in `All`; `Done` filter matches only Complete; `limit_columns` behavior stays in layout.

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mdm-app shell::state`
Expected: FAIL.

- [ ] **Step 3: Implement `state.rs`**

Port the selection/index logic from `crates/spike/src/app.rs` and extend it to the set-based `Selection`. Keep `sort_key`/`sort_dir` persisted by the Host (`ShellPrefs`), not inside `Shell`. The escape order is exactly: search open → selection non-empty → overlay → modal → leave Settings view → `None`. `default_order` ranks `Running (0), Queued (1), Paused/Stopped (2), Done (3), Failed (4)` — failed items appear at the end of `All` with danger status and also in History. `filter_rows` applies the active `Filter`, then a case-insensitive substring match on file name, host or URL.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p mdm-app shell::state`
Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell/state.rs
git commit -m "Add shell state machine for selection, escape order and shortcuts"
```

---

### Task 6: Download actions: open file, show in Explorer, open folder, resume, retry

**Files:**
- Create: `crates/app/src/shell/actions.rs`

**Interfaces:**
- Produces:
  - `pub enum RowStatus { Running, Paused, Queued, Done, Failed }`
  - `pub enum Action { OpenFile, ShowInExplorer, OpenFolder, Pause, Resume, Retry, CopyUrl, Remove { delete_file: bool }, Redownload, Properties }`
  - `pub fn state_action(status: RowStatus) -> Option<Action>` — Running→Pause, Paused→Resume, Done→OpenFile, Failed→Retry, Queued→None
  - `pub fn row_actions(status: RowStatus) -> Vec<Action>` — the context-menu list in spec order: Open file, Show in Explorer, Open folder, then Pause/Resume or Retry, Copy URL, Remove, Properties (done rows keep Pause/Retry out; running/paused rows keep open actions out; failed rows offer Retry, Copy URL, Remove, Properties, Open folder)
  - `pub enum OpenError { Missing, Launch(String) }`
  - `pub fn open_file_with(path: &Path, launch: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), OpenError>`
  - `pub fn reveal_arg(path: &Path) -> String` → `/select,"<path>"`
  - `pub fn folder_arg(path: &Path) -> String` → `"<folder>"`
  - `pub fn show_in_explorer_with(path: &Path, spawn: impl FnOnce(&str) -> Result<(), String>, open_folder: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), OpenError>`
  - `pub fn open_folder_with(path: &Path, open_folder: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), OpenError>`
  - `pub fn open_file(path: &Path) -> Result<(), OpenError>` (uses `open::that_detached`)
  - `pub fn show_in_explorer(path: &Path) -> Result<(), OpenError>` (spawns `explorer` with `raw_arg(reveal_arg(path))`)
  - `pub fn open_folder(path: &Path) -> Result<(), OpenError>` (uses `open::that_detached(folder)`)

- [ ] **Step 1: Write the failing action tests**

```rust
#[test]
fn state_action_matches_every_row_state() {
    assert!(matches!(state_action(RowStatus::Running), Some(Action::Pause)));
    assert!(matches!(state_action(RowStatus::Paused), Some(Action::Resume)));
    assert!(matches!(state_action(RowStatus::Done), Some(Action::OpenFile)));
    assert!(matches!(state_action(RowStatus::Failed), Some(Action::Retry)));
    assert!(state_action(RowStatus::Queued).is_none());
}

#[test]
fn open_file_reports_a_missing_file_without_launching() {
    let gone = std::path::Path::new("Z:/dwndo-no-such-dir/gone.zip");
    let mut launched = false;
    let r = open_file_with(gone, |_| { launched = true; Ok(()) });
    assert!(matches!(r, Err(OpenError::Missing)));
    assert!(!launched);
}

#[test]
fn open_file_launches_an_existing_file_and_reports_launch_failure() {
    let f = tempfile::NamedTempFile::new().unwrap();
    let r = open_file_with(f.path(), |p| { assert_eq!(p, f.path()); Ok(()) });
    assert!(r.is_ok());
    let r = open_file_with(f.path(), |_| Err("no association".into()));
    assert!(matches!(r, Err(OpenError::Launch(ref m)) if m == "no association"));
}

#[test]
fn reveal_quotes_the_path_after_the_comma() {
    let p = std::path::Path::new(r"C:\Users\A B\file name.zip");
    assert_eq!(reveal_arg(p), r#"/select,"C:\Users\A B\file name.zip""#);
    assert_eq!(folder_arg(p), r#""C:\Users\A B""#);
    let f = tempfile::NamedTempFile::new().unwrap();
    let mut spawned = None;
    let r = show_in_explorer_with(f.path(), |arg| { spawned = Some(arg.to_owned()); Ok(()) }, |_| Ok(()));
    assert!(r.is_ok());
    assert!(spawned.unwrap().starts_with("/select,\""));
}

#[test]
fn show_in_explorer_falls_back_to_the_folder_when_the_file_is_gone() {
    let dir = tempfile::tempdir().unwrap();
    let gone = dir.path().join("gone.zip");
    let mut opened = None;
    let r = show_in_explorer_with(&gone, |_| panic!("must not select a missing file"), |p| { opened = Some(p.to_path_buf()); Ok(()) });
    assert!(r.is_ok());
    assert_eq!(opened.as_deref(), Some(dir.path()));
    let missing_dir = dir.path().join("nope").join("gone.zip");
    let r = show_in_explorer_with(&missing_dir, |_| unreachable!(), |_| unreachable!());
    assert!(matches!(r, Err(OpenError::Missing)));
}

#[test]
fn done_and_failed_menus_offer_the_right_actions() {
    let done = row_actions(RowStatus::Done);
    assert!(matches!(done.first(), Some(Action::OpenFile)));
    assert!(done.iter().any(|a| matches!(a, Action::ShowInExplorer)));
    assert!(done.iter().any(|a| matches!(a, Action::OpenFolder)));
    assert!(!done.iter().any(|a| matches!(a, Action::Pause | Action::Retry)));
    let failed = row_actions(RowStatus::Failed);
    assert!(failed.iter().any(|a| matches!(a, Action::Retry)));
    assert!(!failed.iter().any(|a| matches!(a, Action::OpenFile)));
}
```

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mdm-app shell::actions`
Expected: FAIL.

- [ ] **Step 3: Implement `actions.rs`**

Port the path behavior from `crates/app/src/dialogs.rs` (`open_file`, `show_in_folder`): `explorer` must receive `/select,"<path>"` as a raw arg (Rust's normal quoting breaks paths with spaces). `ShowInExplorer` on a missing file opens its existing parent folder; when the folder is gone too, return `OpenError::Missing`. `open_folder` opens the parent folder without selecting; if the file is missing but the folder exists, open the folder; if neither exists, `OpenError::Missing`. Include `#[cfg(windows)]` and `#[cfg(unix)]` branches, with the pure arg builders shared for tests.

Action semantics in the app (wired in Tasks 9-10): `Pause` → `App::stop(id)`; `Resume` → `App::start(id, false)` for `Status::Stopped` (continues from the saved state file); `Retry` → `App::start(id, false)` for `Status::Error`; `OpenFile`/`ShowInExplorer`/`OpenFolder` only on `Status::Complete`; `Redownload` → existing redownload flow; `CopyUrl` → clipboard copy of `item.url`.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p mdm-app shell::actions`
Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell/actions.rs
git commit -m "Add shell actions for open file, show in Explorer, open folder and resume"
```

---

### Task 7: Window chrome: title bar, corners, reduced motion and solid default

**Files:**
- Create: `crates/app/src/shell/win.rs`
- Create: `crates/app/src/shell/chrome.rs` (title-bar part)

**Interfaces:**
- Produces (in `shell/win.rs`):
  - `pub fn hwnd(cc: &eframe::CreationContext<'_>) -> Option<isize>`
  - `pub const TITLEBAR_H: f32 = 32.0; pub const CAPTION_W: f32 = 44.0;`
  - `pub struct CaptionLayout { pub minimize: Rect, pub maximize: Rect, pub close: Rect }`
  - `pub fn caption_layout(window: Rect) -> CaptionLayout`
  - `pub struct Visible { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }`
  - `pub fn clamp_to_monitor(saved: [i32; 4], monitors: &[Visible]) -> Option<[i32; 4]>`
  - `pub enum CornerStyle { Square, Round18 }`
  - `pub fn corner_style(win11_build: Option<u32>, maximized: bool) -> CornerStyle` (round only when build >= 22000 and not maximized)
  - `pub fn set_round_region(hwnd: Option<isize>, style: CornerStyle)`
  - `pub fn animations_enabled() -> bool` (queries `SPI_GETCLIENTAREAANIMATION`; returns true on non-Windows)
  - `pub fn system_dark() -> bool`
  - `pub fn apply_backdrop(hwnd: Option<isize>, dark: bool) -> bool` (experiment only; false without the env flag)
  - `pub fn glass_experiment() -> bool` (`DWNDO_EXPERIMENT_GLASS=1`)
  - `pub enum CaptionKind { Minimize, Maximize, Restore, Close }`
  - `pub fn paint_caption_button(painter, rect, kind: CaptionKind, hovered: bool, pressed: bool, palette: &Palette)` (close hover `#C42B1C`, glyph states)
  - `pub fn titlebar_drag(ui: &Ui, rect: Rect, hwnd: Option<isize>)` (drag moves the OS window, double-click toggles maximize, right-click opens the system menu; comment the best-effort Snap Layouts hatch requirement)
  - `pub struct WinCtx { pub hwnd: Option<isize>, pub caption_hover: Option<CaptionKind>, pub caption_pressed: Option<CaptionKind>, pub region: Option<CornerStyle>, pub anim_ok: bool, pub maximized: bool }` (derive `Default`; `win_ctx` passed through `ShellCtx` from Task 8)
- Produces (in `shell/chrome.rs`):
  - `pub fn title_bar(ui: &mut Ui, palette: &Palette, host: &mut dyn Host, win_ctx: &mut WinCtx)` — 32 px, brand mark + `DWNDO` at the Brand role, caption buttons right, close hover `#C42B1C`

- [ ] **Step 1: Write the failing geometry tests**

```rust
#[test]
fn caption_buttons_are_44x32_from_the_right_edge() {
    let w = Rect::from_min_size(pos2(0.0, 0.0), vec2(1100.0, 700.0));
    let c = caption_layout(w);
    assert_eq!(c.close, Rect::from_min_size(pos2(1056.0, 0.0), vec2(44.0, 32.0)));
    assert_eq!(c.maximize, Rect::from_min_size(pos2(1012.0, 0.0), vec2(44.0, 32.0)));
    assert_eq!(c.minimize, Rect::from_min_size(pos2(968.0, 0.0), vec2(44.0, 32.0)));
}

#[test]
fn corners_round_only_on_win11_22000_and_never_maximized() {
    assert!(matches!(corner_style(Some(22631), false), CornerStyle::Round18));
    assert!(matches!(corner_style(Some(22000), false), CornerStyle::Round18));
    assert!(matches!(corner_style(Some(21996), false), CornerStyle::Square));
    assert!(matches!(corner_style(Some(22631), true), CornerStyle::Square));
    assert!(matches!(corner_style(None, false), CornerStyle::Square));
}

#[test]
fn offscreen_window_is_clamped_onto_a_monitor() {
    let monitors = [Visible { x: 0, y: 0, w: 1920, h: 1080 }];
    let saved = [-5000, 100, 1100, 700];
    let out = clamp_to_monitor(saved, &monitors).unwrap();
    assert!(out[0] >= 0 && out[0] + out[2] <= 1920);
    assert!(out[1] >= 0 && out[1] + out[3] <= 1080);
    assert!(clamp_to_monitor([0, 0, 1100, 700], &monitors).is_some());
}
```

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mdm-app shell::win`
Expected: FAIL.

- [ ] **Step 3: Port `crates/spike/src/win.rs` and title-bar code from `crates/spike/src/chrome.rs`**

Carry over the verified pieces from the prototype: `hwnd`, `apply_backdrop` (rename env to `DWNDO_EXPERIMENT_GLASS`), `set_round_region` (18 px diameter, `SetWindowRgn`), `set_dark`, `system_dark`, `animations_enabled`, corner + caption geometry. Default remains solid fills; `apply_backdrop` returns `false` unless the experiment flag is set. Title bar: 32 px, mark 18 px + wordmark, caption buttons 44x32 with the close hover `#C42B1C`, drag/double-click/right-click system menu. Record the Snap Layouts finding from the prototype report in a module comment and keep the best-effort hatch path; do not block on it.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p mdm-app shell::win`
Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell/win.rs crates/app/src/shell/chrome.rs
git commit -m "Add v2 window chrome, corner region and reduced-motion query"
```

---

### Task 8: Host bridge, view models and shell scaffold behind the dev switch

**Files:**
- Create: `crates/app/src/shell/view.rs`
- Modify: `crates/app/src/shell/mod.rs`, `crates/app/src/app.rs`, `crates/app/src/main.rs`, `crates/app/src/settings.rs`
- Test: inline tests in `shell/view.rs`

**Interfaces:**
- Produces (in `shell/view.rs`):
  - `pub struct RowView { pub id: u64, pub name: String, pub host: String, pub kind: ChipKind, pub status: RowStatus, pub size: Option<u64>, pub downloaded: u64, pub fraction: Option<f32>, pub speed_bps: Option<f64>, pub eta_s: Option<f64>, pub connections: Option<(usize, usize)>, pub error: Option<String>, pub added: Option<i64>, pub resumable: Option<bool>, pub url: String }`
  - `pub struct SegmentRow { pub start: u64, pub cursor: u64, pub end: u64 }`; `impl SegmentRow { pub fn fraction(&self) -> f32; pub fn len(&self) -> u64 }`
  - `pub struct ConnRow { pub id: u32, pub range: String, pub speed_bps: Option<f64>, pub status: ConnState }` where `pub enum ConnState { Connecting, Receiving, Retrying, Finished, Failed, Retired }`
  - `pub enum SelectedDetail { Single(DetailView), Many { count: usize, size: u64, downloaded: u64, rate: f64, fraction: Option<f32> } }`
  - `pub struct DetailView { pub id: u64, pub name: String, pub status: RowStatus, pub status_line: String, pub url: String, pub dest: PathBuf, pub size: Option<u64>, pub downloaded: u64, pub rate: Option<f64>, pub eta_s: Option<f64>, pub resumable: Option<bool>, pub segments: Vec<SegmentRow>, pub connections: Vec<ConnRow>, pub started: Option<String>, pub error: Option<String>, pub checksum_ok: Option<bool>, pub queue_pos: Option<(usize, usize)>, pub queue_start: Option<String>, pub host: String, pub kind: ChipKind }`
  - `pub struct Counts { pub active: usize, pub queued: usize, pub paused: usize, pub done: usize, pub failed: usize, pub total_speed_bps: f64, pub queue_count: usize }`
  - `pub struct ShellPrefs { pub theme: ThemeMode, pub reduce_motion: Option<bool>, pub dark_os: bool, pub high_contrast: Option<SysColors>, pub interface_scale: f32 }`
  - `pub fn chip_kind(name: &str) -> ChipKind` (iso/img→Iso, zip/7z/rar→Zip, exe/msi→Exe, tar/gz/xz→Tar, else Other)
  - `pub fn fmt_bytes(u64) -> String`, `pub fn fmt_speed(f64) -> String`, `pub fn fmt_eta(f64) -> String`, `pub fn fmt_percent(f32) -> String` (reuse `model::` formatters where suitable)
- Produces (in `shell/mod.rs`):
  - `pub trait Host { fn shell_prefs(&self) -> ShellPrefs; fn set_theme_mode(&mut self, mode: ThemeMode); fn set_reduce_motion(&mut self, on: Option<bool>); fn counts(&self) -> Counts; fn rows(&self) -> Vec<RowView>; fn selected_detail(&mut self, ids: &[u64]) -> Option<SelectedDetail>; fn speed_series(&self) -> Vec<f32>; fn perform(&mut self, action: Action, ids: &[u64], ctx: &egui::Context); }`
  - `pub struct ShellCtx { pub shell: Shell, pub win: WinCtx }`
  - `pub fn show(ui: &mut egui::Ui, host: &mut dyn Host, ctx: &mut ShellCtx)` — installs fonts/theme, paints the frame, routes areas. In this task it paints the title bar, sidebar, status bar and a downloads placeholder body; later tasks fill the body and views.
  - Later tasks extend `Host` with the methods named in their own Interfaces sections (`limiter`/`set_limiter` in Task 12, queue edits in Task 13, history in Task 15, settings fields in Task 16); each extension is implemented in `impl Host for App` in the same task.
- `crates/app/src/settings.rs`: add `#[serde(default)] pub theme: Option<ThemeMode>` (serde names `system`/`light`/`dark` lowercase) and `#[serde(default)] pub reduce_motion: Option<bool>`. Keep old fields so legacy UI still reads them.
- `crates/app/src/main.rs`: read `DWNDO_DEV_SHELL=1` and pass `shell_enabled` through `App::new`.

- [ ] **Step 1: Write the failing projection tests**

```rust
#[test]
fn chip_kind_covers_the_letter_chips_and_defaults_to_other() {
    assert_eq!(chip_kind("ubuntu.iso"), ChipKind::Iso);
    assert_eq!(chip_kind("photos.ZIP"), ChipKind::Zip);
    assert_eq!(chip_kind("setup.exe"), ChipKind::Exe);
    assert_eq!(chip_kind("src.tar.gz"), ChipKind::Tar);
    assert_eq!(chip_kind("notes.pdf"), ChipKind::Other);
}
```

Also add an `App`-level test (inside `app.rs` tests, using existing helpers) that projects two items: a `Complete` file and a `Stopped` one with `resumable = Some(true)`, then asserts `RowView.status` is `Done` and `Paused`, `selected_detail` for both returns `Many` with summed size, and `rows()` for `Error` yields `Failed`. Construct `Item` with the existing test builders or `serde_json::from_value` if none exist.

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mdm-app chip_kind_covers_the_letter_chips_and_defaults_to_other`
Expected: FAIL.

- [ ] **Step 3: Implement projection and `impl Host for App`**

Map app statuses: `Status::Downloading → RowStatus::Running`, `Status::Stopped → RowStatus::Paused`, `Status::Queued → Queued`, `Status::Complete → Done`, `Status::Error → Failed`. Fill `downloaded`, `size`, live rate from `Item.live.rate`, live snapshot for segments/connections (port the field mapping from `crates/app/src/progress.rs` where `mdm_engine::Snapshot` is read), `error` from `Item.error`, `added` from `Item.added` (parse to unix seconds via chrono; `None` stays `None`). `ShellPrefs`: `theme.unwrap_or(if dark_mode_support { System } else { Light })`; effective dark = mode or system dark. `perform` routes: `Pause → self.stop(id)`, `Resume/Retry → self.start(id, false)`, `OpenFile → shell::actions::open_file`, `ShowInExplorer`, `OpenFolder`, `CopyUrl → main::copy_text`, `Remove`, `Redownload`, `Properties` sets the shell modal. On `OpenError::Missing` set `Shell.inline_error = Some(InlineError { id, message, redownload: true })`; on `OpenError::Launch(msg)` set the same with `redownload: false`; successful open clears it.

In `App::paint_frame`, when `shell_enabled` is true, call `shell::show(ui, self, &mut shell_ctx)` and return; otherwise run the legacy paint path. Repaint policy hook: when shell is enabled, only request repaint when `host.counts().active > 0` (10 Hz via `ctx.request_repaint_after(Duration::from_millis(100))`) or an animation is running; never request a plain repaint when idle. `DWNDO_DEV_SHELL=1` only selects the new path during development; Task 17 removes the switch and legacy path.

- [ ] **Step 4: Run tests and a smoke launch**

```powershell
cargo test -p mdm-app
$env:DWNDO_DEV_SHELL = "1"; target\debug\dwndo.exe
```

Expected: tests PASS; window opens with new title bar/sidebar/status bar and no panic. Close it.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell crates/app/src/app.rs crates/app/src/main.rs crates/app/src/settings.rs
git commit -m "Add shell Host bridge and staged shell scaffold"
```

---

### Task 9: Downloads view: header, search, chips, column header, rows

**Files:**
- Create: `crates/app/src/shell/downloads.rs`
- Modify: `crates/app/src/shell/mod.rs`, `crates/app/src/app.rs` (`impl Host` fills `rows`, wired via Task 8)

**Interfaces:**
- Produces:
  - `pub fn view(ui: &mut Ui, host: &mut dyn Host, ctx: &mut ShellCtx)` — paints header (44 px), filter chips, search field, column header (20 px) and the list
  - `pub fn header(ui: &mut Ui, host: &mut dyn Host, ctx: &mut ShellCtx, visible_rows: &[RowView])`
  - `pub fn row(ui: &mut Ui, row: &RowView, ctx: &mut ShellCtx, palette: &Palette, content_w: f32) -> Option<Action>` — returns the action clicked via hover button or row activation
  - `pub fn context_menu(ui: &mut Ui, target: &RowView, ctx: &mut ShellCtx) -> Option<Action>`
  - `pub fn empty_state(ui: &mut Ui, host: &mut dyn Host, ctx: &mut ShellCtx, searching: bool)`
- Layout rules: row 42 px, hairline separators, name cell = 24 px letter chip + 12 px semibold name + 10.5 px meta (host · connections) + 2 px progress bar; columns Name / Size / Progress / Speed / ETA sized with `list_columns(window_w - SIDEBAR_W)`; hidden in order ETA, Speed, Size; header micro caps 10 px with 0.08 em tracking; hover reveals one state action (`state_action`) and overflow at the right edge floating over the last visible column with zero layout shift.

- [ ] **Step 1: Write the failing behavior tests for filtering, sorting and row state**

Pure helpers (kept in `downloads.rs` or `state.rs` and tested there): `visible_rows(host_rows, filter, query, sort_key, sort_dir) -> Vec<RowView>`. Tests:

```rust
#[test]
fn filters_split_rows_by_status_and_keep_failed_in_all() {
    let rows = sample_rows(); // helper building one of each RowStatus
    assert_eq!(visible_rows(&rows, Filter::All, "", SortKey::Default, SortDir::Asc).len(), 5);
    assert_eq!(visible_rows(&rows, Filter::Active, "", SortKey::Default, SortDir::Asc).iter().map(|r| r.status).collect::<Vec<_>>(), vec![RowStatus::Running, RowStatus::Paused]);
    assert_eq!(visible_rows(&rows, Filter::Queued, "", SortKey::Default, SortDir::Asc).len(), 1);
    assert_eq!(visible_rows(&rows, Filter::Done, "", SortKey::Default, SortDir::Asc).len(), 1);
}

#[test]
fn search_matches_name_host_and_url() {
    let rows = sample_rows();
    assert_eq!(visible_rows(&rows, Filter::All, "archive", SortKey::Default, SortDir::Asc).len(), 1);
    assert_eq!(visible_rows(&rows, Filter::All, "cdn.example", SortKey::Default, SortDir::Asc).len(), 2);
    assert!(visible_rows(&rows, Filter::All, "zzz-none", SortKey::Default, SortDir::Asc).is_empty());
}

#[test]
fn sorting_by_size_and_speed_is_numeric_not_lexical() {
    let rows = sample_rows();
    let by_size = visible_rows(&rows, Filter::All, "", SortKey::Size, SortDir::Desc);
    assert!(by_size.first().unwrap().size.unwrap() > by_size.last().unwrap().size.unwrap_or(0));
}
```

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mdm-app visible_rows`
Expected: FAIL.

- [ ] **Step 3: Port the downloads view from `crates/spike/src/downloads.rs`**

Seed from the spike: header with `Downloads` title + subtitle `N active · X MB/s total`, circular search button and neutral `Add URL` pill; inline search expanding to 200 px with Esc clearing and closing; filter chips `All`, `Active`, `Queued`, `Done` with counts; column header; rows with letter chip, progress bar, columns, hover state action + overflow. Replace demo model access with `RowView` data. Click selects (opens drawer); Ctrl/Shift multi-select via `Shell.selection`; Enter/Space/Delete on selection via `Intent`. Row hover action invokes the `Action` from `state_action`; overflow opens `Overlay::ContextMenu` at the pointer. Search filters live by file name, host or URL. Empty states: no downloads at all → title `Nothing downloading`, line `Paste a link, drop a file, or add a URL.`, `Add URL` pill, `Ctrl+N` hint, link to install the extension; active search with no matches → `No downloads match` plus clear-search action.

- [ ] **Step 4: Run tests and visual smoke**

Run: `cargo test -p mdm-app` then launch with `DWNDO_DEV_SHELL=1` against a copy of a v0.1 data folder; verify rows, filters, search, hover and context menu render.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell crates/app/src/app.rs
git commit -m "Build the v2 downloads view on real host data"
```

---

### Task 10: Details drawer with live actions

**Files:**
- Create: `crates/app/src/shell/drawer.rs`
- Modify: `crates/app/src/shell/mod.rs`, `crates/app/src/shell/actions.rs` (add missing-file inline error text path), `crates/app/src/app.rs` (`selected_detail` projection)
- Test: inline `#[cfg(test)] mod tests` in `drawer.rs` for layout decisions

**Interfaces:**
- Produces:
  - `pub fn view(ui: &mut Ui, host: &mut dyn Host, ctx: &mut ShellCtx, detail: &SelectedDetail, palette: &Palette, window_w: f32) -> Option<Action>`
  - `pub fn column_split(window_w: f32) -> DrawerCols` (from `layout::drawer_columns`)
  - `pub fn actions_for(status: RowStatus) -> Vec<Action>` — Done: `OpenFile` primary, `ShowInExplorer` secondary, `OpenFolder` tertiary; Paused: `Resume` + `Cancel`; Failed: `Retry` + `Cancel`; Running: `Pause` + `Cancel`; Queued: `Cancel`. The `Cancel` pill paints as its own label but emits `Action::Remove { delete_file: false }`, which opens the in-app Remove confirmation; files are kept unless the user ticks delete.
  - `pub fn segment_blocks(segments: &[SegmentRow], width: f32) -> Vec<(f32, f32, f32)>` — `(x, w, fraction)` for each live segment with 1-2 px gaps, proportional to byte range (handles 1-32 segments)
  - `pub fn connection_rows(detail: &DetailView, narrow: bool) -> Vec<ConnRow>` (4 rows in wide; up to 8 in a compact 2x4 grid in narrow)
  - `pub fn inline_error(ui: &mut Ui, err: &InlineError, palette: &Palette) -> Option<Action>` — message plus `Redownload` pill when `redownload` is true

- [ ] **Step 1: Write the failing layout tests**

```rust
#[test]
fn segment_blocks_cover_the_bar_with_gaps() {
    let segs = vec![
        SegmentRow { start: 0, cursor: 50, end: 100 },
        SegmentRow { start: 100, cursor: 100, end: 200 },
        SegmentRow { start: 200, cursor: 250, end: 400 },
    ];
    let blocks = segment_blocks(&segs, 200.0);
    assert_eq!(blocks.len(), 3);
    assert!((blocks[0].1 - 50.0).abs() < 0.01);
    assert!((blocks[2].1 - 100.0).abs() < 0.01);
    assert!((blocks[0].2 - 0.5).abs() < 0.01);
    assert!((blocks[1].2 - 0.0).abs() < 0.01);
}

#[test]
fn a_32_segment_bar_still_has_visible_blocks() {
    let segs: Vec<_> = (0..32).map(|i| SegmentRow { start: i * 1000, cursor: i * 1000 + 400, end: i * 1000 + 1000 }).collect();
    let blocks = segment_blocks(&segs, 400.0);
    assert_eq!(blocks.len(), 32);
    assert!(blocks.iter().all(|b| b.1 >= 1.0), "each block keeps at least 1 px");
}

#[test]
fn drawer_actions_cover_done_paused_failed_and_running() {
    assert!(matches!(actions_for(RowStatus::Done).first(), Some(Action::OpenFile)));
    assert!(actions_for(RowStatus::Done).iter().any(|a| matches!(a, Action::ShowInExplorer)));
    assert!(actions_for(RowStatus::Done).iter().any(|a| matches!(a, Action::OpenFolder)));
    assert!(actions_for(RowStatus::Paused).iter().any(|a| matches!(a, Action::Resume)));
    assert!(actions_for(RowStatus::Failed).iter().any(|a| matches!(a, Action::Retry)));
    assert!(actions_for(RowStatus::Running).iter().any(|a| matches!(a, Action::Pause)));
}
```

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mdm-app shell::drawer`
Expected: FAIL.

- [ ] **Step 3: Port `crates/spike/src/drawer.rs` onto `DetailView`**

Drawer appears only with a non-empty selection; 132 px tall; 180 ms slide (0 ms reduced); Esc or close clears selection. Column 1: name, status line, 2x2 fields (file size, downloaded, transfer rate, resume), URL on hover and in Properties. Column 2: segment label, segment bar from `segment_blocks`, started/time left, action pills (`Pause`/`Resume` + `Cancel`; failed `Retry`). Column 3 wide: connections table (4 rows + `N more`, columns #, range, speed, status dot, `View all` → Properties); narrow: compact 2x4 grid. Multi-select: `N downloads selected`, totals, combined bar, bulk `Resume`, `Pause`, `Remove`, no connection table. Queued: queue position and start condition instead of segments. Failed: danger status, error line, `Retry`. Done: `Open file` primary, `Show in Explorer` secondary, `Open folder` tertiary, checksum result. Missing-file action result sets `Shell.inline_error`; render it at the top of the drawer with a `Redownload` pill. Multi-select bulk actions map to: Resume → `Action::Resume` for every selected paused row, Pause → `Action::Pause` for running rows, Remove → opens the Remove confirmation for all ids.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p mdm-app shell::drawer`
Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell crates/app/src/app.rs
git commit -m "Build the v2 details drawer with open, reveal and resume actions"
```

---

### Task 11: Modal base, Remove confirmation, Properties and Add URL

**Files:**
- Create: `crates/app/src/shell/dialogs.rs`, `crates/app/src/shell/add_url.rs`
- Modify: `crates/app/src/shell/mod.rs`, `crates/app/src/app.rs` (`Host::perform` Remove/Redownload/AddUrl), `crates/app/src/queue.rs`/`store.rs` unchanged

**Interfaces:**
- Produces (in `shell/dialogs.rs`):
  - `pub fn modal_frame(ui: &mut Ui, title: &str, width: f32, palette: &Palette, add_contents: impl FnOnce(&mut Ui) -> ModalResult) -> ModalResult` — dimming layer, centered surface, 8 px radius, soft short shadow, focus trap, Esc closes, title at DialogTitle role
  - `pub enum ModalResult { Open, Cancel, Confirmed }`
  - `pub fn confirm_remove(ui: &mut Ui, ids: &[u64], delete_file: &mut bool, palette: &Palette) -> ModalResult` — text follows existing pluralized copy in `i18n/en.tsv`; `Also delete the file(s) from disk` checkbox; destructive confirm uses danger pill; default focus Cancel; Enter confirms only when confirm focused
  - `pub fn properties(ui: &mut Ui, detail: &DetailView, palette: &Palette) -> ModalResult` — 520 px (8 px radius), fields: name, URL (selectable/copyable), destination, size, downloaded, status, added, resume, checksum, server, full connection table with all rows and the segment bar; buttons: `Open file` / `Show in Explorer` / `Open folder` for done, `Redownload` for failed/missing, `Copy URL`, `Close`
- Produces (in `shell/add_url.rs`):
  - `pub struct AddUrlForm { pub text: String, pub dest: PathBuf, pub category: Category, pub queue: Option<usize>, pub start_now: bool, pub file_name: Option<String>, pub referer: Option<String>, pub checksum: Option<String>, pub advanced_open: bool, pub rows: Vec<UrlRow> }`
  - `pub struct UrlRow { pub text: String, pub parsed: Option<Url>, pub error: Option<String>, pub include: bool }`
  - `pub fn validate(text: &str) -> Vec<UrlRow>` (http/https/ftp only; whitespace-separated or line-separated; each row valid or error; duplicates within the batch marked invalid)
  - `pub fn parsed_count(rows: &[UrlRow]) -> usize`
  - `pub fn view(ui: &mut Ui, form: &mut AddUrlForm, palette: &Palette, prefill: Option<&str>) -> AddResult` where `pub enum AddResult { Idle, Cancel, Add { start_now: bool } }`
  - `pub fn add_to_host(host: &mut dyn Host, form: &AddUrlForm, start_now: bool)` (calls existing `App` add path for each included valid row)

- [ ] **Step 1: Write the failing validation tests**

```rust
#[test]
fn add_url_validation_splits_valid_invalid_and_duplicates() {
    let rows = validate("https://example.com/a.zip\nnot a url\nftp://host/b.bin\nhttps://example.com/a.zip\n");
    assert_eq!(rows.len(), 4);
    assert!(rows[0].parsed.is_some());
    assert!(rows[1].parsed.is_none() && rows[1].error.is_some());
    assert!(rows[2].parsed.is_some());
    assert!(rows[3].parsed.is_none(), "duplicate in the batch");
    assert_eq!(parsed_count(&rows), 2);
}

#[test]
fn add_url_rejects_unsupported_schemes() {
    let rows = validate("magnet:?xt=urn:btih:aa javascript:alert(1) mailto:a@b");
    assert_eq!(parsed_count(&rows), 0);
}
```

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mdm-app add_url_`
Expected: FAIL.

- [ ] **Step 3: Implement the modal base, Remove, Properties and Add URL**

Port layout and wording from existing `dialogs.rs` where behavior must survive (validation, destination history, category list, checksum parsing) but paint with shell tokens/roles, no `winui.rs`. Add URL: 520 px modal, multiline URL field with live validation and parsed count, destination folder picker (`rfd` already in deps), category dropdown, queue dropdown, `Start now` / `Add to queue`, Advanced expander (filename, referer, checksum), batch rows with valid/invalid state and per-row remove; primary `Add` neutral pill, secondary `Cancel`; Enter adds, Ctrl+Enter adds and starts, Esc cancels; clipboard prefill only when opened with `Add URL` and clipboard holds a URL. Remove: `Modal::Remove { ids, delete_file }` confirmation, never deletes files unless ticked; Shift+Delete opens with `delete_file = true` checked. Properties opens from context menu, drawer `View all`, and `Ctrl+I`. These in-app modals replace the legacy dialogs' roles for the shell; legacy dialogs stay for the legacy path until Task 17.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p mdm-app add_url_` and `cargo test -p mdm-app shell::dialogs`
Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell crates/app/src/app.rs
git commit -m "Add in-app modal base with remove, properties and add URL"
```

---

### Task 12: Context menu, keyboard, focus, accessibility and the speed limiter popover

**Files:**
- Modify: `crates/app/src/shell/mod.rs`, `crates/app/src/shell/downloads.rs`, `crates/app/src/shell/drawer.rs`, `crates/app/src/shell/chrome.rs`, `crates/app/src/shell/state.rs`
- Test: inline tests in `state.rs` (shortcut + focus order) and `chrome.rs` (sparkline points)

**Interfaces:**
- Produces:
  - `pub struct KeyFocus { pub area: FocusArea, pub index: usize }` with `pub enum FocusArea { Sidebar, FilterChips, List, Drawer, StatusBar }`
  - `pub fn tab_order(ctx: &Shell) -> Vec<(FocusArea, usize)>`
  - `pub fn apply_intent(intent: Intent, shell: &mut Shell, host: &mut dyn Host, ctx: &egui::Context)`
  - `pub fn context_menu_items(status: RowStatus) -> Vec<(&'static str, Action)>` (labels via `i18n::t` at paint time)
  - `pub fn sparkline_points(series: &[f32], rect: Rect) -> Vec<Pos2>` (60x12 sparkline, empty series → flat baseline)
  - `pub fn limiter_popover(ui: &mut Ui, palette: &Palette, limits: &mut LimiterEdit) -> LimiterResult` where `LimiterEdit { within_limit, per_file_kb, preset_selected, custom_kb }`; presets + custom KB/s + unlimited
- Speed limiter popover writes through `Host` (extend trait: `fn limiter(&self) -> LimiterEdit; fn set_limiter(&mut self, edit: &LimiterEdit);` mapped to existing `settings.speed_limit_on` / `speed_limit_kb` and `App` limiter update).

- [ ] **Step 1: Write the failing focus and sparkline tests**

```rust
#[test]
fn tab_order_starts_at_sidebar_and_reaches_every_chrome_area() {
    let s = Shell::default();
    let order = tab_order(&s);
    assert!(matches!(order.first(), Some((FocusArea::Sidebar, 0))));
    assert!(order.contains(&(FocusArea::FilterChips, 0)));
    assert!(order.contains(&(FocusArea::StatusBar, 0)));
}

#[test]
fn sparkline_of_an_empty_series_is_a_flat_baseline() {
    let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(60.0, 12.0));
    let pts = sparkline_points(&[], rect);
    assert_eq!(pts.len(), 2);
    assert_eq!(pts[0].y, pts[1].y);
}
```

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mdm-app tab_order sparkline`
Expected: FAIL.

- [ ] **Step 3: Wire the interaction layer**

- Context menu: right-click a row (selecting it if outside the current selection) or overflow button or Shift+F10 opens `Overlay::ContextMenu`; items from `actions::row_actions(status)` with icons and shortcut hints shown right-aligned; keyboard Up/Down navigates, Enter runs, Esc closes; click outside closes; `Delete` opens Remove confirmation with files kept; `Shift+Delete` pre-checks delete-files.
- Keyboard: `Ctrl+N` Add URL, `Ctrl+F` search, `Ctrl+,` Settings, `Ctrl+1..4` views (Downloads, Queues, Scheduled, History), `Space` pause/resume (paused/stopped → Resume, running → Pause, queued → nothing), `Delete` remove, `Enter` open file on done rows and drawer focus otherwise, `Ctrl+Enter` show in Explorer, `Shift+F10` context menu, arrows move selection, `Esc` chain via `Shell::on_escape`. Typing guard when search or any text field has focus. Full tab order across sidebar, chips, list, drawer, status bar; modal traps focus; on close focus returns to the invoking control.
- Accessibility: every custom control calls `response.widget_info(|| WidgetInfo::labeled(...))` with role and accessible label/value (rows announce name, status, percent; drawer buttons announce action + download name; caption buttons labelled Minimize/Maximize/Close). `sense(Sense::click())` or `focusable` so AccessKit exposes them.
- Focus ring: 2 px `focus` ring with 1 px offset on keyboard-focused controls, never hidden. Hover uses 120 ms and press 90 ms transitions from `layout::motion`.
- Status bar: left `N active · N queued · N paused` or `N selected · X GB`; right sparkline (60x12), total speed, limiter icon button opening `Overlay::Limiter` popover. Offline shows `Offline` and pauses active downloads with a resume path (existing `NetWatch` events feed `Host`).

- [ ] **Step 4: Run tests and keyboard smoke**

Run: `cargo test -p mdm-app shell::state shell::chrome`; then launch with `DWNDO_DEV_SHELL=1`, select with arrow keys, press Enter / Ctrl+Enter / Space / Shift+F10 / Esc and verify each action and focus ring.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell crates/app/src/app.rs
git commit -m "Add shell context menu, keyboard navigation, accessibility and limiter popover"
```

---

### Task 13: Queues view

**Files:**
- Create: `crates/app/src/shell/queues.rs`
- Modify: `crates/app/src/shell/mod.rs`, `crates/app/src/shell/view.rs` (`QueueView`, `QueueMember`), `crates/app/src/app.rs` (`impl Host`: queues)
- Test: inline tests in `queues.rs` for pure helpers

**Interfaces:**
- Produces:
  - `pub struct QueueView { pub index: usize, pub name: String, pub member_count: usize, pub running: bool, pub schedule_label: String, pub max_active: Option<u32>, pub dest: Option<PathBuf>, pub speed_limit_kb: Option<u64>, pub members: Vec<QueueMember> }`
  - `pub struct QueueMember { pub id: u64, pub name: String, pub status: RowStatus, pub fraction: Option<f32> }`
  - `pub enum QueueAction { Create, Rename(usize, String), Delete(usize), Start(usize), Stop(usize), AddMembers(usize, Vec<u64>), RemoveMember(usize, u64), SaveSettings(usize, QueueSettingsEdit), MoveUp(usize, u64), MoveDown(usize, u64) }`
  - `pub struct QueueSettingsEdit { pub max_active: Option<u32>, pub dest: Option<PathBuf>, pub start: StartEdit, pub speed_limit_kb: Option<u64> }`
  - `pub fn view(ui: &mut Ui, host: &mut dyn Host, ctx: &mut ShellCtx)` — list of queues with name, member count, state, schedule; create/rename/edit members/delete/start/stop; drag downloads into a queue (egui drag payload carries `u64` id, drop on a queue card calls `AddMembers`)

- [ ] **Step 1: Write the failing helper tests**

```rust
#[test]
fn schedule_label_reads_naturally() {
    let mut q = crate::queue::Queue::new("Night", true);
    q.schedule.start_on_startup = true;
    assert!(schedule_label(&q).contains("startup"));
    q.schedule.start_at = Some((1, 30, 0));
    q.schedule.days = [true; 7];
    let label = schedule_label(&q);
    assert!(label.contains("01:30"), "{label}");
}
```

Also test `member_progress` aggregation (finished members excluded from counts).

- [ ] **Step 2: Run and watch it fail**

Run: `cargo test -p mdm-app shell::queues`
Expected: FAIL.

- [ ] **Step 3: Implement the view over existing `queue.rs` data**

Read queues from `App::queues` via `Host`. Every mutation maps to existing queue operations used by `App::start_queue`, `stop_queue`, queue editing and `store` save. Keep the queue settings fields that exist today (max active downloads, destination, start condition, speed limit); drop shutdown/script options per spec 10.6 (Task 14 removes the data fields). Deletion asks for confirmation in the in-app modal; it never deletes downloaded files. Empty state: `No queues yet` with `Create queue`.

- [ ] **Step 4: Run tests and smoke**

Run: `cargo test -p mdm-app shell::queues` then `DWNDO_DEV_SHELL=1` smoke: create a queue, add a member, start, stop.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell crates/app/src/shell/view.rs crates/app/src/app.rs
git commit -m "Build the v2 queues view"
```

---

### Task 14: Scheduled view and removal of shutdown/scripts

**Files:**
- Create: `crates/app/src/shell/scheduled.rs`
- Modify: `crates/app/src/scheduler.rs`, `crates/app/src/queue.rs`, `crates/app/src/settings.rs`, `crates/app/src/app.rs`
- Test: inline tests in `scheduled.rs` and surviving `scheduler.rs` tests

**Interfaces:**
- Produces:
  - `pub struct Upcoming { pub title: String, pub detail: String, pub next_run: String, pub enabled: bool, pub kind: UpcomingKind }`; `pub enum UpcomingKind { QueueStart(usize), QueueStop(usize), LimitOn, LimitOff }`
  - `pub fn upcoming(queues: &[queue::Queue], settings: &Settings, now: chrono::DateTime<chrono::Local>) -> Vec<Upcoming>` sorted by next run, disabled windows excluded or marked
  - `pub fn view(ui: &mut Ui, host: &mut dyn Host, ctx: &mut ShellCtx)` — time windows: start/stop queues at set times and days; speed limit windows; upcoming actions list with enable toggles and next-run time
- Removes from `queue::Schedule` and settings: turn-off/shutdown/exit-when-done (`TurnOff`), script/hook fields, "once at" date calendar fields if only used by shutdown paths — keep only start/stop windows for queues and speed limit windows and retries. Update `store.rs` to still deserialize old records (`#[serde(default)]`, unknown fields ignored — serde default behavior) and Task 8 migration to drop removed fields on next save. Port the `scheduler.rs` tests that still apply; delete the ones for removed features.

- [ ] **Step 1: Write the failing upcoming tests**

```rust
#[test]
fn upcoming_lists_a_daily_queue_window_with_next_run() {
    let mut q = crate::queue::Queue::new("Night", true);
    q.schedule.start_at = Some((2, 0, 0));
    q.schedule.stop_at = Some((6, 0, 0));
    q.schedule.days = [true; 7];
    let now = chrono::Local.with_ymd_and_hms(2026, 12, 15, 23, 0, 0).unwrap();
    let list = upcoming(&[q], &Settings::default(), now);
    let start = list.iter().find(|u| matches!(u.kind, UpcomingKind::QueueStart(0))).unwrap();
    assert!(start.next_run.contains("02:00"), "{}", start.next_run);
    assert!(start.enabled);
}
```

Also a test that `Settings` deserializes a v0.1 JSON blob containing removed shutdown/script keys without error.

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mdm-app shell::scheduled`
Expected: FAIL.

- [ ] **Step 3: Implement the view and trim the scheduler data**

Port the scheduler form from `crates/app/src/scheduler.rs` onto shell widgets; wire enable toggles and speed-limit windows to existing settings (`limiter_on_startup`/schedule window settings kept). Remove shutdown and script paths from `scheduler.rs`, `queue.rs`, `settings.rs`, `app.rs` and the legacy options screen references compile only on legacy path; delete tests for the removed behavior. `Esc` in the view returns to Downloads through the shell escape chain.

- [ ] **Step 4: Run tests**

Run: `cargo test -p mdm-app` 
Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell crates/app/src/scheduler.rs crates/app/src/queue.rs crates/app/src/settings.rs crates/app/src/app.rs
git commit -m "Build the v2 scheduled view and remove shutdown and script options"
```

---

### Task 15: History data and History view

**Files:**
- Create: `crates/app/src/history.rs`, `crates/app/src/shell/history.rs`
- Modify: `crates/app/src/main.rs`, `crates/app/src/app.rs` (record transitions), `crates/app/src/shell/mod.rs`, `crates/app/src/shell/view.rs`, `crates/app/src/store.rs` (optional `finished` timestamps source)
- Test: inline tests in `history.rs` and `shell/history.rs`

**Interfaces:**
- Produces (in `crate::history`):
  - `pub struct Entry { pub id: u64, pub url: String, pub file_name: String, pub dest: PathBuf, pub size: Option<u64>, pub outcome: Outcome, pub at: i64, pub error: Option<String> }`
  - `pub enum Outcome { Completed, Failed }`; `pub enum HistoryFilter { All, Completed, Failed }`
  - `#[derive(Default)] pub struct History { pub entries: Vec<Entry> }` with `load_from(path) -> History`, `save_to(path) -> io::Result<()>`, `record(&mut self, entry: Entry, now: i64)`, `prune(&mut self, now: i64)` (retention 90 days, no setting), `group_by_day(&self, now_local: chrono::DateTime<chrono::Local>) -> Vec<(String, Vec<&Entry>)>` (labels `Today`, `Yesterday`, then `YYYY-MM-DD`), `search(&self, query: &str, filter: HistoryFilter) -> Vec<&Entry>`
  - `pub const RETENTION_DAYS: i64 = 90;`
  - file at `data_dir/history.json`: `{ "version": 1, "entries": [...] }`; damaged file is kept aside (`history.corrupt-<n>.json`) like `store.rs` does
  - `record` is called from `App` when an item transitions into `Complete` or `Error` (in the existing poll/update path), carrying item id, url, file name, dest, size, error. Duplicate consecutive records with same id+outcome+at are ignored.
- Produces (in `shell/history.rs`):
  - `pub fn view(ui: &mut Ui, host: &mut dyn Host, ctx: &mut ShellCtx)` — grouped list, search by name/host/URL, filter Completed/Failed, row actions: `Open file`, `Open folder`, `Copy URL`, `Redownload` (re-adds URL via `Host`), Clear history with confirmation; empty state `Nothing here yet`
- Host additions: `fn history(&self) -> Vec<history::Entry>`, `fn clear_history(&mut self)`, `fn redownload_url(&mut self, url: &str, ctx: &egui::Context)`.

- [ ] **Step 1: Write the failing history tests**

```rust
#[test]
fn retention_keeps_ninety_days_and_drops_older() {
    let now = 1_800_000_000;
    let mut h = History::default();
    h.record(entry(1, now - 89 * 86_400), now);
    h.record(entry(2, now - 91 * 86_400), now);
    h.prune(now);
    let ids: Vec<_> = h.entries.iter().map(|e| e.id).collect();
    assert_eq!(ids, vec![1]);
}

#[test]
fn grouping_labels_today_yesterday_and_dates() {
    use chrono::TimeZone;
    let now = chrono::Local.with_ymd_and_hms(2026, 12, 15, 12, 0, 0).unwrap();
    let at = |y, m, d, h| chrono::Local.with_ymd_and_hms(y, m, d, h, 0, 0).unwrap().timestamp();
    let mut h = History::default();
    h.record(entry_at(1, at(2026, 12, 10, 9)), now.timestamp());
    h.record(entry_at(2, at(2026, 12, 14, 9)), now.timestamp());
    h.record(entry_at(3, at(2026, 12, 15, 10)), now.timestamp());
    let groups = h.group_by_day(now);
    let labels: Vec<&str> = groups.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(labels, vec!["Today", "Yesterday", "2026-12-10"]);
    assert_eq!(groups[0].1[0].id, 3);
}
```

Include a search test matching name, host and URL and a Completed/Failed filter test.

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mdm-app history::`
Expected: FAIL.

- [ ] **Step 3: Implement data, recording and view**

Mirror `store.rs` atomic save style (temp file + rename). `App` loads history on start, prunes and saves at start and on exit, records transitions. History view uses shell rows/empty states; row actions call the same `actions.rs` helpers (`open_file`, `open_folder`, copy, and `Redownload` → add-URL flow). Clear history removes entries only, never files. Do not delete the related files from disk under any path.

- [ ] **Step 4: Run tests**

Run: `cargo test -p mdm-app history`
Expected: PASS.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/history.rs crates/app/src/shell crates/app/src/app.rs crates/app/src/main.rs crates/app/src/shell/view.rs
git commit -m "Add durable download history and the v2 history view"
```

---

### Task 16: Settings view and v0.1 settings migration

**Files:**
- Create: `crates/app/src/shell/settings.rs`
- Modify: `crates/app/src/settings.rs`, `crates/app/src/shell/mod.rs`, `crates/app/src/shell/state.rs` (`Nav::Settings` section state), `crates/app/src/app.rs` (`Host` settings methods)
- Test: inline tests in `shell/settings.rs`, `settings.rs`

**Interfaces:**
- Produces:
  - `pub struct SettingsNav { pub section: Section }`; `pub enum Section { General, Downloads, Connection, Browser, Appearance, Advanced }`
  - `pub const NAV_W: f32 = 168.0;`
  - `pub fn sections() -> [(Section, &'static str); 6]` (labels through `i18n::t`)
  - `pub fn view(ui: &mut Ui, host: &mut dyn Host, ctx: &mut ShellCtx)` — sidebar stays 178 px, secondary nav 168 px, content applies instantly, no OK/Cancel, Esc or any sidebar click leaves Settings to Downloads
  - `pub fn theme_options() -> [(ThemeMode, &'static str); 3]` — System, Light, Dark
  - `pub fn scale_options() -> [u16; 5]` — 100, 125, 150, 200 (and 175 if the existing `scale.rs` supports it)
  - `pub fn motion_label(v: Option<bool>) -> &'static str` (Follow Windows / On / Off)
- `Settings` additions: nothing beyond Task 8 (`theme`, `reduce_motion`); new settings keys removed features already dropped in Phase 1. In `migrate` (from Phase 1) when `from_schema < 2` and `theme.is_none()`: set `theme = Some(if dark_mode_support { ThemeMode::System } else { ThemeMode::Light })`. Keep `dark_mode_support` field mapping for legacy UI until Task 17.

- [ ] **Step 1: Write the failing section and migration tests**

```rust
#[test]
fn settings_has_six_sections_in_order() {
    let s = sections();
    assert_eq!(s.len(), 6);
    assert!(matches!(s[0].0, Section::General));
    assert!(matches!(s[5].0, Section::Advanced));
    assert_eq!(NAV_W, 168.0);
}

#[test]
fn scale_options_stay_inside_the_supported_range() {
    for v in scale_options() {
        assert!((100..=200).contains(&v));
    }
}
```

In `settings.rs` tests: old JSON without `theme` reads `theme == None`; JSON with `"theme":"dark"` reads `Some(ThemeMode::Dark)`; migration on an old blob with `"dark_mode_support": false` sets `Some(ThemeMode::Light)`; old blob with missing field sets `Some(ThemeMode::System)`.

- [ ] **Step 2: Run and watch them fail**

Run: `cargo test -p mdm-app shell::settings`
Expected: FAIL.

- [ ] **Step 3: Implement the six sections over real settings**

Paint with shell widgets (text field, toggle, dropdown, number field, path picker, pills). Wire each control to the existing `Settings` field and the same apply functions the legacy `options.rs` calls (e.g. limiter update, language change calls `i18n::set_lang`, interface scale calls `scale::set`, theme updates `Host` palette + `win::set_dark`, reduce motion updates `ShellPrefs`). Sections and fields:
1. General: language, start with Windows, tray behavior (close exits default; minimize stays), notifications, update check.
2. Downloads: default folder, categories/folder rules, max active downloads, connections per download (1-32), per-server limits, filename conflicts, clipboard watching (default off), checksum after download.
3. Connection: proxy mode system/manual/PAC, PAC URL, host/port/auth, DNS mode, site logins, timeouts/retries.
4. Browser: extension status per browser, take over browser downloads, overlay toggle, exclude list, native host repair.
5. Appearance: theme, interface scale, reduce motion.
6. Advanced: logs folder, data folder, update channel, portable info, diagnostics, reset settings (confirmation modal), about (version, GPL notice, font/icon licenses, third-party notices).
Keep only settings that still exist after Phase 1; if a legacy control referenced a removed feature, omit it. Add `i18n` notes for every new label.

- [ ] **Step 4: Run tests and smoke**

Run: `cargo test -p mdm-app shell::settings` then `DWNDO_DEV_SHELL=1` smoke each section and change theme/scale/motion.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/shell crates/app/src/settings.rs crates/app/src/app.rs
git commit -m "Build the v2 settings view with six sections and theme migration"
```

---

### Task 17: Cut over: remove the legacy UI, dev switch and legacy commands

**Files:**
- Modify: `crates/app/src/main.rs`, `crates/app/src/app.rs`, `crates/app/src/tray.rs`, `crates/app/src/win32.rs`, `crates/app/src/unix.rs`, `crates/app/src/renderer.rs`, `crates/app/src/scale.rs`, `crates/app/src/launch.rs`, `crates/app/src/shell/mod.rs`
- Delete: `crates/app/src/chrome.rs`, `dialogs.rs`, `fileicons.rs`, `find.rs`, `help.rs`, `icons.rs`, `langpick.rs`, `list.rs`, `options.rs`, `palette.rs`, `progress.rs`, `properties.rs`, `scrollbar.rs`, `theme.rs`, `themeicons.rs`, `winui.rs`, `xdgicons.rs`, `selection.rs` (superseded by `shell/state.rs`)
- Test: `crates/app/src/tests` and workspace tests updated

**Interfaces:**
- Produces: `shell::show` is the only UI entry; `DWNDO_DEV_SHELL` is gone; `App` holds `ShellCtx` directly; `main.rs` sets window default 1100x700, minimum 900x600, restores size/position/maximized clamped with `win::clamp_to_monitor`, applies `win::set_round_region` on resize/maximize state changes; tray menu is rebuilt: `Open DWNDO`, `Add URL…`, `Pause all`, `Resume all`, `Exit`.

- [ ] **Step 1: Switch the entry point**

In `App::paint_frame`, remove the legacy branch and the `shell_enabled` field; always call `shell::show`. Remove `mod` lines for the deleted files from `main.rs`, and delete the files. Work through `cargo check -p mdm-app` errors by deleting legacy-only code or repointing to shell helpers (e.g. old `dialogs::open_file` call sites use `shell::actions`; `app::open_item` opens file on Complete and opens the drawer/progress otherwise when not in legacy mode).

- [ ] **Step 2: Rework window defaults and commands**

`main.rs`: default size 1100x700, min 900x600, restore via `clamp_to_monitor` over the monitor list; keep `DWNDO_ZOOM`/`DWNDO_OFFSCREEN` test hooks. `Cmd` handling: `AddUrl` opens the shell Add URL modal prefilled with the clipboard only when it came from `Add URL`; `CopyUrl`, `Pause`, `Resume`, `Remove` map to shell actions; commands that only existed for old UI (Help pages, Theme, DrawWith, Export/Import, Drop target, Categories) are deleted in Phase 1 Task 8 already or here if still present. Extension/IPC/native/host commands keep their existing IPC protocol; no removed-feature commands remain in parsing. Tray: keep `tray.rs` data/menu plumbing, switch menu items to the five above; pause/resume all act on all non-complete downloads. Window chrome: title bar drag/double-click/system menu done in Task 7; ensure the top 32 px is not consumed by content and caption buttons track maximize state.

- [ ] **Step 3: Sweep for dead code**

```powershell
rg -n "DWNDO_DEV_SHELL|shell_enabled|mod winui|mod list|mod options|mod chrome|mod palette|mod dialogs|mod theme" crates/app/src
cargo clippy --workspace --all-targets -- -D warnings
```

Expected: no matches for the switch or deleted modules; clippy clean with no `allow(dead_code)` added for old UI. Remove any temporary `#![allow(dead_code)]` that was used while porting.

- [ ] **Step 4: Run the full suite and smoke**

Run: `cargo test --workspace`; launch release build, verify downloads add/resume/pause/remove, open file/show in Explorer/open folder, all views, tray menu, second-instance URL handoff, and `DWNDO_OFFSCREEN=1` capture still works.

- [ ] **Step 5: Commit**

```powershell
git add -A crates/app/src
git commit -m "Cut over to the v2 shell and remove the legacy UI"
```

---

### Task 18: i18n catalogs, pseudo-locale stress, visual QA and window constraints

**Files:**
- Modify: `tools/i18n/extract.py` (if any sink changed), `i18n/en.tsv` (regenerated)
- Create: `tools/lab/shell-qa.ps1`, `tools/lab/fixtures/shell-qa/downloads.json`, `tools/lab/fixtures/shell-qa/history.json`, `tools/lab/fixtures/shell-qa/settings.json`
- Create: `docs/superpowers/reports/2026-12-15-shell-qa.md`

**Interfaces:**
- Produces: `python tools/i18n/extract.py --check` passes; `tools/lab/shell-qa.ps1 -Exe <exe> -Server <labserver.exe> -OutDir .superpowers/v2/shots` captures:
  - widths 900, 1100, 1440 at 100% in dark and light; scales 100/125/150/200 at 1100; reduced motion; empty downloads; empty history; search with no results; drawer wide/narrow; multi-select; queued, failed, done, running (with live server connections); context menu; limiter popover; Add URL (empty + batch with invalid row); Properties; Settings sections; Queues; Scheduled; History; long file names; pseudo-locale (`DWNDO_PSEUDO=1`, strings expanded 1.4x).
- `DWNDO_PSEUDO=1` is a debug/test-only env read in `i18n::t`: wraps returned English strings with a 1.4x expansion (repeat with filler letters, keep `{placeholders}` intact) so clipping shows up before real translations arrive. It is documented in the report and has no effect on stored data.

- [ ] **Step 1: Regenerate catalogs and add the pseudo-locale helper**

Run `python tools/i18n/extract.py`; commit the regenerated `i18n/en.tsv` with any new shell strings (all wired through the sinks so the extractor finds them). Add `DWNDO_PSEUDO=1` support in `i18n.rs` with a unit test: `t("Downloads")` under pseudo expands and preserves placeholders in `fmt`.

- [ ] **Step 2: Write `tools/lab/shell-qa.ps1` and fixtures**

Model it on `tools/lab/docs-shots.ps1` (offscreen via `DWNDO_DATA_DIR`, `DWNDO_OFFSCREEN=1`, PrintWindow capture). Fixture folder provides deterministic rows: two running downloads from the lab server (so segments and connections are real), one paused with a state file, one queued, one failed with error text, two done with existing sample files (one with spaces in the name, one long mono name), and history entries. Run the full matrix above; fail the script if any expected PNG is missing or the app exits early.

- [ ] **Step 3: Review shots against the spec and fix clipping/contrast**

Checklist for each shot: no clipped or truncated strings beyond intended ellipsis; header fits at 900; columns hide in order; drawer 3 columns at 1100+, 2 columns below; hit targets >= 32; focus ring visible; both themes AA; selected row uses accent_soft; letter chips clear; caption close hover color; corners round on Win11 and square on Win10 (record OS build). Record every defect and fix in the same task cycle; re-capture.

- [ ] **Step 4: Write the QA report**

`docs/superpowers/reports/2026-12-15-shell-qa.md`: matrix table, OS build, Mica/solid outcome (solid default, experiment flag finding), remaining exceptions with reasons, links to shot files in `.superpowers/v2/shots/`.

- [ ] **Step 5: Commit**

```powershell
git add i18n tools/lab tools/lab/fixtures crates/app/src/i18n.rs docs/superpowers/reports/2026-12-15-shell-qa.md
git commit -m "Add shell i18n regeneration, pseudo-locale stress and visual QA matrix"
```

---

### Task 19: Performance measurement, budget report and spike removal

**Files:**
- Create: `tools/lab/measure-shell.ps1`
- Modify: `Cargo.toml` (remove `crates/spike` member), `crates/spike/` (delete), `docs/superpowers/reports/2026-12-15-phase2-exit.md` (new)
- Test: measured runs recorded in the report

**Interfaces:**
- Produces: `measure-shell.ps1 -Exe <dwndo.exe> -Seconds <n> -Out <json>` writes `{ "exe_bytes", "cold_start_ms", "warm_start_ms", "idle_ws_mb", "idle_private_ws_mb", "idle_private_bytes_mb", "idle_cpu_ms", "idle_frames", "active_8_ws_mb", "active_8_private_ws_mb", "active_8_cpu_pct", "active_8_frames_per_10s", "scroll_frame_ms_p95" }`. Startup timing uses ETW or process-start to first painted frame via the shell's stats hook (`DWNDO_SHELL_STATS=<path>` writing `first_frame_ms` once and periodic `frames=` counts, same csv format as the spike stats hook). Idle run uses an untouched pointer and no foreground window, 60 s. Active run starts eight downloads against `labserver` for 10 s. Scroll frame timing samples the UI frame delta over 300 wheel events.

- [ ] **Step 1: Add the stats hook and script**

`DWNDO_SHELL_STATS=<path>` is dev/test-only: records `first_frame_ms`, frame count per interval, and whether the window is visible. Script pattern follows the spike's `.superpowers/spike/` measurement scripts, committed under `tools/lab/`. Ensure the script always closes the app it started and never leaves `dwndo.exe` running.

- [ ] **Step 2: Measure cold/warm start, idle and active**

Build release: `cargo build --release -p mdm-app`. Run measure-shell for idle 60 s twice (report both, flag pointer/foreground disturbances) and active 10 s with 8 labserver downloads. Record numbers.

Check budgets from spec section 14: warm start <= 1.2 s, cold <= 2.5 s, idle private WS <= 120 MB and not worse than v0.1 baseline, idle CPU <= 0.2%, zero idle frames, 8 active <= 250 MB total, scroll frame <= 8 ms p95 at 60 Hz, installer <= 20 MB. If a budget is missed, state what was traded in the report; silent regression is not acceptable.

- [ ] **Step 3: Build installer if Inno Setup 6 is available**

`pwsh -File tools/installer/build.ps1`; record installer and portable ZIP sizes from `target/dist/`.

- [ ] **Step 4: Remove the spike crate and write the exit report**

Delete `crates/spike/` and its workspace member; confirm `cargo test --workspace` still passes. Report: what was built, screenshots reference, matrix results, performance tables with before/after against Phase 1 slim baseline, budget verdicts, deviations, open items (icon/wordmark, signing, benchmark machine, translations for new strings, Win10 vs Win11 support decision, Snap Layouts).

- [ ] **Step 5: Commit**

```powershell
git add -A Cargo.toml Cargo.lock crates/spike tools/lab/measure-shell.ps1 docs/superpowers/reports/2026-12-15-phase2-exit.md
git commit -m "Measure the v2 shell, record the Phase 2 exit report and remove the spike"
```

---

## Phase 2 Exit Checklist

- [ ] Approved Graphite Drawer shell is the only UI; legacy modules and `DWNDO_DEV_SHELL` are gone.
- [ ] Downloads actions work everywhere: open file, show in Explorer (file selected), open folder, resume, retry; missing files show inline error + Redownload.
- [ ] Contrast gates, keyboard paths, focus rings, 32x32 hit targets and AccessKit labels pass.
- [ ] Visual QA at 900/1100/1440 and 100/125/150/200% in both themes, reduced motion, empty states and pseudo-locale shows no unintended clipping.
- [ ] i18n catalog regenerated and `--check` passes.
- [ ] Performance budgets measured and reported with deviations explained; installer size recorded.
- [ ] `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check` pass.
