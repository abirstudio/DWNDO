# DWNDO v2 Phase 1: Slim Core Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Remove every cut feature from the v0.1 tree, keep the HTTP/FTP engine and download state, migrate v0.1 data safely, and record the baseline the shell rebuild is measured against.

**Architecture:** Compiler-checked slices. Pin migration behavior first, then delete one feature family at a time while the app still builds, then remove the unused crates, trim the CLI/installer/extension, and finish with catalogs, docs and measurements. Every task ends with the touched crates' tests passing and a commit.

**Tech Stack:** Rust 2024, cargo workspace, egui/eframe 0.37, Inno Setup 6, MV3 extension, PowerShell 7.

**Spec:** `docs/superpowers/specs/2026-12-14-v2-design.md` (sections 7, 13, 14, 15 Phase 1)

## Global Constraints

- Windows 10 1809+ and Windows 11 x64. One binary plus installer. No second runtime (.NET, WebView2, bundled browser).
- Keep `mdm-engine`, the `downloads.json` list format, v0.1 settings migration, GPL-3.0-or-later and upstream attribution.
- Never delete a user's downloaded files. Migration skips removed records; their files stay where they are.
- New user-facing strings go through the existing `i18n::t` / `i18n::mark` sinks; `python tools/i18n/extract.py` must leave `i18n/en.tsv` unchanged.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass before the phase is done.
- `.superpowers/` stays out of git. Build artifacts go to `target/`.

## Review Focus

1. A v0.1 `downloads.json` containing torrent, video, gallery, debrid-remote and plain HTTP records: the plain records must survive, the removed ones must be skipped without resuming or re-downloading, and the file must not be rewritten over a damaged copy.
2. A v0.1 settings blob with removed keys and keychain references: kept settings must survive; debrid references must leave the keychain; site logins must stay.
3. A removed CLI subcommand (`torrent-get`, `video-get`, `install-ytdlp`): it must fail fast with a clear message and exit code 2, never launch the GUI or hang.
4. An installer upgrade over v0.1: torrent associations and tasks must disappear; browser native messaging and start-with-Windows must survive.
5. An old extension build: no `video.js` content script may load; direct-file capture and the native messaging handshake must still work.

---

## File Structure

- `crates/app/src/main.rs` — module list and startup dispatch.
- `crates/app/src/app.rs` — `App` state, commands, feature wiring.
- `crates/app/src/model.rs` — `Item`, `Status`, `Job`, formatting.
- `crates/app/src/settings.rs` — `Settings`, schema, sealed secrets.
- `crates/app/src/store.rs` — `downloads.json` load/save, migration filtering.
- `crates/app/src/options.rs`, `dialogs.rs`, `help.rs` — old UI pages that mention removed features.
- `crates/app/src/migrate.rs` — new: one-time migration log and keychain cleanup.
- `crates/cli/src/lib.rs` — command enum and handlers.
- `crates/tools/src/*` — helper-tool code; only update/signature/network modules survive.
- `tools/installer/mdm.iss`, `tools/installer/build.ps1` — installer scope.
- `extension/manifest.json`, `extension/background.js`, `extension/page.js`, `extension/video.js` — extension scope.
- `tools/i18n/extract.py`, `i18n/en.tsv` — catalogs.
- `docs/superpowers/reports/2026-12-15-phase1-baseline.md` — new baseline report.
- `docs/superpowers/reports/2026-12-15-phase1-slim-core.md` — new exit report.

---

### Task 1: Record the v0.1 baseline before changing code

**Files:**
- Create: `tools/lab/measure-app.ps1`
- Create: `docs/superpowers/reports/2026-12-15-phase1-baseline.md`

**Interfaces:**
- Consumes: the current release exe (`target/release/dwndo.exe`) and `DWNDO_DATA_DIR`.
- Produces: `measure-app.ps1 -Exe <path> -Seconds <n> -Out <json>` writing
  `{ "exe_bytes": u64, "idle_ws_mb": f64, "idle_private_ws_mb": f64, "idle_cpu_ms": f64, "start_to_window_ms": f64 }`.

- [ ] **Step 1: Write `tools/lab/measure-app.ps1`**

It creates a fresh temp data folder, sets `DWNDO_DATA_DIR`, starts the exe hidden with
`Start-Process -PassThru`, polls `MainWindowHandle` for `start_to_window_ms`, waits
`-Seconds`, reads `WorkingSet64`, `PrivateMemorySize64`, `Win32_PerfFormattedData_PerfProc_Process.WorkingSetPrivate`,
and `TotalProcessorTime`, writes the JSON, then closes the process with `CloseMainWindow` and
`Stop-Process` after a 2 s grace period. It must never leave `dwndo.exe` running.

- [ ] **Step 2: Build the v0.1 release**

Run in a Developer PowerShell (or prefix with the vcvars64 call):

```powershell
cargo build --release -p mdm-app
```

Expected: `target/release/dwndo.exe` exists.

- [ ] **Step 3: Run the baseline**

```powershell
pwsh -File tools/lab/measure-app.ps1 -Exe target/release/dwndo.exe -Seconds 60 -Out .superpowers/phase1-baseline.json
Get-Content .superpowers/phase1-baseline.json
```

Expected: valid JSON; `exe_bytes > 0`; `idle_private_ws_mb > 0`.

- [ ] **Step 4: Record it**

Create `docs/superpowers/reports/2026-12-15-phase1-baseline.md` with the machine, Windows
build, commit (`git rev-parse HEAD`), the JSON values in a table, and the exact command used.
State that this is the "never worse than v0.1" reference for section 14.

- [ ] **Step 5: Commit**

```powershell
git add tools/lab/measure-app.ps1 docs/superpowers/reports/2026-12-15-phase1-baseline.md
git commit -m "Record the v0.1 memory and size baseline"
```

---

### Task 2: Pin migration behavior before deleting anything

**Files:**
- Modify: `crates/app/src/settings.rs`
- Modify: `crates/app/src/store.rs`
- Test: inline `#[cfg(test)] mod tests` in both files

**Interfaces:**
- Consumes: `ListFile`, `Loaded`, `Settings`.
- Produces:
  - `pub const SCHEMA: u32 = 2;` in `settings.rs`
  - `#[serde(default)] pub schema: u32` as the first `Settings` field
  - `pub struct Migration { pub skipped_removed: usize, pub from_schema: u32 }`
  - `Loaded { ..., pub migration: Migration }`
  - `fn item_is_removed(v: &serde_json::Value) -> bool` returning true when the object has a
    non-null `torrent`, `video`, `gallery` or `remote` key.

- [ ] **Step 1: Write the failing migration test**

In `store.rs` tests:

```rust
#[test]
fn removed_kinds_are_skipped_and_plain_downloads_survive() {
    let json = br#"{
      "next_id": 9, "version": 2,
      "items": [
        {"id":1,"url":"https://example.com/a.zip","file_name":"a.zip","dest":"C:\\d\\a.zip","size":10,"downloaded":0,"status":"Queued","category":"Other","description":"","last_try":null,"error":null,"resumable":null},
        {"id":2,"url":"magnet:?xt=urn:btih:aa","file_name":"b","dest":"C:\\d","size":null,"downloaded":0,"status":"Stopped","category":"Other","description":"","last_try":null,"error":null,"resumable":null,"torrent":{}},
        {"id":3,"url":"https://youtube.com/watch?v=x","file_name":"c.mp4","dest":"C:\\d\\c.mp4","size":null,"downloaded":0,"status":"Stopped","category":"Other","description":"","last_try":null,"error":null,"resumable":null,"video":{}},
        {"id":4,"url":"https://example.com/g","file_name":"g","dest":"C:\\d","size":null,"downloaded":0,"status":"Stopped","category":"Other","description":"","last_try":null,"error":null,"resumable":null,"gallery":{}},
        {"id":5,"url":"magnet:?xt=urn:btih:bb","file_name":"e","dest":"C:\\d","size":null,"downloaded":0,"status":"Stopped","category":"Other","description":"","last_try":null,"error":null,"resumable":null,"remote":{}}
      ]
    }"#;
    let f = parse_bytes_for_test(json).expect("a list");
    assert_eq!(f.items.len(), 1);
    assert_eq!(f.items[0].id, 1);
    assert_eq!(f.migration.skipped_removed, 4);
    assert_eq!(f.next_id, 9);
}
```

Add a settings test:

```rust
#[test]
fn old_settings_default_to_schema_zero_and_new_ones_write_two() {
    let old: Settings = serde_json::from_str(r#"{"speed_limit_kb": 77}"#).unwrap();
    assert_eq!(old.schema, 0);
    assert_eq!(old.speed_limit_kb, 77);
    assert_eq!(serde_json::to_value(Settings::default()).unwrap()["schema"], 2);
}
```

- [ ] **Step 2: Run them and watch them fail**

Run: `cargo test -p mdm-app removed_kinds_are_skipped_and_plain_downloads_survive old_settings_default_to_schema_zero_and_new_ones_write_two`
Expected: FAIL — `schema`, `migration`, `parse_bytes_for_test` missing.

- [ ] **Step 3: Implement**

Add `schema` to `Settings` and `Default` (`schema: 0` so an old blob reads as 0; `Default::default()`
used by new installs must write `SCHEMA` — set `schema: SCHEMA` in `Default` and let the old-blob
test assert 0 because serde fills the missing field with `u32::default()`, not `Settings::default()`).
Add `Migration` and the JSON-key filter in `parse_bytes`; expose
`#[cfg(test)] fn parse_bytes_for_test` that calls the same function.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p mdm-app`
Expected: PASS, including the two new tests.

- [ ] **Step 5: Commit**

```powershell
git add crates/app/src/settings.rs crates/app/src/store.rs
git commit -m "Skip removed download kinds and version settings on load"
```

---

### Task 3: Remove the torrent feature from the app

**Files:**
- Delete: `crates/app/src/torrents.rs`, `crates/app/src/torrentdlg.rs`, `crates/app/src/torrentfiles.rs`
- Modify: `crates/app/src/main.rs`, `app.rs`, `model.rs`, `settings.rs`, `options.rs`, `dialogs.rs`, `help.rs`, `store.rs`

**Interfaces:**
- Consumes: `Item`, `Job`, `Settings`, `Cmd`, `App`.
- Produces: no `torrent`, magnet or torrent-settings path in the app; migration still skips the
  `torrent` JSON key (Task 2).

- [ ] **Step 1: Delete the modules and their `mod` lines**

Remove the three files and the three `mod` declarations in `main.rs`.

- [ ] **Step 2: Remove the state and wiring**

Delete `Item::torrent`, `TorrentSpec`, `Job::Torrent`, `App::torrent_dlg`, `torrent_settings`,
`add_trackers`, `torrent_files`, `torrent_resync`, `torrent_idle_since`, `accountant`,
`account_at`, `account_saved`, the torrent speed fields, `Cmd` variants that only open torrent
UI, the torrent branches in `start`, `poll`, `open_item`, `run`, drag/drop and the tray menu,
the torrent settings pages and menu entries, and every `settings.torrent_*` /
`settings.debrid_torrents` use. Let `cargo check -p mdm-app` list the rest; fix each error by
deleting the torrent-only path, not by stubbing it.

- [ ] **Step 3: Verify no torrent path remains**

```powershell
rg -n "mdm_torrent|crate::torrents|TorrentSpec|torrent_dlg|torrent_settings" crates/app/src
```

Expected: no output. `torrent` remains only in the migration key list and comments that say it
is skipped.

- [ ] **Step 4: Run the app tests**

Run: `cargo test -p mdm-app`
Expected: PASS; the Task 2 migration test still passes.

- [ ] **Step 5: Commit**

```powershell
git add -A crates/app/src
git commit -m "Remove the torrent UI and torrent download path"
```

---

### Task 4: Remove debrid and phone remote control

**Files:**
- Delete: `crates/app/src/debrid.rs`, `crates/app/src/remote.rs`
- Modify: `crates/app/src/main.rs`, `app.rs`, `model.rs`, `settings.rs`, `options.rs`, `help.rs`, `store.rs`

**Interfaces:**
- Consumes: `DebridAccount`, `RemoteSpec`, `Job::Remote`, remote pairing state.
- Produces: no debrid account, remote listener, QR pairing or remote settings path.

- [ ] **Step 1: Delete the modules and `mod` lines**

Remove `debrid.rs`, `remote.rs`, `mod debrid`, `mod remote`, and the `qrcodegen` dependency from
`crates/app/Cargo.toml`.

- [ ] **Step 2: Remove state and wiring**

Delete `DebridAccount`, `Item::remote`, `RemoteSpec`, `Job::Remote`, `App::remote_*` fields,
`Cmd`/options entries for accounts, pairing, remote port/listen, the debrid tick and the remote
torrent poll. Remove `settings.debrid_*` and `settings.remote_*`. The keychain references are
handled by the Task 11 sweep; do not call `secrets::forget_all()` here.

- [ ] **Step 3: Verify and test**

```powershell
rg -n "mdm_debrid|mdm_remote|crate::debrid|crate::remote|DebridAccount|RemoteSpec" crates/app/src
cargo test -p mdm-app
```

Expected: no matches; tests PASS.

- [ ] **Step 4: Commit**

```powershell
git add -A crates/app/src crates/app/Cargo.toml
git commit -m "Remove debrid accounts and phone remote control"
```

---

### Task 5: Remove video, gallery and helper-tool downloads

**Files:**
- Delete: `crates/app/src/videodlg.rs`, `playlistdlg.rs`, `gallerydlg.rs`, `helpers.rs`, `grabber.rs`
- Modify: `crates/app/src/main.rs`, `app.rs`, `model.rs`, `settings.rs`, `options.rs`, `dialogs.rs`, `help.rs`, `errors.rs`, `store.rs`

**Interfaces:**
- Consumes: `VideoSpec`, `GallerySpec`, `PackageTag`, `Job::Video`, `Job::Gallery`, `mdm_tools::video`, `mdm_tools::gallery`, `mdm_tools::pages`.
- Produces: `Job` has only `File(Download)`; no yt-dlp/ffmpeg/gallery-dl install or capture path.

- [ ] **Step 1: Delete the five modules and their `mod` lines**

- [ ] **Step 2: Remove state and wiring**

Delete the `Job` variants, `Item::video`, `Item::gallery`, `Item::package`, `VideoSpec`,
`GallerySpec`, `PackageTag`, `App::video_dlg`, `gallery_dlg`, `helpers`, the helper-offer
startup path, the video/gallery branches in `start`, `poll`, `open_item`, `run`, drag/drop and
the menus, `settings.video_*`, `settings.grabber_*`, `settings.helpers_offered`, and the
`mdm_tools::video|gallery|pages` calls. Keep `mdm-tools` for updates until Task 10.

- [ ] **Step 3: Verify and test**

```powershell
rg -n "VideoJob|GalleryJob|VideoSpec|GallerySpec|mdm_tools::video|mdm_tools::gallery|mdm_tools::pages" crates/app/src
cargo test -p mdm-app
```

Expected: no matches; tests PASS.

- [ ] **Step 4: Commit**

```powershell
git add -A crates/app/src
git commit -m "Remove video, gallery and helper-tool downloads"
```

---

### Task 6: Remove RSS feeds

**Files:**
- Delete: `crates/app/src/rss.rs`, `crates/app/src/rssdlg.rs`
- Modify: `crates/app/src/main.rs`, `app.rs`, `settings.rs`, `options.rs`, `help.rs`, `Cargo.toml`

**Interfaces:**
- Produces: no `rss.json`, feed store, rules or RSS settings; `roxmltree` and `regex` leave the app's dependencies.

- [ ] **Step 1: Delete the modules, `mod` lines and dependencies**

Remove `roxmltree` and `regex` from `crates/app/Cargo.toml` if no other app module uses them
(check with `rg "roxmltree|regex::" crates/app/src`).

- [ ] **Step 2: Remove state and wiring**

Delete `App::rss*` fields, `RssEvent`, the rss tick, the `rss.json` load/save, the feed settings
pages and menu entries, and every `settings.rss_*` field.

- [ ] **Step 3: Verify and test**

```powershell
rg -n "crate::rss|rssdlg|RssEvent|rss\.json" crates/app/src
cargo test -p mdm-app
```

Expected: no matches; tests PASS.

- [ ] **Step 4: Commit**

```powershell
git add -A crates/app/src crates/app/Cargo.toml
git commit -m "Remove RSS feeds and their rules"
```

---

### Task 7: Remove archive extraction

**Files:**
- Delete: `crates/app/src/extractq.rs`
- Modify: `crates/app/src/main.rs`, `app.rs`, `model.rs`, `settings.rs`, `options.rs`, `help.rs`, `Cargo.toml`

**Interfaces:**
- Produces: no extraction queue, auto-extract settings or `PackageTag` package path; `mdm-extract` leaves the app.

- [ ] **Step 1: Delete the module and `mod` line**

- [ ] **Step 2: Remove state and wiring**

Delete `App::extracts`, `Item::package`, the package/extract branches, `settings.extract_*`, the
Archive options page and menu entries, and the `mdm-extract` dependency.

- [ ] **Step 3: Verify and test**

```powershell
rg -n "extractq|mdm_extract|extract_auto|extract_delete|extract_subfolder" crates/app/src
cargo test -p mdm-app
```

Expected: no matches; tests PASS.

- [ ] **Step 4: Commit**

```powershell
git add -A crates/app/src crates/app/Cargo.toml
git commit -m "Remove archive extraction"
```

---

### Task 8: Remove theme files, sounds, `.ef2`, renderer picker and the drop target

**Files:**
- Delete: `crates/app/src/themefile.rs`, `crates/app/src/themeicons.rs`, `crates/app/src/droptarget.rs`
- Modify: `crates/app/src/main.rs`, `app.rs`, `settings.rs`, `options.rs`, `help.rs`, `renderer.rs`, `Cargo.toml`

**Interfaces:**
- Produces: built-in light/dark/system, interface scale and the automatic wgpu/glow fallback stay;
  no custom theme file, Base16/pywal, sound, `.ef2` or user renderer setting.

- [ ] **Step 1: Delete the modules and `mod` lines**

- [ ] **Step 2: Remove state and wiring**

Delete `Cmd::Theme`, `OpenThemesFolder`, `AddThemeFile`, `DrawWith`, `Export`, `Import`,
`ToggleDropTarget`, the sound settings and playback, the `.ef2` encoder/decoder path, the
themes folder and theme-file options pages, the drop-target window, and `App::drop_target`.
Keep `Cmd::InterfaceSize`, `ToggleDarkMode`, `ToggleAlwaysDark` and `renderer.rs`'s automatic
fallback.

- [ ] **Step 3: Verify and test**

```powershell
rg -n "themefile|themeicons|droptarget|Cmd::Theme|AddThemeFile|DrawWith|sounds\[" crates/app/src
cargo test -p mdm-app
```

Expected: no matches; tests PASS. A runtime start with a v0.1 settings blob still opens.

- [ ] **Step 4: Commit**

```sh
git add -A crates/app/src crates/app/Cargo.toml
git commit -m "Remove theme files, sounds, ef2 and the renderer picker"
```

---

### Task 9: Remove the headless server and MCP

**Files:**
- Delete: `crates/app/src/headless.rs`, `crates/mcp/` (whole crate)
- Modify: `crates/app/src/main.rs`, `crates/app/Cargo.toml`, `Cargo.toml`, `tools/installer/build.ps1`

**Interfaces:**
- Produces: `dwndo.exe` has no `--server` mode and no `dwndo-mcp.exe`; the CLI still works.

- [ ] **Step 1: Delete the module and crate, remove `mod headless` and the `headless::asked` dispatch**

- [ ] **Step 2: Remove the workspace member, `mdm-mcp` dependency and the `dwndo-mcp.exe` copy in `build.ps1`**

- [ ] **Step 3: Verify and test**

```powershell
rg -n "headless|mdm_mcp|dwndo-mcp" crates/app Cargo.toml tools/installer/build.ps1
cargo test -p mdm-app
```

Expected: no matches; tests PASS.

- [ ] **Step 4: Commit**

```sh
git add -A crates/app/src crates/app/Cargo.toml crates/mcp Cargo.toml tools/installer/build.ps1
git commit -m "Remove the headless server and MCP"
```

---

### Task 10: Remove the cut crates and trim `mdm-tools`

**Files:**
- Delete: `crates/torrent/`, `crates/debrid/`, `crates/remote/`, `crates/extract/`
- Modify: `Cargo.toml`, `Cargo.lock`, `crates/app/Cargo.toml`, `crates/cli/Cargo.toml`, `crates/tools/Cargo.toml`, `crates/tools/src/lib.rs`
- Delete from `crates/tools/src/`: `chosen.rs`, `ffmpeg.rs`, `gallery.rs`, `pages.rs`, `playlist.rs`, `relay.rs`, `resolve.rs`, `video.rs`
- Keep: `macos.rs`, `openpgp.rs`, `proc.rs`, `servers.rs`, `update.rs` and the crate root helpers

**Interfaces:**
- Produces: workspace members are the surviving crates only; `mdm-tools` exports the update
  checker, signature verification and server probing used by `help.rs`, `crash.rs`, `errors.rs`.

- [ ] **Step 1: Delete the four crate folders and remove their workspace dependencies**

Also remove `mdm-torrent`, `mdm-debrid`, `mdm-remote`, `mdm-extract` from `crates/app` and
`crates/cli`, and their `[workspace.dependencies]` lines.

- [ ] **Step 2: Trim `mdm-tools`**

Delete the listed modules and their `pub mod` lines; remove now-unused dependencies
(`gallery-dl`, `yt-dlp` keys, etc.) from `crates/tools/Cargo.toml`. Keep the `update`, `servers`,
`proc`, `openpgp` and `macos` paths. Let `cargo check --workspace` list what still references a
deleted module; remove those call sites (the app tasks above already removed the feature paths).

- [ ] **Step 3: Run the workspace tests**

Run: `cargo test --workspace`
Expected: PASS. The first build after the crate removal is slow; let it finish.

- [ ] **Step 4: Commit**

```sh
git add -A Cargo.toml Cargo.lock crates
git commit -m "Remove the torrent, debrid, remote, extract and MCP crates"
```

---

### Task 11: Finish settings migration and keychain cleanup

**Files:**
- Create: `crates/app/src/migrate.rs`
- Modify: `crates/app/src/main.rs`, `crates/app/src/app.rs`, `crates/app/src/store.rs`, `crates/app/src/secrets.rs`

**Interfaces:**
- Consumes: `Loaded { migration, settings, .. }`, `secrets::Vault`.
- Produces:
  - `pub fn run(loaded: &store::Loaded) -> Report` in `migrate.rs`
  - `pub struct Report { pub skipped_downloads: usize, pub removed_accounts: usize, pub from_schema: u32 }`
  - one `tracing::info!("migration: skipped {skipped_downloads} removed downloads, removed {removed_accounts} debrid accounts (schema {from_schema})")` line when anything changed
  - a targeted `Vault::forget_key(&self, key: &str) -> Result<(), Fault>` used only for
    `debrid/{n}` keys; never `forget_all` (site logins must survive)

- [ ] **Step 1: Write the failing migration test**

```rust
#[test]
fn migration_removes_debrid_keys_but_keeps_site_logins() {
    let vault = test_vault();
    vault.put("debrid/1", "secret-a");
    vault.put("login/1", "secret-b");
    let report = run_with(&vault, 3, 1, 0);
    assert_eq!(report.skipped_downloads, 3);
    assert_eq!(report.removed_accounts, 1);
    assert!(vault.get("debrid/1").is_none());
    assert_eq!(vault.get("login/1").as_deref(), Some("secret-b"));
}
```

Use the fake keychain the existing `secrets.rs` tests use; do not touch the real Credential Manager.

- [ ] **Step 2: Run it and watch it fail**

Run: `cargo test -p mdm-app migration_removes_debrid_keys_but_keeps_site_logins`
Expected: FAIL — `migrate` missing.

- [ ] **Step 3: Implement `migrate.rs` and call it once after `store::load()` in `App::new`**

`run` logs the single line, marks the settings for saving (so the schema and removed fields are
written back), and leaves unknown keys alone. It never deletes files. If the keychain is locked,
log a warning and leave the references for the next save's sweep.

- [ ] **Step 4: Run the tests**

Run: `cargo test -p mdm-app`
Expected: PASS.

- [ ] **Step 5: Commit**

```sh
git add -A crates/app/src
git commit -m "Migrate v0.1 settings and remove debrid keychain entries"
```

---

### Task 12: Trim the CLI to download commands

**Files:**
- Modify: `crates/cli/src/lib.rs` (commands and tests), `crates/cli/Cargo.toml`

**Interfaces:**
- Keep: `get`/`add`, `status`, `list`, `pause`, `resume`, `remove`, `limits` (and their existing aliases).
- Remove: `install-ytdlp`, `install-ffmpeg`, `install-gallery-dl`, `video-info`, `video-get`,
  `playlist-info`, `playlist-get`, `torrent-create`, `torrent-info`, `torrent-get`, `gallery-*`,
  debrid account flags.

- [ ] **Step 1: Write the failing parse test**

In `crates/cli/src/lib.rs` tests (clap exits with code 2 for an unknown subcommand; the
launcher only forwards the app's exit code, so test the parser directly, not the launcher):

```rust
#[test]
fn removed_commands_are_unknown_subcommands() {
    use clap::Parser;
    for cmd in ["torrent-get", "video-get", "install-ytdlp", "gallery-get"] {
        let err = Cli::try_parse_from(["dwndo", cmd]).expect_err(cmd);
        assert_eq!(err.kind(), clap::error::ErrorKind::InvalidSubcommand, "{cmd}");
        assert_eq!(err.exit_code(), 2, "{cmd}");
    }
}
```

- [ ] **Step 2: Run it and watch it fail**

Run: `cargo test -p mdm-cli removed_commands_are_unknown_subcommands`
Expected: FAIL — the commands parse successfully today.

- [ ] **Step 3: Delete the variants, handlers, imports and dependencies**

Remove `mdm-torrent` from `crates/cli/Cargo.toml`. Keep the `launched` path and the exit-code
contract. Update the `long_about` string to "downloads without the window".

- [ ] **Step 4: Run the CLI tests**

Run: `cargo test -p mdm-cli`
Expected: PASS, including `removed_commands_are_unknown_subcommands`.

- [ ] **Step 5: Commit**

```sh
git add -A crates/cli
git commit -m "Trim the command line to download commands"
```

---

### Task 13: Trim the installer

**Files:**
- Modify: `tools/installer/mdm.iss`, `tools/installer/build.ps1`, `tools/installer/languages.iss`
- Create: `tools/installer/check-scope.ps1`
- Modify: `.github/workflows/ci.yml`

**Interfaces:**
- Produces: `check-scope.ps1` exits 0 only when the installer has no `torrent`, `magnet` or
  `dwndo-mcp` token and still has the `browser` and `startup` tasks.

- [ ] **Step 1: Write `check-scope.ps1`**

It reads `mdm.iss` and `build.ps1`, fails on `torrent|magnet|dwndo-mcp` (case-insensitive), and
requires `Name: "browser"`, `Name: "startup"` and the native-messaging host registration.

- [ ] **Step 2: Run it against the current installer and watch it fail**

Run: `pwsh -File tools/installer/check-scope.ps1`
Expected: FAIL, naming the torrent task.

- [ ] **Step 3: Remove the torrent task, registry entries, uninstall cleanup and `dwndo-mcp.exe`**

Keep browser integration, start-with-Windows, desktop icon, portable ZIP and the `--forget-sign-ins`
uninstall hook. Remove the torrent/magnet associations and their `ForgetIfOurs` cleanup.

- [ ] **Step 4: Run the check and add it to CI**

Run: `pwsh -File tools/installer/check-scope.ps1`
Expected: PASS. Add the same command as a step in `.github/workflows/ci.yml` after the extension
checks.

- [ ] **Step 5: Commit**

```sh
git add -A tools/installer .github/workflows/ci.yml
git commit -m "Remove torrent and MCP entries from the installer"
```

---

### Task 14: Trim the browser extension

**Files:**
- Delete: `extension/video.js`
- Modify: `extension/manifest.json`, `extension/manifest.firefox.json`, `extension/manifest.safari.json`, `extension/background.js`, `extension/page.js`, `extension/popup.js`, `tools/extension/test.mjs`, `tools/extension/check-pack.mjs`

**Interfaces:**
- Produces: no video/gallery content script or message; direct-file capture, popup and native
  messaging still work.

- [ ] **Step 1: Write the failing packaging check**

Add to `tools/extension/check-pack.mjs`:

```js
const manifest = JSON.parse(readFileSync("extension/manifest.json", "utf8"));
const scripts = (manifest.content_scripts || []).flatMap((c) => c.js || []);
assert(!scripts.includes("video.js"), "video.js must not be packaged");
assert(scripts.includes("page.js"), "direct-file capture script must stay");
```

- [ ] **Step 2: Run it and watch it fail**

Run: `node tools/extension/check-pack.mjs`
Expected: FAIL — `video.js` is packaged.

- [ ] **Step 3: Remove the video content script, messages and UI**

Delete `video.js`, its `content_scripts` entry, the video/gallery message handlers in
`background.js`/`page.js`/`popup.js`, and the video locale strings. Keep the direct-file link
overlay and the native messaging handshake. If a removed permission (`scripting`, `proxy`) is no
longer used, remove it from all three manifests.

- [ ] **Step 4: Run the extension tests and packer**

Run: `node tools/extension/test.mjs; node tools/extension/check-pack.mjs`
Expected: PASS.

- [ ] **Step 5: Commit**

```sh
git add -A extension tools/extension
git commit -m "Remove the video overlay from the browser extension"
```

---

### Task 15: Update catalogs and documentation

**Files:**
- Modify: `i18n/en.tsv` (generated), `tools/i18n/extract.py` only if a sink is removed
- Delete: `docs/torrents.md`, `docs/torrent-security.md`, `docs/video.md`, `docs/galleries.md`, `docs/rss-feeds.md`, `docs/remote-control.md`, `docs/debrid.md`, `docs/themes.md`, `docs/link-grabber.md`, `docs/server.md`, `docs/ai-assistants.md`, `docs/automation-api.schema.json`
- Create: `docs/removed-in-v2.md`
- Modify: `docs/README.md`, `docs/options.md`, `docs/keyboard-shortcuts.md`, `README.md`, `CHANGELOG.md`

**Interfaces:**
- Produces: `python tools/i18n/extract.py` leaves `i18n/en.tsv` unchanged; docs describe only
  kept features and the migration behavior.

- [ ] **Step 1: Run the extractor**

Run: `python tools/i18n/extract.py`
Expected: `i18n/en.tsv` loses the removed strings. Commit the regenerated file.

- [ ] **Step 2: Remove or rewrite docs**

Delete the cut feature pages. Add `docs/removed-in-v2.md` listing every removed feature, the
one-time migration behavior (skipped records, kept files, removed keychain entries), and the
extension update requirement. Update links in `docs/README.md` and `README.md`; remove cut
settings from `docs/options.md` and cut shortcuts from `docs/keyboard-shortcuts.md`.

- [ ] **Step 3: Check the catalog**

Run: `python tools/i18n/extract.py --check`
Expected: PASS.

- [ ] **Step 4: Commit**

```sh
git add -A i18n docs README.md CHANGELOG.md
git commit -m "Update catalogs and docs for the v2 scope"
```

---

### Task 16: Measure, verify and report the slim core

**Files:**
- Create: `docs/superpowers/reports/2026-12-15-phase1-slim-core.md`

**Interfaces:**
- Consumes: `tools/lab/measure-app.ps1`, the Phase 1 baseline report.
- Produces: the Phase 1 exit report with before/after numbers and the remaining risks.

- [ ] **Step 1: Run the full verification**

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node tools/extension/test.mjs
node tools/extension/check-pack.mjs
pwsh -File tools/installer/check-scope.ps1
python tools/i18n/extract.py --check
```

Expected: all pass.

- [ ] **Step 2: Build and measure**

```powershell
cargo build --release -p mdm-app
pwsh -File tools/lab/measure-app.ps1 -Exe target/release/dwndo.exe -Seconds 60 -Out .superpowers/phase1-slim.json
```

If Inno Setup 6 is installed, run `pwsh -File tools/installer/build.ps1` and record the installer
and portable ZIP sizes from `target/dist/`.

- [ ] **Step 3: Write the report**

Include: what was removed; the migration behavior; test counts; `exe_bytes`, installer size,
idle private working set, idle CPU, start-to-window; the baseline comparison; anything that got
worse and why. State that the shell is still the v0.1 IDM-style UI and Phase 2 replaces it.

- [ ] **Step 4: Commit**

```sh
git add docs/superpowers/reports/2026-12-15-phase1-slim-core.md
git commit -m "Report the Phase 1 slim core exit"
```

---

## Phase 1 Exit Checklist

- [ ] `cargo test --workspace` passes.
- [ ] A v0.1 data folder opens: plain downloads load, removed records are skipped, no files are deleted.
- [ ] No removed feature appears in the app UI, settings, installer, extension or CLI help.
- [ ] `i18n/en.tsv` matches the code.
- [ ] Baseline and post-slim numbers are in the reports; the shell rebuild can start.
