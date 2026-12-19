//! The engine against the lab's real HTTP server: a whole download, a pause and resume, a
//! server without ranges, and a failure.

use std::time::Duration;

use dwn_do_engine::{Engine, Job};
use dwn_do_model::backend::DownloadList;
use dwn_do_model::{DownloadEvent, Status};
use dwn_do_transport::Transport;
use mdm_labserver::{Config, LabServer, content};
use tokio::sync::mpsc::UnboundedReceiver;
use url::Url;

const SIZE: usize = 2 * 1024 * 1024;

fn filled(seed: u64, len: usize) -> Vec<u8> {
    let mut buf = vec![0u8; len];
    content::fill(seed, 0, &mut buf);
    buf
}

fn start_engine() -> (Engine, UnboundedReceiver<DownloadEvent>) {
    Engine::new(Transport::new().unwrap())
}

/// The next event matching `want`, or a failure after a minute.
async fn next_until(
    events: &mut UnboundedReceiver<DownloadEvent>,
    want: impl Fn(&DownloadEvent) -> bool,
) -> DownloadEvent {
    loop {
        let event = tokio::time::timeout(Duration::from_secs(60), events.recv())
            .await
            .expect("an event in time")
            .expect("the events stay open");
        if want(&event) {
            return event;
        }
    }
}

#[tokio::test]
async fn downloads_over_several_connections() {
    let lab = LabServer::start(Config::default()).await.unwrap();
    let url: Url = lab.url("/gen/2M/t.bin?seed=9").parse().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (engine, mut events) = start_engine();
    let id = engine.add(Job {
        url,
        folder: dir.path().to_owned(),
        name: Some("t.bin".into()),
        connections: 4,
    });
    next_until(
        &mut events,
        |e| matches!(e, DownloadEvent::Completed { id: eid, .. } if *eid == id),
    )
    .await;
    let file = std::fs::read(dir.path().join("t.bin")).unwrap();
    assert_eq!(file.len(), SIZE);
    assert_eq!(file, filled(9, SIZE), "the bytes are the server's");
    let d = engine.download(id).unwrap();
    assert_eq!(d.status, Status::Complete);
    assert_eq!(d.downloaded, d.size.unwrap());
    assert_eq!(engine.count(Status::Complete), 1);
    assert!(!engine.any_active());
}

#[tokio::test]
async fn pause_and_resume_continue_without_gaps() {
    let lab = LabServer::start(Config::default()).await.unwrap();
    let url: Url = lab
        .url("/gen/2M/p.bin?seed=5&range_rate=128K")
        .parse()
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (engine, mut events) = start_engine();
    let id = engine.add(Job {
        url,
        folder: dir.path().to_owned(),
        name: Some("p.bin".into()),
        connections: 3,
    });
    next_until(
        &mut events,
        |e| matches!(e, DownloadEvent::Progress { downloaded, .. } if *downloaded > 0),
    )
    .await;
    engine.pause(id);
    next_until(
        &mut events,
        |e| matches!(e, DownloadEvent::Paused { id: eid } if *eid == id),
    )
    .await;
    let d = engine.download(id).unwrap();
    assert_eq!(d.status, Status::Paused);
    let partial = d.downloaded;
    assert!(partial > 0 && partial < SIZE as u64, "{partial}");
    // Nothing moves while it is paused.
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(engine.download(id).unwrap().downloaded, partial);
    engine.resume(id);
    next_until(&mut events, |e| {
        matches!(e, DownloadEvent::Completed { .. })
    })
    .await;
    let file = std::fs::read(dir.path().join("p.bin")).unwrap();
    assert_eq!(
        file,
        filled(5, SIZE),
        "no gap and no double write across the pause"
    );
}

#[tokio::test]
async fn a_server_without_ranges_downloads_on_one_connection() {
    let lab = LabServer::start(Config::default()).await.unwrap();
    let url: Url = lab.url("/gen/1M/n.bin?seed=2&no_range=1").parse().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (engine, mut events) = start_engine();
    let id = engine.add(Job {
        url,
        folder: dir.path().to_owned(),
        name: Some("n.bin".into()),
        connections: 4,
    });
    next_until(
        &mut events,
        |e| matches!(e, DownloadEvent::Completed { id: eid, .. } if *eid == id),
    )
    .await;
    let file = std::fs::read(dir.path().join("n.bin")).unwrap();
    assert_eq!(file, filled(2, 1024 * 1024));
    assert_eq!(engine.download(id).unwrap().connections, 1);
}

#[tokio::test]
async fn a_restart_continues_from_the_saved_state() {
    let lab = LabServer::start(Config::default()).await.unwrap();
    let url: Url = lab
        .url("/gen/2M/r.bin?seed=4&range_rate=128K")
        .parse()
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let job = Job {
        url,
        folder: dir.path().to_owned(),
        name: Some("r.bin".into()),
        connections: 3,
    };
    let file = dir.path().join("r.bin");
    let (engine, mut events) = start_engine();
    let id = engine.add(job.clone());
    next_until(
        &mut events,
        |e| matches!(e, DownloadEvent::Progress { downloaded, .. } if *downloaded > 0),
    )
    .await;
    engine.pause(id);
    next_until(&mut events, |e| matches!(e, DownloadEvent::Paused { .. })).await;
    let partial = engine.download(id).unwrap().downloaded;
    assert!(partial > 0 && partial < SIZE as u64, "{partial}");
    // The app closes: the engine and its events go. A new start finds the state beside the file.
    drop(engine);
    drop(events);
    assert!(dwn_do_storage::resume_path(&file).exists());
    let (engine, mut events) = start_engine();
    let id = engine.add(job);
    next_until(
        &mut events,
        |e| matches!(e, DownloadEvent::Completed { id: eid, .. } if *eid == id),
    )
    .await;
    assert_eq!(std::fs::read(&file).unwrap(), filled(4, SIZE));
    assert_eq!(engine.download(id).unwrap().status, Status::Complete);
    assert!(
        !dwn_do_storage::resume_path(&file).exists(),
        "a finished download leaves no resume state"
    );
}

#[tokio::test]
async fn only_the_allowed_number_run_at_once() {
    let lab = LabServer::start(Config::default()).await.unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (engine, mut events) = start_engine();
    engine.set_max_active(1);
    assert_eq!(engine.max_active(), 1);
    let job = |name: &str, seed: u64| Job {
        url: lab
            .url(&format!("/gen/1M/{name}?seed={seed}&range_rate=128K"))
            .parse()
            .unwrap(),
        folder: dir.path().to_owned(),
        name: Some(name.into()),
        connections: 2,
    };
    let a = engine.add(job("a.bin", 1));
    let b = engine.add(job("b.bin", 2));
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(engine.download(a).unwrap().status, Status::Downloading);
    assert_eq!(
        engine.download(b).unwrap().status,
        Status::Queued,
        "it waits"
    );
    // Pausing the running one frees the slot for the waiting one.
    engine.pause(a);
    next_until(
        &mut events,
        |e| matches!(e, DownloadEvent::Paused { id } if *id == a),
    )
    .await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(engine.download(b).unwrap().status, Status::Downloading);
    next_until(
        &mut events,
        |e| matches!(e, DownloadEvent::Completed { id, .. } if *id == b),
    )
    .await;
    // And the paused one goes back in line when continued.
    engine.resume(a);
    next_until(
        &mut events,
        |e| matches!(e, DownloadEvent::Completed { id, .. } if *id == a),
    )
    .await;
    assert_eq!(
        std::fs::read(dir.path().join("a.bin")).unwrap(),
        filled(1, 1024 * 1024)
    );
    assert_eq!(
        std::fs::read(dir.path().join("b.bin")).unwrap(),
        filled(2, 1024 * 1024)
    );
}

#[tokio::test]
async fn a_waiting_download_paused_never_starts() {
    let lab = LabServer::start(Config::default()).await.unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (engine, mut events) = start_engine();
    engine.set_max_active(1);
    let job = |name: &str, seed: u64| Job {
        url: lab
            .url(&format!("/gen/1M/{name}?seed={seed}&range_rate=128K"))
            .parse()
            .unwrap(),
        folder: dir.path().to_owned(),
        name: Some(name.into()),
        connections: 2,
    };
    let a = engine.add(job("a.bin", 1));
    let b = engine.add(job("b.bin", 2));
    tokio::time::sleep(Duration::from_millis(200)).await;
    engine.pause(b);
    next_until(
        &mut events,
        |e| matches!(e, DownloadEvent::Completed { id, .. } if *id == a),
    )
    .await;
    assert_eq!(
        engine.download(b).unwrap().status,
        Status::Paused,
        "it never took the slot"
    );
    assert!(!dir.path().join("b.bin").exists());
}

#[tokio::test]
async fn each_connection_shows_its_speed_and_the_elapsed_time() {
    let lab = LabServer::start(Config::default()).await.unwrap();
    let url: Url = lab
        .url("/gen/1M/s.bin?seed=3&range_rate=64K")
        .parse()
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (engine, _events) = start_engine();
    let id = engine.add(Job {
        url,
        folder: dir.path().to_owned(),
        name: Some("s.bin".into()),
        connections: 2,
    });
    let mut seen = false;
    for _ in 0..300 {
        if let Some(d) = engine.download(id) {
            if d.segments.iter().any(|s| s.speed > 0.0) {
                assert!(d.elapsed > 0.0, "the elapsed time is filled");
                seen = true;
                break;
            }
            if d.status.is_finished() {
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(seen, "a connection's own speed was measured");
}

#[tokio::test]
async fn a_missing_file_fails() {
    let lab = LabServer::start(Config::default()).await.unwrap();
    let url: Url = lab.url("/nothing/here.bin").parse().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (engine, mut events) = start_engine();
    let id = engine.add(Job {
        url,
        folder: dir.path().to_owned(),
        name: None,
        connections: 2,
    });
    let DownloadEvent::Failed { id: eid, error } =
        next_until(&mut events, |e| matches!(e, DownloadEvent::Failed { .. })).await
    else {
        unreachable!()
    };
    assert_eq!(eid, id);
    assert!(error.contains("404"), "{error}");
    let d = engine.download(id).unwrap();
    assert_eq!(d.status, Status::Error);
    assert_eq!(d.error.as_deref(), Some(error.as_str()));
}
