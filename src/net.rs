//! Network plumbing shared by OST's HTTP requests: timing logs for
//! requests, new connections and token mints (TASK-0458).
//!
//! Everything here logs at debug level under the `ost_net` target
//! (`RUST_LOG=warn,ost_net=debug`), and never a token: a request is named
//! by its method, host and the first segments of its path (no query), a
//! token mint by its scope.

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll};
use std::time::Instant;

/// The log target of every timing line here.
pub const TARGET: &str = "ost_net";

/// Connections opened (TCP and TLS) by the clients that count them.
static CONNECTIONS: AtomicU64 = AtomicU64::new(0);
/// Requests sent through [`TimedSend`].
static REQUESTS: AtomicU64 = AtomicU64::new(0);

/// How many connections the counted clients have opened so far.
pub fn connections() -> u64 {
    CONNECTIONS.load(Ordering::Relaxed)
}

/// Whether the timing logs are on (debug level for [`TARGET`]).
pub fn timing() -> bool {
    tracing::enabled!(target: TARGET, tracing::Level::DEBUG)
}

/// A request named for the log: method, host and up to six path
/// segments, with ids (anything with `:`, `@` or `%`, or long) as `…`;
/// never the query (it can carry a token).
pub fn describe(method: &reqwest::Method, url: &reqwest::Url) -> String {
    let path: Vec<&str> = url
        .path_segments()
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .take(6)
        .map(|s| {
            if s.len() > 24 || s.contains([':', '@', '%']) {
                "…"
            } else {
                s
            }
        })
        .collect();
    format!(
        "{method} {}/{}",
        url.host_str().unwrap_or_default(),
        path.join("/")
    )
}

/// The connector layer that counts and times new connections
/// (`reqwest::ClientBuilder::connector_layer`). A request that opens no
/// connection went over one kept from before.
#[derive(Clone, Copy, Default)]
pub struct ConnectionLog;

impl<S> tower_layer::Layer<S> for ConnectionLog {
    type Service = ConnectionLogService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        ConnectionLogService { inner }
    }
}

#[derive(Clone)]
pub struct ConnectionLogService<S> {
    inner: S,
}

impl<S, R> tower_service::Service<R> for ConnectionLogService<S>
where
    S: tower_service::Service<R>,
    S::Future: Send + 'static,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<S::Response, S::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: R) -> Self::Future {
        let started = Instant::now();
        let fut = self.inner.call(req);
        Box::pin(async move {
            let r = fut.await;
            if r.is_ok() {
                let n = CONNECTIONS.fetch_add(1, Ordering::Relaxed) + 1;
                tracing::debug!(
                    target: TARGET,
                    connection = n,
                    ms = started.elapsed().as_millis() as u64,
                    "new connection (TCP and TLS)"
                );
            } else {
                tracing::debug!(
                    target: TARGET,
                    ms = started.elapsed().as_millis() as u64,
                    "connection failed"
                );
            }
            r
        })
    }
}

/// `send()` with a timing line: what was asked, the answer's status and
/// HTTP version, how long it took, and how many connections were opened
/// meanwhile (0: it went over a kept one, unless another request opened
/// one at the same time).
pub trait TimedSend {
    fn send_timed(self) -> impl Future<Output = reqwest::Result<reqwest::Response>> + Send;
}

impl TimedSend for reqwest::RequestBuilder {
    async fn send_timed(self) -> reqwest::Result<reqwest::Response> {
        if !timing() {
            return self.send().await;
        }
        let (client, request) = self.build_split();
        let request = request?;
        let what = describe(request.method(), request.url());
        let n = REQUESTS.fetch_add(1, Ordering::Relaxed) + 1;
        let conns = connections();
        let started = Instant::now();
        let r = client.execute(request).await;
        let ms = started.elapsed().as_millis() as u64;
        let opened = connections().saturating_sub(conns);
        match &r {
            Ok(resp) => tracing::debug!(
                target: TARGET,
                request = n,
                status = resp.status().as_u16(),
                version = ?resp.version(),
                ms,
                opened,
                "{what}"
            ),
            Err(e) => tracing::debug!(
                target: TARGET,
                request = n,
                timeout = e.is_timeout(),
                connect = e.is_connect(),
                ms,
                opened,
                "{what} failed"
            ),
        }
        r
    }
}

/// Times `f` and logs `what` with how long it took (debug, [`TARGET`]).
pub async fn timed<T, F: Future<Output = T>>(what: &str, f: F) -> T {
    if !timing() {
        return f.await;
    }
    let started = Instant::now();
    let r = f.await;
    tracing::debug!(
        target: TARGET,
        ms = started.elapsed().as_millis() as u64,
        "{what}"
    );
    r
}

/// A response's body, read piece by piece and given up as soon as it
/// passes `max` bytes (a declared `Content-Length` over `max` is refused
/// before anything is read), so a server can't make OST buffer, or write
/// to disk, more than the caller expects; a chunked body without a length
/// is counted as it comes.
pub async fn read_capped(mut resp: reqwest::Response, max: usize) -> anyhow::Result<Vec<u8>> {
    if resp.content_length().is_some_and(|n| n > max as u64) {
        anyhow::bail!("The answer is larger than {max} bytes");
    }
    let mut out = Vec::new();
    while let Some(chunk) = resp.chunk().await? {
        if out.len() + chunk.len() > max {
            anyhow::bail!("The answer is larger than {max} bytes");
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

/// A local HTTP server for tests of capped and timed reads.
#[cfg(test)]
pub(crate) mod mock {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// Answers every connection with `head` (status line and headers,
    /// without the blank line) and then `body`, written in pieces with
    /// `gap` between them. Its `http://127.0.0.1:port/` address.
    pub(crate) async fn serve(
        head: &'static str,
        body: Vec<Vec<u8>>,
        gap: std::time::Duration,
    ) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = listener.accept().await {
                let body = body.clone();
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 8192];
                    let _ = s.read(&mut buf).await;
                    if s.write_all(format!("{head}\r\n\r\n").as_bytes())
                        .await
                        .is_err()
                    {
                        return;
                    }
                    for piece in body {
                        if s.write_all(&piece).await.is_err() {
                            return;
                        }
                        let _ = s.flush().await;
                        tokio::time::sleep(gap).await;
                    }
                });
            }
        });
        format!("http://{addr}/")
    }

    /// `piece` as one chunk of a chunked body.
    pub(crate) fn chunk(piece: &[u8]) -> Vec<u8> {
        let mut c = format!("{:x}\r\n", piece.len()).into_bytes();
        c.extend_from_slice(piece);
        c.extend_from_slice(b"\r\n");
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn bodies_stop_at_the_cap() {
        use mock::{chunk, serve};
        let ms = std::time::Duration::from_millis(1);
        // A declared length over the cap is refused before the body.
        let url = serve(
            "HTTP/1.1 200 OK\r\ncontent-length: 1000000",
            vec![vec![b'x'; 10]],
            ms,
        )
        .await;
        let r = reqwest::get(&url).await.unwrap();
        assert!(read_capped(r, 1000).await.is_err());
        // A chunked body with no length is cut off once it passes the cap.
        let piece = vec![b'x'; 400];
        let url = serve(
            "HTTP/1.1 200 OK\r\ntransfer-encoding: chunked",
            vec![chunk(&piece); 100],
            ms,
        )
        .await;
        let r = reqwest::get(&url).await.unwrap();
        let e = read_capped(r, 1000).await.unwrap_err();
        assert!(e.to_string().contains("larger than 1000"), "{e}");
        // Under the cap, the whole body.
        let url = serve(
            "HTTP/1.1 200 OK\r\ntransfer-encoding: chunked",
            vec![chunk(&piece), chunk(&piece), b"0\r\n\r\n".to_vec()],
            ms,
        )
        .await;
        let r = reqwest::get(&url).await.unwrap();
        assert_eq!(read_capped(r, 1000).await.unwrap().len(), 800);
    }

    #[test]
    fn a_request_is_named_without_its_query() {
        let url = reqwest::Url::parse(
            "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/19:abc@thread.v2/messages?pageSize=50&token=secret",
        )
        .unwrap();
        let d = describe(&reqwest::Method::GET, &url);
        assert_eq!(
            d,
            "GET amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/…/messages"
        );
        assert!(!d.contains("secret"));
    }

    #[test]
    fn long_segments_are_left_out() {
        let url =
            reqwest::Url::parse(&format!("https://h.example/v1/{}", "a".repeat(100))).unwrap();
        assert_eq!(
            describe(&reqwest::Method::POST, &url),
            "POST h.example/v1/…"
        );
    }
}

#[cfg(test)]
#[path = "net_timing_tests.rs"]
mod timing_tests;
