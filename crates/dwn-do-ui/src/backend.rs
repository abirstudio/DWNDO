//! The shell's backend boundary: everything the UI is allowed to know about whatever drives
//! its list. The demo model implements it today; a real engine implements it later, without
//! the UI changing.

use crate::model::{Download, Model, Status};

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
        *self = Model::new();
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
}
