//! DWNDO's HTTP transport: what the network gives, without the download logic.
//!
//! DWNDO-owned code. It asks a server about a file, hands out byte ranges and never
//! decides how a download is split, stored or resumed - that is the engine's.

use reqwest::header::{CONTENT_DISPOSITION, CONTENT_RANGE, CONTENT_TYPE, RANGE};
use reqwest::{Client, Response, StatusCode};
use url::Url;

/// What a server says about a file before it is downloaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileInfo {
    /// The address that answered, after redirects.
    pub url: Url,
    /// The whole file's size, when the server said it.
    pub size: Option<u64>,
    /// Does the server take byte ranges? A segmented download needs it.
    pub ranges: bool,
    /// The name the server gives it, if any.
    pub file_name: Option<String>,
    /// Its media type.
    pub content_type: Option<String>,
}

/// Why a request could not be made.
#[derive(Debug, thiserror::Error)]
pub enum TransportError {
    /// Only what the download engine can carry.
    #[error("only http and https addresses can be downloaded")]
    Scheme,
    /// The server refused (404, 403, 500…).
    #[error("the server answered {0}")]
    Status(StatusCode),
    /// The network failed.
    #[error(transparent)]
    Http(#[from] reqwest::Error),
}

/// A connection pool to the servers, kept for reuse between downloads.
#[derive(Clone, Debug)]
pub struct Transport {
    client: Client,
}

impl Transport {
    /// A transport with the default client.
    pub fn new() -> Result<Self, TransportError> {
        Ok(Self {
            client: Client::builder().build()?,
        })
    }

    /// A transport over an already configured client (proxy, DNS, timeouts: the engine's).
    pub fn with_client(client: Client) -> Self {
        Self { client }
    }

    /// Ask what the file is, without downloading it: one byte is asked for.
    pub async fn probe(&self, url: &Url) -> Result<FileInfo, TransportError> {
        check_scheme(url)?;
        let response = self
            .client
            .get(url.clone())
            .header(RANGE, "bytes=0-0")
            .send()
            .await?;
        let head = |response: Response, ranges: bool| {
            let url = response.url().clone();
            let (size, file_name, content_type) = {
                let headers = response.headers();
                (
                    if ranges {
                        headers
                            .get(CONTENT_RANGE)
                            .and_then(|v| v.to_str().ok())
                            .and_then(total_of)
                    } else {
                        response.content_length()
                    },
                    headers
                        .get(CONTENT_DISPOSITION)
                        .and_then(|v| v.to_str().ok())
                        .and_then(file_name_of),
                    headers
                        .get(CONTENT_TYPE)
                        .and_then(|v| v.to_str().ok())
                        .map(str::to_owned),
                )
            };
            FileInfo {
                file_name: file_name.or_else(|| last_part(&url)),
                url,
                size,
                ranges,
                content_type,
            }
        };
        // An empty file: the server refuses the range but names the size.
        if response.status() == StatusCode::RANGE_NOT_SATISFIABLE {
            return Ok(head(response, true));
        }
        let response = ok(response)?;
        let partial = response.status() == StatusCode::PARTIAL_CONTENT;
        Ok(head(response, partial))
    }

    /// Ask for `range` (first and last byte, both included) or, without one, the whole file.
    /// The body is streamed: the caller reads it at its own pace.
    pub async fn get(
        &self,
        url: &Url,
        range: Option<(u64, u64)>,
    ) -> Result<Response, TransportError> {
        check_scheme(url)?;
        let mut request = self.client.get(url.clone());
        if let Some((first, last)) = range {
            request = request.header(RANGE, format!("bytes={first}-{last}"));
        }
        ok(request.send().await?)
    }
}

/// The response, or the reason it can't be used: the server's status, or the network's error.
fn ok(response: Response) -> Result<Response, TransportError> {
    match response.status().is_success() {
        true => Ok(response),
        false => Err(TransportError::Status(response.status())),
    }
}

fn check_scheme(url: &Url) -> Result<(), TransportError> {
    matches!(url.scheme(), "http" | "https")
        .then_some(())
        .ok_or(TransportError::Scheme)
}

/// The whole size a `Content-Range` names: `bytes 0-0/12345`; none for `*`.
fn total_of(value: &str) -> Option<u64> {
    value.rsplit_once('/')?.1.trim().parse().ok()
}

/// The name in a `Content-Disposition`: `filename*=UTF-8''n`, `filename="n"` or `filename=n`.
fn file_name_of(value: &str) -> Option<String> {
    let value = value.trim();
    let rest = value
        .split(';')
        .find_map(|part| part.trim().strip_prefix("filename*="))
        .map(|v| {
            v.rsplit_once("''")
                .map_or(v, |(_, name)| name)
                .trim()
                .to_owned()
        })
        .or_else(|| {
            value
                .split(';')
                .find_map(|part| part.trim().strip_prefix("filename="))
                .map(|v| v.trim().trim_matches('"').to_owned())
        })?;
    (!rest.is_empty()).then_some(rest)
}

/// The address's last part, if it has one.
fn last_part(url: &Url) -> Option<String> {
    url.path_segments()?
        .rfind(|s| !s.is_empty())
        .map(str::to_owned)
}
