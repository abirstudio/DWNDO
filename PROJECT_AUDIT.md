# PROJECT_AUDIT

An honest record of what DWNDO 0.1.0 is, what changed from upstream, what was verified, and what remains open. It is written for maintainers and reviewers, not as marketing.

## 1. Provenance

| Item | Value |
| --- | --- |
| Upstream | [Mister Download Manager](https://github.com/anefzaoui/misterdownloadmanager) |
| Upstream version | v0.5.2 (stable tag) |
| Upstream commit | `605a0c7` |
| Upstream licence | GPL-3.0-or-later |
| Upstream author | Ahmed Nefzaoui and contributors |
| DWNDO repository | https://github.com/abirstudio/DWNDO |
| DWNDO version | 0.1.0 |
| Baseline commit | `9620829 Import Mister Download Manager v0.5.2 (GPL-3.0-or-later)` |

The working tree was created from the v0.5.2 tag, not from moving upstream `HEAD`. The baseline commit contains the untouched upstream source, so every DWNDO change is visible in history.

## 2. What was changed

### Product identity

- Binaries: `dwndo.exe`, `dwndo-cli.exe`, `dwndo-nmhost.exe`, `dwndo-mcp.exe`.
- Data folder: `%APPDATA%\dwndo`; portable mode uses `data` beside the executable.
- Native messaging host: `com.abirstudio.dwndo.host`; Firefox add-on ID `dwndo@abirstudio.github.io`.
- Installer AppId: `E52E9409-4A0C-4543-AC8F-D8AAFD03F153`, publisher Abir Studio.
- Visible strings, registry values, window titles, About/Help links, update endpoint and docs now name DWNDO and the Abir Studio repository.

### Look

- Added `crates/app/assets/themes/dwndo.toml`, a derived theme with light and dark palettes, rounded controls and roomier rows.
- Registered it as the first built-in theme and the default (`theme = "dwndo"`, `always_dark = true`).
- Generated a placeholder DWNDO icon set from `art/DWNDO.png`; the upstream artwork and icon files were removed.

### Browser extension

- Replaced the upstream Chromium manifest key with a newly generated DWNDO key, so the unpacked extension ID is owned by this project.
- Removed upstream store IDs and store-page links until DWNDO has its own listings.
- Native host manifests and caller checks use the new extension ID and Firefox ID.

### Repository

- Removed the upstream website, site translations, marketing imagery, contributor artwork, Docker files and upstream-only workflows.
- Replaced the README and changelog; added BUILD, PROJECT_AUDIT, THIRD_PARTY_NOTICES and rewritten SECURITY/CONTRIBUTING/ATTRIBUTION.
- Kept the upstream user guide in `docs/` and repointed in-app help to the repository's Markdown pages.

## 3. What was verified

The following commands were run in this working tree:

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | pass |
| `cargo check -p mdm-app -p mdm-nmhost -p mdm-cli -p mdm-mcp` | pass (MSVC) |
| `cargo test --workspace` | pass (MSVC) |
| `cargo clippy --workspace --all-targets -- -D warnings` | pass (MSVC) |
| `node tools/extension/test.mjs` | 69 checks pass |
| `node tools/extension/check-pack.mjs` | pass |
| Release build and installer | see section 6 |

Manual checks performed or still required are listed in section 6. Anything not listed as verified is not claimed as tested.

## 4. Security review

- The application is local: no account, no telemetry, no analytics. Download metadata and logs stay in the data folder.
- Update checks contact the GitHub Releases API. The inherited updater only applies a release whose checksum list carries the signing key compiled into the updater; DWNDO 0.1.0 is published unsigned, so automatic replacement is inactive until a DWNDO release key is provisioned and the public key is replaced. **Check for updates** still reads the latest release notes.
- Native messaging accepts only the extension origins/IDs compiled into the host.
- The installer defaults to per-user installation and does not request administrator rights unless the user chooses an all-users install.
- Third-party Rust dependencies and asset licences are recorded in `THIRD_PARTY_NOTICES.md` and `ATTRIBUTION.md`.
- The release workflow uses least-privilege `permissions` and pinned action commits.

## 5. Test and lint results

This section is updated from the actual command output before the release is tagged.

- Formatting: pass.
- Compile: pass with the MSVC toolchain.
- Workspace tests: pass (300 unit tests in `mdm-app` plus the other crates' suites; integration tests that need a desktop, browser, signing key or network are `#[ignore]` as in upstream).
- Clippy with `-D warnings`: pass.
- Browser extension: 69 logic checks pass against fake Firefox and Chrome APIs; the packaged Chromium ZIP, Firefox XPI and store ZIP pass `check-pack.mjs`.

## 6. Release verification

Checked on locally built 0.1.0 artifacts on 2026-12-13, on Windows 11 x64 with the MSVC release build:

- `cargo fmt --all -- --check`, `cargo check --workspace` and
  `cargo clippy --workspace --all-targets -- -D warnings` pass. `cargo test --workspace` passes:
  817 tests passed, 0 failed, 20 ignored (the ignored tests open app windows, ask live DNS or debrid services, or need optional helpers). The extension checks pass (69).
- Installer: a silent per-user install without administrator rights into a temporary folder
  exited 0 and wrote `dwndo.exe`, `dwndo-cli.exe`, `dwndo-nmhost.exe`, `dwndo-mcp.exe`, the
  Chromium and Firefox extension files, `LICENSE.txt` and `ATTRIBUTION.txt`. It created the
  HKCU uninstall entry (version 0.1.0, publisher Abir Studio) and native-messaging registrations
  for Chrome, Chromium, Edge, Brave and Firefox pointing into the install folder. The installed
  app started headless, wrote `logs\mdm.log` and its command channel. A silent uninstall exited
  0 and removed the install folder, the uninstall entry and every native-messaging key; it did
  not touch the profile data folder.
- Portable ZIP: entries use forward slashes under one `DWNDO-0.1.0-portable` folder; it contains
  all four programs, the extension, the licence files and the `data` folder. The app ran
  headless in portable mode, wrote `data\logs\mdm.log` and `data\ipc.json`, and left
  `%APPDATA%\dwndo` absent. Data persisted across a restart.
- Real download through the app: a 32 MiB file from a throttled local HTTP server was added with
  `/d ... /n`, detected as `sample.bin`, paused at 3 MiB (no further progress for 2 seconds),
  resumed, and completed. Its SHA-256 matched the source. `/exit` and a restart kept the
  completed entry and file.
- Real download through `dwndo-cli`: a 2 MiB file from a local HTTP server completed with a
  `done` event, and its SHA-256 and size matched the source.
- Program metadata: x64 PE, ProductName DWNDO, FileVersion 0.1.0, CompanyName Abir Studio,
  copyright naming Abir Studio.
- `SHA256SUMS.txt` matches the installer and the portable ZIP. Local build:
  setup `ea375ece12b9cc2b0385678ea9e7077742aea488006caa3ee3b3e410f33c2a2d`,
  portable `fa98d91390b01c68c39622a9ee00b572c828c5d21586f951317e204916ccfa69`.
- The published `v0.1.0` GitHub release assets were downloaded again and checked on
  2026-12-13: `SHA256SUMS.txt` matches both files, the downloaded installer repeated the
  silent per-user install and uninstall above, and its app started headless. Release build:
  setup `53c173d6d0a59054f27fc72605ed1f88497205fe83259a72f7cb18e3fe97e759`,
  portable `6c8e70cc62fd005b0335bbc0e6d66461771e4b64af61587e5abad09504c7aa34`.

Not exercised before publishing:

- An interactive desktop pass on the release build: theme switching, tray icon behaviour,
  notifications, start with Windows, and browser right-click capture with a real Chrome/Edge
  profile. The automated window and extension tests cover the logic, but they are not a
  substitute for that pass.
- Installation on a clean Windows 10 machine; the local check ran on Windows 11.
- SmartScreen and Authenticode: the 0.1.0 artifacts are unsigned.
- Automatic updates: inactive, because no DWNDO release key is provisioned.
- The uninstaller's optional deletion of user data; the check above left no profile data.


## 7. Known limitations

- The icon is a placeholder; an official DWNDO icon is pending.
- Binaries are unsigned unless a code-signing certificate is configured, so Windows SmartScreen will warn on first run.
- The Chromium extension is distributed unpacked; Chrome Web Store and Firefox add-on listings do not exist yet, and the Firefox XPI is unsigned, so Firefox keeps it only as a temporary add-on.
- Automatic updates are inactive: the inherited updater verifies an upstream release key that DWNDO has not replaced yet.
- The release targets Windows 10/11 x64 only. Upstream Linux/macOS code paths remain in the source but are not part of this release.
- The upstream user guide still contains screenshots and text from upstream; visible product names were updated, but some illustrations show the inherited classic theme.
- Some inherited features (torrents, video helpers, remote control, MCP) are present but are not the focus of this release and were not exhaustively exercised.

## 8. Attribution

DWNDO is not affiliated with or endorsed by Ahmed Nefzaoui. Upstream copyright notices remain in the source and are repeated in `ATTRIBUTION.md`. DWNDO is distributed under GPL-3.0-or-later; corresponding source is this repository.
