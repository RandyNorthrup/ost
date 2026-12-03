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

#[cfg(test)]
mod tests {
    use super::*;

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
