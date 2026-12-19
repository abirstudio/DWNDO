//! The boundary between the shell and the download backend.
//!
//! The shell reads through [`DownloadList`] and asks through [`DownloadActions`]; it never
//! names an engine, a transport or a storage format. The simulated model of the shell
//! prototype and the real engine are both just implementations of these.

use crate::{Download, DownloadId, Speed, Status};

/// What the shell reads from the backend.
pub trait DownloadList {
    /// Every download, in list order.
    fn downloads(&self) -> Vec<Download>;
    /// One download by id.
    fn download(&self, id: DownloadId) -> Option<Download>;
    /// How many are in `status`.
    fn count(&self, status: Status) -> usize;
    /// Is anything running?
    fn any_active(&self) -> bool;
    /// The total speed of everything running.
    fn total_speed(&self) -> Speed;
}

/// What the shell asks the backend to do.
pub trait DownloadActions {
    /// Begin, or continue, a queued or paused download.
    fn start(&mut self, id: DownloadId);
    /// Stop a running download; its data stays for a later start.
    fn pause(&mut self, id: DownloadId);
    /// Take it off the list. Returns whether it was there.
    fn remove(&mut self, id: DownloadId) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Segment;

    /// A small in-memory backend: proves the interfaces can be implemented and held as
    /// objects, the way the shell holds whatever backend it is given.
    #[derive(Default)]
    struct Fake {
        items: Vec<Download>,
    }

    impl DownloadList for Fake {
        fn downloads(&self) -> Vec<Download> {
            self.items.clone()
        }
        fn download(&self, id: DownloadId) -> Option<Download> {
            self.items.iter().find(|d| d.id == id).cloned()
        }
        fn count(&self, status: Status) -> usize {
            self.items.iter().filter(|d| d.status == status).count()
        }
        fn any_active(&self) -> bool {
            self.items.iter().any(|d| d.status.is_active())
        }
        fn total_speed(&self) -> Speed {
            self.items
                .iter()
                .filter(|d| d.status.is_active())
                .map(|d| d.speed)
                .sum()
        }
    }

    impl DownloadActions for Fake {
        fn start(&mut self, id: DownloadId) {
            if let Some(d) = self.items.iter_mut().find(|d| d.id == id) {
                d.status = Status::Downloading;
            }
        }
        fn pause(&mut self, id: DownloadId) {
            if let Some(d) = self.items.iter_mut().find(|d| d.id == id) {
                d.status = Status::Paused;
                d.speed = 0.0;
            }
        }
        fn remove(&mut self, id: DownloadId) -> bool {
            let before = self.items.len();
            self.items.retain(|d| d.id != id);
            self.items.len() != before
        }
    }

    #[test]
    fn the_shell_reads_through_the_list_interface() {
        let fake = Fake {
            items: vec![Download {
                segments: vec![Segment {
                    start: 0,
                    end: 10,
                    done: 4,
                    active: true,
                    speed: 100.0,
                }],
                ..Download::example(1)
            }],
        };
        let list: &dyn DownloadList = &fake;
        assert_eq!(list.downloads().len(), 1);
        assert_eq!(
            list.download(DownloadId(1)).map(|d| d.name),
            Some("big.iso".into())
        );
        assert_eq!(list.download(DownloadId(9)), None);
        assert_eq!(list.count(Status::Downloading), 1);
        assert_eq!(list.count(Status::Paused), 0);
        assert!(list.any_active());
        assert_eq!(list.total_speed(), 100.0);
        let idle = Fake::default();
        assert!(!idle.any_active());
        assert_eq!(idle.total_speed(), 0.0);
    }

    #[test]
    fn the_shell_asks_through_the_actions_interface() {
        let mut fake = Fake {
            items: vec![Download::example(1), Download::example(2)],
        };
        {
            let actions: &mut dyn DownloadActions = &mut fake;
            actions.pause(DownloadId(1));
            actions.start(DownloadId(1));
            assert!(actions.remove(DownloadId(2)));
            assert!(!actions.remove(DownloadId(2)), "already gone");
            actions.pause(DownloadId(99));
        }
        assert_eq!(fake.count(Status::Downloading), 1);
        assert_eq!(fake.downloads().len(), 1);
    }
}
