// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Single sign-on through Microsoft's identity broker on Linux (TASK-0773).
//!
//! On an Intune-enrolled Linux device, Microsoft's identity broker
//! (microsoft-identity-broker, D-Bus `com.microsoft.identity.broker1`)
//! holds the device's Primary Refresh Token. Microsoft Edge, Siemens'
//! linux-entra-sso and teams-for-linux ask it for a PRT SSO cookie and
//! send that as the `x-ms-RefreshTokenCredential` request header on the
//! main- and sub-frame requests to login.microsoftonline.com: Microsoft
//! then signs the page in as the device's user without a prompt, and
//! Conditional Access sees the compliant device.
//!
//! OST does the same for its web profile (WebProfile.qml: the sign-in, the
//! silent renewal, embedded apps and Office pages):
//! - Nothing happens until a web page is about to be shown: Main.qml's
//!   webAppsProfile calls `prepare` as it warms Qt WebEngine or opens the
//!   sign-in, and `attach` with the profile. Then one look at the session
//!   bus: is the broker running or startable (NameHasOwner,
//!   ListActivatableNames)? Without it that is all, for the rest of the
//!   run: nothing is asked of the broker, no error is shown, no plugin is
//!   loaded, and the pages work exactly as before.
//! - With it: getAccounts, the account that is OST's (by its address; at
//!   the first sign-in, the device's account if it has exactly one), and
//!   acquirePrtSsoCookie, asked as Teams desktop's client and else as
//!   Edge's (broker 3.0.2 lists the account to Edge's client only). Broker 3.x wants ssoUrl inside authParameters
//!   and answers `cookieItems[]`; 2.0.1 took ssoUrl beside them and
//!   answered `cookieName`/`cookieContent`: both are sent and both read.
//!   The cookie is fetched again every ten minutes while OST runs (Chrome's
//!   linux-entra-sso: every 30), and stays in the web profile's cookie
//!   store only until its sign-in request (a few seconds after) or its
//!   lifetime (`cookie_lifetime`, at most ten minutes).
//! - The cookie is set by code that needs Qt WebEngine's C++ API. OST
//!   doesn't link Qt WebEngine (TASK-0492), so that is a plugin of its
//!   own, libost-websso.so
//!   (src/websso_plugin.cpp, built by build.rs), which each package
//!   installs in its private library folder (lib/ost-desktop beside bin).
//!   src/webengine.cpp loads it by that path only once the broker has
//!   answered with a cookie. Without the plugin (a build without Qt
//!   WebEngine's headers) OST never looks for the broker.
//!
//! The cookie is a credential: it goes only to https://login.microsoftonline.com,
//! it must be a JWT's characters before it reaches the header, and it is
//! never logged (`SsoHeader`'s Debug leaves it out).

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    // (QML names in camelCase: lookedUp, lookedUpChanged, as the page
    // reads them.)
    #[auto_cxx_name]
    extern "RustQt" {
        /// The broker's sign-in for OST's web profile (Main.qml's
        /// webAppsProfile makes one when Qt WebEngine is first wanted).
        #[qobject]
        #[qml_element]
        #[qproperty(bool, looked_up)]
        #[qproperty(bool, share_point_pending)]
        type WebSso = super::WebSsoRust;
    }

    #[auto_cxx_name]
    unsafe extern "RustQt" {
        /// Look for the broker (in the background) ahead of the first web
        /// page, for the account `upn` ("" before the first sign-in).
        /// `signed_in`: whether OST is signed in (Backend's signedIn);
        /// SharePoint's sign-in from OST's own token is only made then.
        #[qinvokable]
        fn prepare(self: Pin<&mut WebSso>, upn: &QString, signed_in: bool);
        /// `profile` (a WebEngineProfile) gets the broker's header once
        /// the broker has given one, and SharePoint's sign-in while OST is
        /// `signed_in` (as in prepare).
        #[qinvokable]
        unsafe fn attach(
            self: Pin<&mut WebSso>,
            profile: *mut QObject,
            upn: &QString,
            signed_in: bool,
        );
        /// Signed out: the refresher stops and the credential leaves every
        /// profile (the next sign-in prepares it again).
        #[qinvokable]
        fn signed_out(self: Pin<&mut WebSso>);
        /// (Test-harness builds, --websso-redirect-test) `profile` gets the
        /// sign-in plugin with stand-in credential `value` ("" takes it
        /// out, as signing out does), no broker asked; false without the
        /// plugin or for a profile it refuses, and always in other builds.
        #[qinvokable]
        unsafe fn harness_redirect_credential(
            self: Pin<&mut WebSso>,
            profile: *mut QObject,
            value: &QString,
            lifetime_ms: i32,
        ) -> bool;
        /// (The same) `profile` gets SharePoint's cookie for `host` with
        /// stand-in `value`, no server asked; `late`: as the answer to a
        /// fetch from before the last sign-out. Whether it was set.
        #[qinvokable]
        unsafe fn harness_site_cookie(
            self: Pin<&mut WebSso>,
            profile: *mut QObject,
            host: &QString,
            value: &QString,
            late: bool,
        ) -> bool;
        /// (The same) what the test's servers saw, as JSON; "[]" in other
        /// builds.
        #[qinvokable]
        fn harness_redirect_hits(self: &WebSso) -> QString;
    }

    #[auto_cxx_name]
    unsafe extern "RustQt" {
        /// Sign `profile` in to `host`, one of the tenant's own SharePoint
        /// hosts, from OST's own token (sp_session.rs), whatever the
        /// session; answered by share_point_signed_in, with `ok` false
        /// where that can't be done (not signed in, no plugin, another
        /// host, a refusal).
        #[qinvokable]
        unsafe fn sign_in_share_point(
            self: Pin<&mut WebSso>,
            profile: *mut QObject,
            host: &QString,
        );
        /// sign_in_share_point's answer for `host` (in lower case).
        #[qsignal]
        fn share_point_signed_in(self: Pin<&mut WebSso>, host: QString, ok: bool);
    }

    impl cxx_qt::Threading for WebSso {}
}

use core::ffi::{c_char, c_void};
use core::pin::Pin;
use cxx_qt::{CxxQtThread, Threading};
use cxx_qt_lib::QString;
use serde_json::{Value, json};
use std::ffi::CString;
use std::future::Future;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// The broker's well-known name, object and interface.
pub(crate) const BROKER: &str = "com.microsoft.identity.broker1";
pub(crate) const BROKER_PATH: &str = "/com/microsoft/identity/broker1";
pub(crate) const BROKER_IFACE: &str = "com.microsoft.identity.Broker1";
/// Every call's first argument.
const PROTOCOL: &str = "0.0";
/// The clients OST asks the broker as, in order: Teams desktop's (OST's
/// own sign-in uses it too), then Microsoft Edge's. Broker 3.0.2 lists the
/// device's account to Edge's client but none to Teams desktop's (measured
/// on an Intune-enrolled Ubuntu 24.04, 2026-12-13), and gives the PRT SSO
/// cookie for it, as Siemens' linux-entra-sso asks. Both use the native
/// return address.
pub(crate) const CLIENTS: [&str; 2] = [
    "1fec8e78-bce4-4aaf-ab1b-5451cc387264",
    "d7b530a4-7680-4c23-a8bf-c52c121d2e87",
];
const REDIRECT_URI: &str = "https://login.microsoftonline.com/common/oauth2/nativeclient";
/// The page the cookie is for (the broker requires one; Microsoft doesn't
/// check it beyond that, linux-entra-sso notes).
const SSO_URL: &str = "https://login.microsoftonline.com/";
/// The header that carries the cookie.
pub(crate) const HEADER: &str = "x-ms-RefreshTokenCredential";

/// A cookie this long or longer isn't one (they are about 2.5 KB).
const MAX_COOKIE: usize = 16 * 1024;
/// How often the cookie is fetched again, and how soon after a failure.
/// (As often as it may stay in the store: a fresh one is there for the
/// next sign-in; the plugin takes each out after its sign-in request or
/// at its lifetime.)
const REFRESH: Duration = COOKIE_LIFETIME;
/// The longest the cookie stays in the store, its own expiry if sooner
/// (`cookie_lifetime`): what a crash-recovery copy on disk can hold.
pub(crate) const COOKIE_LIFETIME: Duration = Duration::from_secs(10 * 60);
const RETRY: Duration = Duration::from_secs(60);
/// How long before the cookie leaves the store the next one is fetched:
/// time for the broker's calls (Codex).
const REFRESH_AHEAD: Duration = Duration::from_secs(30);
/// The shortest wait between fetches (a cookie close to its expiry).
const REFRESH_MIN: Duration = Duration::from_secs(10);
/// The longest any one D-Bus call may take.
const CALL_TIMEOUT: Duration = Duration::from_secs(20);

/// The plugin with the request interceptor (src/websso_plugin.cpp).
const PLUGIN_FILE: &str = "libost-websso.so";

/// Where the plugin is, beside `exe` (ost-desktop's own path): the
/// package's private library folder (lib/ost-desktop, or lib64 where the
/// distribution puts libraries there), else beside the binary (a cargo
/// build's target folder). None when it isn't there (no Linux, or a build
/// without Qt WebEngine's headers): then OST never looks for the broker.
pub(crate) fn plugin_beside(exe: &std::path::Path) -> Option<std::path::PathBuf> {
    let bin = exe.parent()?;
    let prefix = bin.parent();
    let candidates = [
        prefix.map(|p| p.join("lib/ost-desktop").join(PLUGIN_FILE)),
        prefix.map(|p| p.join("lib64/ost-desktop").join(PLUGIN_FILE)),
        Some(bin.join(PLUGIN_FILE)),
    ];
    candidates.into_iter().flatten().find(|p| p.is_file())
}

/// This ost-desktop's plugin, looked for once (when a web page is first
/// wanted).
fn plugin() -> Option<&'static CString> {
    static PLUGIN: std::sync::OnceLock<Option<CString>> = std::sync::OnceLock::new();
    PLUGIN
        .get_or_init(|| {
            let exe = std::env::current_exe().ok()?;
            let path = plugin_beside(&exe)?;
            CString::new(path.into_os_string().into_encoded_bytes()).ok()
        })
        .as_ref()
}

unsafe extern "C" {
    /// src/webengine.cpp, on the UI thread: `profile` wants the header.
    fn ost_websso_hold(profile: *mut c_void);
    /// src/webengine.cpp, on the UI thread: load the plugin (first call),
    /// attach the held profiles and set the header; false if it couldn't.
    fn ost_websso_enable(
        path: *const c_char,
        name: *const c_char,
        value: *const c_char,
        lifetime_ms: i32,
    ) -> bool;
    /// src/webengine.cpp, on the UI thread: no header from now on.
    fn ost_websso_disable();
    /// Sign-in requests that used the cookie since the last call.
    fn ost_websso_take_used() -> i32;
    /// src/webengine.cpp, on the UI thread: SharePoint's cookie for `host`
    /// (sp_session.rs) into the held profiles, and into one held later;
    /// false when no profile has it yet.
    fn ost_websso_set_site_cookie(
        path: *const c_char,
        name: *const c_char,
        value: *const c_char,
        host: *const c_char,
        cookie_path: *const c_char,
        http_only: bool,
    ) -> bool;
    /// src/webengine.cpp, on the UI thread: SharePoint's cookies out of
    /// every profile.
    fn ost_websso_clear_site_cookies();
}

/// The broker's cookie, as the request header that carries it.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct SsoHeader {
    pub name: String,
    pub value: String,
}

impl std::fmt::Debug for SsoHeader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SsoHeader({}, {} bytes)", self.name, self.value.len())
    }
}

/// Why the broker gave no cookie. Only the broker's status and tag are
/// kept: its context strings can name the user.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum BrokerFailure {
    /// No account of OST's (or, at the first sign-in, not exactly one).
    NoAccount,
    /// The broker answered with an error.
    Refused { status: i64, tag: String },
    /// An answer that isn't what the broker sends (which part).
    Malformed(&'static str),
    /// The call itself failed (D-Bus's error name, or a timeout).
    Bus(String),
}

impl BrokerFailure {
    /// Which failure, as a word the log keeps (OST's log masks the
    /// messages' text).
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Self::NoAccount => "no-account",
            Self::Refused { .. } => "refused",
            Self::Malformed(_) => "malformed",
            Self::Bus(_) => "d-bus",
        }
    }
}

impl std::fmt::Display for BrokerFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoAccount => write!(f, "no account of OST's on this device"),
            Self::Refused { status, tag } => {
                write!(f, "the broker refused (status {status}, tag {tag})")
            }
            Self::Malformed(part) => write!(f, "an answer without {part}"),
            Self::Bus(e) => write!(f, "D-Bus: {e}"),
        }
    }
}

/// getAccounts' request.
pub(crate) fn accounts_request(client: &str) -> String {
    json!({ "clientId": client, "redirectUri": REDIRECT_URI }).to_string()
}

/// The broker's error object, if the answer is one.
fn refused(answer: &Value) -> Option<BrokerFailure> {
    let e = answer.get("error").filter(|e| e.is_object())?;
    Some(BrokerFailure::Refused {
        status: e.get("status").and_then(Value::as_i64).unwrap_or(-1),
        tag: match e.get("tag") {
            Some(Value::String(t)) => t.clone(),
            Some(t @ Value::Number(_)) => t.to_string(),
            _ => String::new(),
        },
    })
}

/// The account of `upn` (any case) in getAccounts' answer; with no `upn`
/// (the first sign-in), the device's account if it has exactly one.
pub(crate) fn pick_account(answer: &str, upn: Option<&str>) -> Result<Value, BrokerFailure> {
    let v: Value =
        serde_json::from_str(answer).map_err(|_| BrokerFailure::Malformed("getAccounts JSON"))?;
    if let Some(e) = refused(&v) {
        return Err(e);
    }
    let accounts = v
        .get("accounts")
        .and_then(Value::as_array)
        .ok_or(BrokerFailure::Malformed("accounts"))?;
    match upn.filter(|u| !u.is_empty()) {
        Some(upn) => accounts
            .iter()
            .find(|a| {
                a.get("username")
                    .and_then(Value::as_str)
                    .is_some_and(|u| u.eq_ignore_ascii_case(upn))
            })
            .cloned()
            .ok_or(BrokerFailure::NoAccount),
        None if accounts.len() == 1 => Ok(accounts[0].clone()),
        None => Err(BrokerFailure::NoAccount),
    }
}

/// acquirePrtSsoCookie's request for `account` (as getAccounts gave it):
/// ssoUrl both in authParameters (broker 3.x) and beside it (2.0.1).
pub(crate) fn cookie_request(client: &str, account: &Value) -> String {
    json!({
        "account": account,
        "authParameters": {
            "account": account,
            "additionalQueryParametersForAuthorization": {},
            "authority": "https://login.microsoftonline.com/common",
            // PRT SSO cookie (1 would be a cached refresh token).
            "authorizationType": 8,
            "clientId": client,
            "redirectUri": REDIRECT_URI,
            "requestedScopes": ["https://graph.microsoft.com/.default"],
            "ssoUrl": SSO_URL,
            "username": account.get("username").cloned().unwrap_or(Value::Null),
            "uxContextHandle": -1,
        },
        "mamEnrollment": false,
        "ssoUrl": SSO_URL,
    })
    .to_string()
}

/// The header in acquirePrtSsoCookie's answer: `cookieItems[0]` (broker
/// 2.0.2 and later) or `cookieName`/`cookieContent` (2.0.1). The name must
/// be the PRT header's and the value a JWT's characters.
pub(crate) fn parse_cookie(answer: &str) -> Result<SsoHeader, BrokerFailure> {
    let v: Value = serde_json::from_str(answer)
        .map_err(|_| BrokerFailure::Malformed("acquirePrtSsoCookie JSON"))?;
    if let Some(e) = refused(&v) {
        return Err(e);
    }
    let item = match v.get("cookieItems") {
        Some(items) => items
            .as_array()
            .and_then(|a| a.first())
            .ok_or(BrokerFailure::Malformed("cookieItems"))?,
        None => &v,
    };
    let name = item
        .get("cookieName")
        .and_then(Value::as_str)
        .ok_or(BrokerFailure::Malformed("cookieName"))?;
    let value = item
        .get("cookieContent")
        .and_then(Value::as_str)
        .ok_or(BrokerFailure::Malformed("cookieContent"))?;
    if !name.eq_ignore_ascii_case(HEADER) {
        return Err(BrokerFailure::Malformed("the PRT cookie's name"));
    }
    let jwt = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.');
    if value.is_empty() || value.len() > MAX_COOKIE || !value.bytes().all(jwt) {
        return Err(BrokerFailure::Malformed("a JWT cookie"));
    }
    Ok(SsoHeader {
        name: HEADER.to_owned(),
        value: value.to_owned(),
    })
}

/// How long the cookie `value` (a JWT) may stay in the store from `now`
/// (seconds since the epoch): until its `exp`, or `iat` + COOKIE_LIFETIME
/// when it has only that, and never past COOKIE_LIFETIME from now. None
/// when it has already expired. Its claims are read only for these times.
pub(crate) fn cookie_lifetime(value: &str, now: i64) -> Option<Duration> {
    use base64::Engine;
    let claims: Option<Value> = value
        .split('.')
        .nth(1)
        .and_then(|p| {
            base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(p.trim_end_matches('='))
                .ok()
        })
        .and_then(|b| serde_json::from_slice(&b).ok());
    let number = |k: &str| claims.as_ref()?.get(k)?.as_i64();
    let cap = COOKIE_LIFETIME.as_secs() as i64;
    let until = match (number("exp"), number("iat")) {
        (Some(exp), _) => exp,
        (None, Some(iat)) => iat + cap,
        (None, None) => now + cap,
    }
    .min(now + cap);
    (until > now).then(|| Duration::from_secs((until - now) as u64))
}

/// When to fetch the cookie after `value` (from `now`): before it leaves
/// the store (cookie_lifetime: the plugin drops it then), with time left
/// for the broker's calls, so a sign-in in between still finds one
/// (Codex). Never longer than REFRESH; an expired one is looked for again
/// after RETRY.
pub(crate) fn refresh_wait(value: &str, now: i64) -> Duration {
    cookie_lifetime(value, now).map_or(RETRY, |l| {
        l.saturating_sub(REFRESH_AHEAD).clamp(REFRESH_MIN, REFRESH)
    })
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// The broker's calls as OST makes them: a trait, so tests answer them
/// over a private connection.
pub(crate) trait BrokerCalls {
    /// `method`'s answer to `request` (both JSON).
    fn call(
        &self,
        method: &'static str,
        request: String,
    ) -> impl Future<Output = Result<String, BrokerFailure>> + Send;
}

/// The broker on a D-Bus connection (`destination`: its name on a bus;
/// None on a private peer-to-peer connection).
pub(crate) struct BusBroker<'a> {
    pub conn: &'a zbus::Connection,
    pub destination: Option<&'static str>,
}

impl BrokerCalls for BusBroker<'_> {
    async fn call(&self, method: &'static str, request: String) -> Result<String, BrokerFailure> {
        let correlation = uuid::Uuid::new_v4().to_string();
        let reply = tokio::time::timeout(
            CALL_TIMEOUT,
            self.conn.call_method(
                self.destination,
                BROKER_PATH,
                Some(BROKER_IFACE),
                method,
                &(PROTOCOL, correlation.as_str(), request.as_str()),
            ),
        )
        .await
        .map_err(|_| BrokerFailure::Bus(format!("{method} timed out")))?
        .map_err(|e| BrokerFailure::Bus(bus_error(&e)))?;
        reply
            .body()
            .deserialize::<String>()
            .map_err(|_| BrokerFailure::Malformed(method))
    }
}

/// A D-Bus error's name only (its message is the broker's text).
fn bus_error(e: &zbus::Error) -> String {
    match e {
        zbus::Error::MethodError(name, _, _) => name.to_string(),
        other => other.to_string().chars().take(80).collect(),
    }
}

/// Whether the bus has the broker, running or startable: asked of the bus
/// itself, so nothing is started and the broker isn't called. Any error
/// (no bus daemon, a bus that doesn't answer) counts as no.
pub(crate) async fn broker_on_bus(conn: &zbus::Connection) -> bool {
    let ask = |method: &'static str, owned: bool| async move {
        let reply = if owned {
            conn.call_method(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                Some("org.freedesktop.DBus"),
                method,
                &(BROKER,),
            )
            .await
        } else {
            conn.call_method(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                Some("org.freedesktop.DBus"),
                method,
                &(),
            )
            .await
        };
        reply.ok()
    };
    let wait = |f| tokio::time::timeout(Duration::from_secs(5), f);
    if let Ok(Some(r)) = wait(ask("NameHasOwner", true)).await
        && r.body().deserialize::<bool>().unwrap_or(false)
    {
        return true;
    }
    match wait(ask("ListActivatableNames", false)).await {
        Ok(Some(r)) => r
            .body()
            .deserialize::<Vec<String>>()
            .is_ok_and(|names| names.iter().any(|n| n == BROKER)),
        _ => false,
    }
}

/// The header for `upn`'s web sign-ins from `broker`.
pub(crate) async fn header_from<B: BrokerCalls>(
    broker: &B,
    upn: Option<&str>,
) -> Result<SsoHeader, BrokerFailure> {
    // The first client the broker lists OST's account to.
    let mut found = Err(BrokerFailure::NoAccount);
    for client in CLIENTS {
        let accounts = broker.call("getAccounts", accounts_request(client)).await?;
        found = pick_account(&accounts, upn).map(|a| (client, a));
        if !matches!(found, Err(BrokerFailure::NoAccount)) {
            break;
        }
    }
    let (client, account) = found?;
    let answer = broker
        .call("acquirePrtSsoCookie", cookie_request(client, &account))
        .await?;
    parse_cookie(&answer)
}

/// One look on `conn`: None when the bus has no broker (and then nothing
/// was asked of it), else what it gave for `upn`.
pub(crate) async fn look_on(
    conn: &zbus::Connection,
    destination: Option<&'static str>,
    upn: Option<&str>,
) -> Option<Result<SsoHeader, BrokerFailure>> {
    if !broker_on_bus(conn).await {
        return None;
    }
    Some(header_from(&BusBroker { conn, destination }, upn).await)
}

/// What the refresher does after a look.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// No broker: stop, and never look again in this run.
    Stop,
    /// Set this header, and look again after the wait.
    Enable(SsoHeader, Duration),
    /// No header (the broker has nothing for OST's account, or failed);
    /// look again after the wait.
    Disable(Duration),
}

pub(crate) fn step(look: Option<Result<SsoHeader, BrokerFailure>>) -> Step {
    step_at(look, unix_now())
}

/// step, `now` seconds after the epoch: the next cookie is fetched before
/// this one leaves the store (refresh_wait).
pub(crate) fn step_at(look: Option<Result<SsoHeader, BrokerFailure>>, now: i64) -> Step {
    match look {
        None => Step::Stop,
        Some(Ok(header)) => {
            let wait = refresh_wait(&header.value, now);
            Step::Enable(header, wait)
        }
        Some(Err(BrokerFailure::NoAccount)) => Step::Disable(REFRESH),
        Some(Err(_)) => Step::Disable(RETRY),
    }
}

/// What OST knows of the broker in this run.
struct Shared {
    /// Some(false) once a look found no broker (then nothing more).
    broker: Option<bool>,
    /// Whose header the refresher fetches ("" before the first sign-in).
    upn: Option<String>,
    /// The refresher.
    task: Option<tokio::task::AbortHandle>,
    /// SharePoint's refresher (sp_session.rs) and whose cookies it fetches.
    sharepoint: Option<(String, tokio::task::AbortHandle)>,
    /// Whether OST is signed in, as QML last said. (A refused sign-in's
    /// tokens stay in the config until OST has restarted, with the sign-in
    /// page open meanwhile: Backend::refused. They sign no page in.)
    signed_in: bool,
}

/// The refresher's generation: each start, and each sign-out, makes a new
/// one. What an older refresher had already queued to the UI thread (a
/// cookie, or taking it out) is let go there, so an account's cookie never
/// comes back after the account changed or signed out (Codex).
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// Whether a refresher of `generation` is still the current one.
pub(crate) fn current_generation(generation: u64) -> bool {
    GENERATION.load(Ordering::SeqCst) == generation
}

/// The same for SharePoint's cookies. (A count of its own: the broker's
/// refresher starting again leaves them alone.)
static SHAREPOINT_GENERATION: AtomicU64 = AtomicU64::new(0);

static SHARED: Mutex<Shared> = Mutex::new(Shared {
    broker: None,
    upn: None,
    task: None,
    sharepoint: None,
    signed_in: false,
});

fn shared() -> std::sync::MutexGuard<'static, Shared> {
    SHARED.lock().unwrap_or_else(|e| e.into_inner())
}

/// `looked_up`: the first look for the broker is over (the header is in,
/// or there is none to set), so Microsoft's sign-in page can load with it.
/// `share_point_pending`: the first fetch of SharePoint's cookies for this
/// sign-in is under way, PAGE_WAIT at the most. A SharePoint page loaded
/// before its cookie is in goes to Microsoft's sign-in and stays there, so
/// the pages wait while it's true (qml/sign_in_sso.mjs; Codex).
#[derive(Default)]
pub struct WebSsoRust {
    looked_up: bool,
    share_point_pending: bool,
}

impl qobject::WebSso {
    fn prepare(mut self: Pin<&mut Self>, upn: &QString, signed_in: bool) {
        if !start(self.qt_thread(), upn.to_string()) {
            self.as_mut().set_looked_up(true);
        }
        // (Main.qml asks again once a sign-in in this run named the
        // account.)
        let did = start_sharepoint(self.qt_thread(), signed_in);
        self.hold_share_point(did);
    }

    /// SharePoint's pages wait for the first fetch of a refresher that has
    /// just started, and for none once it is stopped.
    fn hold_share_point(self: Pin<&mut Self>, did: SharePoint) {
        if let Some(pending) = pages_wait(did) {
            self.set_share_point_pending(pending);
        }
    }

    /// # Safety
    /// `profile` is null or a live QObject, on the UI thread (QML's call).
    fn signed_out(self: Pin<&mut Self>) {
        let mut s = shared();
        GENERATION.fetch_add(1, Ordering::SeqCst);
        if let Some(t) = s.task.take() {
            t.abort();
        }
        s.upn = None;
        s.signed_in = false;
        stop_sharepoint(&mut s);
        drop(s);
        // SAFETY: on the UI thread (QML's call).
        unsafe { ost_websso_disable() };
        self.hold_share_point(SharePoint::Stop);
    }

    /// # Safety
    /// `profile` is null or a live QObject, on the UI thread (QML's call).
    unsafe fn harness_redirect_credential(
        self: Pin<&mut Self>,
        profile: *mut cxx_qt::QObject,
        value: &QString,
        lifetime_ms: i32,
    ) -> bool {
        #[cfg(feature = "test-harness")]
        {
            let (Some(path), false) = (plugin(), profile.is_null()) else {
                return false;
            };
            let (Ok(name), Ok(value)) = (CString::new(HEADER), CString::new(value.to_string()))
            else {
                return false;
            };
            // SAFETY: a live QObject on the UI thread (above); the strings
            // outlive the calls, and the plugin copies them.
            unsafe {
                ost_websso_hold(profile.cast());
                ost_websso_enable(path.as_ptr(), name.as_ptr(), value.as_ptr(), lifetime_ms)
            }
        }
        #[cfg(not(feature = "test-harness"))]
        {
            let _ = (profile, value, lifetime_ms);
            false
        }
    }

    /// # Safety
    /// `profile` is null or a live QObject, on the UI thread (QML's call).
    unsafe fn harness_site_cookie(
        self: Pin<&mut Self>,
        profile: *mut cxx_qt::QObject,
        host: &QString,
        value: &QString,
        late: bool,
    ) -> bool {
        #[cfg(feature = "test-harness")]
        {
            if profile.is_null() {
                return false;
            }
            // SAFETY: a live QObject on the UI thread (above).
            unsafe { ost_websso_hold(profile.cast()) };
            let line = format!("SPOIDCRL={value}; path=/; secure; HttpOnly");
            let now = SHAREPOINT_GENERATION.load(Ordering::SeqCst);
            let generation = if late { now.wrapping_sub(1) } else { now };
            crate::sp_session::parse_set_cookie(&line, &host.to_string())
                .is_some_and(|c| set_site_cookie(&c, generation))
        }
        #[cfg(not(feature = "test-harness"))]
        {
            let _ = (profile, host, value, late);
            false
        }
    }

    fn harness_redirect_hits(&self) -> QString {
        #[cfg(feature = "test-harness")]
        let hits = crate::websso_redirect_test::hits_json();
        #[cfg(not(feature = "test-harness"))]
        let hits = String::from("[]");
        QString::from(hits.as_str())
    }

    /// # Safety
    /// `profile` is null or a live QObject, on the UI thread (QML's call).
    unsafe fn attach(
        self: Pin<&mut Self>,
        profile: *mut cxx_qt::QObject,
        upn: &QString,
        signed_in: bool,
    ) {
        // (Held without a broker too: SharePoint's sign-in may want it.)
        if profile.is_null() || plugin().is_none() {
            return;
        }
        // SAFETY: a live QObject on the UI thread (above); the C++ side
        // keeps only a QPointer to it.
        unsafe { ost_websso_hold(profile.cast()) };
        start(self.qt_thread(), upn.to_string());
        let did = start_sharepoint(self.qt_thread(), signed_in);
        self.hold_share_point(did);
    }
}

impl qobject::WebSso {
    /// # Safety
    /// `profile` is null or a live QObject, on the UI thread (QML's call).
    unsafe fn sign_in_share_point(
        self: Pin<&mut Self>,
        profile: *mut cxx_qt::QObject,
        host: &QString,
    ) {
        let host = host.to_string().to_ascii_lowercase();
        if profile.is_null()
            || plugin().is_none()
            || !shared().signed_in
            || !crate::sp_session::sharepoint_host(&host)
        {
            self.share_point_signed_in(QString::from(host.as_str()), false);
            return;
        }
        // SAFETY: a live QObject on the UI thread (above); the C++ side
        // keeps only a QPointer to it.
        unsafe { ost_websso_hold(profile.cast()) };
        let generation = SHAREPOINT_GENERATION.load(Ordering::SeqCst);
        let thread = self.qt_thread();
        crate::backend::runtime().spawn(async move {
            let got = crate::sp_session::tenant_cookie(&host).await;
            if let Err(e) = &got {
                tracing::info!(host = %host, "SharePoint sign-in failed: {}", crate::sp_session::short(e));
            }
            let _ = thread.queue(move |this| {
                let ok = got.is_ok_and(|c| set_site_cookie(&c, generation));
                this.share_point_signed_in(QString::from(host.as_str()), ok);
            });
        });
    }
}

/// Whose header to fetch: the signed-in account's user principal name, which
/// is what the broker lists (its address can differ), else `passed`
/// (QML's, before the first sign-in: none, or the address typed).
fn account_name(passed: String) -> String {
    teams_cli::config::Config::of_window()
        .ok()
        .and_then(|c| c.user_principal_name())
        .filter(|u| !u.is_empty())
        .unwrap_or(passed)
}

/// Look for the broker for `upn` and keep its header fresh, unless that
/// is already under way (or there is no broker, or no plugin). False when
/// there's nothing to look for (no plugin, no broker this run).
fn start(thread: CxxQtThread<qobject::WebSso>, upn: String) -> bool {
    if plugin().is_none() {
        return false;
    }
    let upn = account_name(upn);
    let mut s = shared();
    if s.broker == Some(false) {
        return false;
    }
    let running = s.task.as_ref().is_some_and(|t| !t.is_finished());
    let drop_header = match start_decision(running, s.upn.as_deref(), &upn) {
        Start::Keep => return true,
        Start::Restart { drop_header } => drop_header,
    };
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    if let Some(t) = s.task.take() {
        t.abort();
    }
    // Another account: the last one's header goes at once.
    if drop_header {
        // SAFETY: on the UI thread (QML's call).
        unsafe { ost_websso_disable() };
    }
    s.upn = Some(upn.clone());
    s.task = Some(
        crate::backend::runtime()
            .spawn(refresh(thread, upn, generation))
            .abort_handle(),
    );
    true
}

/// What start() does for account `upn`, given whether the refresher runs
/// and for which account: keep it (the same account), or start it again,
/// first dropping the header when it was another account's. A refresher
/// started before the first sign-in ("") restarts once the sign-in names
/// the account, and the header it chose without one goes (Codex).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Start {
    Keep,
    Restart { drop_header: bool },
}

pub(crate) fn start_decision(running: bool, current: Option<&str>, upn: &str) -> Start {
    if running && current == Some(upn) {
        return Start::Keep;
    }
    Start::Restart {
        drop_header: current.is_some_and(|u| u != upn),
    }
}

/// How often the refresher asks whether a sign-in used the cookie.
const USED_POLL: Duration = Duration::from_secs(2);

/// Wait `wait`, or less: until `used` says the cookie was used (asked
/// every `poll`). True when it was.
pub(crate) async fn wait_or_used(
    wait: Duration,
    poll: Duration,
    mut used: impl FnMut() -> bool,
) -> bool {
    let end = tokio::time::Instant::now() + wait;
    loop {
        let now = tokio::time::Instant::now();
        if now >= end {
            return false;
        }
        tokio::time::sleep(poll.min(end - now)).await;
        if used() {
            return true;
        }
    }
}

/// The refresher: look, set or clear the header, wait, again. What it
/// queues to the UI thread applies only while it's still the current
/// refresher (`generation`).
async fn refresh(thread: CxxQtThread<qobject::WebSso>, upn: String, generation: u64) {
    let upn = Some(upn.as_str()).filter(|u| !u.is_empty());
    loop {
        let look = match tokio::time::timeout(CALL_TIMEOUT, zbus::Connection::session()).await {
            Ok(Ok(conn)) => look_on(&conn, Some(BROKER), upn).await,
            _ => None,
        };
        if let Some(Err(e)) = &look {
            tracing::info!(failure = e.kind(), "identity broker: no web sign-in cookie");
        }
        let had_broker = shared().broker == Some(true);
        let queued = match step(look) {
            // The broker was there and can't be reached now (the bus
            // failed, or it went away): its last header goes, and the look
            // is tried again (Codex review).
            Step::Stop if had_broker => {
                tracing::info!("identity broker: unreachable for now; web sign-in as before");
                thread
                    .queue(move |_| {
                        if current_generation(generation) {
                            // SAFETY: queued to the UI thread.
                            unsafe { ost_websso_disable() }
                        }
                    })
                    .map(|()| RETRY)
            }
            Step::Stop => {
                shared().broker = Some(false);
                tracing::debug!("identity broker: not on the session bus; web sign-in as before");
                let _ = thread.queue(|mut this| this.as_mut().set_looked_up(true));
                return;
            }
            Step::Enable(header, wait) => {
                shared().broker = Some(true);
                thread
                    .queue(move |mut this| {
                        if current_generation(generation) {
                            enable(&header);
                        }
                        this.as_mut().set_looked_up(true);
                    })
                    .map(|()| wait)
            }
            Step::Disable(wait) => {
                shared().broker = Some(true);
                thread
                    .queue(move |mut this| {
                        if current_generation(generation) {
                            // SAFETY: queued to the UI thread.
                            unsafe { ost_websso_disable() };
                        }
                        this.as_mut().set_looked_up(true);
                    })
                    .map(|()| wait)
            }
        };
        // (The WebSso is gone: OST is quitting.)
        let Ok(wait) = queued else { return };
        // Until the next fetch, or sooner: a sign-in used the cookie (it
        // leaves the store then), so the next sign-in gets a fresh one
        // (Codex).
        // SAFETY: a plain C call; the plugin's counter is atomic.
        wait_or_used(wait, USED_POLL, || unsafe { ost_websso_take_used() } > 0).await;
    }
}

/// On the UI thread: the plugin in (first time), the held profiles
/// attached, and `header` set.
fn enable(header: &SsoHeader) {
    let (Some(path), Ok(name), Ok(value)) = (
        plugin(),
        CString::new(header.name.as_str()),
        CString::new(header.value.as_str()),
    ) else {
        return;
    };
    let Some(lifetime) = cookie_lifetime(&header.value, unix_now()) else {
        tracing::info!("identity broker: its cookie had already expired");
        // SAFETY: on the UI thread (queued there).
        unsafe { ost_websso_disable() };
        return;
    };
    let lifetime_ms = i32::try_from(lifetime.as_millis()).unwrap_or(i32::MAX);
    // SAFETY: on the UI thread (queued there); the strings outlive the
    // call, and the plugin copies them before they go.
    let ok =
        unsafe { ost_websso_enable(path.as_ptr(), name.as_ptr(), value.as_ptr(), lifetime_ms) };
    if ok {
        tracing::info!("identity broker: web sign-in with the device's account");
    } else {
        tracing::warn!(
            "identity broker: the sign-in plugin couldn't be loaded; web sign-in as before"
        );
    }
}

/// What start_sharepoint does, given whose cookies are being fetched and
/// whose are wanted now.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SharePoint {
    Keep,
    Stop,
    Start,
}

pub(crate) fn sharepoint_decision(running: Option<&str>, wanted: Option<&str>) -> SharePoint {
    match (running, wanted) {
        (running, wanted) if running == wanted => SharePoint::Keep,
        (_, None) => SharePoint::Stop,
        (_, Some(_)) => SharePoint::Start,
    }
}

/// SharePoint's sign-in for the web pages of a work account's device-code
/// session (sp_session.rs), fetched again while OST runs; stopped, and its
/// cookies taken out, once the account is another or none. What it did.
fn start_sharepoint(thread: CxxQtThread<qobject::WebSso>, signed_in: bool) -> SharePoint {
    if plugin().is_none() {
        return SharePoint::Keep;
    }
    let begin = |generation| {
        crate::backend::runtime()
            .spawn(sharepoint(thread, generation))
            .abort_handle()
    };
    follow_sharepoint(&mut shared(), signed_in, crate::sp_session::wanted, begin)
}

/// What `did` means for a SharePoint page about to load: wait (true), don't
/// (false), or as before.
fn pages_wait(did: SharePoint) -> Option<bool> {
    match did {
        SharePoint::Keep => None,
        SharePoint::Stop => Some(false),
        SharePoint::Start => Some(true),
    }
}

/// start_sharepoint's part without the page: `stored`, the account whose
/// tokens OST holds, counts only while OST is signed in; `begin` starts the
/// refresher of a generation. What it did.
fn follow_sharepoint(
    s: &mut Shared,
    signed_in: bool,
    stored: impl FnOnce() -> Option<String>,
    begin: impl FnOnce(u64) -> tokio::task::AbortHandle,
) -> SharePoint {
    s.signed_in = signed_in;
    let wanted = if signed_in { stored() } else { None };
    let running = s.sharepoint.as_ref().filter(|(_, t)| !t.is_finished());
    let running = running.map(|(account, _)| account.as_str());
    let did = sharepoint_decision(running, wanted.as_deref());
    if did == SharePoint::Keep {
        return did;
    }
    let generation = stop_sharepoint(s);
    if let Some(account) = wanted {
        s.sharepoint = Some((account, begin(generation)));
    }
    did
}

/// On the UI thread: no SharePoint cookie from now on, and none an older
/// fetch still brings. The new generation.
fn stop_sharepoint(s: &mut Shared) -> u64 {
    if let Some((_, task)) = s.sharepoint.take() {
        task.abort();
    }
    // SAFETY: on the UI thread (QML's calls).
    unsafe { ost_websso_clear_site_cookies() };
    SHAREPOINT_GENERATION.fetch_add(1, Ordering::SeqCst) + 1
}

/// The longest a SharePoint page waits for the first fetch: past it, it loads
/// with the cookies that are in by then.
const PAGE_WAIT: Duration = Duration::from_secs(10);

/// `fetch`'s result; `let_go` is called if it takes longer than `limit`, and
/// the fetch goes on.
async fn let_go_after<T>(
    limit: Duration,
    fetch: impl Future<Output = T>,
    let_go: impl FnOnce(),
) -> T {
    let mut fetch = std::pin::pin!(fetch);
    if let Ok(got) = tokio::time::timeout(limit, fetch.as_mut()).await {
        return got;
    }
    let_go();
    fetch.await
}

/// SharePoint's refresher: the tenant's hosts' cookies, each set as it comes
/// and only while this refresher is still the current one. The pages waiting
/// for the first fetch load once it's over, whatever it brought.
async fn sharepoint(thread: CxxQtThread<qobject::WebSso>, generation: u64) {
    let pages_load = || {
        thread.queue(move |this| {
            if SHAREPOINT_GENERATION.load(Ordering::SeqCst) == generation {
                this.set_share_point_pending(false);
            }
        })
    };
    let mut failed = 0;
    loop {
        let fetch = crate::sp_session::tenant_cookies(|c| {
            let _ = thread.queue(move |_| {
                set_site_cookie(&c, generation);
            });
        });
        let got = let_go_after(PAGE_WAIT, fetch, || {
            let _ = pages_load();
        });
        match got.await {
            Ok(missing) => failed = crate::sp_session::failed_after(failed, missing),
            Err(e) => {
                failed = crate::sp_session::failed_after(failed, 1);
                let why = crate::sp_session::short(&e);
                tracing::info!("SharePoint sign-in for the web pages: {why}");
            }
        }
        // (An error: the WebSso is gone, OST is quitting.)
        if pages_load().is_err() {
            return;
        }
        tokio::time::sleep(crate::sp_session::wait_after(failed)).await;
    }
}

/// On the UI thread: `c` into the web profiles, unless the account signed
/// out or changed since (`generation`). Whether a profile has it.
fn set_site_cookie(c: &crate::sp_session::SpCookie, generation: u64) -> bool {
    if SHAREPOINT_GENERATION.load(Ordering::SeqCst) != generation {
        return false;
    }
    let (Some(path), Ok(name), Ok(value), Ok(host), Ok(at)) = (
        plugin(),
        CString::new(c.name.as_str()),
        CString::new(c.value.as_str()),
        CString::new(c.host.as_str()),
        CString::new(c.path.as_str()),
    ) else {
        return false;
    };
    // SAFETY: on the UI thread (queued there); the strings outlive the
    // call, and the plugin copies them.
    let set = unsafe {
        ost_websso_set_site_cookie(
            path.as_ptr(),
            name.as_ptr(),
            value.as_ptr(),
            host.as_ptr(),
            at.as_ptr(),
            c.http_only,
        )
    };
    tracing::info!(host = %c.host, set, "SharePoint sign-in for the web pages");
    set
}

#[cfg(test)]
#[path = "web_sso_tests.rs"]
mod tests;
