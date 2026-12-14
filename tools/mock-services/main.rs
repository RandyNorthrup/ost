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
//!       it got to <state-dir>/requests.json.
//!   ost-mock-services seed
//!       Writes a signed-in test account to OST_PROFILE's configuration
//!       (with OST_NO_KEYRING=1: the tokens in the file): synthetic ids and
//!       obviously fake tokens, the unit tests' own.
//!
//! routes.json: `[{"method": "GET", "prefix": "https://…", "status": 200,
//! "json": …}]`, or `"text"` for a text body, or `"file"` (relative to
//! routes.json) for a JSON body kept in a file of its own. The first route
//! whose method and URL prefix match answers (the latest added wins, as in
//! the unit tests' MockServer, so routes.json lists general routes first).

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
    for r in &list {
        let method = r["method"].as_str().context("a route's method")?;
        let prefix = r["prefix"].as_str().context("a route's prefix")?;
        let status = r["status"].as_u64().unwrap_or(200) as u16;
        if let Some(file) = r["file"].as_str() {
            let body =
                std::fs::read_to_string(base.join(file)).with_context(|| file.to_string())?;
            server.json(method, prefix, status, serde_json::from_str(&body)?);
        } else if let Some(text) = r["text"].as_str() {
            let text = text.to_string();
            server.on(method, prefix, move |_| {
                teams_cli::test_support::Reply::text(status, &text)
            });
        } else {
            server.json(method, prefix, status, r["json"].clone());
        }
    }
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join("ca.pem"), server.ca_pem())?;
    std::fs::write(dir.join("addr"), server.address().to_string())?;
    let stop: PathBuf = dir.join("stop");
    while !stop.exists() {
        std::thread::sleep(Duration::from_millis(200));
    }
    let requests: Vec<Value> = server
        .requests()
        .iter()
        .map(|r| {
            serde_json::json!({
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
