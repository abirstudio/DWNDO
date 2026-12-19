# Decisions

Architecture decisions for the independent DWNDO migration. Each one: what, why, the alternatives, what it costs if wrong. Status: **accepted**, **proposed** (waiting for the owner), **pending** (needs information), **rejected**.

## D-001 - Keep egui/eframe for the desktop UI

Accepted (the migration brief says to keep the existing egui direction unless there is a compelling technical reason). The approved UI is egui; replacing it would mean redesigning what the owner approved. Cost if wrong: stuck with egui's manual layout for Fluent details.

## D-002 - Migrate in place (strangler), not in a new repository

Proposed. The workspace keeps the old app running while DWNDO-owned crates are built beside it; the old code is removed only after the new implementation passes the same tests. Alternatives: a fresh repo (throws away the approved UI and the test server), a big-bang rewrite (no working app for months). Cost if wrong: two implementations in one tree for a while, which the matrix tracks.

## D-003 - Which UI is the baseline?

**Pending - owner's answer needed.** Two candidates exist in this repository:
- The shipped IDM-style egui UI (`crates/app`, ~53k lines, the 0.1.0 release).
- The Graphite Drawer shell prototype (`crates/spike`, ~4k lines, approved 2026-12-17 as the v2 direction).

The brief says "preserve the existing UI/UX" and "do not redesign". Those mean different things depending on which one is meant. Cost if wrong: weeks of UI work on the wrong baseline.

## D-004 - The license stays GPL-3.0-or-later

Proposed. The project is GPL-3.0-or-later today and MDM-derived code stays GPL regardless of what is added. "Independent code" removes MDM code, not the GPL obligations of what remains, and DWNDO itself was published under GPL. Alternatives: aim to relicense later (only possible once no MDM-derived file remains - a legal review, not a code decision). Cost if wrong: the project's license story differs from what the owner wants.

## D-005 - Independence means no MDM code in DWNDO-owned crates

Accepted as the definition of the goal. New DWNDO crates are written fresh; they may use third-party libraries but not copy MDM implementation (the brief forbids superficial renames too). The old code is removed after replacement.

## D-006 - Data compatibility is a product decision

Proposed: the download list and settings keep loading (`downloads.json`, schema 2, the v0.1 migration already shipped), and finished files are never touched. Whether *unfinished* v0.1 downloads must resume on the new engine (`.mdm.json` state) is **pending**: it is the hardest compatibility constraint and the owner must say if it is required.

## D-007 - The test suite is the migration's oracle

Accepted. The 602 passing tests (13 ignored) and the extension checks are what proves a replacement matches the old behavior. Tests written for MDM code follow the behavior, not the file: when a feature is reimplemented, its tests move to the DWNDO crate and must pass before the old code is deleted.

## D-008 - Windows first

Accepted. Windows 10/11 x64 is the shipped target. The Unix code path is untested here and is removed or deferred until the end (Phase 5).

## D-009 - Crate naming

Proposed: the brief's `dwn-do-*` names for the new crates (`dwn-do-model`, `dwn-do-events`, `dwn-do-engine`, `dwn-do-transport`, `dwn-do-storage`, `dwn-do-scheduler`, `dwn-do-platform`, `dwn-do-testing`), with the mapping to today's crates in `ARCHITECTURE.md`. The old `mdm-*` names disappear with the old crates. Cost if wrong: renaming later is mechanical.

## D-010 - No fake implementations

Accepted (also the brief's rule). A UI control that loses its backend keeps its appearance with a clear disabled state or an honest message, never a placeholder success.

## D-011 - The v2 slim-core work is the starting point, not wasted

Accepted. The Phase 1 removals (torrents, debrid, remote, RSS, extraction, video/gallery, MCP, headless) shrink the surface the migration must replace: less MDM code to rewrite, the same product goal. The old v2 spec's "keep the engine" decision (spec 8.3) is **superseded** by the owner's brief of 2026-12-19.
