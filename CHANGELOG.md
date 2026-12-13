# Changelog

All notable changes to DWNDO are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-13

The first public Abir Studio release, derived from Mister Download Manager 0.5.2 (GPL-3.0-or-later).

The installer and programs are unsigned: Windows SmartScreen may warn on first run. Automatic updates stay off until a DWNDO release key is provisioned and built into the updater.

### Added

- DWNDO product identity: `dwndo.exe`, `dwndo-cli.exe`, `dwndo-nmhost.exe` and `dwndo-mcp.exe`; data folder `%APPDATA%\dwndo`; native messaging host `com.abirstudio.dwndo.host`.
- New default **DWNDO** theme: deep charcoal surfaces, violet accent, cyan links, rounded controls and roomier rows. Ships in light and dark variants; dark is the default.
- New placeholder DWNDO icon set (16–256 px, `.ico` and extension icons), generated from `art/DWNDO.png` by `tools/icon/build_icon.py`.
- New Inno Setup AppId and Abir Studio publisher metadata, so DWNDO installs alongside the upstream application.
- New Chromium extension key and ID, generated for DWNDO; the upstream extension identity is not reused.
- Windows-only CI and release workflows with pinned action versions and least-privilege permissions.
- Project documentation: `BUILD.md`, `PROJECT_AUDIT.md`, `THIRD_PARTY_NOTICES.md`, and rewritten `README.md`, `ATTRIBUTION.md`, `SECURITY.md`, `CONTRIBUTING.md` and this changelog.

### Changed

- Renamed visible product text, window titles, registry values, installer messages, extension strings and documentation from the upstream name to DWNDO.
- Workspace version is now `0.1.0`; authors are Abir Studio.
- In-app Help, About and update checks point at `github.com/abirstudio/DWNDO`, not upstream.
- Browser extension packages are named `dwndo-chromium.zip`, `dwndo-firefox.xpi` and `dwndo-chrome-store.zip`.
- Installer signing tool identifier is `dwndosign`; build output keeps `DWNDO-<version>-*` names.

### Removed

- Upstream website, marketing pages, site translations, marketing screenshots tooling and contributor artwork.
- Upstream Chrome Web Store and Firefox add-on listings from the app and extension metadata (DWNDO has no store listing yet).

### Upstream

- Engine and application source: Mister Download Manager v0.5.2, commit `605a0c7`, GPL-3.0-or-later.
- Upstream copyright notices and attribution are preserved; see `ATTRIBUTION.md`.
