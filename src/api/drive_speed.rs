//! OneDrive and SharePoint requests made fast (TASK-0470): Graph `$batch`
//! in place of one GET per item, at most a few batches or requests in
//! flight at once, and debug-level timing lines.
//!
//! Timing lines go to the `ost_drive` target at debug level
//! (`RUST_LOG=warn,ost_drive=debug`) and name the operation and how many
//! rows it had, never a file name, an id or a token.

use std::future::Future;
use std::time::Instant;

use futures::StreamExt;
use serde_json::{Value, json};

use super::client::TeamsClient;

/// The log target of the timing lines.
pub const TARGET: &str = "ost_drive";
/// Graph answers at most 20 requests per `$batch`.
pub const BATCH_SIZE: usize = 20;
/// Batches (or single requests) in flight at once: enough to hide the
/// round trips, few enough to stay clear of Graph's throttling (Teams'
/// own clients keep about this many).
pub const IN_FLIGHT: usize = 4;

/// A timing line: `op` (a fixed name such as "load:folder") took this
/// long since `started` and had `rows` rows.
pub fn timing(op: &str, started: Instant, rows: usize) {
    tracing::debug!(
        target: TARGET,
        op,
        rows,
        ms = started.elapsed().as_millis() as u64,
        "timing"
    );
}

/// Run `f` and log how long it took as `op`, with the rows `count` finds
/// in its answer.
pub async fn timed<T, F: Future<Output = T>>(op: &str, count: impl Fn(&T) -> usize, f: F) -> T {
    let started = Instant::now();
    let out = f.await;
    timing(op, started, count(&out));
    out
}

/// `f` over every item, at most `limit` at once, the answers in the
/// items' order.
pub async fn ordered<I, T, F, Fut>(items: Vec<I>, limit: usize, f: F) -> Vec<T>
where
    F: Fn(I) -> Fut,
    Fut: Future<Output = T>,
{
    futures::stream::iter(items.into_iter().map(f))
        .buffered(limit.max(1))
        .collect()
        .await
}

/// The `$batch` body for these GETs (Graph paths, each with its query),
/// ids "0".. in order.
pub fn batch_body(paths: &[String]) -> Value {
    json!({ "requests": paths.iter().enumerate().map(|(i, p)| json!({
        "id": i.to_string(),
        "method": "GET",
        "url": p,
    })).collect::<Vec<_>>() })
}

/// The answers of a `$batch` reply in the requests' order (`n` of them):
/// each 2xx answer's body, None for a failed one or one missing.
pub fn batch_answers(reply: &Value, n: usize) -> Vec<Option<Value>> {
    let mut out = vec![None; n];
    for r in reply["responses"].as_array().into_iter().flatten() {
        let Some(i) = r["id"].as_str().and_then(|i| i.parse::<usize>().ok()) else {
            continue;
        };
        let ok = r["status"]
            .as_u64()
            .is_some_and(|s| (200..300).contains(&s));
        if ok && i < n {
            out[i] = Some(r["body"].clone());
        }
    }
    out
}

/// GET each Graph path through `$batch`, 20 to a batch and a few batches
/// at once; the bodies in the paths' order (None where Graph failed).
pub async fn graph_gets(client: &TeamsClient, paths: &[String]) -> Vec<Option<Value>> {
    let chunks: Vec<Vec<String>> = paths.chunks(BATCH_SIZE).map(<[String]>::to_vec).collect();
    ordered(chunks, IN_FLIGHT, |chunk| async move {
        let n = chunk.len();
        match client.graph_post("/$batch", &batch_body(&chunk)).await {
            Ok(r) => batch_answers(&r.json().await.unwrap_or_default(), n),
            Err(e) => {
                tracing::warn!("Graph batch: {e:#}");
                vec![None; n]
            }
        }
    })
    .await
    .into_iter()
    .flatten()
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn a_batch_names_each_request_by_its_place() {
        let b = batch_body(&["/users/a?$select=mail".into(), "/users/b".into()]);
        assert_eq!(b["requests"][0]["id"], "0");
        assert_eq!(b["requests"][1]["url"], "/users/b");
        assert_eq!(b["requests"][1]["method"], "GET");
    }

    #[test]
    fn answers_come_back_in_order_whatever_order_graph_sends() {
        let reply = json!({ "responses": [
            { "id": "2", "status": 200, "body": { "v": 2 } },
            { "id": "0", "status": 200, "body": { "v": 0 } },
            { "id": "1", "status": 404, "body": { "error": {} } },
            { "id": "9", "status": 200, "body": { "v": 9 } },
        ]});
        let a = batch_answers(&reply, 4);
        assert_eq!(a[0].as_ref().unwrap()["v"], 0);
        assert!(a[1].is_none(), "a failed answer is None");
        assert_eq!(a[2].as_ref().unwrap()["v"], 2);
        assert!(a[3].is_none(), "a missing answer is None");
    }

    #[tokio::test]
    async fn ordered_keeps_order_and_never_runs_more_than_the_limit() {
        let running = Arc::new(AtomicUsize::new(0));
        let most = Arc::new(AtomicUsize::new(0));
        let out = ordered((0..50).collect(), 4, |i: u64| {
            let (running, most) = (running.clone(), most.clone());
            async move {
                let now = running.fetch_add(1, Ordering::SeqCst) + 1;
                most.fetch_max(now, Ordering::SeqCst);
                // Later items finish sooner: the order must still hold.
                tokio::time::sleep(std::time::Duration::from_millis(50 - i)).await;
                running.fetch_sub(1, Ordering::SeqCst);
                i * 2
            }
        })
        .await;
        assert_eq!(out, (0..50).map(|i| i * 2).collect::<Vec<_>>());
        assert_eq!(most.load(Ordering::SeqCst), 4, "four at once, no more");
    }

    #[tokio::test]
    async fn fifty_requests_four_at_a_time_take_about_a_quarter_of_the_sequential_time() {
        let started = std::time::Instant::now();
        ordered((0..50).collect(), IN_FLIGHT, |_: u32| async {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        })
        .await;
        // Sequential: 50 x 20 ms = 1 s. Four at once: 13 rounds, 260 ms.
        let ms = started.elapsed().as_millis();
        assert!((250..700).contains(&ms), "{ms} ms");
    }
}
