//! DWNDO's domain model: the types the shell, the engine and the storage share.
//!
//! DWNDO-owned code. Nothing here is copied from another download manager.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub mod backend;

/// A download's identity in the list. Only grows, never reused.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct DownloadId(pub u64);

/// Bytes per second.
pub type Speed = f64;

/// Where a download is in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    /// Waiting for its turn (a queue, or the app starting up).
    Queued,
    /// Running now.
    Downloading,
    /// Stopped by the user; it can continue.
    Paused,
    /// Finished: the whole file is there.
    Complete,
    /// It failed; the error says why and it can be retried.
    Error,
}

impl Status {
    /// Is it using the network now?
    pub fn is_active(self) -> bool {
        matches!(self, Status::Downloading)
    }

    /// Is there nothing left to do?
    pub fn is_finished(self) -> bool {
        matches!(self, Status::Complete)
    }
}

/// One connection's byte range of the file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    /// First byte of the range.
    pub start: u64,
    /// One past the last byte of the range.
    pub end: u64,
    /// Bytes written inside the range (0..=len).
    pub done: u64,
    /// Is a connection on it right now?
    pub active: bool,
    /// This connection's speed now.
    pub speed: Speed,
}

impl Segment {
    /// The range's length in bytes.
    pub fn len(&self) -> u64 {
        self.end.saturating_sub(self.start)
    }

    /// The length is zero: an empty range has nothing to download.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The whole range is written.
    pub fn complete(&self) -> bool {
        self.done >= self.len()
    }

    /// How much of the range is written, 0..=1.
    pub fn fraction(&self) -> f32 {
        if self.is_empty() {
            0.0
        } else {
            (self.done as f64 / self.len() as f64).clamp(0.0, 1.0) as f32
        }
    }
}

/// One download in the list, as the shell shows it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Download {
    pub id: DownloadId,
    /// The address asked for.
    pub url: String,
    /// The file's name.
    pub name: String,
    /// The server's host, for display.
    pub host: String,
    /// Where the file goes.
    pub folder: PathBuf,
    /// The whole file's size, once the server said it.
    pub size: Option<u64>,
    /// Bytes written so far.
    pub downloaded: u64,
    /// Current speed over every connection.
    pub speed: Speed,
    /// Connections the download is set to use.
    pub connections: usize,
    pub status: Status,
    /// The ranges being written; empty before the plan is known.
    pub segments: Vec<Segment>,
    /// The user's note, or the old list's text for it.
    #[serde(default)]
    pub description: String,
    /// Why it failed, for `Status::Error`.
    pub error: Option<String>,
    /// Seconds since it started; not saved (the engine knows it).
    #[serde(skip)]
    pub elapsed: f64,
}

impl Download {
    /// Bytes left, when the size is known.
    pub fn remaining(&self) -> Option<u64> {
        self.size.map(|s| s.saturating_sub(self.downloaded))
    }

    /// How much is downloaded, 0..=1 (0 while the size is unknown).
    pub fn fraction(&self) -> f32 {
        match self.size {
            Some(s) if s > 0 => (self.downloaded as f64 / s as f64).clamp(0.0, 1.0) as f32,
            _ => 0.0,
        }
    }

    /// Seconds left at the current speed; none while paused, failed or at no speed.
    pub fn eta_seconds(&self) -> Option<f64> {
        if self.status != Status::Downloading || self.speed <= 0.0 {
            return None;
        }
        self.remaining().map(|r| r as f64 / self.speed)
    }

    /// Connections writing right now.
    pub fn active_segments(&self) -> usize {
        self.segments
            .iter()
            .filter(|s| s.active && !s.complete())
            .count()
    }

    /// A complete, plausible download for tests and previews.
    pub fn example(id: u64) -> Download {
        Download {
            id: DownloadId(id),
            url: "https://example.com/big.iso".into(),
            name: "big.iso".into(),
            host: "example.com".into(),
            folder: PathBuf::from(r"C:\Downloads"),
            size: Some(1000),
            downloaded: 400,
            speed: 100.0,
            connections: 8,
            status: Status::Downloading,
            segments: vec![
                Segment {
                    start: 0,
                    end: 500,
                    done: 400,
                    active: true,
                    speed: 100.0,
                },
                Segment {
                    start: 500,
                    end: 1000,
                    done: 0,
                    active: true,
                    speed: 0.0,
                },
            ],
            description: String::new(),
            error: None,
            elapsed: 0.0,
        }
    }
}

/// What happens in the app, in order, as the shell and any observer sees it.
#[derive(Clone, Debug, PartialEq)]
pub enum DownloadEvent {
    /// A download joined the list.
    Added { id: DownloadId },
    /// It began (or began again).
    Started { id: DownloadId },
    /// New numbers while it runs.
    Progress {
        id: DownloadId,
        downloaded: u64,
        size: Option<u64>,
        speed: Speed,
        connections: usize,
    },
    /// The user stopped it.
    Paused { id: DownloadId },
    /// It continued.
    Resumed { id: DownloadId },
    /// It finished: the file is whole at `path`.
    Completed {
        id: DownloadId,
        path: PathBuf,
        size: u64,
        seconds: f64,
    },
    /// It failed; `error` says why.
    Failed { id: DownloadId, error: String },
    /// It left the list; `file_deleted` says whether its file went too.
    Removed { id: DownloadId, file_deleted: bool },
    /// A queue changed: what runs, what waits.
    QueueUpdated {
        queue: String,
        running: Vec<DownloadId>,
        waiting: usize,
    },
    /// The total speed changed.
    SpeedUpdated { total: Speed },
}

impl DownloadEvent {
    /// The download it is about; [`DownloadId(0)`](DownloadId) for the list-wide ones.
    pub fn download(&self) -> DownloadId {
        match self {
            DownloadEvent::Added { id }
            | DownloadEvent::Started { id }
            | DownloadEvent::Progress { id, .. }
            | DownloadEvent::Paused { id }
            | DownloadEvent::Resumed { id }
            | DownloadEvent::Completed { id, .. }
            | DownloadEvent::Failed { id, .. }
            | DownloadEvent::Removed { id, .. } => *id,
            DownloadEvent::QueueUpdated { .. } | DownloadEvent::SpeedUpdated { .. } => {
                DownloadId(0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_download_measures_itself() {
        let d = Download {
            id: DownloadId(7),
            url: "https://example.com/big.iso".into(),
            name: "big.iso".into(),
            host: "example.com".into(),
            folder: std::path::PathBuf::from(r"C:\Downloads"),
            size: Some(1000),
            downloaded: 400,
            speed: 100.0,
            connections: 8,
            status: Status::Downloading,
            segments: vec![
                Segment {
                    start: 0,
                    end: 500,
                    done: 400,
                    active: true,
                    speed: 100.0,
                },
                Segment {
                    start: 500,
                    end: 1000,
                    done: 0,
                    active: false,
                    speed: 0.0,
                },
            ],
            description: String::new(),
            error: None,
            elapsed: 0.0,
        };
        assert_eq!(d.remaining(), Some(600));
        assert!((d.fraction() - 0.4).abs() < 1e-6);
        assert_eq!(d.eta_seconds(), Some(6.0));
        assert_eq!(d.active_segments(), 1);
        assert_eq!(d.segments[0].len(), 500);
        assert!(!d.segments[0].complete());
        assert!(d.segments[1].is_empty() || !d.segments[1].complete());
    }

    #[test]
    fn an_unknown_size_has_no_fraction_and_no_eta() {
        let d = Download {
            size: None,
            downloaded: 10,
            speed: 0.0,
            status: Status::Downloading,
            ..Download::example(1)
        };
        assert_eq!(d.fraction(), 0.0);
        assert_eq!(d.eta_seconds(), None);
        assert_eq!(d.remaining(), None);
    }

    #[test]
    fn a_paused_download_has_no_eta() {
        let d = Download {
            status: Status::Paused,
            ..Download::example(2)
        };
        assert_eq!(d.eta_seconds(), None);
        assert!(!d.status.is_active());
        assert!(!d.status.is_finished());
    }

    #[test]
    fn events_carry_the_download_they_are_about() {
        let id = DownloadId(3);
        let events = [
            DownloadEvent::Added { id },
            DownloadEvent::Started { id },
            DownloadEvent::Progress {
                id,
                downloaded: 5,
                size: Some(10),
                speed: 2.0,
                connections: 1,
            },
            DownloadEvent::Paused { id },
            DownloadEvent::Resumed { id },
            DownloadEvent::Completed {
                id,
                path: std::path::PathBuf::from(r"C:\d\a.bin"),
                size: 10,
                seconds: 5.0,
            },
            DownloadEvent::Failed {
                id,
                error: "connection reset".into(),
            },
            DownloadEvent::Removed {
                id,
                file_deleted: true,
            },
        ];
        for e in events {
            assert_eq!(e.download(), id);
        }
        let queue = DownloadEvent::QueueUpdated {
            queue: "Main download queue".into(),
            running: vec![id],
            waiting: 2,
        };
        assert_eq!(queue.download(), DownloadId(0), "not about one download");
        assert_eq!(
            DownloadEvent::SpeedUpdated { total: 42.0 }.download(),
            DownloadId(0)
        );
    }
}
