//! The download list on disk: DWNDO's own format, plus a reader for the `downloads.json` the
//! Mister Download Manager era wrote, so old lists open without the old code.

use std::path::{Path, PathBuf};

use dwn_do_model::{Download, DownloadId, Status};
use serde::{Deserialize, Serialize};

use crate::atomic::write_atomic;

/// The marker every list DWNDO writes carries.
const FORMAT: &str = "dwndo-list";
/// The list format written now.
const VERSION: u32 = 1;
/// The connections a new download gets when nothing says otherwise.
const DEFAULT_CONNECTIONS: usize = 8;

/// Why a list could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("the download list is damaged: {0}")]
    Damaged(#[from] serde_json::Error),
}

/// The download list as DWNDO saves it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedList {
    /// [`FORMAT`]: distinguishes it from an old list.
    #[serde(default)]
    pub format: String,
    /// The format's version.
    #[serde(default)]
    pub version: u32,
    /// The next id to give.
    #[serde(default)]
    pub next_id: u64,
    /// The downloads.
    #[serde(default)]
    pub items: Vec<Download>,
}

impl SavedList {
    pub fn new(next_id: u64, items: Vec<Download>) -> Self {
        Self {
            format: FORMAT.into(),
            version: VERSION,
            next_id,
            items,
        }
    }
}

/// What reading a list gave.
#[derive(Clone, Debug, Default)]
pub struct Loaded {
    /// The list.
    pub list: SavedList,
    /// It came from an old file, read as it is (not rewritten).
    pub legacy: bool,
    /// Records of removed kinds that were skipped (their files are untouched).
    pub skipped: usize,
    /// An old file's settings blob, kept as it was for the migration.
    pub settings: Option<serde_json::Value>,
    /// An old file's queues, kept as they were.
    pub queues: Vec<serde_json::Value>,
}

/// Read a list: DWNDO's, or the old one's. A missing file is an empty list.
pub fn load(path: &Path) -> Result<Loaded, StorageError> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Loaded::default()),
        Err(e) => return Err(e.into()),
    };
    // DWNDO's own, or the old one's: the marker decides.
    let value: serde_json::Value = serde_json::from_slice(&bytes)?;
    if value.get("format").and_then(|f| f.as_str()) == Some(FORMAT) {
        let list: SavedList = serde_json::from_value(value)?;
        return Ok(Loaded {
            list,
            ..Loaded::default()
        });
    }
    legacy(value)
}

/// Write the list safely.
pub fn save(path: &Path, list: &SavedList) -> Result<(), StorageError> {
    write_atomic(path, &serde_json::to_vec_pretty(list)?)?;
    Ok(())
}

/// One row of the old file: the fields DWNDO uses, and the removed kinds' markers.
#[derive(Deserialize)]
struct LegacyItem {
    id: u64,
    url: String,
    #[serde(default)]
    file_name: String,
    #[serde(default)]
    dest: PathBuf,
    #[serde(default)]
    size: Option<u64>,
    #[serde(default)]
    downloaded: u64,
    #[serde(default)]
    status: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    error: Option<String>,
    // Any of these makes it a record of a removed kind: skipped.
    #[serde(default)]
    torrent: Option<serde_json::Value>,
    #[serde(default)]
    video: Option<serde_json::Value>,
    #[serde(default)]
    gallery: Option<serde_json::Value>,
    #[serde(default)]
    remote: Option<serde_json::Value>,
}

impl LegacyItem {
    /// A record of a removed kind (torrent, video, gallery, remote)?
    fn removed(&self) -> bool {
        self.torrent.is_some()
            || self.video.is_some()
            || self.gallery.is_some()
            || self.remote.is_some()
    }

    /// The kept ones, as DWNDO's own download. The old statuses map onto the new ones: a
    /// download that ran when the file was written is queued again, never still running.
    fn into_download(self) -> Option<Download> {
        let host = url::Url::parse(&self.url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_owned))
            .unwrap_or_default();
        let name = if self.file_name.is_empty() {
            self.dest
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        } else {
            self.file_name
        };
        let folder = self.dest.parent().map(Path::to_owned).unwrap_or_default();
        Some(Download {
            id: DownloadId(self.id),
            url: self.url,
            name,
            host,
            folder,
            size: self.size,
            downloaded: self.downloaded,
            speed: 0.0,
            connections: DEFAULT_CONNECTIONS,
            status: status_of(&self.status),
            segments: Vec::new(),
            description: self.description,
            error: self.error,
            elapsed: 0.0,
        })
        .filter(|d| !d.url.is_empty())
        .map(|mut d| {
            if d.name.is_empty() {
                d.name = "download".into();
            }
            d
        })
    }
}

/// The old status names, onto the new ones.
fn status_of(saved: &str) -> Status {
    match saved {
        "Complete" => Status::Complete,
        "Error" => Status::Error,
        "Stopped" => Status::Paused,
        // "Queued", "Downloading" (nothing runs at load) and anything unknown.
        _ => Status::Queued,
    }
}

/// The old file's wrapper: the list, and what DWNDO keeps untouched for the migration.
#[derive(Deserialize, Default)]
struct LegacyFile {
    #[serde(default)]
    next_id: u64,
    #[serde(default)]
    items: Vec<LegacyItem>,
    #[serde(default)]
    settings: serde_json::Value,
    #[serde(default)]
    queues: Vec<serde_json::Value>,
}

/// Read the old format out of its parsed value.
fn legacy(value: serde_json::Value) -> Result<Loaded, StorageError> {
    let file: LegacyFile = serde_json::from_value(value)?;
    let mut skipped = 0;
    let mut items = Vec::new();
    let mut next_id = file.next_id;
    for item in file.items {
        if item.removed() {
            skipped += 1;
            continue;
        }
        next_id = next_id.max(item.id + 1);
        if let Some(d) = item.into_download() {
            items.push(d);
        }
    }
    let settings = match file.settings {
        serde_json::Value::Null => None,
        v => Some(v),
    };
    Ok(Loaded {
        list: SavedList {
            format: String::new(),
            version: 0,
            next_id,
            items,
        },
        legacy: true,
        skipped,
        settings,
        queues: file.queues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_list_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("downloads.json");
        let list = SavedList::new(3, vec![Download::example(1), Download::example(2)]);
        save(&path, &list).unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.list, list);
        assert!(!loaded.legacy);
        assert_eq!(loaded.skipped, 0);
    }

    #[test]
    fn a_missing_file_is_an_empty_list() {
        let dir = tempfile::tempdir().unwrap();
        let loaded = load(&dir.path().join("none.json")).unwrap();
        assert_eq!(loaded.list, SavedList::default());
        assert!(!loaded.legacy);
    }

    #[test]
    fn the_old_file_loads_without_its_removed_kinds() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("downloads.json");
        std::fs::write(
            &path,
            r#"{
              "next_id": 9,
              "version": 2,
              "settings": {"schema": 2, "language": "de", "speed_limit_kb": 77},
              "queues": [{"name": "Main download queue", "ids": [1, 2]}],
              "items": [
                {"id": 1, "url": "https://example.com/a.zip", "file_name": "a.zip",
                 "dest": "C:\\dl\\a.zip", "size": 100, "downloaded": 100, "status": "Complete"},
                {"id": 2, "url": "magnet:?xt=urn:btih:aa", "file_name": "b", "dest": "C:\\dl\\b",
                 "status": "Stopped", "torrent": {}},
                {"id": 3, "url": "https://example.com/v", "file_name": "v.mp4", "dest": "C:\\dl\\v.mp4",
                 "status": "Downloading", "video": {"page": "https://example.com/v"}},
                {"id": 4, "url": "https://example.com/g", "file_name": "g.jpg", "dest": "C:\\dl\\g.jpg",
                 "status": "Queued", "gallery": {}},
                {"id": 5, "url": "https://example.com/r", "file_name": "r.bin", "dest": "C:\\dl\\r.bin",
                 "status": "Error", "remote": {}},
                {"id": 6, "url": "https://example.com/b.iso", "dest": "C:\\dl\\b.iso",
                 "status": "Stopped", "error": "connection reset"}
              ]
            }"#,
        )
        .unwrap();
        let loaded = load(&path).unwrap();
        assert!(loaded.legacy);
        assert_eq!(loaded.skipped, 4, "torrent, video, gallery, remote");
        let items = &loaded.list.items;
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id, DownloadId(1));
        assert_eq!(items[0].status, Status::Complete);
        assert_eq!(items[0].folder, PathBuf::from(r"C:\dl"));
        assert_eq!(items[0].size, Some(100));
        assert_eq!(items[1].id, DownloadId(6));
        assert_eq!(
            items[1].name, "b.iso",
            "named from its path when the file has no name"
        );
        assert_eq!(items[1].status, Status::Paused);
        assert_eq!(items[1].error.as_deref(), Some("connection reset"));
        assert_eq!(loaded.list.next_id, 9);
        assert_eq!(
            loaded
                .settings
                .as_ref()
                .and_then(|s| s.get("speed_limit_kb")),
            Some(&serde_json::json!(77)),
            "the settings are kept for the migration"
        );
        assert_eq!(loaded.queues.len(), 1);
        // Reading it never rewrites it.
        let before = std::fs::read(&path).unwrap();
        load(&path).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[test]
    fn a_damaged_file_is_an_error_and_is_not_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("downloads.json");
        std::fs::write(&path, b"{broken").unwrap();
        assert!(matches!(load(&path), Err(StorageError::Damaged(_))));
        assert_eq!(std::fs::read(&path).unwrap(), b"{broken");
    }
}
