# Migration Matrix

Every significant component, what it is today, what happens to it, and in which phase. Status values: **keep** (stays, DWNDO-owned), **adapt** (kept with a DWNDO interface around it), **replace** (new DWNDO implementation, old removed after the new one passes), **remove**, **pending** (needs an owner decision).

Sources: the repository at commit `34fa466`, `docs/ARCHITECTURE.md` (inherited), `PROJECT_AUDIT.md`, this session's verification (fmt, clippy, 602 tests passed / 13 ignored, extension 51 checks, installer scope, i18n check).

| Component | Today | Origin | Decision | Phase | Risk |
|---|---|---|---|---|---|
| Download engine (`crates/engine`) | Segmented HTTP/FTP downloader, resume, proxy, DNS, speed limit | MDM | replace | 3 | High: resume state format, server-cap learning, integrity |
| Resume state (`.mdm.json`) | mdm-engine's format | MDM | pending | 3 | High: unfinished v0.1 downloads may not resume |
| Transport (reqwest/tokio usage) | Inside mdm-engine | MDM | replace | 3 | Medium: proxy/DNS behavior must match |
| IPC command channel (`crates/ipc`) | Local token-protected socket, single instance | MDM | replace | 2-3 | Medium: extension and CLI speak it |
| Data folder + capture rules | `mdm-ipc` | MDM | adapt | 2 | Low |
| Automation API types | `mdm-ipc::api` | MDM | adapt | 2 | Low: scripts depend on the JSON |
| App state machine (`app.rs`) | 248 KB, holds everything | MDM | adapt | 2-4 | High: UI behavior depends on it |
| UI painter (`winui.rs`, `chrome.rs`, `list.rs`, dialogs, options, progress) | egui widgets | MDM | replace: the shell built from the prototype becomes the UI; the legacy UI runs only until it covers it | 4 | High if the design changes: the approved design is the prototype's (D-003) |
| UI theme/palette (`theme.rs`, `palette.rs`) | DWNDO theme on the inherited theming code | MDM + DWNDO | adapt | 4 | Low |
| Settings (`settings.rs`) | Serialized JSON, schema 2 | MDM + DWNDO migration | replace storage, keep schema | 2 | Medium: user settings must load |
| Download list store (`store.rs`) | Atomic JSON writes, backups | MDM | replace | 2 | High: user data |
| Queue and scheduler | In `app` | MDM | replace | 3 | Medium |
| Speed limiter | Engine + UI | MDM | replace | 3 | Low |
| Secrets/keychain (`secrets.rs`) | Windows Credential Manager | MDM | adapt | 2 | Medium: debrid entries already migrated |
| Win32 layer (`win32.rs`) | 179 KB of platform calls | MDM | adapt | 2 | Medium |
| Unix layer (`unix.rs`) | 112 KB, untested on Windows release | MDM | remove or defer | 5 | Low for Windows |
| Crash reports (`crates/crash`) | Monitor + minidumps | MDM | adapt | 5 | Low |
| Geo (`crates/geo`) | DB-IP country table | MDM | adapt | 5 | Low: data is CC BY 4.0 |
| Tools (`crates/tools`) | update, servers, proc, openpgp | MDM | adapt | 5 | Low |
| Native messaging host (`crates/nmhost`) | Browser ↔ app bridge | MDM | replace | 4 | Medium: extension protocol |
| CLI (`crates/cli`) | get/resume/status/pause/start/remove/delete/api | MDM | adapt | 4 | Low: covered by tests |
| Browser extension | MV3 Chromium/Firefox/Safari | MDM + DWNDO identity | adapt | 4 | Medium: stores, signing |
| Installer (`tools/installer`) | Inno Setup 6, DWNDO metadata, v0.1 cleanup | MDM + DWNDO | keep | 6 | Low |
| i18n catalogs (`i18n/`) | 87 TSV files, craft-i18n | MDM texts + DWNDO | keep | 4 | Medium: new strings need translations |
| Test server (`crates/labserver`) | Range/FTP fault server | MDM | adapt into `dwn-do-testing` | 1-3 | Low |
| Test suite | 602 passed, 13 ignored | MDM mostly | keep as the migration's oracle | 1-6 | High if dropped: it is the only proof |
| Shell (`dwn-do-ui`, `dwndo-shell`) | Graphite Drawer | DWNDO | keep: promoted from `crates/spike` to `crates/dwn-do-ui` (D-003) | 4 | Low: it is DWNDO's own code |
| Backend boundary (`dwn-do-model::backend`) | `DownloadList`, `DownloadActions` traits | DWNDO | keep: the shell's only door to any backend | 1-4 | Low: object-safe, tested with a fake |
| Inherited docs (`docs/`) | User guide, architecture | MDM + DWNDO edits | adapt | 6 | Low |
| DWNDO docs (README, PROJECT_AUDIT, BUILD, this set) | DWNDO's | DWNDO | keep | - | None |
| `art/` (DWNDO artwork, placeholder icon) | Own | DWNDO | keep | 6 | Final icon open |

## What is already DWNDO's (verified)

- The Graphite Drawer prototype (`crates/spike`, 4,135 lines).
- The settings migration (`crates/app/src/migrate.rs`) and the v2 schema bump.
- The DWNDO theme, product identity, installer customization and Windows release pipeline.
- The extension identity (key, IDs, native host name), the DWNDO icon generator.
- The DWNDO documentation and the measurement script `tools/lab/measure-app.ps1`.
- All post-import cleanup (torrent, debrid, remote, RSS, extraction, video/gallery, MCP, headless, the theme-style removal).

## What is still MDM's (verified by the import commit `9620829`)

Every crate listed in `ARCHITECTURE.md` section 1 as MDM-derived, the UI code included. "Preserve the UI" and "100% independent" pull against each other for the UI: keeping the UI code as it is keeps MDM-derived code. The two honest options are in DECISIONS.md D-003.
