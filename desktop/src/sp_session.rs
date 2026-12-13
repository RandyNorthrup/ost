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
//! web sign-in plugin (src/websso_plugin.cpp), before the first page and
//! again before it runs out. No page script.
//!
//! Only for a work account's device-code session (a browser sign-in in OST
//! has Microsoft's web session already), and only for the tenant's own
//! SharePoint hosts (`<tenant>.sharepoint.com`, `<tenant>-my.sharepoint.com`).
//! The cookie is a credential: it goes only to its own host and is never
//! logged (`SpCookie`'s Debug leaves it out).

use std::time::Duration;

/// The cookie SharePoint's NativeClient/Authenticate sets.
pub(crate) const COOKIE: &str = "SPOIDCRL";
/// A cookie this long or longer isn't one.
const MAX_VALUE: usize = 8 * 1024;
/// How often the cookies are fetched again while OST runs. They are kept
/// as session cookies (never written to the profile's disk), so each run
/// fetches its own when its first web page is wanted.
pub(crate) const REFRESH: Duration = Duration::from_secs(30 * 60);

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

/// Whether the stored sign-in is a work account's device-code sign-in (not
/// OST's web view, not a personal account): the session whose web profile
/// has no Microsoft web session.
pub(crate) fn wanted() -> bool {
    let flow = teams_cli::config::Config::load()
        .ok()
        .and_then(|c| c.auth_flow);
    !teams_cli::auth::is_browser_flow(flow.as_deref())
        && !teams_cli::auth::is_personal_flow(flow.as_deref())
}

/// `host`'s cookie, if it is one of the tenant's SharePoint hosts (its root
/// site or OneDrive host), from a token of OST's own session for it.
pub(crate) async fn tenant_cookie(host: &str) -> anyhow::Result<SpCookie> {
    use teams_cli::api;
    let client = api::client::TeamsClient::new().await?;
    let hosts =
        api::app_host::tenant_sharepoint_hosts(&api::app_host::sharepoint_host(&client).await);
    anyhow::ensure!(
        hosts.iter().any(|h| h == host),
        "not one of the tenant's SharePoint hosts"
    );
    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .build()?;
    let token =
        teams_cli::auth::oauth::access_token_for(&format!("https://{host}/.default")).await?;
    sign_in(&http, &format!("https://{host}"), host, &token).await
}

/// The tenant's SharePoint hosts' cookies (its root site and OneDrive/// The tenant's SharePoint hosts' cookies (its root site and OneDrive
/// host), each from a token of OST's own session for that host. A host
/// whose sign-in fails is left out (logged by host only); an error when
/// none is signed in.
pub(crate) async fn tenant_cookies() -> anyhow::Result<Vec<SpCookie>> {
    use teams_cli::api;
    let client = api::client::TeamsClient::new().await?;
    let hosts =
        api::app_host::tenant_sharepoint_hosts(&api::app_host::sharepoint_host(&client).await);
    anyhow::ensure!(!hosts.is_empty(), "no SharePoint host for this tenant");
    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .build()?;
    let mut cookies = Vec::new();
    for host in hosts {
        let got = async {
            let token =
                teams_cli::auth::oauth::access_token_for(&format!("https://{host}/.default"))
                    .await?;
            sign_in(&http, &format!("https://{host}"), &host, &token).await
        }
        .await;
        match got {
            Ok(c) => cookies.push(c),
            Err(e) => {
                let why: String = format!("{e:#}").chars().take(160).collect();
                tracing::info!(host = %host, "SharePoint sign-in failed: {why}");
            }
        }
    }
    anyhow::ensure!(!cookies.is_empty(), "no SharePoint host signed in");
    Ok(cookies)
}

#[cfg(test)]
#[path = "sp_session_tests.rs"]
mod tests;
