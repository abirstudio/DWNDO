//! DWNDO's shell: the Graphite Drawer interface and its design system.
//!
//! DWNDO-owned code (D-003). The UI reads through [`backend::ShellBackend`] and knows nothing
//! of engines or storage formats.

pub mod app;
pub mod backend;
pub mod chrome;
pub mod downloads;
pub mod drawer;
pub mod fonts;
pub mod layout;
pub mod model;
pub mod paint;
pub mod theme;
pub mod win;
