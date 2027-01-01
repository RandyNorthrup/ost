// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! SharePoint's session for OST's web pages after a sign-in in the user's
//! own browser (issue #402).
//!
//! A device-code sign-in (the browser's way, for a passkey kept in a browser
//! or a password manager) leaves OST's web profile without Microsoft's web
//! session, so a SharePoint page (a recording's player, Lists, a SharePoint
//! tab, a document in SharePoint's viewer) would show Microsoft's sign-in
//! inside OST. Teams' SharePoint frames sign in from Teams' own token
//! instead: SharePoint's `/_api/SP.OAuth.NativeClient/Authenticate` takes a
//! bearer token for the site and answers with its SPOIDCRL cookie, which
//! SharePoint then accepts for its pages (OneDrive's frames, teamslogon.aspx).
//! OST does the same natively: a token from its own session, the request
//! from Rust, and the cookie put into the web profile's cookie store by the
//! web sign-in plugin (src/websso_plugin.cpp), as Qt WebEngine is first
//! wanted and every 30 minutes after. No page script.
//!
//! Only for a work account's device-code session (a browser sign-in in OST
//! has Microsoft's web session already), and for OneDrive's Copilot pane in
//! any session (OdspCopilotWeb.qml); and only for the tenant's own
//! SharePoint hosts (`<tenant>.sharepoint.com`, `<tenant>-my.sharepoint.com`).
//! Only while OST is signed in: a refused sign-in's tokens, still stored
//! until OST has restarted, sign no page in.
//! The cookie is a credential: it goes only to its own host, is never
//! logged (`SpCookie`'s Debug leaves it out), and leaves the store when the
//! account signs out or changes (web_sso.rs).

use std::time::Duration;
use teams_cli::auth::TokenStore;

/// The cookie SharePoint's NativeClient/Authenticate sets.
pub(crate) const COOKIE: &str = "SPOIDCRL";
/// A cookie this long or longer isn't one.
const MAX_VALUE: usize = 8 * 1024;
/// How often the cookies are fetched again while OST runs. They are
/// session cookies, so each run fetches its own.
const REFRESH: Duration = Duration::from_secs(30 * 60);
/// The first wait after a fetch that failed (offline, a server's error);
/// it doubles with each one after it, up to REFRESH.
const RETRY: Duration = Duration::from_secs(60);

/// How many fetches failed in a row, after one that left `missing` hosts
/// without a cookie: a host left out counts, so its pages don't wait for the
/// next refresh to be signed in.
pub(crate) fn failed_after(failed: u32, missing: usize) -> u32 {
    if missing == 0 {
        0
    } else {
        failed.saturating_add(1)
    }
}

/// How long to wait before the next fetch, after `failed` failed in a row.
pub(crate) fn wait_after(failed: u32) -> Duration {
    match failed {
        0 => REFRESH,
        n => RETRY.saturating_mul(1 << (n - 1).min(8)).min(REFRESH),
    }
}

/// A SharePoint host's SPOIDCRL cookie, as the profile's cookie store takes
/// it (host-only for `host`, Secure, a session cookie).
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct SpCookie {
    pub host: String,
    pub name: String,
    pub value: String,
    pub path: String,
    pub http_only: bool,
}

impl std::fmt::Debug for SpCookie {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "SpCookie({} for {}, {} bytes)",
            self.name,
            self.host,
            self.value.len()
        )
    }
}

/// Whether `host` is a SharePoint Online host name (`<name>.sharepoint.com`,
/// one label before it).
pub(crate) fn sharepoint_host(host: &str) -> bool {
    host.strip_suffix(".sharepoint.com").is_some_and(|t| {
        !t.is_empty()
            && !t.contains('.')
            && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })
}

/// Cookie characters (RFC 6265's cookie-octet: visible ASCII but `"`, `,`,
/// `;` and `\`).
fn cookie_octets(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| (0x21..=0x7e).contains(&b) && !matches!(b, b'"' | b',' | b';' | b'\\'))
}

/// The SPOIDCRL cookie in one Set-Cookie header of `host`'s answer, if it
/// is one (one already expired, Max-Age 0 or less, isn't).
pub(crate) fn parse_set_cookie(header: &str, host: &str) -> Option<SpCookie> {
    let mut parts = header.split(';');
    let (name, value) = parts.next()?.trim().split_once('=')?;
    let (name, value) = (name.trim(), value.trim());
    if name != COOKIE || value.len() > MAX_VALUE || !cookie_octets(value) {
        return None;
    }
    let mut cookie = SpCookie {
        host: host.to_ascii_lowercase(),
        name: name.to_owned(),
        value: value.to_owned(),
        path: "/".to_owned(),
        http_only: false,
    };
    for attr in parts {
        let (key, val) = attr
            .trim()
            .split_once('=')
            .map_or((attr.trim(), ""), |(k, v)| (k.trim(), v.trim()));
        match key.to_ascii_lowercase().as_str() {
            "path" if val.starts_with('/') && cookie_octets(val) => cookie.path = val.to_owned(),
            "max-age" if val.parse::<i64>().is_ok_and(|age| age <= 0) => return None,
            "httponly" => cookie.http_only = true,
            _ => {}
        }
    }
    Some(cookie)
}

/// `host`'s SPOIDCRL cookie for `token` (a bearer token for
/// https://`host`), from its NativeClient/Authenticate.
pub(crate) async fn sign_in(
    http: &reqwest::Client,
    base: &str,
    host: &str,
    token: &str,
) -> anyhow::Result<SpCookie> {
    anyhow::ensure!(sharepoint_host(host), "not a SharePoint host");
    let reply = http
        .post(format!("{base}/_api/SP.OAuth.NativeClient/Authenticate"))
        .bearer_auth(token)
        .header(reqwest::header::CONTENT_LENGTH, "0")
        .send()
        .await?;
    let status = reply.status();
    anyhow::ensure!(
        status.is_success(),
        "NativeClient/Authenticate answered {status}"
    );
    reply
        .headers()
        .get_all(reqwest::header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find_map(|h| parse_set_cookie(h, host))
        .ok_or_else(|| anyhow::anyhow!("no {COOKIE} cookie in the answer"))
}

/// The account whose web pages want SharePoint's sign-in: the one of a work
/// account's device-code sign-in (not of OST's web view, not a personal
/// account), whose web profile has no Microsoft web session. None for any
/// other session, while nobody is signed in, and while another account's
/// sign-in is stored than the window's: OST restarts for that one.
pub(crate) fn wanted() -> Option<String> {
    let config = teams_cli::config::Config::of_window().ok()?;
    wanted_by(&config)
}

pub(crate) fn wanted_by(config: &teams_cli::config::Config) -> Option<String> {
    let flow = config.auth_flow.as_deref();
    if config.get_refresh_token().is_none()
        || teams_cli::auth::is_browser_flow(flow)
        || teams_cli::auth::is_personal_flow(flow)
    {
        return None;
    }
    Some(config.user_principal_name().unwrap_or_default())
}

/// The tenant's own SharePoint hosts: its root site and OneDrive host.
async fn tenant_hosts() -> anyhow::Result<Vec<String>> {
    use teams_cli::api::{app_host, client::TeamsClient};
    let client = TeamsClient::new().await?;
    let hosts = app_host::tenant_sharepoint_hosts(&app_host::sharepoint_host(&client).await);
    anyhow::ensure!(!hosts.is_empty(), "no SharePoint host for this tenant");
    Ok(hosts)
}

/// `host`'s cookie, from a token of OST's own session for it.
async fn host_cookie(host: &str) -> anyhow::Result<SpCookie> {
    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .build()?;
    let token =
        teams_cli::auth::oauth::access_token_for(&format!("https://{host}/.default")).await?;
    sign_in(&http, &format!("https://{host}"), host, &token).await
}

/// `host`'s cookie, if it is one of the tenant's own SharePoint hosts.
pub(crate) async fn tenant_cookie(host: &str) -> anyhow::Result<SpCookie> {
    anyhow::ensure!(
        tenant_hosts().await?.iter().any(|h| h == host),
        "not one of the tenant's SharePoint hosts"
    );
    host_cookie(host).await
}

/// An error's text as the log keeps it.
pub(crate) fn short(e: &anyhow::Error) -> String {
    format!("{e:#}").chars().take(160).collect()
}

/// The tenant's SharePoint hosts' cookies, each given to `each` as it comes,
/// and how many hosts have none: a host whose sign-in fails is left out
/// (logged by host only). An error when none is signed in.
pub(crate) async fn tenant_cookies(each: impl FnMut(SpCookie)) -> anyhow::Result<usize> {
    let hosts = tenant_hosts().await?;
    hosts_cookies(hosts, |h| async move { host_cookie(&h).await }, each).await
}

/// tenant_cookies for `hosts`, all fetched at once: a slow host keeps no
/// other's cookie waiting.
async fn hosts_cookies<F>(
    hosts: Vec<String>,
    fetch: impl Fn(String) -> F,
    mut each: impl FnMut(SpCookie),
) -> anyhow::Result<usize>
where
    F: Future<Output = anyhow::Result<SpCookie>>,
{
    use futures::StreamExt;
    let one = |host: String| {
        let got = fetch(host.clone());
        async move { (host, got.await) }
    };
    let mut fetches: futures::stream::FuturesUnordered<_> = hosts.into_iter().map(one).collect();
    let (mut signed_in, mut missing) = (0, 0);
    while let Some((host, got)) = fetches.next().await {
        match got {
            Ok(c) => {
                signed_in += 1;
                each(c);
            }
            Err(e) => {
                missing += 1;
                tracing::info!(host = %host, "SharePoint sign-in failed: {}", short(&e));
            }
        }
    }
    anyhow::ensure!(signed_in > 0, "no SharePoint host signed in");
    Ok(missing)
}

#[cfg(test)]
#[path = "sp_session_tests.rs"]
mod tests;
