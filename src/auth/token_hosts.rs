// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Where OST's tokens may go: the one check every request that attaches a
//! Teams, Skype, IC3 or Graph token makes on its exact destination.
//!
//! A token is attached only when the address is `https`, carries no user
//! name or password, names a host (not an IP address) and that host is one
//! of the Microsoft services the token is meant for: an exact host, or a
//! subdomain of a listed domain matched on a label boundary
//! (`x.teams.microsoft.com` matches `teams.microsoft.com`;
//! `evil-teams.microsoft.com.example` and `evilteams.microsoft.com` don't).
//! Everything else (card images, link previews and other third-party
//! addresses) is fetched without credentials, or not at all.

use anyhow::{Result, bail};
use std::sync::OnceLock;
use std::time::Duration;

/// Which token a request carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience {
    /// The Skype token (and the IC3 token Teams' calling stack swaps in):
    /// Teams' chat, media store (AMS), URL preview proxy, call controller,
    /// presence and the other Teams services in the account's region
    /// endpoints (authsvc's `regionGtms`).
    Teams,
    /// Microsoft Graph.
    Graph,
}

/// Domains (with their subdomains) the Skype/IC3 tokens go to. Every
/// regional endpoint Teams' authsvc hands out is under one of them
/// (checked against the work tenant's `regionGtms`, 2026-11-25).
const TEAMS_DOMAINS: &[&str] = &[
    "teams.microsoft.com",
    "teams.cloud.microsoft",
    "teams.office.com",
    "teams.internal.office.com",
    "teams.core.microsoft",
    "teams.live.com",
    "skype.com",
    // Trouter, Teams' push channel (Skype's).
    "trouter.io",
];

/// Exact hosts the Skype token also goes to: the URL preview proxy's
/// picture host, and the Trouter registrar a work account's negotiate
/// names (checked live 2026-12-03).
const TEAMS_HOSTS: &[&str] = &["urlp.sfbassets.com", "communications.svc.cloud.microsoft"];

const GRAPH_HOSTS: &[&str] = &["graph.microsoft.com"];

/// Microsoft's own service domains a token-bearing request may be
/// redirected to (the same services, their file stores and sign-in). Not
/// domains anyone can register a subdomain of (Azure's windows.net,
/// azurewebsites.net, azureedge.net).
const MICROSOFT_DOMAINS: &[&str] = &[
    "microsoft.com",
    "office.com",
    "office.net",
    "office365.com",
    "officeapps.live.com",
    "sharepoint.com",
    "svc.ms",
    "1drv.com",
    "onenote.com",
    "microsoftonline.com",
    "live.com",
    "skype.com",
    "trouter.io",
    "sfbassets.com",
];

/// The address's host when it is a well-formed `https` address with a DNS
/// name and no credentials in it; lowercase, as `url` normalizes it.
fn https_host(url: &str) -> Option<String> {
    let u = url::Url::parse(url.trim()).ok()?;
    if u.scheme() != "https" || !u.username().is_empty() || u.password().is_some() {
        return None;
    }
    match u.host()? {
        url::Host::Domain(d) => {
            let d = d.to_ascii_lowercase();
            // A trailing dot names the same host to DNS but slips past an
            // exact comparison; nothing Teams uses has one.
            (!d.is_empty() && !d.ends_with('.')).then_some(d)
        }
        url::Host::Ipv4(_) | url::Host::Ipv6(_) => None,
    }
}

/// `host` is `domain` or one of its subdomains (label boundary).
fn under(host: &str, domain: &str) -> bool {
    host == domain
        || host
            .strip_suffix(domain)
            .is_some_and(|rest| rest.ends_with('.'))
}

/// A host under Microsoft's own top-level domain (`.microsoft`).
fn microsoft_tld(host: &str) -> bool {
    host.rsplit('.').next() == Some("microsoft") && host.contains('.')
}

/// SharePoint Online's domain: every tenant's sites are on a subdomain.
const SHAREPOINT_DOMAIN: &str = "sharepoint.com";

/// The `https://{host}` origin of a SharePoint Online address, the one
/// form a SharePoint token's audience (`{origin}/.default`) and request
/// may take: the address must parse as `https` with no user name or
/// password and a DNS host that is a subdomain of `sharepoint.com` on a
/// label boundary (`contoso.sharepoint.com`, `contoso-my.sharepoint.com`;
/// not `sharepoint.com` itself, `evilsharepoint.com` or
/// `contoso.sharepoint.com.evil.example`). The port is dropped (https's
/// own); the address is checked as a parser reads it, not split on `/`,
/// so `https://evil.example\@x.sharepoint.com` can't pass as one host and
/// be sent to another.
pub fn sharepoint_origin(url: &str) -> Option<String> {
    let host = https_host(url)?;
    (host != SHAREPOINT_DOMAIN && under(&host, SHAREPOINT_DOMAIN))
        .then(|| format!("https://{host}"))
}

/// [`sharepoint_origin`], as an error naming only the host.
pub fn ensure_sharepoint(url: &str) -> Result<String> {
    if let Some(origin) = sharepoint_origin(url) {
        return Ok(origin);
    }
    let host = url::Url::parse(url.trim())
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_default();
    bail!("Not a SharePoint address: {host:?}")
}

/// Whether a request to `url` may carry a token for `audience`.
pub fn allowed(url: &str, audience: Audience) -> bool {
    let Some(host) = https_host(url) else {
        return false;
    };
    match audience {
        Audience::Teams => {
            TEAMS_DOMAINS.iter().any(|d| under(&host, d)) || TEAMS_HOSTS.contains(&host.as_str())
        }
        Audience::Graph => GRAPH_HOSTS.contains(&host.as_str()),
    }
}

/// [`allowed`], as an error naming only the host (never the address,
/// which can carry a query).
pub fn ensure(url: &str, audience: Audience) -> Result<()> {
    if allowed(url, audience) {
        return Ok(());
    }
    let host = url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_default();
    bail!("Refusing to send credentials to {host:?}: not a Microsoft service address for them")
}

/// A token-bearing request's address, built so it can only be one of the
/// Microsoft services `audience`'s token is for: `base` (a regional
/// endpoint) must pass [`allowed`] (https, exact host allowlist), each of
/// `segments` is appended as one percent-encoded path segment (a value
/// can't add a path, query or host of its own), and `query` is encoded.
pub fn service_url(
    base: &str,
    audience: Audience,
    segments: &[&str],
    query: &[(&str, &str)],
) -> Result<reqwest::Url> {
    ensure(base, audience)?;
    let mut u = reqwest::Url::parse(base)?;
    {
        let mut path = u
            .path_segments_mut()
            .map_err(|_| anyhow::anyhow!("Not a service address"))?;
        path.pop_if_empty();
        for s in segments {
            path.push(s);
        }
    }
    if !query.is_empty() {
        u.query_pairs_mut().extend_pairs(query);
    }
    Ok(u)
}

/// Whether a request carrying a token may follow a redirect to `url`:
/// https, and one of the token hosts or Microsoft's own services.
pub fn redirect_allowed(url: &str) -> bool {
    let Some(host) = https_host(url) else {
        return false;
    };
    allowed(url, Audience::Teams)
        || allowed(url, Audience::Graph)
        || microsoft_tld(&host)
        || MICROSOFT_DOMAINS.iter().any(|d| under(&host, d))
}

/// The hosts [`redirect_allowed`] accepts, for checks made elsewhere (the
/// media gate's, in a page): domains taken with their subdomains, and
/// exact hosts; any host under the `.microsoft` top-level domain passes
/// too.
pub fn microsoft_service_hosts() -> (Vec<&'static str>, Vec<&'static str>) {
    let mut domains: Vec<&'static str> = TEAMS_DOMAINS.to_vec();
    for d in MICROSOFT_DOMAINS {
        if !domains.contains(d) {
            domains.push(d);
        }
    }
    let mut hosts: Vec<&'static str> = TEAMS_HOSTS.to_vec();
    hosts.extend_from_slice(GRAPH_HOSTS);
    (domains, hosts)
}

/// Loop's own sites, the only origins in a Loop component's view that get
/// the clipboard (LoopPage.qml): the host page (teams.cloud.microsoft, as
/// Teams hosts Loop), Loop itself and the Fluid CDN its code comes from.
const LOOP_CLIPBOARD_HOSTS: &[&str] = &[
    "teams.cloud.microsoft",
    "loop.cloud.microsoft",
    "loop.microsoft.com",
    "res.cdn.office.net",
];

/// Whether a page of `origin` in a Loop component's view may use the
/// clipboard: https on the default port, on one of
/// [`LOOP_CLIPBOARD_HOSTS`] exactly (not every Microsoft host: a tenant's
/// SharePoint pages and other frames inside Loop don't get it).
pub fn loop_clipboard_allowed(origin: &str) -> bool {
    https_host(origin).is_some_and(|h| LOOP_CLIPBOARD_HOSTS.contains(&h.as_str()))
        && url::Url::parse(origin.trim()).is_ok_and(|u| u.port().is_none())
}

/// Whether a token client follows a redirect to `to` from `from`, in a
/// chain that started at `first`. reqwest drops `Authorization` and
/// `Cookie` on a redirect to another host, but not Teams' own headers
/// (`X-Skypetoken`, `Authentication`), which only requests to Teams'
/// services carry: a chain that started there moves to another host only
/// when that host may have the Skype token too, or is SharePoint Online
/// (file downloads); any other chain stays on Microsoft's services
/// ([`redirect_allowed`]). Never to plain http.
pub fn redirect_followed(first: &str, from: &str, to: &str) -> bool {
    if !redirect_allowed(to) {
        return false;
    }
    let same_host = https_host(from).is_some_and(|h| Some(h) == https_host(to));
    same_host
        || !allowed(first, Audience::Teams)
        || allowed(to, Audience::Teams)
        || sharepoint_origin(to).is_some()
}

/// The redirect policy for HTTP clients whose requests carry tokens:
/// [`redirect_followed`].
pub fn redirect_policy() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        let first = attempt.previous().first().map(url::Url::as_str);
        let from = attempt.previous().last().map(url::Url::as_str);
        let to = attempt.url().as_str();
        if attempt.previous().len() >= 10 {
            attempt.error("too many redirects")
        } else if redirect_followed(first.unwrap_or(to), from.unwrap_or(to), to) {
            attempt.follow()
        } else {
            tracing::warn!(
                host = attempt.url().host_str().unwrap_or_default(),
                "not following a redirect where the request's token may not go"
            );
            attempt.stop()
        }
    })
}

/// How long a shared client waits for a connection (TCP and TLS) before
/// giving up.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// How long [`http_client`] waits for a server that has gone quiet: for
/// the answer's headers once the request is sent, then between pieces of
/// its body. A stalled connection fails instead of hanging; uploads and
/// slow answers use [`transfer_client`].
pub const READ_TIMEOUT: Duration = Duration::from_secs(60);
/// How long an idle kept connection stays open for the next request.
const POOL_IDLE_TIMEOUT: Duration = Duration::from_secs(90);

/// The settings every shared client has: the connect timeout, kept
/// connections (with HTTP/2 where the server offers it, through ALPN) and
/// the connection log ([`crate::net::ConnectionLog`]), and TLS 1.2 at
/// least ([`crate::tls::MIN_VERSION`]; TLS 1.3 preferred, with the
/// system OpenSSL's key-exchange groups, X25519MLKEM768 first).
pub(crate) fn shared_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .tls_version_min(reqwest::tls::Version::TLS_1_2)
        .connect_timeout(CONNECT_TIMEOUT)
        .pool_idle_timeout(POOL_IDLE_TIMEOUT)
        .connector_layer(crate::net::ConnectionLog)
}

/// The token clients' settings: https only, and [`redirect_policy`].
fn token_builder() -> reqwest::ClientBuilder {
    shared_builder()
        .https_only(true)
        .redirect(redirect_policy())
}

/// The HTTP client every Teams, Graph and middle-tier request goes through,
/// and any other request that carries a token. It only speaks https: a
/// request (or a redirect) to an http:// address fails before anything is
/// sent, so no token, mail address or directory id can leave in cleartext
/// even if a caller builds a URL from a server-provided endpoint without
/// checking its scheme. Local helpers that serve http://127.0.0.1 (live
/// streaming, the diagnostics viewer) build their own clients.
///
/// One client for the whole process (a clone shares it): its connections
/// and TLS sessions are kept and reused, so a request to a host asked
/// before needs no new handshake. A server that goes quiet for
/// [`READ_TIMEOUT`] fails the request; uploads use [`transfer_client`].
#[cfg_attr(any(test, feature = "test-support"), track_caller)]
pub fn http_client() -> reqwest::Client {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(c) = test_route::client(token_builder().read_timeout(READ_TIMEOUT)) {
        return c;
    }
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            token_builder()
                .read_timeout(READ_TIMEOUT)
                .build()
                .expect("the https-only Teams HTTP client")
        })
        .clone()
}

/// [`http_client`] without its read timeout, for requests that send or
/// wait long: uploads (the answer comes only once the whole body is sent)
/// and answers that take a while to start. A dead connection still ends
/// (TCP keepalive).
#[cfg_attr(any(test, feature = "test-support"), track_caller)]
pub fn transfer_client() -> reqwest::Client {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(c) = test_route::client(token_builder()) {
        return c;
    }
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            token_builder()
                .build()
                .expect("the https-only Teams transfer client")
        })
        .clone()
}

/// A shared client for requests that carry no token (public pictures and
/// stock content, pre-authorised download addresses): kept connections and
/// the connect and read timeouts, with reqwest's usual redirects.
#[cfg_attr(any(test, feature = "test-support"), track_caller)]
pub fn plain_client() -> reqwest::Client {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(c) = test_route::client(plain_builder()) {
        return c;
    }
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT
        .get_or_init(|| plain_builder().build().expect("the plain HTTP client"))
        .clone()
}

/// [`plain_client`]'s settings: up to ten redirects, never from https to
/// plain http (a pre-authorised download address is its own credential).
fn plain_builder() -> reqwest::ClientBuilder {
    shared_builder()
        .read_timeout(READ_TIMEOUT)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            let was_https = attempt.previous().iter().any(|u| u.scheme() == "https");
            if attempt.previous().len() >= 10 {
                attempt.error("too many redirects")
            } else if !redirect_keeps_https(was_https, attempt.url().scheme()) {
                tracing::warn!("not following a redirect from https to plain http");
                attempt.stop()
            } else {
                attempt.follow()
            }
        }))
}

/// [`plain_client`], https only (every request and redirect): for the
/// public content OST downloads from Microsoft's CDNs without a token
/// (video effects' backgrounds, the clip recorder's music), each body read
/// with [`crate::net::read_capped`].
pub fn https_plain_client() -> reqwest::Client {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(c) = test_route::client(plain_builder().https_only(true)) {
        return c;
    }
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            plain_builder()
                .https_only(true)
                .build()
                .expect("the https-only plain HTTP client")
        })
        .clone()
}

/// Whether a redirect to a `scheme` address may be followed: a chain that
/// was https stays https.
fn redirect_keeps_https(was_https: bool, scheme: &str) -> bool {
    !was_https || scheme == "https"
}

/// Where a test sends this thread's requests ([`crate::test_support`]):
/// the shared clients keep their settings (https only, the redirect
/// policy, the timeouts) but resolve every host to the test's local HTTPS
/// server and trust only its certificate authority.
#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(ost_coverage, coverage(off))]
pub(crate) mod test_route {
    use std::cell::RefCell;
    use std::net::SocketAddr;

    /// A test's server, its authority, and which route it is: a new number
    /// each time one is set, so state kept per test server (the chat-service
    /// gates) is that server's alone, even when a later server is given its
    /// port.
    type Route = (SocketAddr, reqwest::Certificate, u64);

    thread_local! {
        static ROUTE: RefCell<Option<Route>> = const { RefCell::new(None) };
    }

    tokio::task_local! {
        static CARRIED: Option<Route>;
    }

    /// `fut` with the server of the test that asks for it here, whichever
    /// thread runs it (TASK-1192).
    pub(crate) fn carried<F: Future>(fut: F) -> impl Future<Output = F::Output> {
        CARRIED.scope(route(), fut)
    }

    fn route() -> Option<Route> {
        let task = CARRIED.try_with(Clone::clone).ok().flatten();
        task.or_else(|| ROUTE.with(|r| r.borrow().clone()))
    }

    /// Route numbers, for [`id`].
    static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

    struct ToServer(SocketAddr);

    impl reqwest::dns::Resolve for ToServer {
        fn resolve(&self, _name: reqwest::dns::Name) -> reqwest::dns::Resolving {
            let addr = self.0;
            Box::pin(async move { Ok(Box::new(std::iter::once(addr)) as reqwest::dns::Addrs) })
        }
    }

    /// The mock services a whole process talks to (docs/testing/coverage.md,
    /// "Integration coverage"): `OST_MOCK_SERVICES` (a loopback address)
    /// and `OST_MOCK_SERVICES_CA` (the file with its authority's PEM), read
    /// once. Compiled into `test-support` builds only, which no release
    /// has (CI checks the release package for these names); like a test's
    /// own server, every host resolves to it and only its authority is
    /// trusted. The HTTP clients ([`process_route`]) and the WebSockets
    /// (`trouter::websocket`'s mock services route) both go there.
    #[cfg(feature = "test-support")]
    #[cfg_attr(ost_coverage, coverage(off))]
    pub(crate) fn process_services() -> Option<&'static (SocketAddr, Vec<u8>)> {
        static PROCESS: std::sync::OnceLock<Option<(SocketAddr, Vec<u8>)>> =
            std::sync::OnceLock::new();
        PROCESS
            .get_or_init(|| {
                services_from(
                    std::env::var("OST_MOCK_SERVICES").ok(),
                    std::env::var("OST_MOCK_SERVICES_CA").ok(),
                )
            })
            .as_ref()
    }

    /// The mock services `addr` and `ca` (the file with their authority's
    /// PEM) name: only a literal loopback address (127.0.0.0/8 or ::1; a
    /// name such as "localhost" isn't resolved, so DNS can't point it
    /// elsewhere) with a readable authority, else none. Every host the
    /// route covers resolves to that address, so a request it carries, and
    /// the token in it, never leaves the machine.
    #[cfg(feature = "test-support")]
    #[cfg_attr(ost_coverage, coverage(off))]
    pub(super) fn services_from(
        addr: Option<String>,
        ca: Option<String>,
    ) -> Option<(SocketAddr, Vec<u8>)> {
        let addr: SocketAddr = addr?.parse().ok()?;
        if !addr.ip().is_loopback() {
            return None;
        }
        let pem = std::fs::read(ca?).ok()?;
        Some((addr, pem))
    }

    #[cfg(feature = "test-support")]
    #[cfg_attr(ost_coverage, coverage(off))]
    fn process_route() -> Option<(SocketAddr, reqwest::Certificate)> {
        let (addr, pem) = process_services()?;
        Some((*addr, reqwest::Certificate::from_pem(pem).ok()?))
    }

    #[cfg(not(feature = "test-support"))]
    fn process_route() -> Option<(SocketAddr, reqwest::Certificate)> {
        None
    }

    /// Whether a shared client no test routed refuses every host
    /// ([`Refuse`]): always in this crate's own tests, and once
    /// [`refuse_unrouted`] is called (the desktop's tests, where its
    /// runtime is made) or the program is a test binary cargo built
    /// ([`a_test_binary`], so a desktop test that runs before anything
    /// made the runtime is covered too); never in a harness build that
    /// talks to Teams on purpose (TASK-1250).
    static REFUSE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(cfg!(test));

    /// Whether this program is a test binary: cargo puts those, and only
    /// those, in a `deps` folder of its target (a harness build runs as
    /// `target/<profile>/ost-desktop` or a copy of it).
    fn a_test_binary() -> bool {
        static TEST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *TEST.get_or_init(|| {
            std::env::current_exe().is_ok_and(|e| {
                e.parent()
                    .and_then(|d| d.file_name())
                    .is_some_and(|d| d == "deps")
            })
        })
    }

    /// From here on, a request no test server answers fails the test
    /// instead of going out ([`REFUSE`]).
    pub fn refuse_unrouted() {
        REFUSE.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    /// A shared client taken in a test with no server of its own: it
    /// resolves no host, and names the test, the host, where the client
    /// was taken and the function that asked, so what to answer with a
    /// [`crate::test_support::MockServer`] is plain (TASK-1250).
    struct Refuse {
        thread: String,
        taken_at: &'static std::panic::Location<'static>,
    }

    /// The first function of ours on the stack that isn't the client's
    /// own plumbing (the request's sending, `TeamsClient`'s helpers): the
    /// one that asked, such as `teams_cli::api::msgactions::mark_unread`.
    fn asker() -> String {
        let bt = std::backtrace::Backtrace::force_capture().to_string();
        bt.lines()
            .map(str::trim)
            .filter_map(|l| l.split_once(": ").map(|(_, f)| f))
            .filter(|f| f.starts_with("teams_cli::") || f.starts_with("ost_desktop::"))
            .find(|f| {
                !f.contains("token_hosts::test_route::")
                    && !f.contains("::net::")
                    && !f.starts_with("teams_cli::api::client::")
            })
            .map(|f| f.trim_end_matches("::{{closure}}").to_string())
            .unwrap_or_else(|| "?".into())
    }

    impl reqwest::dns::Resolve for Refuse {
        fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
            // (Loopback by name is no network, so it only fails the
            // request, as a client that takes public addresses only fails
            // it: this resolver stands in for the client's own, so it may
            // not let through what that one wouldn't. A test's own local
            // server answers at 127.0.0.1, an address no resolver sees.)
            if name.as_str().eq_ignore_ascii_case("localhost") {
                return Box::pin(async {
                    Err::<reqwest::dns::Addrs, Box<dyn std::error::Error + Send + Sync>>(
                        "localhost isn't resolved in unit tests: a local server answers at 127.0.0.1".into(),
                    )
                });
            }
            let msg = format!(
                "no network in unit tests: test `{}` asked {} with no test server (request from {}, client taken at {}); \
                 answer it with test_support::MockServer, or make no request",
                self.thread,
                name.as_str(),
                asker(),
                self.taken_at
            );
            // (On the test's own thread the panic fails that test; on
            // another one it would only end a task, so the run stops.)
            if std::thread::current().name() == Some(self.thread.as_str()) {
                panic!("{msg}");
            }
            // (Straight to stderr: a test's captured output dies with it.)
            let mut err = std::io::stderr();
            let _ = std::io::Write::write_all(&mut err, format!("{msg}\n").as_bytes());
            let _ = std::io::Write::flush(&mut err);
            std::process::abort();
        }
    }

    pub(crate) fn set(route: Option<(SocketAddr, reqwest::Certificate)>) {
        let route = route.map(|(addr, ca)| {
            let id = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            (addr, ca, id)
        });
        ROUTE.with(|r| *r.borrow_mut() = route);
    }

    /// This test's server's route: its address and the number it was set
    /// under ([`set`]), if one is set.
    pub(crate) fn id() -> Option<(SocketAddr, u64)> {
        route().map(|(addr, _, id)| (addr, id))
    }

    /// `builder` pointed at this test's server, if one is set; else,
    /// in a `test-support` build only, at the mock services the
    /// environment names ([`process_route`]).
    #[track_caller]
    pub(crate) fn client(builder: reqwest::ClientBuilder) -> Option<reqwest::Client> {
        let test = route().map(|(addr, ca, _)| (addr, ca));
        let Some((addr, ca)) = test.or_else(process_route) else {
            if !REFUSE.load(std::sync::atomic::Ordering::SeqCst) && !a_test_binary() {
                return None;
            }
            let refuse = Refuse {
                thread: std::thread::current().name().unwrap_or("?").to_string(),
                taken_at: std::panic::Location::caller(),
            };
            return Some(
                builder
                    .no_proxy()
                    .dns_resolver(refuse)
                    .build()
                    .expect("the refusing test client"),
            );
        };
        Some(
            builder
                // (a proxy in the environment would get the requests)
                .no_proxy()
                .dns_resolver(ToServer(addr))
                .tls_certs_only([ca])
                .build()
                .expect("the test client"),
        )
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    /// A test with no server of its own asks nothing of the network: the
    /// shared client refuses the host before it is resolved, failing the
    /// test with its name, the host and the function that asked
    /// (TASK-1250).
    #[test]
    fn a_request_no_test_server_answers_fails_its_test() {
        // (Whether this build's backtraces name it at all: with line tables
        // alone as debug info, a function with others inlined into it stands
        // there without its path, and an async one without its name;
        // TASK-1432.)
        async fn ask_teams(named: std::sync::mpsc::Sender<bool>) {
            let trace = std::backtrace::Backtrace::force_capture().to_string();
            let mut functions = trace.lines().filter_map(|l| l.split_once(": "));
            let here = |f: &str| f.starts_with("teams_cli::") && f.contains("::ask_teams");
            named.send(functions.any(|(_, f)| here(f))).unwrap();
            let _ = http_client()
                .get("https://chat.teams.invalid/v1/users/ME")
                .send()
                .await;
        }
        let (tell, named) = std::sync::mpsc::channel();
        let failed = std::thread::Builder::new()
            .name("guard-probe".into())
            .spawn(|| {
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap()
                    .block_on(ask_teams(tell))
            })
            .unwrap()
            .join()
            .expect_err("refused: the test fails");
        let msg = failed.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(msg.contains("test `guard-probe`"), "{msg}");
        assert!(msg.contains("asked chat.teams.invalid"), "{msg}");
        if named.recv().unwrap() {
            assert!(msg.contains("ask_teams"), "the function that asked: {msg}");
        } else {
            eprintln!("this build's backtraces don't name `ask_teams`, so {msg}");
        }
        assert!(
            msg.contains("token_hosts.rs"),
            "where the client was taken: {msg}"
        );
        // A test's own local server answers at its address; by name, the
        // request fails quietly (no panic) and nothing reaches it.
        let local = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = local.local_addr().unwrap().port();
        std::thread::spawn(move || {
            use std::io::{Read, Write};
            let (mut c, _) = local.accept().unwrap();
            let _ = c.read(&mut [0u8; 1024]);
            let _ = c.write_all(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n");
        });
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        // (The request is made inside the runtime: reqwest's send needs one.)
        let by_name = rt.block_on(async move {
            plain_client()
                .get(format!("http://localhost:{port}/"))
                .send()
                .await
        });
        assert!(by_name.is_err(), "localhost by name: no answer");
        let status = rt.block_on(async move {
            plain_client()
                .get(format!("http://127.0.0.1:{port}/"))
                .send()
                .await
                .map(|r| r.status().as_u16())
        });
        assert_eq!(status.ok(), Some(204), "127.0.0.1 is the test's own");
    }

    /// The mock services route (test-support builds only) takes a literal
    /// loopback address and nothing else: another address, a host name or
    /// a missing authority gives no route, so the shared clients go to the
    /// real hosts as in a release.
    #[cfg(feature = "test-support")]
    #[cfg_attr(ost_coverage, coverage(off))]
    #[test]
    fn the_mock_services_route_is_loopback_only() {
        let ca = std::env::temp_dir().join(format!("ost-route-ca-{}.pem", std::process::id()));
        std::fs::write(&ca, b"pem").unwrap();
        let ca_path = || Some(ca.display().to_string());
        let route = |addr: &str| test_route::services_from(Some(addr.into()), ca_path());
        assert_eq!(route("127.0.0.1:4433").map(|(a, _)| a.port()), Some(4433));
        assert!(route("[::1]:4433").is_some());
        assert!(
            route("127.8.9.10:4433").is_some(),
            "all of 127.0.0.0/8 is loopback"
        );
        for elsewhere in [
            "10.0.0.5:443",
            "192.168.1.2:443",
            "52.112.0.1:443",
            "[2001:db8::1]:443",
            "0.0.0.0:443",
        ] {
            assert!(route(elsewhere).is_none(), "{elsewhere} must give no route");
        }
        // A name isn't resolved (DNS could point it anywhere).
        assert!(route("localhost:4433").is_none());
        assert!(route("teams.microsoft.com:443").is_none());
        // No authority, or one that can't be read: no route.
        assert!(test_route::services_from(Some("127.0.0.1:4433".into()), None).is_none());
        assert!(
            test_route::services_from(
                Some("127.0.0.1:4433".into()),
                Some("/nonexistent/ca.pem".into())
            )
            .is_none()
        );
        assert!(test_route::services_from(None, ca_path()).is_none());
        let _ = std::fs::remove_file(&ca);
    }

    #[tokio::test]
    async fn the_teams_client_refuses_plain_http() {
        // Refused by the client itself: nothing is resolved or sent.
        let err = http_client()
            .get("http://teams.microsoft.com/api/mt/part/amer-03/beta/me")
            .send()
            .await
            .expect_err("an http:// request must fail");
        assert!(err.is_builder(), "refused before sending, got {err}");
    }

    #[test]
    fn teams_services_get_the_teams_token() {
        for u in [
            "https://teams.microsoft.com/api/mt/part/amer-03/beta/users",
            "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations",
            "https://us-api.asm.skype.com/v1/objects/0-wus-d1-abc/views/imgo",
            "https://us-storage.asm.skype.com:444/v1/objects/x",
            "https://us-prod.asyncgw.teams.microsoft.com/urlp/v1/url/content?url=https%3a%2f%2fexample.com%2fa.png",
            "https://noam.msgapi.teams.microsoft.com:444/x",
            "https://csa.svcs.teams.office.com/x",
            "https://amer03.public.mt.teams.internal.office.com/x",
            "https://prod.appsuggestions.teams.cloud.microsoft/x",
            "https://us.antiphish.teams.core.microsoft/x",
            "https://api.flightproxy.teams.microsoft.com/api/v2/ep/x",
            "https://pub-ent-ussc-05-f.trouter.teams.microsoft.com/v4/f/x",
            "https://teams.live.com/api/chatsvc/consumer/v1/x",
            "https://urlp.sfbassets.com/x",
            "HTTPS://TEAMS.MICROSOFT.COM/x",
        ] {
            assert!(allowed(u, Audience::Teams), "{u}");
        }
        assert!(allowed(
            "https://graph.microsoft.com/v1.0/me",
            Audience::Graph
        ));
        assert!(!allowed(
            "https://graph.microsoft.com/v1.0/me",
            Audience::Teams
        ));
        assert!(!allowed("https://teams.microsoft.com/x", Audience::Graph));
    }

    #[test]
    fn lookalikes_and_other_addresses_get_nothing() {
        for u in [
            // Plain http, even to the right host.
            "http://us-prod.asyncgw.teams.microsoft.com/urlp/v1/url/content?url=x",
            "http://teams.microsoft.com/",
            // Lookalike hosts.
            "https://evil-microsoft.com/",
            "https://evilteams.microsoft.com.evil.net/",
            "https://teams.microsoft.com.evil.net/x",
            "https://microsoft.com.evil.net/",
            "https://evilskype.com/",
            "https://asm.skype.com.evil.example/x",
            "https://notteams.microsoft.com/",
            "https://teams.microsoft.com./x",
            // The host hidden behind user info, a fragment or a query.
            "https://teams.microsoft.com@evil.example/x",
            "https://user:pw@teams.microsoft.com/x",
            "https://evil.example#.teams.microsoft.com",
            "https://evil.example?.teams.microsoft.com",
            "https://evil.example/.teams.microsoft.com",
            "https://evil.example\\.teams.microsoft.com",
            // IP literals.
            "https://127.0.0.1/x",
            "https://10.0.0.1/x",
            "https://[::1]/x",
            "https://52.113.194.132/x",
            // Not https, or not an address.
            "ftp://teams.microsoft.com/x",
            "wss://go.trouter.teams.microsoft.com/x",
            "data:image/png;base64,AAAA",
            "teams.microsoft.com/x",
            "",
            // Third-party pictures.
            "https://media1.giphy.com/media/x/giphy.gif",
            "https://example.com/card.png",
        ] {
            assert!(!allowed(u, Audience::Teams), "{u}");
            assert!(!allowed(u, Audience::Graph), "{u}");
        }
        assert!(!allowed(
            "https://graph.microsoft.com.evil.net/",
            Audience::Graph
        ));
        assert!(!allowed(
            "https://evilgraph.microsoft.com/",
            Audience::Graph
        ));
        assert!(!allowed("https://x.graph.microsoft.com/", Audience::Graph));
        let e = ensure("https://evil.example/a?token=secret", Audience::Teams).unwrap_err();
        assert!(!e.to_string().contains("secret"), "{e}");
    }

    #[test]
    fn service_addresses_are_built_safely() {
        let u = service_url(
            "https://teams.microsoft.com/api/mt/part/amer-03",
            Audience::Teams,
            &[
                "v2.0",
                "me",
                "calendars",
                "events",
                "040000008200e0",
                "respond",
            ],
            &[
                ("eventType", "Single"),
                ("eventStartDateTime", "2026-11-25T10:00:00.000Z"),
            ],
        )
        .unwrap();
        assert_eq!(
            u.as_str(),
            "https://teams.microsoft.com/api/mt/part/amer-03/v2.0/me/calendars/events/040000008200e0/respond?eventType=Single&eventStartDateTime=2026-11-25T10%3A00%3A00.000Z"
        );
        // A value stays one segment.
        let u = service_url(
            "https://teams.microsoft.com/api/x/",
            Audience::Teams,
            &["a/../../b?c#d"],
            &[],
        )
        .unwrap();
        assert_eq!(
            u.as_str(),
            "https://teams.microsoft.com/api/x/a%2F..%2F..%2Fb%3Fc%23d"
        );
        assert!(
            service_url(
                "http://teams.microsoft.com/api",
                Audience::Teams,
                &["x"],
                &[]
            )
            .is_err()
        );
        assert!(service_url("https://evil.example/api", Audience::Teams, &["x"], &[]).is_err());
    }

    #[test]
    fn sharepoint_addresses_are_parsed_not_split() {
        for (u, origin) in [
            (
                "https://contoso.sharepoint.com/sites/T/_api/web",
                "https://contoso.sharepoint.com",
            ),
            (
                "https://contoso-my.sharepoint.com:443/_api/v2.0/drives/b!d/items/X?a=1",
                "https://contoso-my.sharepoint.com",
            ),
            (
                "HTTPS://Contoso.SharePoint.com",
                "https://contoso.sharepoint.com",
            ),
            (
                "  https://a.b.sharepoint.com/x  ",
                "https://a.b.sharepoint.com",
            ),
        ] {
            assert_eq!(sharepoint_origin(u).as_deref(), Some(origin), "{u}");
            assert_eq!(ensure_sharepoint(u).unwrap(), origin);
        }
        for u in [
            // Plain http, or no scheme.
            "http://contoso.sharepoint.com/x",
            "contoso.sharepoint.com/x",
            "//contoso.sharepoint.com/x",
            // The bare domain and lookalikes.
            "https://sharepoint.com/x",
            "https://evilsharepoint.com/x",
            "https://contoso.sharepoint.com.evil.example/x",
            "https://contoso.sharepoint.com./x",
            "https://contoso.sharepoint.co/x",
            // The host hidden behind user info, a backslash, a fragment or a query.
            "https://evil.example@contoso.sharepoint.com/x",
            "https://contoso.sharepoint.com@evil.example/x",
            "https://user:pw@contoso.sharepoint.com/x",
            "https://evil.example\\@contoso.sharepoint.com/x",
            "https://evil.example\\.sharepoint.com/x",
            "https://evil.example#.sharepoint.com",
            "https://evil.example?.sharepoint.com",
            "https://evil.example/.sharepoint.com",
            // IP literals and nothing at all.
            "https://10.0.0.1/x",
            "",
        ] {
            assert_eq!(sharepoint_origin(u), None, "{u}");
            assert!(ensure_sharepoint(u).is_err(), "{u}");
        }
        let e = ensure_sharepoint("https://evil.example/a?access_token=secret").unwrap_err();
        assert!(!e.to_string().contains("secret"), "{e}");
    }

    #[test]
    fn the_work_registrar_gets_the_skype_token() {
        assert!(allowed(
            "https://communications.svc.cloud.microsoft/registrar/prod/V2/registrations",
            Audience::Teams
        ));
        assert!(!allowed(
            "https://x.communications.svc.cloud.microsoft/registrar",
            Audience::Teams
        ));
        assert!(!allowed(
            "http://communications.svc.cloud.microsoft/registrar",
            Audience::Teams
        ));
    }

    #[test]
    fn redirects_stay_on_microsofts_services_over_https() {
        assert!(redirect_allowed("https://contoso.sharepoint.com/x"));
        assert!(redirect_allowed("https://loop.cloud.microsoft/x"));
        assert!(redirect_allowed("https://login.microsoftonline.com/x"));
        assert!(redirect_allowed("https://us-api.asm.skype.com/x"));
        assert!(!redirect_allowed("http://contoso.sharepoint.com/x"));
        assert!(!redirect_allowed("https://evil.example/x"));
        assert!(!redirect_allowed("https://x.blob.core.windows.net/x"));
        assert!(!redirect_allowed("https://microsoft.evil.example/x"));
        assert!(!redirect_allowed("https://evilmicrosoft.com/x"));
        assert!(!redirect_allowed("https://10.0.0.1/x"));
    }

    /// The lists given to the media gate (microsoft_service_hosts) accept
    /// exactly what redirect_allowed does.
    #[test]
    fn the_service_host_lists_match_redirect_allowed() {
        let (domains, hosts) = microsoft_service_hosts();
        let by_lists = |host: &str| {
            domains.iter().any(|d| under(host, d)) || hosts.contains(&host) || microsoft_tld(host)
        };
        let mut samples: Vec<String> = Vec::new();
        for d in TEAMS_DOMAINS
            .iter()
            .chain(MICROSOFT_DOMAINS)
            .chain(TEAMS_HOSTS)
            .chain(GRAPH_HOSTS)
        {
            samples.push(d.to_string());
            samples.push(format!("x.{d}"));
            samples.push(format!("x{d}"));
            samples.push(format!("{d}.evil.example"));
        }
        samples.extend(["loop.cloud.microsoft", "microsoft", "evil.example"].map(String::from));
        for h in samples {
            assert_eq!(
                by_lists(&h),
                redirect_allowed(&format!("https://{h}/")),
                "{h}"
            );
        }
    }

    #[test]
    fn plain_downloads_never_fall_back_to_http() {
        assert!(redirect_keeps_https(true, "https"));
        assert!(!redirect_keeps_https(true, "http"));
        assert!(redirect_keeps_https(false, "http"));
        assert!(redirect_keeps_https(false, "https"));
    }

    /// A chain that started at Teams' services (whose requests may carry
    /// the Skype token in headers reqwest keeps) leaves them only for
    /// another Teams service or SharePoint's downloads; others keep to
    /// Microsoft's services as before.
    #[test]
    fn teams_token_chains_stay_where_the_token_may_go() {
        let teams = "https://teams.microsoft.com/api/mt/x";
        let ams = "https://us-api.asm.skype.com/v1/objects/x";
        // Same host, another Teams service, SharePoint: followed.
        assert!(redirect_followed(
            teams,
            teams,
            "https://teams.microsoft.com/api/mt/y"
        ));
        assert!(redirect_followed(teams, teams, ams));
        assert!(redirect_followed(
            ams,
            ams,
            "https://contoso-my.sharepoint.com/_layouts/15/download.aspx"
        ));
        // Other Microsoft hosts: not from a Teams chain.
        for to in [
            "https://login.microsoftonline.com/x",
            "https://www.microsoft.com/x",
            "https://outlook.office.com/x",
            "https://onedrive.live.com/x",
        ] {
            assert!(!redirect_followed(teams, teams, to), "{to}");
            assert!(!redirect_followed(teams, ams, to), "{to}");
        }
        // A chain that started at Graph (its bearer is dropped by reqwest
        // on a host change) keeps to Microsoft's services as before.
        let graph = "https://graph.microsoft.com/v1.0/me/drive/items/x/content";
        assert!(redirect_followed(
            graph,
            graph,
            "https://contoso-my.sharepoint.com/_layouts/15/download.aspx"
        ));
        assert!(redirect_followed(
            graph,
            graph,
            "https://login.microsoftonline.com/x"
        ));
        // Never off Microsoft's services or to http, whoever started it.
        for first in [teams, graph] {
            assert!(!redirect_followed(first, first, "https://evil.example/x"));
            assert!(!redirect_followed(
                first,
                first,
                "http://teams.microsoft.com/x"
            ));
        }
    }

    #[test]
    fn only_loops_own_sites_get_the_clipboard() {
        for ok in [
            "https://teams.cloud.microsoft",
            "https://teams.cloud.microsoft/",
            "https://loop.cloud.microsoft",
            "https://loop.microsoft.com",
            "https://res.cdn.office.net",
            "https://Loop.Cloud.Microsoft",
        ] {
            assert!(loop_clipboard_allowed(ok), "{ok}");
        }
        for bad in [
            // Microsoft's, but not Loop's: a tenant's SharePoint, sign-in,
            // Office pages.
            "https://contoso.sharepoint.com",
            "https://contoso-my.sharepoint.com",
            "https://login.microsoftonline.com",
            "https://www.office.com",
            "https://x.teams.cloud.microsoft",
            "https://teams.cloud.microsoft.evil.example",
            "https://teams.cloud.microsoft:8443",
            "http://teams.cloud.microsoft",
            "https://user@teams.cloud.microsoft",
            "https://evil.example",
            "null",
            "",
        ] {
            assert!(!loop_clipboard_allowed(bad), "{bad}");
        }
    }
}

#[cfg(test)]
#[path = "token_hosts_redirect_tests.rs"]
mod redirect_tests;
