# DWNDO Architecture

The architecture of DWNDO as it is, and as the independent migration makes it. This file is the migration's own document; `docs/ARCHITECTURE.md` is the inherited upstream description of the old code and is replaced when the migration removes it.

Status: Phase 0 (audit). Nothing below the "target" line is built yet.

## 1. Current architecture (verified 2026-12-19)

A Rust workspace (edition 2024, rust-version 1.95, `resolver = 3`, GPL-3.0-or-later), all members under `crates/*`: 11 crates, about 87,000 lines of Rust.

| Crate | Lines | Role | Origin |
|---|---:|---|---|
| `app` (`mdm-app`) | 53,526 | The desktop app (`dwndo.exe`): egui UI and application logic | MDM-derived |
| `engine` (`mdm-engine`) | 13,730 | The download engine: HTTP(S)/FTP(S), segmentation, resume, proxy, DNS, checksums | MDM-derived |
| `labserver` (`mdm-labserver`) | 5,296 | Range/FTP test server with fault injection | MDM-derived |
| `dwn-do-ui` (`dwndo-shell`) | 4,135 | The Graphite Drawer shell: the approved desktop UI (its design system, downloads view, drawer, window chrome) | DWNDO original (D-003) |
| `ipc` (`mdm-ipc`) | 2,603 | Single-instance channel, data folder, capture rules, automation API types | MDM-derived |
| `crash` (`mdm-crash`) | 2,353 | Crash/freeze monitor and reports | MDM-derived |
| `tools` (`mdm-tools`) | 2,228 | System helpers: update, servers, processes, OpenPGP, macOS | MDM-derived |
| `nmhost` (`mdm-nmhost`) | 1,870 | Browser native-messaging host | MDM-derived |
| `cli` (`mdm-cli`) | 614 | Headless download commands and automation API commands | MDM-derived |
| `geo` (`mdm-geo`) | 347 | IP-to-country table (DB-IP Lite, CC BY 4.0) | MDM-derived |
| `dwn-do-model` | ~450 | DWNDO's domain model (downloads, statuses, segments, events) and the shell/backend boundary (`DownloadList`, `DownloadActions`) | DWNDO original |

Outside the workspace: `extension/` (MV3 Chromium, Firefox, Safari), `tools/` (installer, extension packing, i18n, lab), `i18n/` (87 TSV catalogs), `docs/`, `art/`.

### The app's layers (verified by file inventory)

- **UI painting**: `winui.rs` (267 KB, the widget painter), `chrome.rs` (title bar), `list.rs` (download list), `dialogs.rs`, `options.rs`, `progress.rs`, `help.rs`, `palette.rs`, `theme.rs`, `icons.rs`, `scrollbar.rs`, `scale.rs`.
- **App logic**: `app.rs` (248 KB, the application state machine), `queue.rs`, `scheduler.rs`, `settings.rs`, `store.rs`, `model.rs`, `selection.rs`, `batch.rs`, `categories.rs`, `find.rs`, `properties.rs`, `quota.rs`, `checksum.rs`, `regional.rs`.
- **Platform**: `win32.rs` (179 KB), `unix.rs` (112 KB), `tray.rs`, `wake.rs`, `whereis.rs`, `xdgicons.rs`, `fileicons.rs`, `native.rs`, `netwatch.rs`.
- **Integration**: `extension.rs`, `secrets.rs`, `update.rs`, `crash.rs`, `crashui.rs`, `errors.rs`, `i18n.rs`, `migrate.rs`.
- **Rendering**: `renderer.rs` (OpenGL or the system API).
- UI stack: egui/eframe 0.37 on `anefzaoui/egui`'s fork and `storytold/winit`'s fork, patched in the workspace `Cargo.toml`; `egui_extras` for SVG/images; `craft-i18n`/`craft-atomic` from `storytold/craft-libs`.

### Coupling between UI and the old backend (verified by import counts)

24 files under `crates/app/src` name an `mdm_*` crate. Heaviest: `app.rs` (48 references), `settings.rs` (42), `dialogs.rs` (18), `extension.rs` (17), `unix.rs` (17), `options.rs` (14), `main.rs` (14), `update.rs` (13), `whereis.rs` (13), `win32.rs` (12). `app` depends on `mdm-cli`, `mdm-engine`, `mdm-geo`, `mdm-ipc`, `mdm-tools` and `mdm-crash` directly.

The UI is therefore not separable today by a crate boundary: it reads `mdm_engine::Options` and `mdm_ipc::Command` types directly. The migration's first technical job is an adapter/view-model layer.

## 2. Target architecture

DWNDO-owned crates, the UI and engine separated, the UI depending only on DWNDO interfaces:

```
apps/desktop            the shell binary (today crates/app, kept in place until cutover)
crates/
  dwn-do-model          domain types: Download, Status, Category, Settings, Queue, events
  dwn-do-events         event bus / typed application events between engine and UI
  dwn-do-engine         download orchestration: probe, plan, run, pause, resume, integrity
  dwn-do-transport      HTTP(S)/FTP(S) connections, proxy, DNS, speed limit, retry
  dwn-do-storage        download list, settings, resume state, crash-safe atomic writes
  dwn-do-scheduler      queues, schedule, concurrency, priorities
  dwn-do-platform       Win32 calls, tray, startup, notifications, keychain
  dwn-do-testing        the range/fault server and fixtures (from mdm-labserver's tests)
integrations/browser-extension
installers/
docs/
```

Mapping from today's code: `engine` splits into `dwn-do-engine` + `dwn-do-transport`; `ipc` splits into `dwn-do-model` + `dwn-do-storage` + parts of `dwn-do-platform`; `queue`/`scheduler` in `app` become `dwn-do-scheduler`; `app`'s UI stays in `apps/desktop` (egui kept).

### Principles

1. The UI talks to DWNDO view models and events only; no `mdm_*` or `dwn_do_engine` internals in UI files.
2. Third-party libraries are allowed (reqwest, tokio, egui, serde), DWNDO's own orchestration is DWNDO's.
3. No code copied from MDM into the new crates. The old code is removed only after its replacement passes the same tests.
4. Data compatibility is a product decision (see DECISIONS.md): completed history and settings keep loading; unfinished resume state is decided before the engine cutover.

## 3. What is verified, what is assumed

Verified: crate list, line counts, import counts, dependency list, the UI file inventory, the git history, the license fields, the 602 passing tests / 13 ignored in this tree.

Assumed, to confirm with the owner: which UI is the approved baseline (the shipped IDM-style UI or the Graphite Drawer prototype), whether the GPL stays, and whether unfinished `.mdm.json` downloads must resume on the new engine.
