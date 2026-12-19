# Third-Party Licenses

DWNDO's own code is licensed GPL-3.0-or-later (`Cargo.toml` → `workspace.package.license`). This file records what DWNDO uses from others, what each license requires, and how the list is kept true. It complements `ATTRIBUTION.md` (upstream and asset credits) and `THIRD_PARTY_NOTICES.md` (the bundled notices).

Status: Phase 0 audit - inventory started, final check runs at release (Phase 6).

## 1. Policy

- Every dependency must be license-compatible with GPL-3.0-or-later distribution.
- No dependency may bring code from Internet Download Manager or another download manager.
- MDM-derived code stays under GPL-3.0-or-later with its copyright notices until it is removed; removing it does not un-license the DWNDO code written on top of it.
- A dependency is added only with its license recorded here.

## 2. Rust crates (verified: `Cargo.lock` has 822 package entries)

The lockfile is the source of truth for versions. The expected license mix for this stack is permissive (MIT, Apache-2.0, BSD, ISC, MPL-2.0 for some transitive crates, Unicode-3.0 for ICU data). Each must be checked before a release with a license scanner over `cargo metadata`, for example:

```powershell
cargo install cargo-license --locked
cargo license --do-not-bundle
```

Any crate whose license is not permissive or GPL-compatible is a blocker and goes in this file with its finding.

## 3. Git dependencies (verified in the workspace `Cargo.toml`)

| Dependency | Source | Why |
|---|---|---|
| `craft-atomic`, `craft-i18n` | `storytold/craft-libs`, rev `1a11a489…` | i18n catalogs and atomic file writes |
| `egui`, `eframe`, `epaint`, `ecolor`, `emath`, `egui-winit`, `egui_glow`, `egui-wgpu`, `egui_extras` | `anefzaoui/egui`, rev `d110a3cc…` (patched) | The UI stack's fork, the same commits craft-libs uses |
| `winit` | `storytold/winit`, rev `a517b384…` (patched) | Window backend |

The egui fork is made by the upstream MDM author. It is a fork of egui (MIT/Apache-2.0), not MDM application code; it must be treated as a third-party dependency with its own license files, and the question "does DWNDO want to depend on the upstream author's fork of egui forever" is open (DECISIONS.md).

## 4. Bundled assets and data

| Asset | Where | License / credit |
|---|---|---|
| IP-to-country table (DB-IP Lite) | `crates/geo` data | CC BY 4.0, DB-IP - attribution required |
| Country flags | `crates/app/assets/flags` | Check the source of each set before release |
| UI icons (Fluent and others) | `crates/app/assets/icons` | Fluent UI System Icons: MIT; other sets to be checked |
| Fonts (family names in the UI) | embedded in the app | To be inventoried: each font's license must ship |
| DWNDO artwork | `art/` | Abir Studio (placeholder icon) |

## 5. Upstream

| Component | License |
|---|---|
| Mister Download Manager v0.5.2 (`605a0c7`) | GPL-3.0-or-later, Ahmed Nefzaoui and contributors |

Attribution is preserved in `ATTRIBUTION.md` and in the source notices.

## 6. Open licence questions

1. Does DWNDO want to stay on `anefzaoui/egui` and `storytold/winit` forks (verified) or move to released egui/winit? Moving is the cleaner long-term licence story but risks the approved UI's behavior.
2. Which icon and flag sets ship, and what do their licenses require?
3. Does DWNDO keep GPL-3.0-or-later, or aim to relicense once no MDM-derived code remains? See DECISIONS.md D-004.
