//! The engine's resume state beside a download's file: what is already written, so a later
//! start continues instead of beginning again. DWNDO's own format (`<file>.dwndo.json`), never
//! the old `.mdm.json` one.

use std::path::{Path, PathBuf};

use dwn_do_model::Segment;
use serde::{Deserialize, Serialize};

use crate::atomic::write_atomic;

/// What an unfinished download has on disk.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResumeState {
    /// The address it was downloading (the state belongs to this address, not to a reused name).
    pub url: String,
    /// The whole file's size.
    pub size: u64,
    /// Each range and how much of it is written.
    pub segments: Vec<Segment>,
}

/// The state file beside `file`: `name.ext.dwndo.json`.
pub fn resume_path(file: &Path) -> PathBuf {
    let mut name = file
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(".dwndo.json");
    file.with_file_name(name)
}

impl ResumeState {
    /// Read it, if there is one and it parses. A damaged one is ignored: the download starts over.
    pub fn load(file: &Path) -> Option<Self> {
        serde_json::from_slice(&std::fs::read(resume_path(file)).ok()?).ok()
    }

    /// Write it safely.
    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        write_atomic(&resume_path(file), &bytes)
    }

    /// The state is done with: the download completed or left the list.
    pub fn remove(file: &Path) {
        let _ = std::fs::remove_file(resume_path(file));
    }

    /// Bytes written in all.
    pub fn done(&self) -> u64 {
        self.segments.iter().map(|s| s.done).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segment(start: u64, end: u64, done: u64) -> Segment {
        Segment {
            start,
            end,
            done,
            active: false,
            speed: 0.0,
        }
    }

    #[test]
    fn round_trips_beside_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("movie.mkv");
        std::fs::write(&file, b"partial").unwrap();
        assert_eq!(ResumeState::load(&file), None, "nothing saved yet");
        let state = ResumeState {
            url: "https://example.com/movie.mkv".into(),
            size: 1000,
            segments: vec![segment(0, 499, 300), segment(500, 999, 100)],
        };
        state.save(&file).unwrap();
        assert!(resume_path(&file).ends_with("movie.mkv.dwndo.json"));
        assert_eq!(ResumeState::load(&file), Some(state.clone()));
        assert_eq!(state.done(), 400);
        ResumeState::remove(&file);
        assert_eq!(ResumeState::load(&file), None);
    }

    #[test]
    fn a_damaged_state_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.bin");
        std::fs::write(resume_path(&file), b"{not json").unwrap();
        assert_eq!(ResumeState::load(&file), None);
    }
}
