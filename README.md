# DWNDO

<p align="center">
  <img src="docs/images/logo.png" alt="DWNDO" width="144">
</p>

<h3 align="center">DOWNLOAD DIFFERENT.</h3>

<p align="center">
  A premium, free download manager for Windows 10 and 11 (x64).<br>
  Built on the open-source engine of Mister Download Manager, restyled and reworked by Abir Studio.
</p>

<p align="center">
  <a href="https://github.com/abirstudio/DWNDO/releases/latest"><b>Download DWNDO 0.1.0</b></a>
  &nbsp;·&nbsp;
  <a href="BUILD.md">Build from source</a>
  &nbsp;·&nbsp;
  <a href="CHANGELOG.md">What's new</a>
</p>

---

## What it does

- **Fast HTTP/HTTPS downloads** with several connections per file, automatic retry and resume after a broken connection, a restart, or a reboot.
- **A real queue**: start, pause, cancel and reorder downloads; schedule them and limit how many run at once.
- **A live download list** with progress, speed, ETA, size and destination, plus search, filters and sorting.
- **Browser integration** for Chrome, Edge and Brave: right-click a link to send it to DWNDO, or let DWNDO catch downloads automatically. The native messaging host is installed with the app.
- **A premium dark interface** by default, with a violet accent, cyan highlights, rounded controls and roomier rows. The classic look, high contrast and the native look are still available in View → Theme.
- **Windows integration**: notification-area icon, close or minimize to tray, start with Windows (optional), notifications, file and folder shortcuts.
- **Installer and portable mode**: install for the current user without administrator rights, or unpack the portable ZIP and keep settings and history beside the program.
- **Your data stays local**: the download list, settings and logs live in `%APPDATA%\dwndo` (or the portable `data` folder). No account, no ads, no telemetry.

DWNDO also keeps the upstream engine's scheduler and command-line download commands. The next release (v2) narrows DWNDO to the download manager core: torrents, video and gallery downloads, debrid accounts, phone remote control, RSS feeds, archive extraction, MCP/automation and custom theme files are removed, with your old downloads and settings migrated on first start. See [docs/removed-in-v2.md](docs/removed-in-v2.md). The Windows 0.1.0 release is tested around the download-manager core described above.

## Download

The release ships two verified artifacts:

| File | What it is |
| --- | --- |
| `DWNDO-0.1.0-setup.exe` | Installer for Windows 10/11 x64. Per-user by default, so no administrator rights are needed. |
| `DWNDO-0.1.0-portable.zip` | Unzip anywhere and run `dwndo.exe`. The `data` folder beside it keeps settings and history local. |

Check `SHA256SUMS.txt` against the files you downloaded. The installer can register browser integration; portable mode intentionally does not write outside its folder, so browser integration needs the installer.

## Browser extension

The extension is bundled with the installer and the portable ZIP:

- **Chrome, Edge, Brave**: open `chrome://extensions`, turn on Developer mode, choose **Load unpacked**, and select the `extension/chromium` folder from the DWNDO install folder.
- **Firefox**: open `about:debugging#/runtime/this-firefox`, choose **Load Temporary Add-on**, and select `extension/dwndo-firefox.xpi`.

The extension uses native messaging to hand downloads to DWNDO. Its Chromium ID is fixed by the manifest key in this repository; the Firefox add-on ID is `dwndo@abirstudio.github.io`.

## Build and test

See [BUILD.md](BUILD.md) for prerequisites and the exact commands. In short:

```powershell
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
powershell -File tools/installer/build.ps1
```

## Project status

DWNDO 0.1.0 is the first public Abir Studio release. It is a rebrand of Mister Download Manager 0.5.2; the upstream engine, tests and user guide are retained and the product identity, theme, icons, installer and Windows release pipeline are new. See [PROJECT_AUDIT.md](PROJECT_AUDIT.md) for what was changed, what was tested and what is still inherited.

## Licence and attribution

DWNDO is free software under the **GNU General Public License v3.0 or later**. See [LICENSE](LICENSE).

It is derived from [Mister Download Manager](https://github.com/anefzaoui/misterdownloadmanager) by Ahmed Nefzaoui and contributors, also GPL-3.0-or-later. DWNDO is not affiliated with or endorsed by the upstream author. Upstream copyright notices are preserved. See [ATTRIBUTION.md](ATTRIBUTION.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

The DWNDO icon in this release is a placeholder made by Abir Studio; an official icon will replace it in a later release. No IDM artwork, logos or branding are used.
