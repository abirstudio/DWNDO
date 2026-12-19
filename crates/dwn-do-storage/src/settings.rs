//! DWNDO's settings on disk: its own file, and a reader for the kept fields of the old
//! settings blob (which lived inside the old download list).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::atomic::write_atomic;

/// What DWNDO keeps between runs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The interface language (a catalog code), if chosen.
    pub language: Option<String>,
    /// Where new downloads go; none: the user's Downloads folder.
    pub download_dir: Option<PathBuf>,
    /// Connections per download.
    pub max_connections: u32,
    /// Downloads that may run at once.
    pub max_active: usize,
    /// The speed limit in KB/s for all downloads; 0 is no limit.
    pub speed_limit_kb: u64,
    /// Ask before a download is removed.
    pub confirm_remove: bool,
    /// When removing: also delete the file.
    pub remove_files: bool,
    /// After a download completes: open its file.
    pub open_file_on_complete: bool,
    /// After a download completes: show its folder, the file selected.
    pub open_folder_on_complete: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: None,
            download_dir: None,
            max_connections: 8,
            max_active: 3,
            speed_limit_kb: 0,
            confirm_remove: true,
            remove_files: false,
            open_file_on_complete: false,
            open_folder_on_complete: false,
        }
    }
}

impl Settings {
    /// The kept fields of a v0.1 settings blob; the rest is ignored.
    pub fn from_legacy(value: &serde_json::Value) -> Self {
        let mut s = Settings {
            language: value
                .get("language")
                .and_then(|v| v.as_str())
                .map(str::to_owned),
            max_connections: value
                .get("max_connections")
                .and_then(|v| v.as_u64())
                .map_or(8, |n| n.clamp(1, 128) as u32),
            speed_limit_kb: value
                .get("speed_limit_kb")
                .and_then(|v| v.as_u64())
                .unwrap_or(0),
            confirm_remove: value
                .get("confirm_delete")
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
            remove_files: value
                .get("delete_files_too")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            ..Settings::default()
        };
        // The old categories each had a folder; General's is where plain downloads went.
        if let Some(rows) = value.get("category_dirs").and_then(|v| v.as_array()) {
            for row in rows {
                let pair = row.as_array();
                let key = pair.and_then(|p| p.first()).and_then(|k| k.as_str());
                let dir = pair.and_then(|p| p.get(1)).and_then(|d| d.as_str());
                if let (Some("General"), Some(dir)) = (key, dir) {
                    s.download_dir = Some(PathBuf::from(dir));
                }
            }
        }
        s
    }

    /// Read them from `path`: a missing or damaged file gives the defaults.
    pub fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    /// Write them safely.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        write_atomic(path, &bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        assert_eq!(
            Settings::load(&path),
            Settings::default(),
            "missing: defaults"
        );
        let s = Settings {
            download_dir: Some(PathBuf::from(r"D:\Files")),
            max_active: 5,
            speed_limit_kb: 512,
            ..Settings::default()
        };
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);
        std::fs::write(&path, b"{broken").unwrap();
        assert_eq!(
            Settings::load(&path),
            Settings::default(),
            "damaged: defaults"
        );
    }

    #[test]
    fn the_old_blob_keeps_what_v2_has() {
        let old = serde_json::json!({
            "schema": 1,
            "language": "de",
            "max_connections": 16,
            "speed_limit_kb": 77,
            "speed_limit_on": true,
            "confirm_delete": false,
            "delete_files_too": true,
            "category_dirs": [["Compressed", "D:\\C"], ["General", "D:\\In"]],
            "torrent_settings": {"share": true},
            "debrid_accounts": [{"service": "real-debrid"}]
        });
        let s = Settings::from_legacy(&old);
        assert_eq!(s.language.as_deref(), Some("de"));
        assert_eq!(s.max_connections, 16);
        assert_eq!(s.speed_limit_kb, 77);
        assert!(!s.confirm_remove);
        assert!(s.remove_files);
        assert_eq!(s.download_dir, Some(PathBuf::from(r"D:\In")));
        assert_eq!(
            Settings::from_legacy(&serde_json::json!({})),
            Settings::default()
        );
    }
}
