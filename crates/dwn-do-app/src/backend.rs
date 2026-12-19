//! The production backend: DWNDO's engine and storage behind the shell's boundary.
//!
//! The shell asks it through [`ShellBackend`] only; here the domain downloads are mapped onto
//! the shell's view rows, and the list is saved beside the engine's own resume state.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use dwn_do_engine::{Engine, Job};
use dwn_do_model::backend::DownloadList;
use dwn_do_model::{Download as Saved, DownloadEvent, DownloadId, Status as SavedStatus};
use dwn_do_storage::{ResumeState, SavedList, Settings};
use dwn_do_transport::Transport;
use dwn_do_ui::backend::{Preferences, ShellBackend};
use dwn_do_ui::model::{Download as View, Kind, Segment as ViewSegment, Status as ViewStatus};

/// How many speed samples the sparkline keeps (as the shell draws it).
const HISTORY: usize = 28;
/// How often a changed list is written while the app runs.
const SAVE_EVERY: Duration = Duration::from_secs(5);

/// The shell's backend for the real app.
pub struct RealBackend {
    engine: Engine,
    events: tokio::sync::mpsc::UnboundedReceiver<DownloadEvent>,
    /// Finished or failed downloads from the saved list: shown, not run.
    kept: Vec<Saved>,
    history: Vec<f32>,
    /// Where the list is saved.
    path: PathBuf,
    /// Where new downloads go.
    folder: PathBuf,
    /// The settings in force.
    settings: Settings,
    last_save: Instant,
    dirty: bool,
}

impl RealBackend {
    /// Open the saved list and continue what it left unfinished (the engine's resume state
    /// beside each file decides from where). New downloads go to the settings' folder, or to
    /// `default_folder` when they name none.
    pub fn open(path: PathBuf, default_folder: PathBuf) -> Self {
        let (engine, events) = Engine::new(Transport::new().expect("the HTTP transport starts"));
        let settings_path = path.with_file_name("settings.json");
        let has_settings = settings_path.exists();
        let mut settings = Settings::load(&settings_path);
        let mut kept = Vec::new();
        match dwn_do_storage::load(&path) {
            Ok(loaded) => {
                // The old settings lived inside the old list: read them once.
                if !has_settings && let Some(blob) = &loaded.settings {
                    settings = Settings::from_legacy(blob);
                    let _ = settings.save(&settings_path);
                }
                let items = tidy(loaded.list.items, &default_folder);
                // New rows continue after the saved ones: a restart never reuses ids.
                engine.set_next_id(items.len() as u64 + 1);
                for item in items {
                    match item.status {
                        SavedStatus::Complete | SavedStatus::Error => kept.push(item),
                        _ => {
                            if let Ok(url) = item.url.parse() {
                                engine.add(Job {
                                    url,
                                    folder: item.folder.clone(),
                                    name: Some(item.name.clone()),
                                    connections: item.connections,
                                });
                            }
                        }
                    }
                }
            }
            Err(e) => eprintln!("dwndo: the saved list was not read ({e}); starting empty"),
        }
        engine.set_max_active(settings.max_active);
        let folder = settings
            .download_dir
            .clone()
            .map(|d| resolved(&d, &default_folder))
            .unwrap_or(default_folder);
        Self {
            engine,
            events,
            kept,
            history: Vec::new(),
            path,
            folder,
            settings,
            last_save: Instant::now(),
            dirty: false,
        }
    }

    /// The settings in force.
    #[allow(dead_code)] // The Settings view reads this next.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Every download: the running ones and the kept ones, in id order.
    fn snapshot(&self) -> Vec<Saved> {
        let mut all = self.engine.downloads();
        all.extend(self.kept.iter().cloned());
        all.sort_by_key(|d| d.id);
        all
    }

    /// A row's file path.
    fn file_of(&self, id: u32) -> Option<PathBuf> {
        self.snapshot()
            .into_iter()
            .find(|d| d.id.0 as u32 == id)
            .map(|d| d.folder.join(&d.name))
    }

    /// Write the list now.
    pub fn save(&mut self) {
        let items = self.snapshot();
        let next_id = items.iter().map(|d| d.id.0).max().unwrap_or(0) + 1;
        match dwn_do_storage::save(&self.path, &SavedList::new(next_id, items)) {
            Ok(()) => self.dirty = false,
            Err(e) => eprintln!("dwndo: the list was not saved ({e})"),
        }
        self.last_save = Instant::now();
    }
}

impl Drop for RealBackend {
    fn drop(&mut self) {
        if self.dirty {
            self.save();
        }
    }
}

/// The saved rows made safe to run again: one row per file (the one that got furthest), fresh
/// ids in order, and folders made real (an old file could say `Downloads`, relative to nothing).
fn tidy(items: Vec<Saved>, default_folder: &Path) -> Vec<Saved> {
    let mut items = items;
    // The furthest copy first, so it is the one kept.
    items.sort_by_key(|d| std::cmp::Reverse(d.downloaded));
    let mut seen = HashSet::new();
    items.retain(|d| seen.insert((d.url.clone(), d.folder.clone())));
    items.sort_by_key(|d| d.id);
    for (n, d) in items.iter_mut().enumerate() {
        d.id = DownloadId(n as u64 + 1);
        d.folder = resolved(&d.folder, default_folder);
    }
    items
}

/// A folder as the app uses it: an empty one is `default_folder`, a relative one (old settings
/// could have `Downloads`) is under the user's home.
fn resolved(folder: &Path, default_folder: &Path) -> PathBuf {
    if folder.as_os_str().is_empty() {
        return default_folder.to_owned();
    }
    if folder.is_absolute() {
        return folder.to_owned();
    }
    std::env::var_os("USERPROFILE")
        .map(|home| PathBuf::from(home).join(folder))
        .unwrap_or_else(|| folder.to_owned())
}

/// The shell's view of one download.
fn view(d: &Saved) -> View {
    View {
        // The shell's ids are u32; they grow from 1 and never reach the wrap in practice.
        id: d.id.0 as u32,
        name: d.name.clone(),
        host: d.host.clone(),
        url: d.url.clone(),
        size: d.size.unwrap_or(0) as f64,
        nominal_speed: d.speed,
        cur_speed: d.speed,
        connections: d.connections,
        status: match d.status {
            SavedStatus::Queued => ViewStatus::Queued,
            SavedStatus::Downloading => ViewStatus::Downloading,
            SavedStatus::Paused => ViewStatus::Paused,
            SavedStatus::Complete => ViewStatus::Done,
            SavedStatus::Error => ViewStatus::Error,
        },
        kind: kind_of(&d.name),
        segments: d
            .segments
            .iter()
            .map(|s| ViewSegment {
                start: s.start as f64,
                end: s.end as f64,
                done: s.done as f64,
                active: s.active,
                speed: s.speed,
            })
            .collect(),
        elapsed: d.elapsed,
        error: d.error.clone(),
        jitter_seed: 0,
    }
}

/// The type chip: the file's extension, in the shell's few families.
fn kind_of(name: &str) -> Kind {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "iso" | "img" => Kind::Iso,
        "zip" | "7z" | "rar" | "tar" | "gz" | "xz" => Kind::Zip,
        "exe" | "msi" => Kind::Exe,
        _ => Kind::Other,
    }
}

impl ShellBackend for RealBackend {
    fn rows(&self) -> Vec<View> {
        self.snapshot().iter().map(view).collect()
    }

    fn get(&self, id: u32) -> Option<View> {
        self.snapshot()
            .iter()
            .find(|d| d.id.0 as u32 == id)
            .map(view)
    }

    fn count(&self, status: ViewStatus) -> usize {
        self.rows().iter().filter(|d| d.status == status).count()
    }

    fn any_active(&self) -> bool {
        self.rows()
            .iter()
            .any(|d| d.status == ViewStatus::Downloading)
    }

    fn total_speed(&self) -> f64 {
        self.engine.total_speed()
    }

    fn history(&self) -> &[f32] {
        &self.history
    }

    fn toggle_pause(&mut self, id: u32) {
        self.dirty = true;
        match self.get(id).map(|d| d.status) {
            // Running or still waiting for a slot: stop it (a waiting one leaves the line).
            Some(ViewStatus::Downloading | ViewStatus::Queued) => {
                self.engine.pause(DownloadId(id as u64))
            }
            // Paused or failed: continue (a failed one retries from its saved state).
            Some(_) => self.engine.resume(DownloadId(id as u64)),
            None => {}
        }
    }

    fn start(&mut self, id: u32) {
        self.dirty = true;
        self.engine.resume(DownloadId(id as u64));
    }

    fn remove(&mut self, id: u32) -> bool {
        self.dirty = true;
        if self.engine.remove(DownloadId(id as u64)) {
            return true;
        }
        let before = self.kept.len();
        if let Some(gone) = self
            .kept
            .iter()
            .position(|d| d.id.0 as u32 == id)
            .map(|i| self.kept.remove(i))
        {
            ResumeState::remove(&gone.folder.join(&gone.name));
        }
        self.kept.len() != before
    }

    fn advance(&mut self, _dt: f64) {
        while let Ok(event) = self.events.try_recv() {
            match event {
                DownloadEvent::Completed { path, .. } => {
                    self.dirty = true;
                    // The completion actions: the file first, the folder can always be shown.
                    if self.settings.open_file_on_complete {
                        let _ = open::that(&path);
                    } else if self.settings.open_folder_on_complete {
                        let _ = show_in_folder(&path);
                    }
                }
                DownloadEvent::Progress { .. } => {}
                _ => self.dirty = true,
            }
        }
        self.history.push(self.engine.total_speed() as f32);
        if self.history.len() > HISTORY {
            self.history.remove(0);
        }
        if self.dirty && self.last_save.elapsed() >= SAVE_EVERY {
            self.save();
        }
    }

    fn reset(&mut self) {
        // The real list is not a demo: there is nothing to start over.
    }

    fn add(&mut self, url: &str) -> Result<(), String> {
        let url: url::Url = url
            .trim()
            .parse()
            .map_err(|_| "Not a web address".to_string())?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err("Only http and https addresses can be downloaded".into());
        }
        self.engine.add(Job {
            url,
            folder: self.folder.clone(),
            name: None,
            connections: self.settings.max_connections as usize,
        });
        self.dirty = true;
        Ok(())
    }

    fn preferences(&self) -> Preferences {
        Preferences {
            max_active: self.settings.max_active,
            confirm_remove: self.settings.confirm_remove,
            remove_files: self.settings.remove_files,
            open_file_on_complete: self.settings.open_file_on_complete,
            open_folder_on_complete: self.settings.open_folder_on_complete,
        }
    }

    fn set_preferences(&mut self, prefs: Preferences) {
        self.settings.max_active = prefs.max_active;
        self.settings.confirm_remove = prefs.confirm_remove;
        self.settings.remove_files = prefs.remove_files;
        self.settings.open_file_on_complete = prefs.open_file_on_complete;
        self.settings.open_folder_on_complete = prefs.open_folder_on_complete;
        self.engine.set_max_active(prefs.max_active);
        if let Err(e) = self
            .settings
            .save(&self.path.with_file_name("settings.json"))
        {
            eprintln!("dwndo: the settings were not saved ({e})");
        }
    }

    fn open_file(&mut self, id: u32) -> Result<(), String> {
        let path = self.file_of(id).ok_or("No such download")?;
        if !path.exists() {
            return Err("The file is not there yet".into());
        }
        open::that(&path).map_err(|e| format!("Can't open {}: {e}", path.display()))
    }

    fn open_folder(&mut self, id: u32) -> Result<(), String> {
        let path = self.file_of(id).ok_or("No such download")?;
        show_in_folder(&path)
    }

    fn remove_files(&mut self, id: u32) -> bool {
        let Some(row) = self.snapshot().into_iter().find(|d| d.id.0 as u32 == id) else {
            return false;
        };
        let path = row.folder.join(&row.name);
        // A running download's file is open: the row goes and the file stays.
        let live = matches!(row.status, SavedStatus::Downloading | SavedStatus::Queued);
        self.dirty = true;
        let removed = if self.engine.remove(DownloadId(id as u64)) {
            true
        } else {
            let before = self.kept.len();
            self.kept.retain(|d| d.id.0 as u32 != id);
            self.kept.len() != before
        };
        if removed && !live {
            ResumeState::remove(&path);
            if let Err(e) = std::fs::remove_file(&path)
                && e.kind() != std::io::ErrorKind::NotFound
            {
                eprintln!("dwndo: {} was not deleted ({e})", path.display());
            }
        }
        removed
    }
}

/// Show `path` in its folder with the file selected (Windows' Explorer), or the folder itself.
fn show_in_folder(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let arg = format!("/select,\"{}\"", path.display());
        std::process::Command::new("explorer.exe")
            .raw_arg(arg)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Can't open the folder: {e}"))
    }
    #[cfg(not(windows))]
    {
        let dir = path.parent().unwrap_or(path);
        open::that(dir).map_err(|e| format!("Can't open the folder: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_maps_the_status_and_the_kind() {
        let d = Saved {
            status: SavedStatus::Error,
            error: Some("connection reset".into()),
            name: "movie.mkv".into(),
            ..dwn_do_model::Download::example(4)
        };
        let v = view(&d);
        assert_eq!(v.id, 4);
        assert_eq!(v.status, ViewStatus::Error);
        assert_eq!(v.error.as_deref(), Some("connection reset"));
        assert_eq!(v.kind, Kind::Other);
        assert_eq!(kind_of("setup.exe"), Kind::Exe);
        assert_eq!(kind_of("image.iso"), Kind::Iso);
        assert_eq!(kind_of("data.zip"), Kind::Zip);
        assert_eq!(v.segments.len(), d.segments.len());
    }

    #[test]
    fn a_saved_list_opens_with_kept_rows() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("downloads.json");
        let done = Saved {
            status: SavedStatus::Complete,
            ..dwn_do_model::Download::example(2)
        };
        dwn_do_storage::save(&path, &SavedList::new(3, vec![done])).unwrap();
        let mut backend = RealBackend::open(path.clone(), dir.path().to_owned());
        assert_eq!(
            backend.rows().len(),
            1,
            "the finished one is kept and shown"
        );
        assert_eq!(backend.count(ViewStatus::Done), 1);
        // Rows are renumbered from 1 on load, so the old id is not the one to use.
        let id = backend.rows()[0].id;
        assert!(backend.remove(id));
        assert!(backend.rows().is_empty());
        backend.advance(0.1);
        backend.save();
        let reloaded = dwn_do_storage::load(&path).unwrap();
        assert!(reloaded.list.items.is_empty(), "the removal is saved");
    }

    #[tokio::test]
    async fn adding_an_address_downloads_it() {
        let lab = mdm_labserver::LabServer::start(mdm_labserver::Config::default())
            .await
            .unwrap();
        let url = lab.url("/gen/32K/y.bin?seed=3");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("downloads.json");
        let mut backend = RealBackend::open(path, dir.path().to_owned());
        assert!(backend.add("").is_err());
        assert!(backend.add("stray").is_err());
        assert!(backend.add("ftp://x/y.bin").is_err(), "only http(s)");
        backend.add(&url).unwrap();
        assert_eq!(backend.rows().len(), 1);
        for _ in 0..200 {
            backend.advance(0.05);
            if backend.count(ViewStatus::Done) == 1 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert_eq!(backend.count(ViewStatus::Done), 1, "it ran to completion");
        let file = std::fs::read(dir.path().join("y.bin")).unwrap();
        let mut want = vec![0u8; 32 * 1024];
        mdm_labserver::content::fill(3, 0, &mut want);
        assert_eq!(file, want);
    }

    #[tokio::test]
    async fn the_settings_decide_the_folder_and_the_connections() {
        let lab = mdm_labserver::LabServer::start(mdm_labserver::Config::default())
            .await
            .unwrap();
        let url = lab.url("/gen/32K/z.bin?seed=6");
        let dir = tempfile::tempdir().unwrap();
        let into = dir.path().join("into");
        std::fs::create_dir_all(&into).unwrap();
        let path = dir.path().join("downloads.json");
        Settings {
            download_dir: Some(into.clone()),
            max_active: 1,
            max_connections: 2,
            ..Settings::default()
        }
        .save(&path.with_file_name("settings.json"))
        .unwrap();
        let mut backend = RealBackend::open(path, dir.path().to_owned());
        assert_eq!(backend.settings().max_active, 1);
        backend.add(&url).unwrap();
        assert_eq!(
            backend.rows()[0].connections,
            2,
            "the settings' connections"
        );
        for _ in 0..200 {
            backend.advance(0.05);
            if backend.count(ViewStatus::Done) == 1 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert!(into.join("z.bin").exists(), "saved in the settings' folder");
        assert!(!dir.path().join("z.bin").exists());
    }

    #[tokio::test]
    async fn pausing_at_once_then_resuming_still_completes() {
        let lab = mdm_labserver::LabServer::start(mdm_labserver::Config::default())
            .await
            .unwrap();
        let url = lab.url("/gen/256K/e.bin?seed=2&range_rate=8K");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("downloads.json");
        let mut backend = RealBackend::open(path, dir.path().to_owned());
        backend.add(&url).unwrap();
        // Pause at once, before anything is written.
        backend.toggle_pause(1);
        for _ in 0..200 {
            backend.advance(0.05);
            if backend.rows()[0].status == ViewStatus::Paused {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(backend.rows()[0].status, ViewStatus::Paused);
        // Resume: it must run to the end.
        backend.toggle_pause(1);
        for _ in 0..600 {
            backend.advance(0.05);
            if backend.rows()[0].status == ViewStatus::Done {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(
            backend.rows()[0].status,
            ViewStatus::Done,
            "resume after an immediate pause completes"
        );
        let file = std::fs::read(dir.path().join("e.bin")).unwrap();
        let mut want = vec![0u8; 256 * 1024];
        mdm_labserver::content::fill(2, 0, &mut want);
        assert_eq!(file, want);
    }

    #[tokio::test]
    async fn pause_then_resume_completes_in_the_app_too() {
        let lab = mdm_labserver::LabServer::start(mdm_labserver::Config::default())
            .await
            .unwrap();
        let url = lab.url("/gen/1M/m.bin?seed=8&range_rate=32K");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("downloads.json");
        let mut backend = RealBackend::open(path, dir.path().to_owned());
        backend.add(&url).unwrap();
        for _ in 0..200 {
            backend.advance(0.05);
            if backend
                .rows()
                .first()
                .is_some_and(|d| d.segments.iter().any(|s| s.done > 0.0))
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(backend.rows()[0].status, ViewStatus::Downloading);
        backend.toggle_pause(1);
        for _ in 0..200 {
            backend.advance(0.05);
            if backend.rows()[0].status == ViewStatus::Paused {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(backend.rows()[0].status, ViewStatus::Paused);
        let partial = backend.rows()[0]
            .segments
            .iter()
            .map(|s| s.done)
            .sum::<f64>();
        assert!(partial > 0.0);
        backend.toggle_pause(1);
        for _ in 0..400 {
            backend.advance(0.05);
            if backend.rows()[0].status == ViewStatus::Done {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(
            backend.rows()[0].status,
            ViewStatus::Done,
            "resume runs it to the end"
        );
        let file = std::fs::read(dir.path().join("m.bin")).unwrap();
        let mut want = vec![0u8; 1024 * 1024];
        mdm_labserver::content::fill(8, 0, &mut want);
        assert_eq!(file, want);
    }

    #[test]
    fn preferences_are_saved_and_a_removal_can_delete_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("downloads.json");
        let file = dir.path().join("done.bin");
        std::fs::write(&file, b"data").unwrap();
        let kept = Saved {
            status: SavedStatus::Complete,
            folder: dir.path().to_owned(),
            name: "done.bin".into(),
            ..dwn_do_model::Download::example(1)
        };
        dwn_do_storage::save(&path, &SavedList::new(2, vec![kept])).unwrap();
        let mut backend = RealBackend::open(path, dir.path().to_owned());
        let prefs = Preferences {
            max_active: 2,
            confirm_remove: false,
            remove_files: true,
            ..Preferences::default()
        };
        backend.set_preferences(prefs);
        assert_eq!(backend.preferences(), prefs);
        let saved = Settings::load(&dir.path().join("settings.json"));
        assert_eq!(
            (saved.max_active, saved.confirm_remove, saved.remove_files),
            (2, false, true)
        );
        let id = backend.rows()[0].id;
        // A file that is gone is not opened.
        std::fs::remove_file(&file).unwrap();
        assert!(backend.open_file(id).is_err());
        std::fs::write(&file, b"data").unwrap();
        assert!(backend.remove_files(id));
        assert!(!file.exists(), "the file is deleted");
        assert!(backend.rows().is_empty());
    }

    #[tokio::test]
    async fn a_saved_download_runs_through_the_engine() {
        let lab = mdm_labserver::LabServer::start(mdm_labserver::Config::default())
            .await
            .unwrap();
        let url = lab.url("/gen/64K/x.bin?seed=1");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("downloads.json");
        let item = Saved {
            url: url.clone(),
            folder: dir.path().to_owned(),
            name: "x.bin".into(),
            status: SavedStatus::Queued,
            size: None,
            ..dwn_do_model::Download::example(1)
        };
        dwn_do_storage::save(&path, &SavedList::new(2, vec![item])).unwrap();
        let mut backend = RealBackend::open(path.clone(), dir.path().to_owned());
        for _ in 0..200 {
            backend.advance(0.05);
            if backend.count(ViewStatus::Done) == 1 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert_eq!(backend.count(ViewStatus::Done), 1, "it ran to completion");
        let file = std::fs::read(dir.path().join("x.bin")).unwrap();
        let mut want = vec![0u8; 64 * 1024];
        mdm_labserver::content::fill(1, 0, &mut want);
        assert_eq!(file, want);
        backend.save();
        let reloaded = dwn_do_storage::load(&path).unwrap();
        assert_eq!(reloaded.list.items[0].status, SavedStatus::Complete);
    }
}
