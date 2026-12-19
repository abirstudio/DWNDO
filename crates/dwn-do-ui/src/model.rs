//! Deterministic simulated downloads for the shell prototype. No network, no disk.

pub const KB: f64 = 1024.0;
pub const MB: f64 = 1024.0 * KB;
pub const GB: f64 = 1024.0 * MB;

pub const HISTORY_LEN: usize = 28;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Downloading,
    Queued,
    Paused,
    Done,
    /// It failed; the drawer says why.
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Iso,
    Zip,
    Exe,
    /// Any other file.
    Other,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Iso => "ISO",
            Kind::Zip => "ZIP",
            Kind::Exe => "EXE",
            Kind::Other => "FILE",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Segment {
    /// Start offset in the file.
    pub start: f64,
    /// End offset in the file.
    pub end: f64,
    /// Bytes written inside this segment (0..=len).
    pub done: f64,
    pub active: bool,
    /// Bytes per second on this connection right now.
    pub speed: f64,
}

impl Segment {
    pub fn len(&self) -> f64 {
        self.end - self.start
    }

    pub fn fraction(&self) -> f32 {
        if self.len() <= 0.0 {
            0.0
        } else {
            (self.done / self.len()).clamp(0.0, 1.0) as f32
        }
    }

    pub fn complete(&self) -> bool {
        self.done >= self.len() - 1e-6
    }
}

#[derive(Clone, Debug)]
pub struct Download {
    pub id: u32,
    pub name: String,
    pub host: String,
    pub url: String,
    pub size: f64,
    pub nominal_speed: f64,
    pub cur_speed: f64,
    pub connections: usize,
    pub status: Status,
    pub kind: Kind,
    pub segments: Vec<Segment>,
    /// Seconds since the download started (simulated).
    pub elapsed: f64,
    /// Why it failed, for `Status::Error`.
    pub error: Option<String>,
    /// The demo simulation's speed wobble seed; a real backend leaves it 0.
    pub jitter_seed: u32,
}

impl Download {
    pub fn done(&self) -> f64 {
        self.segments.iter().map(|s| s.done).sum()
    }

    pub fn remaining(&self) -> f64 {
        (self.size - self.done()).max(0.0)
    }

    pub fn fraction(&self) -> f32 {
        if self.size <= 0.0 {
            0.0
        } else {
            (self.done() / self.size).clamp(0.0, 1.0) as f32
        }
    }

    pub fn active_segments(&self) -> usize {
        self.segments
            .iter()
            .filter(|s| s.active && !s.complete())
            .count()
    }

    pub fn eta(&self) -> Option<f64> {
        if self.status != Status::Downloading || self.cur_speed <= 0.0 {
            return None;
        }
        Some(self.remaining() / self.cur_speed)
    }

    /// Planned connections: the configured count, even before they all run.
    pub fn configured(&self) -> usize {
        self.connections
    }
}

/// Split a file into equal byte ranges. `done_fraction` of the file is already on disk,
/// spread as completed segments followed by `active` partial ones; the rest sit idle.
pub(crate) fn segments_for(
    size: f64,
    connections: usize,
    done_fraction: f64,
    active: usize,
) -> Vec<Segment> {
    let n = connections.max(1);
    let mut segs: Vec<Segment> = (0..n)
        .map(|i| {
            let start = size * i as f64 / n as f64;
            let end = if i + 1 == n {
                size
            } else {
                size * (i + 1) as f64 / n as f64
            };
            Segment {
                start,
                end,
                done: 0.0,
                active: false,
                speed: 0.0,
            }
        })
        .collect();

    let active = active.min(n);
    let mut remaining = size * done_fraction.clamp(0.0, 1.0);
    let mut full = 0usize;
    while active > 0 && full + active < n && remaining >= segs[full].len() * 1.001 {
        segs[full].done = segs[full].len();
        remaining -= segs[full].len();
        full += 1;
    }
    if active > 0 {
        let each = (remaining / active as f64).min(segs[full].len());
        for seg in segs.iter_mut().skip(full).take(active) {
            seg.done = each;
            seg.active = each > 0.0;
        }
    }
    segs
}

/// A downloading file with no live range (fresh start or after a resume) wakes every
/// unfinished range so data starts moving again.
fn wake_if_idle(d: &mut Download) {
    if d.segments.iter().any(|s| s.active && !s.complete()) {
        return;
    }
    if d.segments.iter().all(Segment::complete) {
        return;
    }
    for s in &mut d.segments {
        if !s.active && !s.complete() {
            s.active = true;
        }
    }
}

pub struct Model {
    pub downloads: Vec<Download>,
    /// Recent total speeds (bytes per second), oldest first, sampled at 5 Hz.
    pub history: Vec<f32>,
    /// The shell's settings, as the Settings view changes them.
    pub prefs: crate::backend::Preferences,
    hist_accum: f64,
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}

impl Model {
    pub fn new() -> Self {
        let ubuntu_size = 2.10 * GB;
        let blender_size = 3.10 * GB;
        let python_size = 28.1 * MB;
        let downloads = vec![
            Download {
                id: 1,
                name: "ubuntu-24.04.3-desktop-amd64.iso".into(),
                host: "releases.ubuntu.com".into(),
                url: "https://releases.ubuntu.com/24.04.3/ubuntu-24.04.3-desktop-amd64.iso".into(),
                size: ubuntu_size,
                nominal_speed: 18.4 * MB,
                cur_speed: 18.4 * MB,
                connections: 8,
                status: Status::Downloading,
                kind: Kind::Iso,
                segments: segments_for(ubuntu_size, 8, 0.64, 5),
                elapsed: 52.0,
                error: None,
                jitter_seed: 0x1234_5678,
            },
            Download {
                id: 2,
                name: "blender-4.5.2-windows-x64.zip".into(),
                host: "download.blender.org".into(),
                url:
                    "https://download.blender.org/release/Blender4.5/blender-4.5.2-windows-x64.zip"
                        .into(),
                size: blender_size,
                nominal_speed: 12.1 * MB,
                cur_speed: 12.1 * MB,
                connections: 6,
                status: Status::Downloading,
                kind: Kind::Zip,
                segments: segments_for(blender_size, 6, 0.81, 4),
                elapsed: 71.0,
                error: None,
                jitter_seed: 0x0BAD_F00D,
            },
            Download {
                id: 3,
                name: "python-3.13.1-amd64.exe".into(),
                host: "www.python.org".into(),
                url: "https://www.python.org/ftp/python/3.13.1/python-3.13.1-amd64.exe".into(),
                size: python_size,
                nominal_speed: 8.2 * MB,
                cur_speed: 0.0,
                connections: 8,
                status: Status::Queued,
                kind: Kind::Exe,
                segments: segments_for(python_size, 8, 0.0, 0),
                elapsed: 0.0,
                error: None,
                jitter_seed: 0x00C0_FFEE,
            },
        ];
        let mut model = Self {
            downloads,
            history: Vec::with_capacity(HISTORY_LEN),
            hist_accum: 0.0,
            prefs: Default::default(),
        };
        // A gentle pre-roll so the sparkline has shape on the first frame.
        let total = model.total_speed();
        for i in 0..HISTORY_LEN {
            let f = i as f64;
            let wave = (f * 0.55).sin() * 0.035 + (f * 1.3).cos() * 0.015;
            model.history.push((total * (1.0 + wave)) as f32);
        }
        model
    }

    /// Sample state with every active download held paused (idle measurement runs).
    pub fn new_idle() -> Self {
        let mut m = Self::new();
        m.pause_all();
        m
    }

    pub fn pause_all(&mut self) {
        for d in &mut self.downloads {
            if d.status == Status::Downloading {
                d.status = Status::Paused;
                d.cur_speed = 0.0;
                for s in &mut d.segments {
                    s.speed = 0.0;
                }
            }
        }
    }

    pub fn get(&self, id: u32) -> Option<&Download> {
        self.downloads.iter().find(|d| d.id == id)
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Download> {
        self.downloads.iter_mut().find(|d| d.id == id)
    }

    pub fn count(&self, status: Status) -> usize {
        self.downloads.iter().filter(|d| d.status == status).count()
    }

    pub fn any_active(&self) -> bool {
        self.downloads
            .iter()
            .any(|d| d.status == Status::Downloading)
    }

    pub fn total_speed(&self) -> f64 {
        self.downloads
            .iter()
            .filter(|d| d.status == Status::Downloading)
            .map(|d| d.cur_speed)
            .sum()
    }

    pub fn toggle_pause(&mut self, id: u32) {
        if let Some(d) = self.get_mut(id) {
            match d.status {
                Status::Downloading => {
                    d.status = Status::Paused;
                    d.cur_speed = 0.0;
                    for s in &mut d.segments {
                        s.speed = 0.0;
                    }
                }
                Status::Paused => {
                    d.status = Status::Downloading;
                    d.cur_speed = d.nominal_speed;
                    wake_if_idle(d);
                }
                Status::Queued | Status::Done | Status::Error => {}
            }
        }
    }

    pub fn start(&mut self, id: u32) {
        if let Some(d) = self.get_mut(id)
            && (d.status == Status::Queued || d.status == Status::Paused)
        {
            d.status = Status::Downloading;
            d.cur_speed = d.nominal_speed;
            wake_if_idle(d);
        }
    }

    pub fn remove(&mut self, id: u32) -> bool {
        let before = self.downloads.len();
        self.downloads.retain(|d| d.id != id);
        self.downloads.len() != before
    }

    /// Advance the simulation by `dt` seconds. Deterministic given the state.
    pub fn advance(&mut self, dt: f64) {
        if dt <= 0.0 {
            return;
        }
        for d in &mut self.downloads {
            if d.status != Status::Downloading {
                continue;
            }
            d.elapsed += dt;
            // Small deterministic speed wobble around the nominal rate.
            d.jitter_seed = d
                .jitter_seed
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223);
            let r = ((d.jitter_seed >> 8) & 0xFFFF) as f64 / 65535.0;
            d.cur_speed = d.nominal_speed * (0.94 + r * 0.12);
            wake_if_idle(d);

            let active: Vec<usize> = d
                .segments
                .iter()
                .enumerate()
                .filter(|(_, s)| s.active && !s.complete())
                .map(|(i, _)| i)
                .collect();
            if active.is_empty() {
                if d.segments.iter().all(Segment::complete) {
                    d.status = Status::Done;
                    d.cur_speed = 0.0;
                }
                continue;
            }
            let share = d.cur_speed / active.len() as f64;
            let mut completed = Vec::new();
            for &i in &active {
                let s = &mut d.segments[i];
                s.speed = share;
                s.done = (s.done + share * dt).min(s.len());
                if s.complete() {
                    completed.push(i);
                }
            }
            for i in completed {
                d.segments[i].active = false;
                d.segments[i].speed = 0.0;
                d.segments[i].done = d.segments[i].len();
                // Wake the next unstarted range, if any.
                if let Some(j) = d.segments.iter().position(|s| !s.active && s.done <= 0.0) {
                    d.segments[j].active = true;
                }
            }
            if d.segments.iter().all(Segment::complete) {
                d.status = Status::Done;
                d.cur_speed = 0.0;
            }
        }

        self.hist_accum += dt;
        while self.hist_accum >= 0.2 {
            self.hist_accum -= 0.2;
            let total = self.total_speed() as f32;
            if self.history.len() >= HISTORY_LEN {
                self.history.remove(0);
            }
            self.history.push(total);
        }
    }
}

pub fn fmt_bytes(bytes: f64) -> String {
    if bytes >= GB {
        format!("{:.2} GB", bytes / GB)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes / MB)
    } else if bytes >= KB {
        format!("{:.0} KB", bytes / KB)
    } else {
        format!("{:.0} B", bytes.max(0.0))
    }
}

pub fn fmt_speed(bytes_per_sec: f64) -> String {
    if bytes_per_sec >= GB {
        format!("{:.2} GB/s", bytes_per_sec / GB)
    } else if bytes_per_sec >= MB {
        format!("{:.1} MB/s", bytes_per_sec / MB)
    } else if bytes_per_sec >= KB {
        format!("{:.0} KB/s", bytes_per_sec / KB)
    } else {
        format!("{:.0} B/s", bytes_per_sec.max(0.0))
    }
}

pub fn fmt_eta(seconds: f64) -> String {
    let s = seconds.max(0.0).round() as u64;
    if s < 60 {
        format!("{s} s")
    } else if s < 3600 {
        format!("{} min", s / 60)
    } else {
        format!("{} h {:02}", s / 3600, (s % 3600) / 60)
    }
}

pub fn fmt_percent(fraction: f32) -> String {
    format!("{}%", (fraction.clamp(0.0, 1.0) * 100.0).round() as i32)
}

pub fn fmt_elapsed(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    if s < 3600 {
        format!("{:02}:{:02}", s / 60, s % 60)
    } else {
        format!("{}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_speed_eta_and_percent_formatting() {
        assert_eq!(fmt_bytes(2.10 * GB), "2.10 GB");
        assert_eq!(fmt_bytes(28.1 * MB), "28.1 MB");
        assert_eq!(fmt_speed(18.4 * MB), "18.4 MB/s");
        assert_eq!(fmt_eta(42.0), "42 s");
        assert_eq!(fmt_eta(240.0), "4 min");
        assert_eq!(fmt_percent(0.64), "64%");
        assert_eq!(fmt_elapsed(52.0), "00:52");
        assert_eq!(fmt_elapsed(3725.0), "1:02:05");
    }

    #[test]
    fn sample_state_matches_the_brief() {
        let m = Model::new();
        assert_eq!(m.downloads.len(), 3);

        let u = m.get(1).unwrap();
        assert!(
            (u.fraction() * 100.0 - 64.0).abs() <= 1.0,
            "ubuntu at 64%: {}",
            u.fraction()
        );
        assert_eq!(u.connections, 8);
        assert_eq!(u.active_segments(), 5);
        assert_eq!(u.status, Status::Downloading);

        let b = m.get(2).unwrap();
        assert!(
            (b.fraction() * 100.0 - 81.0).abs() <= 1.0,
            "blender at 81%: {}",
            b.fraction()
        );
        assert_eq!(b.connections, 6);
        assert_eq!(b.active_segments(), 4);

        let p = m.get(3).unwrap();
        assert_eq!(p.status, Status::Queued);
        assert_eq!(p.done(), 0.0);
        assert_eq!(p.connections, 8);

        assert_eq!(m.count(Status::Downloading), 2);
        assert_eq!(m.count(Status::Queued), 1);
        assert!(
            (m.total_speed() - 30.5 * MB).abs() < 1.0,
            "total 30.5 MB/s: {}",
            m.total_speed()
        );
        assert!(m.any_active());
    }

    #[test]
    fn advance_moves_active_downloads_only() {
        let mut m = Model::new();
        let before = m.get(1).unwrap().done();
        let queued_before = m.get(3).unwrap().done();
        m.advance(1.0);
        let after = m.get(1).unwrap().done();
        assert!(after > before, "ubuntu grew: {before} -> {after}");
        // Within jitter: 0.94..1.06 of the nominal speed for one second.
        let delta = after - before;
        assert!(
            (18.4 * MB * 0.94 - 1.0..=18.4 * MB * 1.06 + 1.0).contains(&delta),
            "delta {delta}"
        );
        assert_eq!(m.get(3).unwrap().done(), queued_before);
        assert_eq!(m.get(3).unwrap().status, Status::Queued);
        assert!(m.get(2).unwrap().done() > 0.0);
    }

    #[test]
    fn pausing_both_active_downloads_stops_activity() {
        let mut m = Model::new();
        m.toggle_pause(1);
        assert!(m.any_active());
        assert_eq!(m.get(1).unwrap().status, Status::Paused);
        m.toggle_pause(2);
        assert!(!m.any_active());
        assert_eq!(m.total_speed(), 0.0);
        let frozen = m.get(1).unwrap().done();
        m.advance(1.0);
        assert_eq!(
            m.get(1).unwrap().done(),
            frozen,
            "paused downloads do not move"
        );

        m.toggle_pause(1);
        assert_eq!(m.get(1).unwrap().status, Status::Downloading);
        assert!(m.any_active());
    }

    #[test]
    fn queued_download_starts_on_request() {
        let mut m = Model::new();
        m.start(3);
        let p = m.get(3).unwrap();
        assert_eq!(p.status, Status::Downloading);
        assert!(p.cur_speed > 0.0);
        m.advance(1.0);
        assert!(m.get(3).unwrap().done() > 0.0);
        assert_eq!(m.count(Status::Queued), 0);
        assert_eq!(m.count(Status::Downloading), 3);
    }

    #[test]
    fn remove_and_idle_model() {
        let mut m = Model::new();
        assert!(m.remove(2));
        assert!(!m.remove(2));
        assert_eq!(m.downloads.len(), 2);

        let idle = Model::new_idle();
        assert!(!idle.any_active());
        assert_eq!(idle.count(Status::Paused), 2);
        assert_eq!(idle.history.len(), HISTORY_LEN);
    }

    #[test]
    fn running_to_completion_marks_done() {
        let mut m = Model::new();
        // 2.1 GB at ~18 MB/s needs ~40 s; step in 0.2 s ticks up to 120 s.
        let mut done_at = None;
        for i in 0..600 {
            m.advance(0.2);
            if m.get(1).unwrap().status == Status::Done {
                done_at = Some(i);
                break;
            }
        }
        assert!(done_at.is_some(), "ubuntu finished within 120 s");
        let u = m.get(1).unwrap();
        assert!(u.remaining() < 1.0);
        assert!(u.eta().is_none());
        assert!(m.count(Status::Done) >= 1);
    }
}
