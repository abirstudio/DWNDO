//! The transport against the lab's real HTTP server: probes, ranges, redirects, refusals.

use dwn_do_transport::{Transport, TransportError};
use mdm_labserver::{Config, LabServer, content};
use url::Url;

fn filled(seed: u64, offset: u64, len: usize) -> Vec<u8> {
    let mut buf = vec![0u8; len];
    content::fill(seed, offset, &mut buf);
    buf
}

#[tokio::test]
async fn probes_and_downloads_the_whole_file() {
    let lab = LabServer::start(Config::default()).await.unwrap();
    let url: Url = lab.url("/gen/64K/file.bin?seed=7").parse().unwrap();
    let t = Transport::new().unwrap();
    let info = t.probe(&url).await.unwrap();
    assert_eq!(info.size, Some(64 * 1024));
    assert!(info.ranges, "the lab takes ranges");
    assert_eq!(info.file_name.as_deref(), Some("file.bin"));
    assert_eq!(info.url, url, "nothing redirected it");
    let body = t.get(&url, None).await.unwrap().bytes().await.unwrap();
    assert_eq!(body.as_ref(), filled(7, 0, 64 * 1024).as_slice());
}

#[tokio::test]
async fn a_range_returns_exactly_those_bytes() {
    let lab = LabServer::start(Config::default()).await.unwrap();
    let url: Url = lab.url("/gen/64K/file.bin?seed=7").parse().unwrap();
    let t = Transport::new().unwrap();
    let part = t.get(&url, Some((1000, 1999))).await.unwrap();
    assert_eq!(part.status(), reqwest::StatusCode::PARTIAL_CONTENT);
    let body = part.bytes().await.unwrap();
    assert_eq!(body.as_ref(), filled(7, 1000, 1000).as_slice());
}

#[tokio::test]
async fn a_server_without_ranges_is_reported() {
    let lab = LabServer::start(Config::default()).await.unwrap();
    let url: Url = lab.url("/gen/4K/no.bin?seed=3&no_range=1").parse().unwrap();
    let t = Transport::new().unwrap();
    let info = t.probe(&url).await.unwrap();
    assert!(!info.ranges, "the server ignores Range");
    assert_eq!(info.size, Some(4096));
}

#[tokio::test]
async fn a_redirect_is_followed_and_the_final_address_kept() {
    let lab = LabServer::start(Config::default()).await.unwrap();
    let target: Url = lab.url("/gen/1K/r.bin?seed=1").parse().unwrap();
    let mut url: Url = lab.url("/redirect").parse().unwrap();
    url.query_pairs_mut().append_pair("to", target.as_str());
    let t = Transport::new().unwrap();
    let info = t.probe(&url).await.unwrap();
    assert_eq!(info.url, target);
    assert_eq!(info.size, Some(1024));
}

#[tokio::test]
async fn refusals_are_errors() {
    let lab = LabServer::start(Config::default()).await.unwrap();
    let t = Transport::new().unwrap();
    let missing: Url = lab.url("/nothing/here.bin").parse().unwrap();
    match t.get(&missing, None).await {
        Err(TransportError::Status(s)) => assert_eq!(s, reqwest::StatusCode::NOT_FOUND),
        other => panic!("expected a 404, got {other:?}"),
    }
    let ftp: Url = "ftp://example.com/a.bin".parse().unwrap();
    assert!(matches!(
        t.get(&ftp, None).await,
        Err(TransportError::Scheme)
    ));
    assert!(matches!(t.probe(&ftp).await, Err(TransportError::Scheme)));
}
