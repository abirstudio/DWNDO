//! DWNDO's storage: the download list on disk, safely, and the engine's resume state.
//!
//! DWNDO-owned code. It reads what the Mister Download Manager era wrote (a `downloads.json`
//! of the fork) without depending on that code's types, so old data opens and the old
//! implementation can go.

pub mod atomic;
pub mod list;
pub mod resume;
pub mod settings;

pub use atomic::write_atomic;
pub use list::{Loaded, SavedList, StorageError, load, save};
pub use resume::{ResumeState, resume_path};
pub use settings::Settings;
