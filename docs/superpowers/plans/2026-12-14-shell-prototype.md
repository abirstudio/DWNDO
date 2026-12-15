# DWNDO v2 Shell Prototype Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [x]`) syntax for tracking.

**Goal:** Build a throwaway, interactive egui prototype of the approved Graphite Drawer shell so the owner can judge the real visuals, motion, adaptive layout and memory use before the full rebuild.

**Architecture:** A new binary crate `crates/spike` (`dwndo-spike`) in the existing workspace, using the same patched egui 0.37 / eframe / wgpu D3D12 stack as the app. The prototype paints its own Fluent chrome and controls, runs a deterministic simulated download model, and applies Windows 11 DWM Mica with a solid fallback. It shares no engine, store or app code.

**Tech Stack:** Rust 2024, eframe 0.37 (patched git), egui 0.37, wgpu 30 (DX12 only), windows-sys 0.61, Geist Mono static faces bundled under the SIL OFL 1.1.

**Spec:** `docs/superpowers/specs/2026-12-14-v2-design.md`

## Global Constraints

- Window: default 1100x700 logical px, minimum 900x600, custom 32 px title bar, no OS title bar.
- Sidebar 178 px; content surfaces and tokens exactly as spec section 9; one face, Geist Mono, for every string.
- Download rows 42 px; details drawer 132 px, visible only with a selection, three columns at >= 1100 px and two below.
- Progress repaint 10 Hz while downloads run; zero repaint when nothing changes; only opacity/position/size animate.
- Motion: 90 ms press, 120 ms hover, 180 ms drawer; respect the Windows animation setting.
- Low-end target: measure private working set, idle CPU, active CPU and first-frame time; no WebView2, no .NET, no bundled browser.
- Removed features stay removed: no torrent, video, remote, RSS, debrid or extract code in the spike.
- The spike is disposable. No app crate, installer or release path may depend on it.

## Review Focus

- Window at 900x600: ETA hides first, drawer switches to two columns, nothing clips or overlaps.
- A long file name at every width: ellipsis, never a pushed or clipped column.
- Light theme and Mica off: opaque surfaces, readable contrast, no transparent holes.
- Paused/queued only: frame counter stops and idle CPU is ~0.
- Search text field focused: Space and other shortcuts must type, not act on the list; Esc still closes search.

---

### Task 1: Crate scaffold, Geist Mono, first window

**Files:**
- Create: `crates/spike/Cargo.toml`
- Create: `crates/spike/src/main.rs`
- Create: `crates/spike/src/fonts.rs`
- Create: `crates/spike/src/theme.rs` (tokens only, dark palette)
- Create: `crates/spike/assets/fonts/GeistMono-Regular.ttf`
- Create: `crates/spike/assets/fonts/GeistMono-Medium.ttf`
- Create: `crates/spike/assets/fonts/GeistMono-SemiBold.ttf`
- Create: `crates/spike/assets/fonts/GeistMono-Bold.ttf`
- Create: `crates/spike/assets/fonts/OFL.txt`
- Create: `crates/spike/README.md`

**Interfaces:**
- Produces: `fonts::font(size: f32, weight: fonts::Weight) -> egui::FontId`, `fonts::install(ctx: &egui::Context)`, `fonts::Weight::{Regular, Medium, SemiBold, Bold}`.
- Produces: `theme::Mode::{Dark, Light}`, `theme::Palette` with the spec roles.
- Produces: a 1100x700 undecorated, transparent-capable wgpu window titled `DWNDO Shell Prototype`.

- [x] **Step 1: Download the four static Geist Mono TTFs and the OFL text into `crates/spike/assets/fonts/`**

URLs: `https://fonts.gstatic.com/s/geistmono/v6/or3yQ6H-1_WfwkMZI_qYPLs1a-t7PU0AbeE9KJ5T.ttf` (400), `...AbeEPKJ5T.ttf` (500), `...AbeHjL55T.ttf` (600), `...AbeHaL55T.ttf` (700); license from `https://raw.githubusercontent.com/google/fonts/main/ofl/geistmono/OFL.txt`.

- [x] **Step 2: Create the crate**

`Cargo.toml`: package `dwndo-spike`, bin `dwndo-spike`, `version/edition/rust-version/license/authors/publish` from the workspace, dependencies `eframe` (workspace, `wgpu_no_default_features`), `egui` (workspace); Windows-only `wgpu` 30 with `dx12`, `windows-sys` (workspace), `raw-window-handle` 0.6; `[lints] workspace = true`.

- [x] **Step 3: Install the four faces as named families and as the defaults**

Families `gm`, `gm-medium`, `gm-semibold`, `gm-bold`; prepend `gm` and each weight to the existing default fallbacks so no glyph turns into tofu. Set `TextStyle::Body`, `Button`, `Small` to `gm` at 12 px.

- [x] **Step 4: Open the first window**

`eframe::run_native` with `NativeOptions { renderer: Wgpu, viewport: ViewportBuilder::default().with_title("DWNDO Shell Prototype").with_inner_size([1100.0, 700.0]).with_min_inner_size([900.0, 600.0]).with_decorations(false).with_transparent(cfg!(windows)), .. }`, wgpu DX12/Fxc/LowPower as `crates/app/src/renderer.rs` does, and an `App::update` that fills the window with `Palette::dark().content` and draws `DWNDO` in the title bar area.

- [x] **Step 5: Build and run**

Run: `cmd /c '"C:\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1 && cargo run -p dwndo-spike'`
Expected: window opens 1100x700 with no title bar, dark fill, Geist Mono wordmark.

- [x] **Step 6: Commit**

`git add crates/spike && git commit -m "spike: scaffold egui shell prototype with Geist Mono"`

### Task 2: Simulated model and formatting

**Files:**
- Create: `crates/spike/src/model.rs`
- Test: same file, `#[cfg(test)] mod tests`

**Interfaces:**
- Produces: `Model::new()`, `Model::advance(dt: f64)`, `Model::toggle_pause(id: u32)`, `Model::start(id: u32)`, `Model::remove(id: u32)`, `Model::select_next(dir: i32)`, `Model::selected_download() -> Option<&Download>`, `Model::total_speed() -> f64`, `Model::count(Status) -> usize`, `Model::any_active() -> bool`.
- Produces: `fmt_bytes(f64) -> String`, `fmt_speed(f64) -> String`, `fmt_eta(f64) -> String`, `fmt_percent(f32) -> String`.
- Sample state: ubuntu ISO 2.10 GB at 64%, 8 connections, 5 active, 18.4 MB/s; blender ZIP 3.10 GB at 81%, 6 connections, 4 active, 12.1 MB/s; python EXE 28.1 MB queued, 8 connections.

- [x] **Step 1: Write the failing tests**

Tests pin: `fmt_bytes(2.10*GB) == "2.10 GB"`, `fmt_bytes(28.1*MB) == "28.1 MB"`, `fmt_speed(18.4*MB) == "18.4 MB/s"`, `fmt_eta(42.0) == "42 s"`, `fmt_eta(240.0) == "4 min"`, ubuntu percent 64 +/- 1 and blender 81 +/- 1, `advance(1.0)` raises ubuntu's done bytes and leaves the queued python at 0, `toggle_pause` makes `any_active()` false when both active downloads pause, and `start(3)` moves python to Downloading.

- [x] **Step 2: Run tests to verify they fail**

Run: `cmd /c '"C:\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>&1 && cargo test -p dwndo-spike'`
Expected: compile error, functions not defined.

- [x] **Step 3: Implement the model**

Segments are equal byte ranges with `done` bytes, per-segment speed and an `active` flag. `advance` distributes each downloading download's speed across its active segments, clamps at range end, activates the next idle segment on completion, computes speed history at 5 Hz, and marks a download Done at 100%. A hidden `R` reset rebuilds the sample state. The simulation is deterministic (LCG seed) and tests use exact arithmetic on one tick.

- [x] **Step 4: Run tests to verify they pass**

Run: same command; expected PASS for all tests.

- [x] **Step 5: Commit**

`git add crates/spike && git commit -m "spike: simulate downloads and format bytes, speed and ETA"`

### Task 3: Adaptive layout and easing

**Files:**
- Create: `crates/spike/src/layout.rs`
- Test: same file

**Interfaces:**
- Produces: `list_columns(content_width: f32) -> ListColumns`, fields `size`, `progress`, `speed`, `eta`; `drawer_layout(window_width: f32) -> DrawerLayout::{Wide, Narrow}`; `ease_standard(t: f32) -> f32`.

- [x] **Step 1: Write the failing tests**

Pin: 922 px -> all columns; 782 px -> no ETA; 722 px -> no ETA but speed and size; 560 px -> size hidden; 1100 -> Wide drawer; 1099 -> Narrow; ease endpoints 0 and 1 and monotonicity over 0..=1.

- [x] **Step 2: Run tests to verify they fail**

Run: `cargo test -p dwndo-spike layout`
Expected: compile error.

- [x] **Step 3: Implement**

Thresholds on content width: ETA at >= 800, speed at >= 660, size at >= 560. Drawer wide at window >= 1100. `ease_standard` is the cubic bezier (0.2, 0, 0, 1) solved by 8 Newton iterations.

- [x] **Step 4: Run tests to verify they pass**

Run: `cargo test -p dwndo-spike layout`; expected PASS.

- [x] **Step 5: Commit**

`git add crates/spike && git commit -m "spike: layout breakpoints and standard easing"`

### Task 4: Fluent chrome, sidebar, downloads list, status bar

**Files:**
- Create: `crates/spike/src/paint.rs` (text, ellipsis, pills, chips, icons)
- Create: `crates/spike/src/chrome.rs` (title bar, sidebar, status bar)
- Create: `crates/spike/src/downloads.rs` (header, filter chips, table, rows)
- Create: `crates/spike/src/app.rs`
- Modify: `crates/spike/src/main.rs`

**Interfaces:**
- Produces: `paint::icon(painter, icon: Icon, rect: Rect, color: Color32, width: f32)`, `paint::ellipsize(painter, text, font, color, max_width) -> String`, `paint::pill(ui, rect, label, kind: PillKind) -> Response`.
- Produces: `App` implementing `eframe::App`, storing `Model`, `Mode`, `Nav`, `Filter`, search state, selection, `Instant` for first-frame stats.
- Consumes: `fonts`, `theme`, `model`, `layout`.

- [x] **Step 1: Paint the title bar**

32 px; translucent (Mica) or opaque `title` fill; 17 px accent mark with the download glyph; `DWNDO` 13 px bold; caption buttons 44x32 with 120 ms hover and 90 ms press; close hover `#C42B1C`; drag region sends `ViewportCommand::StartDrag`; double click toggles maximize; minimize/maximize/close send viewport commands.

- [x] **Step 2: Paint the sidebar and status bar**

Sidebar 178 px with Downloads 2, Queues 3, Scheduled, History, spacer, Settings; 32 px items, 16 px icons, accent 2 px active marker, muted counts, 120 ms hover. Status bar 22 px: `N active · N queued · N paused` left; 12-bar sparkline, `Total 30.5 MB/s`, limiter and theme buttons right.

- [x] **Step 3: Paint the downloads view**

Header with 26 px semibold `Downloads`, live subtitle, circular search button, `Add URL` pill. Filter pills `All 3`, `Active 2`, `Queued 1`, `Done 0`. Column header `NAME SIZE PROGRESS SPEED ETA` aligned with rows. Rows 42 px: 24 px tinted type chip, 11.5 px name (ellipsized), 9.5 px host/status meta, 2 px progress bar, right-aligned size/percent/speed/ETA; selected row `accent_soft`; hover reveals a 22 px pause/resume circle over the ETA column while the ETA fades; no layout shift. Wrap in vertical clipping only; no scrolling needed for three rows.

- [x] **Step 4: Wire interactions and adaptivity**

Click selects and opens the drawer; click again keeps it. Pause/resume from hover and Space. Filter and search narrow the rows live. Empty result shows `No downloads match` plus a `Clear` pill. Columns use `layout::list_columns`. Add URL and non-Downloads nav items show a status-bar notice instead of pretending.

- [x] **Step 5: Build and verify visually**

Run the app; capture `tools/lab/capwin.ps1 -ProcessId <pid> -Out .superpowers/spike/wide.png`; expected: title bar, sidebar, 3 rows, status bar, no clipped text at 1100x700.

- [x] **Step 6: Commit**

`git add crates/spike && git commit -m "spike: paint Fluent chrome, sidebar, download list and status bar"`

### Task 5: Details drawer, motion, keyboard and theme

**Files:**
- Create: `crates/spike/src/drawer.rs`
- Modify: `crates/spike/src/app.rs`, `crates/spike/src/theme.rs`

**Interfaces:**
- Produces: `drawer::show(app: &mut App, ui: &mut Ui, rect: Rect, palette: Palette, mode: Mode, open: f32)`.
- Consumes: model, palette, fonts, layout.

- [x] **Step 1: Implement the drawer**

132 px, bottom of the content area, slides 14 px up and fades over 180 ms. Wide: file name/status and 2x2 fields; segments block (one per connection, proportional, gaps) with `% · ETA left`, started time, `downloaded / size`, Pause/Cancel pills; connections table, 4 rows in two columns with active dots. Narrow: two columns, fields and segment block left, compact 4-row connection grid right. Queued: queue position and Start/Remove. Done: Open file/Open folder and checksum placeholder. Esc or close clears the selection.

- [x] **Step 2: Wire keyboard and theme**

`Ctrl+F` search, `Ctrl+T` theme, `Space` pause/resume, `Up/Down` select, `Esc` search then selection, `R` reset demo; shortcuts ignored while a text field has focus except Esc and Ctrl+F. Theme toggle follows the system theme at start; light palette from spec; toggle updates the DWM dark-mode attribute.

- [x] **Step 3: Verify motion and states**

Run; select rows; check the drawer opens/closes smoothly, pause changes the bar to muted, filter chips and search work, Esc clears, Ctrl+T flips theme, 900x600 uses the two-column drawer and hides ETA.

- [x] **Step 4: Commit**

`git add crates/spike && git commit -m "spike: details drawer, motion, keyboard and light theme"`

### Task 6: Mica, reduced motion, repaint policy and measurements

**Files:**
- Create: `crates/spike/src/win.rs`
- Modify: `crates/spike/src/main.rs`, `crates/spike/src/app.rs`
- Create: `docs/superpowers/reports/2026-12-14-shell-prototype.md`

**Interfaces:**
- Produces: `win::hwnd(cc) -> Option<isize>`, `win::apply_backdrop(hwnd, dark) -> bool`, `win::set_dark(hwnd, dark)`, `win::animations_enabled() -> bool`, `win::solid_requested() -> bool`.

- [x] **Step 1: Apply Windows 11 materials**

If the window is Windows 11 22H2+ and `DWNDO_SPIKE_SOLID` is not set, set `DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_MAINWINDOW`, `DWMWA_USE_IMMERSIVE_DARK_MODE` per theme and `DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND`. Return whether the backdrop took. When it did not, use opaque title bar and sidebar; when it did, 200/255 alpha fills show Mica.

- [x] **Step 2: Enforce repaint policy and reduced motion**

Clear to transparent; request repaint every 100 ms only while a downloading row is visible; animations request their own frames; when everything is paused/queued/done, request nothing. `SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION)` disables hover/drawer transitions.

- [x] **Step 3: Add measurement hooks**

`DWNDO_SPIKE_STATS=<path>` appends `first_frame_ms=...`, then `t_ms=... frames=N active=0|1` every 2 s when the count changed. Env starts: `DWNDO_SPIKE_IDLE=1` (all paused), `DWNDO_SPIKE_MODE=light|dark`, `DWNDO_SPIKE_SIZE=WxH`, `DWNDO_SPIKE_NO_SELECT=1`.

- [x] **Step 4: Measure and capture**

Capture dark/light at 1100x700, 900x600 and 1440x900; run a 10 s active CPU sample, a 10 s idle sample and a fresh-start sample; record private working set, frame count delta and first-frame ms. Store files under `.superpowers/spike/` and results in the report.

- [x] **Step 5: Write the report and update the spec open items**

Report: screenshots, numbers, Mica yes/no and fallback, motion behavior, deviations from spec, and a keep/change recommendation. Update the design doc open items with the Mica result and prototype verdict placeholders.

- [x] **Step 6: Commit**

`git add crates/spike docs/superpowers/reports .superpowers/spike && git commit -m "spike: Mica, repaint policy, measurements and prototype report"` (if `.superpowers/` is ignored, commit only the crate and report).

## Self-Review

- Spec coverage for the prototype: custom title bar (Task 4), sidebar (4), 3 sample downloads (2, 4), inspector (5), light/dark (5), Mica (6), adaptive widths (3, 4, 5), low RAM/no idle repaint (6), motion (5, 6), Geist Mono (1), performance review (6).
- Review Focus tests: 900 px and drawer width (Task 3), long names (Task 4 ellipsis), light theme and solid fallback (Task 5, 6), idle frame counter (Task 6), search focus shortcut suppression (Task 5).
- Deliberately out of scope: real engine, real downloads, settings pages, Add URL modal, extension overlay, installers, translations, accessibility tree beyond labels on interactive controls.
- The spike remains a separate crate and is deleted or excluded before release.
