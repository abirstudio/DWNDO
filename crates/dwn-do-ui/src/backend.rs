//! The shell's backend boundary: everything the UI is allowed to know about whatever drives
//! its list. The demo model implements it today; a real engine implements it later, without
//! the UI changing.

use crate::model::{Download, Kind, Model, Status, segments_for};

/// The shell's settings: what the Settings view shows and changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preferences {
    /// Downloads that may run at once.
    pub max_active: usize,
    /// Ask before a download is removed.
    pub confirm_remove: bool,
    /// When removing: also delete the file (the first state of the question).
    pub remove_files: bool,
    /// After a download completes, open its file.
    pub open_file_on_complete: bool,
    /// After a download completes, show its folder (the file selected).
    pub open_folder_on_complete: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            max_active: 3,
            confirm_remove: true,
            remove_files: false,
            open_file_on_complete: false,
            open_folder_on_complete: false,
        }
    }
}

/// What the shell needs from its backend.
pub trait ShellBackend {
    /// Every row, in list order.
    fn rows(&self) -> Vec<Download>;
    /// One row by id.
    fn get(&self, id: u32) -> Option<Download>;
    /// How many are in `status`.
    fn count(&self, status: Status) -> usize;
    /// Is anything running?
    fn any_active(&self) -> bool;
    /// The total speed now (bytes per second).
    fn total_speed(&self) -> f64;
    /// Recent total speeds for the sparkline, oldest first.
    fn history(&self) -> &[f32];
    /// Stop or continue a download.
    fn toggle_pause(&mut self, id: u32);
    /// Begin a queued or paused download.
    fn start(&mut self, id: u32);
    /// Take it off the list. Returns whether it was there.
    fn remove(&mut self, id: u32) -> bool;
    /// Let time pass (the demo's simulation; a real backend ticks its engine here).
    fn advance(&mut self, dt: f64);
    /// Start over: the demo's fresh list, or a real backend's reload.
    fn reset(&mut self);
    /// Add an address to the list. The error says why not (not a web address…).
    fn add(&mut self, url: &str) -> Result<(), String>;
    /// The settings in force.
    fn preferences(&self) -> Preferences;
    /// Change the settings.
    fn set_preferences(&mut self, prefs: Preferences);
    /// Open a row's file with its program.
    fn open_file(&mut self, id: u32) -> Result<(), String>;
    /// Show a row's file in its folder, selected.
    fn open_folder(&mut self, id: u32) -> Result<(), String>;
    /// Remove a row and delete its file.
    fn remove_files(&mut self, id: u32) -> bool;
}

impl ShellBackend for Model {
    fn rows(&self) -> Vec<Download> {
        self.downloads.clone()
    }

    fn get(&self, id: u32) -> Option<Download> {
        Model::get(self, id).cloned()
    }

    fn count(&self, status: Status) -> usize {
        Model::count(self, status)
    }

    fn any_active(&self) -> bool {
        Model::any_active(self)
    }

    fn total_speed(&self) -> f64 {
        Model::total_speed(self)
    }

    fn history(&self) -> &[f32] {
        &self.history
    }

    fn toggle_pause(&mut self, id: u32) {
        Model::toggle_pause(self, id);
    }

    fn start(&mut self, id: u32) {
        Model::start(self, id);
    }

    fn remove(&mut self, id: u32) -> bool {
        Model::remove(self, id)
    }

    fn advance(&mut self, dt: f64) {
        Model::advance(self, dt);
    }

    fn reset(&mut self) {
        let idle = std::env::var("DWNDO_SPIKE_IDLE").is_ok_and(|v| !v.is_empty() && v != "0");
        let prefs = self.prefs;
        *self = if idle {
            Model::new_idle()
        } else {
            Model::new()
        };
        self.prefs = prefs;
    }

    fn preferences(&self) -> Preferences {
        self.prefs
    }

    fn set_preferences(&mut self, prefs: Preferences) {
        self.prefs = prefs;
    }

    fn open_file(&mut self, _id: u32) -> Result<(), String> {
        Err("Opening files is not part of the demo".into())
    }

    fn open_folder(&mut self, _id: u32) -> Result<(), String> {
        Err("Opening folders is not part of the demo".into())
    }

    fn remove_files(&mut self, id: u32) -> bool {
        Model::remove(self, id)
    }

    fn add(&mut self, url: &str) -> Result<(), String> {
        let url = url.trim();
        if url.is_empty() {
            return Err("Type a web address".into());
        }
        let Some((_, rest)) = url.split_once("://") else {
            return Err("Not a web address: it starts with https://".into());
        };
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        if host.is_empty() {
            return Err("Not a web address: it names no server".into());
        }
        let id = self.downloads.iter().map(|d| d.id).max().unwrap_or(0) + 1;
        let name = url
            .split(['?', '#'])
            .next()
            .unwrap_or(url)
            .rsplit('/')
            .find(|s| !s.is_empty())
            .unwrap_or("download")
            .to_owned();
        let kind = match name
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str()
        {
            "iso" => Kind::Iso,
            "zip" | "7z" | "rar" => Kind::Zip,
            "exe" | "msi" => Kind::Exe,
            _ => Kind::Other,
        };
        let size = 10.0 * crate::model::MB;
        self.downloads.push(Download {
            id,
            name,
            host: host.to_owned(),
            url: url.to_owned(),
            size,
            nominal_speed: 4.0 * crate::model::MB,
            cur_speed: 0.0,
            connections: 8,
            status: Status::Queued,
            kind,
            segments: segments_for(size, 8, 0.0, 0),
            elapsed: 0.0,
            error: None,
            jitter_seed: 0x51DE_0000 + id,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_demo_model_can_be_driven_as_the_backend() {
        let mut backend: Box<dyn ShellBackend> = Box::new(Model::new());
        let id = backend.rows()[0].id;
        assert!(backend.any_active());
        let speed = backend.total_speed();
        assert!(speed > 0.0);
        backend.toggle_pause(id);
        assert_eq!(backend.count(Status::Paused), 1);
        backend.start(id);
        assert_eq!(backend.count(Status::Downloading), 2);
        assert!(!backend.history().is_empty());
        backend.advance(0.25);
        let len = backend.rows().len();
        assert!(backend.remove(id));
        assert_eq!(backend.rows().len(), len - 1);
        assert!(!backend.remove(id));
    }

    #[test]
    fn the_demo_model_adds_an_address() {
        let mut model = Model::new();
        let before = model.downloads.len();
        assert!(model.add("").is_err());
        assert!(model.add("stray").is_err());
        assert!(model.add("https://example.com/files/report.pdf").is_ok());
        let d = model.downloads.last().unwrap();
        assert_eq!(model.downloads.len(), before + 1);
        assert_eq!(d.name, "report.pdf");
        assert_eq!(d.host, "example.com");
        assert_eq!(d.status, Status::Queued);
        assert_eq!(d.kind, crate::model::Kind::Other);
    }
}
