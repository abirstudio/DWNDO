# DWNDO v2 shell prototype review

Date: 2026-12-15
Status: approved 2026-12-17
Crate: `crates/spike` (`dwndo-spike`, throwaway, not part of the release)
Plan: `docs/superpowers/plans/2026-12-14-shell-prototype.md`

This prototype exists to review the real visual design, motion, adaptive layout and
memory use of the approved "Graphite Drawer" direction before the full shell rebuild.
It shares no engine or store code with the app. It is deleted or excluded before release.

## Evidence

Screenshots and measurement logs are in `.superpowers/spike/` (ignored by git; local
machine evidence). Rebuild and rerun with `crates/spike/README.md` and the helper
scripts `.superpowers/spike/capture.ps1` and `.superpowers/spike/measure.ps1`.

| Shot | What it shows |
|---|---|
| `shots/dark-1100.png` | Default 1100x700 dark shell, wide drawer, active row selected |
| `shots/light-1100.png` | Same layout in light theme |
| `shots/dark-900.png`, `shots/light-900.png` | 900x600 minimum: ETA hidden, narrow two-column drawer |
| `shots/dark-1440.png`, `shots/light-1440.png` | 1440x900 expanded: all data columns, wide drawer |
| `shots/dark-hover1.png` | Row hover action floating over the last column, ETA faded, no layout shift |
| `shots/dark-search.png`, `shots/light-search.png` | Inline search focused with query "blender": one matching row |
| `shots/dark-searchdd.png` | Search query "dd" with no match; alignment fix visible |
| `shots/dark-empty.png` | Search query "zzz" with no matches: "No downloads match" + Clear |
| `shots/dark-paused.png` | Paused state: muted row progress and drawer |
| `shots/dark-select3.png` | Drawer follows selection to the queued third download |
| `shots/dark-deleted.png`, `shots/light-deleted.png` | Library empty state after Delete (Add URL pill), dark and light |
| `shots/dark-ctrl-t.png` | Theme switched at runtime with Ctrl+T |
| `shots/dark-long-900.png`, `shots/dark-long-1100.png` | Long filename ellipsis without column shift at 900 and 1100 |
| `shots/dark-nosel.png` | Start with no selection (drawer closed) |
| `shots/dark-glass.png`, `shots/dark-solid.png` | Glass-fill experiment vs solid default (both over an opaque swapchain) |
| `shots/dark-reduced-hover.png` | Hover with reduced motion (no transition) |
| `shots/corner-zoom-final.png` | Rounded window corner zoom (6x) from `dark-1100.png` |
| `perf/summary.txt`, `perf/idlecheck.txt` | Final release build measurement pass and 60 s idle check |

All screenshots were re-taken from the final release exe after the search alignment fix.

## Visual and layout review

- **Realized direction:** Graphite Drawer with quiet dark surfaces, teal accent for
  progress/selection/focus, neutral pills, circular search button, one bundled face
  (Geist Mono). No toolbar, no ribbon, no categories tree.
- **Chrome:** 32 px custom title bar with app mark, DWNDO wordmark, "shell prototype"
  label and 44x32 minimize/maximize/close buttons (close hover `#C42B1C`); 178 px
  sidebar with Downloads, Queues, Scheduled, History, Settings pinned to the bottom;
  22 px status bar with counts, 12-bar sparkline, total speed, limiter and theme icons.
- **Downloads view:** header with live `N active · total` subtitle, search and Add URL;
  filter chips with counts; column header; three sample downloads (Ubuntu ISO active,
  Blender ZIP active, Python EXE queued); 42 px rows with type chip, name, host/status
  meta, thin progress bar and right-aligned size/progress/speed/ETA.
- **Adaptive layout:** breakpoints use the content width (window minus sidebar):
  ETA at >= 800, SPEED at >= 660, SIZE at >= 580. At 900x600 ETA is hidden and the
  drawer switches to the narrow two-column layout (segment block left, compact 2x4
  connection grid right) with no clipped text. At 1440x900 all columns and the wide
  three-column drawer are shown.
- **Hover and selection:** row hover fades in the pause/resume/start circle over the
  last visible column and fades that column's value; no layout shift. Selected rows use
  `accent_soft`; the wide drawer shows fields, per-connection proportional segment
  blocks, segment count, started time, downloaded/size and Pause/Cancel pills.
- **States checked:** selected/paused/queued/done variants, hover action, filter chips,
  live search, no-match empty state, library-empty state (Add URL primary pill),
  light/dark toggle, long names, selection moving between rows, and deletion.
- **Known UX question:** if the current filter or search hides the selected row, the
  drawer stays open for the hidden download. Decide in the full shell whether hiding a
  selection clears it or pins the inspector.

### Contrast and tokens

`cargo test -p dwndo-spike` includes `palettes_meet_aa_text_contrast`: both palettes,
selected row, sidebar, semantic status colors, focus ring and all three file-type chips
clear 4.5:1 for text. Adjustments made during review and recorded in the design spec:

- Dark `text_muted` `#94959E` -> `#9899A2` (4.67:1 on selected row).
- Light `text_muted` `#6F7079` -> `#66676F` (4.81:1 on sidebar).
- Light `accent`/`focus` `#0E7C6F` -> `#0C7569` (4.77:1 on sidebar).
- Light file-type chip inks: `#7F5200` ISO, `#0A6B60` ZIP, `#0C6E49` EXE (4.7-4.8:1
  on their own 16% tint).
- Alpha-muted text at 0.75/0.85 was replaced with the full `text_muted` token.

## Mica, materials and rounded corners

**Mica did not show through in the wgpu HWND stack.** On Windows 11 build 26200,
`DwmSetWindowAttribute(DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_MAINWINDOW)` and
`DwmExtendFrameIntoClientArea(-1)` are accepted (`backdrop_attribute=true`), and the
DWM dark-mode and corner-preference attributes are applied. However, the eframe/wgpu
transparent-window request logs:

`[WARN] egui_wgpu::winit: Transparent window was requested, but the active wgpu surface does not support a CompositeAlphaMode with transparency.`

An opaque wgpu HWND swapchain cannot reveal the DWM backdrop. `DWNDO_SPIKE_GLASS=1`
therefore only darkens the bar with 200/255-alpha fills over the opaque surface; it was
kept as an experiment and is not the default. `DWNDO_SPIKE_SOLID=1` skips the backdrop
attribute and uses solid fills; shipping default is solid `window`/`sidebar`/`content`
surfaces with normal contrast.

`DwmSetWindowAttribute(DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND)` alone also does
not round this opaque borderless client area, so the prototype clips corners itself with
`SetWindowRgn(CreateRoundRectRgn(..., 18 px diameter))` on Windows 11 build >= 22000,
skipped when maximized and on older Windows (square corners on Windows 10). The region
is reapplied only when physical size or maximized state changes. Pixel probes at the
window's local (0, 0) and (1, 1) show the desktop background rather than the title-bar
fill, confirming the corner is cut (`corner-zoom-final.png` is a 6x zoom of that corner
from `dark-1100.png`). The rounded radius is 9 px in the spike vs the 10 px `window`
radius token.

**Recommendation:** ship solid surfaces as the v2 default and keep the self-cut rounded
corners on Windows 11. Treat true Mica as later optional work requiring a
DirectComposition/premultiplied swapchain or glow renderer; do not block the shell
rebuild on it. Update section 9.6 to describe the solid fallback as the baseline.

## Motion and interaction

- Easing is the spec curve `cubic-bezier(0.2, 0, 0, 1)` (`layout::ease_standard`,
  tested for endpoints, monotonicity, fast start and soft landing).
- Hover transitions are 120 ms, press 90 ms, drawer open/close 180 ms with a 14 px slide
  and fade. Progress/sparkline update on the active 100 ms repaint cadence.
- `SPI_GETCLIENTAREAANIMATION` (or `DWNDO_SPIKE_REDUCED_MOTION=1`) snaps transitions to
  their endpoint; covered by `paint::tests::reduced_motion_snaps_instead_of_animating`
  and `shots/dark-reduced-hover.png`.
- Drawer and controls were exercised by keyboard (`Up/Down`, `Space`, `Esc`, `Delete`,
  `Ctrl+F`, `Ctrl+T`, `R`) and mouse; search focus correctly suppresses other typing
  shortcuts except Esc/Ctrl+F.

## Measured performance

Environment: Windows 11 Pro build 26200, AMD Ryzen 5 3600 (6 cores / 12 threads),
NVIDIA GeForce GT 1030, 1920x1080 display, release build, default 1100x700 dark, seed
selection on. One-core percent is process CPU time / wall time; all-core percent divides
by 12 logical processors.

Method: `.superpowers/spike/measure.ps1` launches a fresh release exe with
`DWNDO_SPIKE_STATS`, waits for the first stats line, settles, parks the pointer at (0, 0)
and, for active samples, waits for the first 2 s stats heartbeat before taking the frame
baseline. At the end of the window it records process CPU time, working set,
`WorkingSetPrivate` (Task Manager's private working set) and `PrivateMemorySize64`
(private commit). Active samples leave the built-in demo downloads running (100 ms
repaint cadence, 10 Hz); idle samples start every download paused (`DWNDO_SPIKE_IDLE=1`),
so the app schedules no repaints. Frame deltas are read from the app's
`t_ms=... frames=N` stats lines. `first_frame_ms` is time from process start to the first
UI pass in the egui stats hook (not GPU present time or full interactive startup). Five
cold starts follow the samples.

| Sample | First frame ms | Working set MB | Private working set MB | Private bytes MB | CPU ms / window | Frames in window | CPU, 1 core / all cores |
|---|---:|---:|---:|---:|---:|---:|---:|
| active-10s | 376.5 | 90.6 | 50.4 | 121.3 | 156.2 | 100 (10 Hz) | 1.56% / 0.130% |
| active-10s-2 | 370.1 | 90.5 | 50.3 | 119.1 | 156.2 | 100 (10 Hz) | 1.56% / 0.130% |
| idle-10s | 385.9 | 89.4 | 49.2 | 118.5 | 0 | 0 | 0% / 0% |
| idle-10s-2 | 384.3 | 89.3 | 49.1 | 116.8 | 15.6 | 0 | 0.16% / 0.013% |
| idle-60s | 375.2 | 89.1 | 48.9 | 118.0 | 31.2 | 0 | 0.05% / 0.004% |

Cold starts (same build, outside any sample window):

| Start | First frame ms | Working set MB | Private working set MB | Private bytes MB |
|---|---:|---:|---:|---:|
| coldstart-1 | 375.8 | 90.6 | 50.4 | 120.1 |
| coldstart-2 | 391.1 | 90.5 | 50.3 | 119.7 |
| coldstart-3 | 415.3 | 90.6 | 50.5 | 119.6 |
| coldstart-4 | 421.8 | 90.5 | 50.3 | 120.3 |
| coldstart-5 | 408.4 | 90.4 | 50.3 | 118.3 |

Against the section 14 budgets:

- **Idle private working set after 60 s (<= 120 MB):** 48.9 MB here, and 48.8 MB in a
  separate 60 s check (`perf/idlecheck.txt`) that recorded 89.1 MB working set, no
  pointer polls inside the window, the spike never foreground, and zero frames in the
  window. Private commit was 118.0 MB in the pass (119.7 MB in the check), so commit
  stays around the 120 MB mark while private working set is less than half the budget.
  "Never worse than v0.1 baseline" remains open until Phase 1 records the v0.1 baseline;
  the spike is shell-only, so these numbers are a floor for the full app, not a guarantee.
- **Idle CPU (<= 0.2%):** 0.00-0.16% of one core across the 10 s windows and 0.05% over
  60 s (31.2 ms total; 0.004% of all cores). No application repaints are scheduled while
  paused. Pointer or window events can still wake egui: an earlier pass kept as
  `perf/summary-pass2.txt` was disturbed by the pointer moving inside the window and
  recorded 99 frames and 0.31% one-core CPU over 60 s; it is excluded from the table.
- **Startup (warm <= 1.2 s, cold <= 2.5 s):** first UI pass was 370-386 ms in the
  samples and 376-422 ms across five cold starts. This is a UI-pass proxy, not a full
  interactive benchmark.
- **Active rendering:** 10 Hz while two simulated downloads run, 156.2 ms CPU per 10 s
  (1.56% of one core / 0.13% of all cores). Working set stayed at 89-91 MB, private
  working set 49-50 MB, private commit 117-121 MB.
- **Not covered by the spike:** eight real active downloads, scroll frame time and
  installer size. Those belong to the Phase 2-3 measurements on the production app.

Detailed lines, per-sample stats files and stderr logs are in `.superpowers/spike/perf/`.

## Deviations from the spec and gaps

- **Hit targets:** prototype controls are 26-30 px tall/wide in places (search/add/chips
  are 30 px, hover action is 22 px, status icons 24x20), below the spec's 32x32 minimum.
  Full shell must keep visual sizes while expanding interactive hit rects to 32x32.
- **Focus and accessibility:** a visible focus ring exists only on the search field;
  other controls lack the 2 px focus ring. AccessKit labels are attached to major
  buttons/rows but the prototype is not a full accessibility implementation (no complete
  tab order, roles/values, high-contrast mapping, or interface scaling tests).
- **Typography compression:** interactive prototype uses compressed sizes in places
  (e.g. 9.5 px chip caps, 11.5 px row titles, 10 px micro labels) to fit the three-column
  drawer; the spec's token table and 10 px minimum apply to the full shell.
- **Scope omissions expected in a spike:** no real engine/downloads, no Add URL modal
  (shows a status-bar notice), other sidebar views are placeholders, no sort, context
  menu, multi-select, scroll list, drag/drop, persistence, installer, extension or
  translations. No `crates/spike` code is part of the release.
- **Mica/radius:** solid fallback as described above; 9 px vs 10 px radius.
- **Snap Layouts:** not implemented in the spike (drag and double-click maximize are);
  still open in the spec.
- **First-frame metric:** `first_frame_ms` measures the first UI pass, as documented;
  it is not a full cold-start-to-interactive benchmark for the real app.

## Fix made during review

The search input text sat about 5 px above the vertical center of the pill because
`egui::TextEdit` defaults to top alignment inside its allocated rect, while the
magnifying glass and clear button were centered. Fixed in
`crates/spike/src/downloads.rs` with `.align(Align2::LEFT_CENTER)`. Verified in fresh
`dark-search`, `light-search`, `dark-empty` and `dark-searchdd` captures: the glyph
box is centered with the icon and clear button and the cursor matches.

## Recommendation

**Keep** the Graphite Drawer direction, the single Geist Mono family, the core layout
and tokens, the adaptive column/drawer breakpoints, and the egui + wgpu/DX12 stack.
The prototype reads as calm, native-adjacent and visibly different from IDM 6.42, while
still showing speed/size/progress/connections cleanly.

**Change before the full rebuild:**
1. Make solid surfaces + Windows 11 rounded-corner clipping the baseline in section 9.6;
   drop the Mica-through-wgpu-swapchain assumption and document composition-based Mica
   as later optional work.
2. Add 32 px hit targets, 2 px focus rings, and AccessKit coverage as real acceptance
   items in Phase 2.
3. Resolve selection-when-hidden-by-filter behavior and choose 9 vs 10 px window radius.
4. Use `first_frame_ms` plus a proper cold/warm-start measurement for the production app,
   and report private working set separately from private commit: the shell-only spike
   already sits around 117-121 MB commit while its private working set is about 49-50 MB.

**Owner verdict:** approved 2026-12-17 ("every thing looks good continue"). Proceed with the
full rebuild: Phase 1 slim core, then Phase 2 shell. The approved additions to the downloads
view are Open file, Show in Explorer (file selected), Open folder and Resume, reachable from
the row, drawer and context menu.
