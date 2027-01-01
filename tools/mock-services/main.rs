// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! ost-mock-services: Microsoft's services as OST's integration flows need
//! them (docs/testing/coverage.md, "Integration coverage"). Built only with
//! teams-cli's `test-support` feature, which no release has.
//!
//!   ost-mock-services serve <routes.json> <state-dir>
//!       Serves the routes (teams-cli's MockServer: HTTPS for every host,
//!       its own certificate authority), writes <state-dir>/addr and
//!       <state-dir>/ca.pem for OST_MOCK_SERVICES and OST_MOCK_SERVICES_CA,
//!       and runs until <state-dir>/stop appears; then writes every request
//!       it got to <state-dir>/requests.json, each with the time it came at
//!       (`ms`, from the first).
//!   ost-mock-services seed
//!       Writes a signed-in test account to OST_PROFILE's configuration
//!       (with OST_NO_KEYRING=1: the tokens in the file): synthetic ids and
//!       obviously fake tokens, the unit tests' own.
//!
//! routes.json: `[{"method": "GET", "prefix": "https://…", "status": 200,
//! "json": …}]` (with `"location"`, that header too), or `"text"` for a text body, or `"file"` (relative to
//! routes.json) for a JSON body kept in a file of its own, or `"batch"` for
//! Graph's JSON batching (`$batch`): `[{"url": "<text in a request's url>",
//! "status": 200, "json": …}]`, each request in the batch answered by the
//! first entry whose text its `url` has (404 when none has). `"headers":
//! {"retry-after": "6"}` adds headers to a route's answer.
//!
//! The route whose method and URL prefix match answers; of several for
//! the same method and prefix, the latest listed whose conditions hold (so
//! routes.json lists general routes first). A route with `"header":
//! {"name": "…", "value": "…"}` answers only a request with that header
//! (Teams' sync token, say), and one with `"phase": "<name>"` only once the
//! flow has entered that phase (run.py's `phase <name>`: the file
//! `<state-dir>/phase-<name>`, as when something changed while the app was
//! closed).

mod trouter;

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::Value;
use teams_cli::auth::TokenStore;
use teams_cli::test_support::{MockServer, signed_in_config};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["serve", routes, dir] => serve(Path::new(routes), Path::new(dir)),
        ["seed"] => seed(),
        _ => bail!("usage: ost-mock-services serve <routes.json> <state-dir> | seed"),
    }
}

fn serve(routes: &Path, dir: &Path) -> Result<()> {
    let list: Vec<Value> = serde_json::from_str(
        &std::fs::read_to_string(routes).with_context(|| format!("{}", routes.display()))?,
    )
    .context("routes.json")?;
    let base = routes.parent().unwrap_or(Path::new("."));
    let server = MockServer::start();
    // Teams' push channel (Trouter) first: a flow's route for the same
    // address wins.
    std::fs::create_dir_all(dir.join("push"))?;
    trouter::install(&server, dir);
    // The routes for each method and prefix, in order, each with the header
    // it needs (if any) and its answer.
    let mut groups: Vec<(RouteKey, Vec<(Condition, Answer)>)> = Vec::new();
    for r in &list {
        let method = r["method"].as_str().context("a route's method")?;
        let prefix = r["prefix"].as_str().context("a route's prefix")?;
        let header = match r.get("header") {
            Some(h) => Some((
                h["name"]
                    .as_str()
                    .context("a route's header name")?
                    .to_ascii_lowercase(),
                h["value"]
                    .as_str()
                    .context("a route's header value")?
                    .to_string(),
            )),
            None => None,
        };
        let phase = match r.get("phase") {
            Some(p) => Some(dir.join(format!("phase-{}", p.as_str().context("a route's phase")?))),
            None => None,
        };
        let header = Condition { header, phase };
        let answer = with_headers(r, answer(r, base)?)?;
        let key = (method.to_string(), prefix.to_string());
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => v.push((header, answer)),
            None => groups.push((key, vec![(header, answer)])),
        }
    }
    for ((method, prefix), routes) in groups {
        server.on(&method, &prefix, move |req| {
            // The latest route whose header and phase (if it names them) hold.
            routes
                .iter()
                .rev()
                .find(|(when, _)| when.holds(req))
                .map(|(_, answer)| answer(req))
                .unwrap_or_else(|| {
                    teams_cli::test_support::Reply::text(
                        404,
                        &format!("no mock for {} {} with these headers", req.method, req.url),
                    )
                })
        });
    }
    std::fs::write(dir.join("ca.pem"), server.ca_pem())?;
    std::fs::write(dir.join("addr"), server.address().to_string())?;
    let stop: PathBuf = dir.join("stop");
    while !stop.exists() {
        std::thread::sleep(Duration::from_millis(200));
    }
    let requests = server.timed_requests();
    let first = requests.first().map(|(at, _)| *at);
    let requests: Vec<Value> = requests
        .iter()
        .map(|(at, r)| {
            serde_json::json!({
                "ms": first.map_or(0, |f| at.duration_since(f).as_millis() as u64),
                "method": r.method,
                "url": r.url,
                "body": r.text(),
            })
        })
        .collect();
    std::fs::write(
        dir.join("requests.json"),
        serde_json::to_string_pretty(&requests)?,
    )?;
    Ok(())
}

/// When a route answers: a request with this header, once the flow is in
/// this phase (its file exists).
struct Condition {
    header: Option<(String, String)>,
    phase: Option<PathBuf>,
}

impl Condition {
    fn holds(&self, req: &teams_cli::test_support::Request) -> bool {
        self.header
            .as_ref()
            .is_none_or(|(name, value)| req.header(name) == Some(value.as_str()))
            && self.phase.as_ref().is_none_or(|p| p.exists())
    }
}

/// A route's method and URL prefix.
type RouteKey = (String, String);

/// A route's answer to a request.
type Answer =
    Box<dyn Fn(&teams_cli::test_support::Request) -> teams_cli::test_support::Reply + Send + Sync>;

/// The answer routes.json gives for route `r` (`json`, `text`, `file` or
/// `batch`, with its `status`); `base` is routes.json's folder.
fn answer(r: &Value, base: &Path) -> Result<Answer> {
    use teams_cli::test_support::Reply;
    let status = r["status"].as_u64().unwrap_or(200) as u16;
    Ok(if let Some(entries) = r["batch"].as_array() {
        let entries = entries.clone();
        Box::new(move |req| {
            let batch = serde_json::from_slice(&req.body).unwrap_or_default();
            Reply::json(status, batch_reply(&entries, &batch))
        })
    } else if let Some(file) = r["file"].as_str() {
        let body = std::fs::read_to_string(base.join(file)).with_context(|| file.to_string())?;
        let json: Value = serde_json::from_str(&body)?;
        Box::new(move |_| Reply::json(status, json.clone()))
    } else if let Some(text) = r["text"].as_str() {
        let text = text.to_string();
        Box::new(move |_| Reply::text(status, &text))
    } else {
        let json = r["json"].clone();
        // (Where what a POST made is: a delivered message's id is read
        // from it.)
        let location = r["location"].as_str().map(str::to_string);
        Box::new(move |_| {
            let reply = Reply::json(status, json.clone());
            match &location {
                Some(l) => reply.header("location", l),
                None => reply,
            }
        })
    })
}

/// `answer` with the `headers` route `r` names (a throttle's `retry-after`,
/// say).
fn with_headers(r: &Value, answer: Answer) -> Result<Answer> {
    let Some(headers) = r["headers"].as_object() else {
        return Ok(answer);
    };
    let headers = headers
        .iter()
        .map(|(k, v)| {
            Ok((
                k.clone(),
                v.as_str().context("a header's value")?.to_string(),
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Box::new(move |req| {
        headers
            .iter()
            .fold(answer(req), |reply, (k, v)| reply.header(k, v))
    }))
}

/// Graph's answer to a JSON batch (`{"requests": [{"id", "url", …}]}`):
/// each request's response from the first of `entries` whose `url` text
/// its address has, in the requests' order.
fn batch_reply(entries: &[Value], batch: &Value) -> Value {
    let responses: Vec<Value> = batch["requests"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|r| {
            let url = r["url"].as_str().unwrap_or_default();
            match entries
                .iter()
                .find(|e| e["url"].as_str().is_some_and(|u| url.contains(u)))
            {
                Some(e) => serde_json::json!({
                    "id": r["id"], "status": e["status"].as_u64().unwrap_or(200),
                    "body": e["json"],
                }),
                None => serde_json::json!({
                    "id": r["id"], "status": 404,
                    "body": {"error": {"code": "itemNotFound", "message": format!("no mock for {url}")}},
                }),
            }
        })
        .collect();
    serde_json::json!({ "responses": responses })
}

fn seed() -> Result<()> {
    // Only ever a named throwaway profile, never the default account's
    // configuration: the name must be one teams-cli takes as a profile (an
    // empty or invalid one falls back to the default), and the directory it
    // resolves to must be that profile's.
    let wanted = std::env::var("OST_PROFILE").unwrap_or_default();
    let profile = teams_cli::config::profile();
    if wanted.is_empty() || profile.as_deref() != Some(wanted.as_str()) {
        bail!(
            "seed writes a named throwaway profile only: set OST_PROFILE to a valid profile name"
        );
    }
    if std::env::var("OST_NO_KEYRING").as_deref() != Ok("1") {
        bail!("seed keeps its fake tokens out of the keyring: set OST_NO_KEYRING=1");
    }
    let dir = teams_cli::config::Config::config_dir()?;
    if !dir.ends_with(std::path::Path::new("profiles").join(&wanted)) {
        bail!(
            "seed would write {} rather than a profile's folder",
            dir.display()
        );
    }
    let mut config = signed_in_config();
    // Obviously fake, and long enough that log redaction masks them
    // wherever they'd appear (src/redact.rs).
    config.set_skype_token("ost-mock-skype-token-not-a-real-token".into(), Some(86_400));
    config.set_graph_token("ost-mock-graph-token-not-a-real-token".into(), Some(86_400));
    config.set_ic3_token("ost-mock-ic3-token-not-a-real-token".into(), Some(86_400));
    config.set_recorder_token(
        "ost-mock-recorder-token-not-a-real-token".into(),
        Some(86_400),
    );
    config.set_refresh_token("ost-mock-refresh-token-not-a-real-token".into());
    config.save()?;
    Ok(())
}
