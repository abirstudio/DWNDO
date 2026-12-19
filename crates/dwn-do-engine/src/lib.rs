//! DWNDO's download engine: one download, split over connections, over the transport.
//!
//! DWNDO-owned code: the plan (which byte ranges), the workers (one per range), the state
//! (what is written where, the speed, the status) and the events the shell listens to.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use dwn_do_model::backend::{DownloadActions, DownloadList};
use dwn_do_model::{Download, DownloadEvent, DownloadId, Segment, Speed, Status};
use dwn_do_storage::ResumeState;
use dwn_do_transport::Transport;
use tokio::io::{AsyncSeekExt, AsyncWriteExt, SeekFrom};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use url::Url;

/// Bytes asked for in one range request.
const CHUNK: u64 = 256 * 1024;
/// How often the speed and a progress event are measured.
const METER_EVERY: std::time::Duration = std::time::Duration::from_millis(250);
/// How many downloads run at once unless the app says otherwise.
const DEFAULT_ACTIVE: usize = 3;

/// Why a download could not be done.
#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error(transparent)]
    Transport(#[from] dwn_do_transport::TransportError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("the server ignored the byte range")]
    RangeIgnored,
    #[error("the download ended with {0} of {1} bytes")]
    Incomplete(u64, u64),
}

/// What to download and where.
#[derive(Clone, Debug)]
pub struct Job {
    pub url: Url,
    pub folder: PathBuf,
    /// The file's name; else the address's last part.
    pub name: Option<String>,
    /// Connections to use when the server takes byte ranges.
    pub connections: usize,
}

/// The speed measurement: when it was last taken, and the bytes written then.
struct Meter {
    at: Instant,
    done: u64,
}

struct Shared {
    url: Url,
    file: PathBuf,
    connections: usize,
    started: Mutex<Option<Instant>>,
    state: Mutex<Download>,
    cancel: Mutex<CancellationToken>,
    meter: Mutex<Meter>,
    /// One meter per segment, for each connection's own speed.
    segment_meters: Mutex<Vec<Meter>>,
}

impl Shared {
    fn id(&self) -> DownloadId {
        self.state.lock().unwrap().id
    }

    fn cancelled(&self) -> bool {
        self.cancel.lock().unwrap().is_cancelled()
    }

    /// Count `written` bytes into the segment `index`, and send a progress event when the
    /// measurement is due.
    fn note(&self, index: usize, written: u64, events: &mpsc::UnboundedSender<DownloadEvent>) {
        let mut st = self.state.lock().unwrap();
        st.downloaded += written;
        if let Some(s) = st.segments.get_mut(index) {
            s.done += written;
            s.active = !s.complete();
        }
        // Each connection's own speed, on the same beat.
        let mut meters = self.segment_meters.lock().unwrap();
        if let Some(m) = meters.get_mut(index)
            && m.at.elapsed() >= METER_EVERY
        {
            let secs = m.at.elapsed().as_secs_f64();
            let done = st.segments[index].done;
            st.segments[index].speed = done.saturating_sub(m.done) as f64 / secs;
            m.at = Instant::now();
            m.done = done;
        }
        let mut meter = self.meter.lock().unwrap();
        if meter.at.elapsed() < METER_EVERY {
            return;
        }
        let secs = meter.at.elapsed().as_secs_f64();
        st.speed = (st.downloaded - meter.done) as f64 / secs;
        meter.at = Instant::now();
        meter.done = st.downloaded;
        let _ = events.send(DownloadEvent::Progress {
            id: st.id,
            downloaded: st.downloaded,
            size: st.size,
            speed: st.speed,
            connections: st.connections,
        });
    }
}

/// The downloads of one app: what exists, what waits, and how many run.
struct Downloads {
    by_id: HashMap<DownloadId, Arc<Shared>>,
    /// The queued ids, oldest first.
    waiting: VecDeque<DownloadId>,
    /// How many run now.
    active: usize,
}

/// What the engine and its running downloads share.
struct Inner {
    transport: Transport,
    events: mpsc::UnboundedSender<DownloadEvent>,
    /// How many downloads may run at once.
    max_active: AtomicUsize,
    state: Mutex<Downloads>,
}

impl Inner {
    /// Start waiting downloads while a slot is free.
    fn pump(self: &Arc<Self>) {
        let mut st = self.state.lock().unwrap();
        let max = self.max_active.load(Ordering::SeqCst);
        while st.active < max {
            let Some(id) = st.waiting.pop_front() else {
                break;
            };
            let Some(shared) = st.by_id.get(&id).cloned() else {
                continue;
            };
            st.active += 1;
            let inner = self.clone();
            tokio::spawn(async move {
                run(inner.clone(), shared).await;
                inner.state.lock().unwrap().active -= 1;
                inner.pump();
            });
        }
    }
}

/// The downloads of one app, and the events they produce.
pub struct Engine {
    inner: Arc<Inner>,
    next_id: AtomicU64,
}

impl Engine {
    /// A new engine and the events it will send.
    pub fn new(transport: Transport) -> (Engine, mpsc::UnboundedReceiver<DownloadEvent>) {
        let (events, incoming) = mpsc::unbounded_channel();
        let inner = Arc::new(Inner {
            transport,
            events,
            max_active: AtomicUsize::new(DEFAULT_ACTIVE),
            state: Mutex::new(Downloads {
                by_id: HashMap::new(),
                waiting: VecDeque::new(),
                active: 0,
            }),
        });
        (
            Engine {
                inner,
                next_id: AtomicU64::new(1),
            },
            incoming,
        )
    }

    /// How many downloads may run at once; the rest wait in order.
    pub fn set_max_active(&self, n: usize) {
        self.inner.max_active.store(n.max(1), Ordering::SeqCst);
        self.inner.pump();
    }

    /// How many may run at once.
    pub fn max_active(&self) -> usize {
        self.inner.max_active.load(Ordering::SeqCst)
    }

    /// Make the next added download take `id`: a restarted app continues the saved list's
    /// numbering instead of reusing its ids.
    pub fn set_next_id(&self, id: u64) {
        self.next_id.store(id, Ordering::Relaxed);
    }

    /// Add a download and start it at once.
    pub fn add(&self, job: Job) -> DownloadId {
        let id = DownloadId(self.next_id.fetch_add(1, Ordering::Relaxed));
        let name = job
            .name
            .clone()
            .or_else(|| {
                job.url
                    .path_segments()
                    .and_then(|mut s| s.rfind(|p| !p.is_empty()))
                    .map(decoded)
            })
            .unwrap_or_else(|| "download.bin".into());
        let file = job.folder.join(&name);
        let mut state = Download {
            id,
            url: job.url.to_string(),
            name,
            host: job.url.host_str().unwrap_or_default().to_owned(),
            folder: job.folder,
            size: None,
            downloaded: 0,
            speed: 0.0,
            connections: job.connections.max(1),
            status: Status::Queued,
            segments: Vec::new(),
            description: String::new(),
            error: None,
            elapsed: 0.0,
        };
        // An unfinished download of this address at this path continues where it stopped,
        // even after the app restarted.
        if file.exists()
            && let Some(saved) = ResumeState::load(&file)
            && saved.url == state.url
        {
            state.size = Some(saved.size);
            state.downloaded = saved.done();
            state.segments = saved.segments;
        }
        let shared = Arc::new(Shared {
            url: job.url,
            file,
            connections: job.connections.max(1),
            started: Mutex::new(None),
            state: Mutex::new(state),
            cancel: Mutex::new(CancellationToken::new()),
            meter: Mutex::new(Meter {
                at: Instant::now(),
                done: 0,
            }),
            segment_meters: Mutex::new(Vec::new()),
        });
        {
            let mut st = self.inner.state.lock().unwrap();
            st.by_id.insert(id, shared);
            st.waiting.push_back(id);
        }
        let _ = self.inner.events.send(DownloadEvent::Added { id });
        // It starts now if a slot is free, else when one is.
        self.inner.pump();
        id
    }

    /// Stop a download; what is written stays for a later [`Self::resume`].
    pub fn pause(&self, id: DownloadId) {
        let shared = {
            let mut st = self.inner.state.lock().unwrap();
            let was_waiting = st.waiting.contains(&id);
            st.waiting.retain(|x| *x != id);
            let shared = st.by_id.get(&id).cloned();
            // A waiting one never runs, so nothing else would mark it paused.
            if was_waiting && let Some(shared) = &shared {
                let mut d = shared.state.lock().unwrap();
                if d.status == Status::Queued {
                    d.status = Status::Paused;
                }
            }
            shared
        };
        if let Some(shared) = shared {
            shared.cancel.lock().unwrap().cancel();
        }
    }

    /// Continue a paused download from where it stopped (it waits for a slot).
    pub fn resume(&self, id: DownloadId) {
        let shared = self.inner.state.lock().unwrap().by_id.get(&id).cloned();
        let Some(shared) = shared else { return };
        {
            let mut st = shared.state.lock().unwrap();
            if !matches!(st.status, Status::Paused | Status::Error) {
                return;
            }
            st.status = Status::Queued;
            st.error = None;
        }
        *shared.cancel.lock().unwrap() = CancellationToken::new();
        {
            let mut st = self.inner.state.lock().unwrap();
            if !st.waiting.contains(&id) {
                st.waiting.push_back(id);
            }
        }
        self.inner.pump();
    }

    /// Take it off the list (its file stays). Returns whether it was there.
    pub fn remove(&self, id: DownloadId) -> bool {
        let shared = {
            let mut st = self.inner.state.lock().unwrap();
            st.waiting.retain(|x| *x != id);
            st.by_id.remove(&id)
        };
        match shared {
            Some(shared) => {
                shared.cancel.lock().unwrap().cancel();
                let _ = self.inner.events.send(DownloadEvent::Removed {
                    id,
                    file_deleted: false,
                });
                self.inner.pump();
                true
            }
            None => false,
        }
    }
}

impl DownloadList for Engine {
    fn downloads(&self) -> Vec<Download> {
        let st = self.inner.state.lock().unwrap();
        let mut all: Vec<Download> = st.by_id.values().map(|s| shown(s)).collect();
        all.sort_by_key(|d| d.id);
        all
    }

    fn download(&self, id: DownloadId) -> Option<Download> {
        self.inner
            .state
            .lock()
            .unwrap()
            .by_id
            .get(&id)
            .map(|s| shown(s))
    }

    fn count(&self, status: Status) -> usize {
        self.downloads()
            .iter()
            .filter(|d| d.status == status)
            .count()
    }

    fn any_active(&self) -> bool {
        self.downloads().iter().any(|d| d.status.is_active())
    }

    fn total_speed(&self) -> Speed {
        self.downloads()
            .iter()
            .filter(|d| d.status.is_active())
            .map(|d| d.speed)
            .sum()
    }
}

impl DownloadActions for Engine {
    fn start(&mut self, id: DownloadId) {
        self.resume(id);
    }

    fn pause(&mut self, id: DownloadId) {
        Engine::pause(self, id);
    }

    fn remove(&mut self, id: DownloadId) -> bool {
        Engine::remove(self, id)
    }
}

/// One download as the app sees it, with how long it has run.
fn shown(shared: &Shared) -> Download {
    let mut d = shared.state.lock().unwrap().clone();
    d.elapsed = shared
        .started
        .lock()
        .unwrap()
        .map_or(0.0, |t| t.elapsed().as_secs_f64());
    d
}

async fn run(inner: Arc<Inner>, shared: Arc<Shared>) {
    let id = shared.id();
    let result = drive(&inner.transport, &inner.events, &shared).await;
    let mut st = shared.state.lock().unwrap();
    st.speed = 0.0;
    for s in &mut st.segments {
        s.active = false;
        s.speed = 0.0;
    }
    if shared.cancelled() {
        st.status = Status::Paused;
        drop(st);
        save_resume(&shared, Status::Paused);
        let _ = inner.events.send(DownloadEvent::Paused { id });
        return;
    }
    match result {
        Ok(()) => {
            st.status = Status::Complete;
            let size = st.size.unwrap_or(st.downloaded);
            drop(st);
            // The file is whole: the resume state is done with.
            ResumeState::remove(&shared.file);
            let seconds = shared
                .started
                .lock()
                .unwrap()
                .map_or(0.0, |t| t.elapsed().as_secs_f64());
            let _ = inner.events.send(DownloadEvent::Completed {
                id,
                path: shared.file.clone(),
                size,
                seconds,
            });
        }
        Err(e) => {
            let error = e.to_string();
            st.status = Status::Error;
            st.error = Some(error.clone());
            drop(st);
            save_resume(&shared, Status::Error);
            let _ = inner.events.send(DownloadEvent::Failed { id, error });
        }
    }
}

/// Keep what is written, so a later start continues - only while the download is still in
/// `only_if`: a run that ended after another one took over must not write over the newer state.
/// A state that can't be saved costs a restart of that download, never its data: the file
/// itself stays.
fn save_resume(shared: &Shared, only_if: Status) {
    let (url, size, segments) = {
        let st = shared.state.lock().unwrap();
        if st.status != only_if {
            return;
        }
        let Some(size) = st.size else { return };
        (st.url.clone(), size, st.segments.clone())
    };
    let state = ResumeState {
        url,
        size,
        segments,
    };
    let _ = state.save(&shared.file);
}

/// One download's whole life: probe if needed, plan, run the workers, check the result.
async fn drive(
    transport: &Transport,
    events: &mpsc::UnboundedSender<DownloadEvent>,
    shared: &Arc<Shared>,
) -> Result<(), EngineError> {
    let size = {
        let known = shared.state.lock().unwrap().size;
        match known {
            Some(size) => size,
            None => {
                let info = transport.probe(&shared.url).await?;
                let size = info.size.unwrap_or(0);
                let n = if info.ranges { shared.connections } else { 1 };
                let mut st = shared.state.lock().unwrap();
                st.size = Some(size);
                st.connections = n;
                st.segments = plan(size, n)
                    .into_iter()
                    .map(|(start, end)| Segment {
                        start,
                        end,
                        done: 0,
                        active: true,
                        speed: 0.0,
                    })
                    .collect();
                size
            }
        }
    };
    {
        let mut st = shared.state.lock().unwrap();
        st.status = Status::Downloading;
        *shared.started.lock().unwrap() = Some(Instant::now());
        *shared.meter.lock().unwrap() = Meter {
            at: Instant::now(),
            done: st.downloaded,
        };
        let n = st.segments.len();
        drop(st);
        let mut meters = shared.segment_meters.lock().unwrap();
        if meters.len() != n {
            *meters = (0..n)
                .map(|_| Meter {
                    at: Instant::now(),
                    done: 0,
                })
                .collect();
        }
    }
    let _ = events.send(DownloadEvent::Started { id: shared.id() });
    if size == 0 {
        return Ok(());
    }
    let file = tokio::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(&shared.file)
        .await?;
    file.set_len(size).await?;
    drop(file);

    let count = shared.state.lock().unwrap().segments.len();
    let mut tasks = Vec::with_capacity(count);
    for index in 0..count {
        tasks.push(tokio::spawn(worker(
            transport.clone(),
            shared.clone(),
            events.clone(),
            index,
        )));
    }
    let mut first_error = None;
    for task in tasks {
        match task.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                first_error.get_or_insert(e);
                shared.cancel.lock().unwrap().cancel();
            }
            Err(e) => {
                first_error.get_or_insert(EngineError::Io(std::io::Error::other(e)));
                shared.cancel.lock().unwrap().cancel();
            }
        }
    }
    if shared.cancelled() {
        return Ok(());
    }
    if let Some(e) = first_error {
        return Err(e);
    }
    let downloaded = shared.state.lock().unwrap().downloaded;
    if downloaded < size {
        return Err(EngineError::Incomplete(downloaded, size));
    }
    Ok(())
}

/// A path part as a file name: percent escapes decoded (`Mutiny%20(2026)` → `Mutiny (2026)`).
fn decoded(part: &str) -> String {
    percent_encoding::percent_decode_str(part)
        .decode_utf8_lossy()
        .into_owned()
}

/// Byte ranges for `n` connections: contiguous, covering `0..size`, ends included.
fn plan(size: u64, n: usize) -> Vec<(u64, u64)> {
    if size == 0 {
        return Vec::new();
    }
    let n = (n as u64).clamp(1, size);
    (0..n)
        .map(|i| {
            let start = size * i / n;
            let end = size * (i + 1) / n - 1;
            (start, end)
        })
        .collect()
}

async fn worker(
    transport: Transport,
    shared: Arc<Shared>,
    events: mpsc::UnboundedSender<DownloadEvent>,
    index: usize,
) -> Result<(), EngineError> {
    // This run's token: a later resume replaces the shared one, and this run must stay stopped.
    let cancel = shared.cancel.lock().unwrap().clone();
    let (end, mut offset, segmented) = {
        let st = shared.state.lock().unwrap();
        let s = &st.segments[index];
        (s.end, s.start + s.done, st.segments.len() > 1)
    };
    let mut file = tokio::fs::OpenOptions::new()
        .write(true)
        .open(&shared.file)
        .await?;
    if !segmented {
        // One connection: the whole file from where it stopped. A server that ignores
        // Range answers 200 with the file from its start: skip what is already written.
        let response = tokio::select! {
            _ = cancel.cancelled() => return Ok(()),
            r = transport.get(&shared.url, Some((offset, end))) => r?,
        };
        let mut skip = 0;
        if response.status().as_u16() == 206 {
            file.seek(SeekFrom::Start(offset)).await?;
        } else {
            skip = offset;
            file.seek(SeekFrom::Start(0)).await?;
        }
        let mut response = response;
        loop {
            // A pause stops at once, even while a slow chunk is on its way.
            let chunk = tokio::select! {
                _ = cancel.cancelled() => return Ok(()),
                c = response.chunk() => c.map_err(|e| EngineError::Transport(e.into()))?,
            };
            let Some(chunk) = chunk else { break };
            let mut data: &[u8] = &chunk;
            if skip > 0 {
                let n = skip.min(data.len() as u64) as usize;
                skip -= n as u64;
                data = &data[n..];
            }
            if data.is_empty() {
                continue;
            }
            file.write_all(data).await?;
            shared.note(index, data.len() as u64, &events);
        }
        return Ok(());
    }
    while offset <= end {
        if cancel.is_cancelled() {
            return Ok(());
        }
        let last = (offset + CHUNK - 1).min(end);
        let mut response = tokio::select! {
            _ = cancel.cancelled() => return Ok(()),
            r = transport.get(&shared.url, Some((offset, last))) => r?,
        };
        if response.status().as_u16() != 206 {
            return Err(EngineError::RangeIgnored);
        }
        file.seek(SeekFrom::Start(offset)).await?;
        loop {
            let chunk = tokio::select! {
                _ = cancel.cancelled() => return Ok(()),
                c = response.chunk() => c.map_err(|e| EngineError::Transport(e.into()))?,
            };
            let Some(chunk) = chunk else { break };
            file.write_all(&chunk).await?;
            offset += chunk.len() as u64;
            shared.note(index, chunk.len() as u64, &events);
        }
    }
    Ok(())
}
