# Contributing to DWNDO

Thanks for helping. DWNDO is a GPL-3.0-or-later project derived from Mister Download Manager; contributions are accepted under the same licence.

## Before you start

- Read `BUILD.md` and make sure the project builds and tests on your machine.
- For a bug, include the DWNDO version, Windows version, steps to reproduce and, when useful, the relevant log lines from `%APPDATA%\dwndo\logs`.
- For a feature, explain the user problem first. DWNDO values a small, reliable download manager over a long list of half-finished options.

## Development workflow

```powershell
cargo fmt --all
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Keep changes focused. Do not reformat unrelated code. New behaviour needs a test; bug fixes should include a regression test where practical.

## Code and UI conventions

- Match the surrounding Rust style and module layout.
- Visible strings go through the existing i18n catalog mechanism; do not hard-code user-facing text in new UI code without following the established pattern.
- The default theme is `crates/app/assets/themes/dwndo.toml`. Theme files change paint and metrics, not layout logic.
- Do not add IDM artwork, logos or branding. DWNDO must remain visually and legally independent.
- Preserve upstream copyright headers and GPL notices. New files are GPL-3.0-or-later and may carry `Copyright (C) 2026 Abir Studio`.

## Browser extension

- The Chromium key in `extension/manifest.json` fixes the unpacked extension ID used by the native messaging host. Do not replace it casually; changing it requires updating `UNPACKED_ID` in `crates/ipc/src/extension.rs` and the related tests.
- Firefox uses `dwndo@abirstudio.github.io`. Keep the native host manifest and the caller check in sync.
- Test with Chrome, Edge and Brave when changing capture or native messaging.

## Commits and pull requests

- Write short, imperative commit subjects.
- One logical change per pull request.
- Describe what you tested and on which Windows version.
- Do not include downloaded binaries, signing keys, certificates or personal data.

## Licence

By contributing you agree that your contribution is licensed under GPL-3.0-or-later and that you have the right to submit it. Do not copy code or assets from projects with incompatible licences.
