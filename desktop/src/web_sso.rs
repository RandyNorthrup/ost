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
//!   The cookie is fetched again every 25 minutes while OST runs (Chrome's
//!   linux-entra-sso: every 30).
//! - The header is added by a request interceptor, which needs Qt
//!   WebEngine's C++ API. OST doesn't link Qt WebEngine (TASK-0492), so the
//!   interceptor is a plugin of its own, libost-websso.so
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

    extern "RustQt" {
        /// The broker's sign-in for OST's web profile (Main.qml's
        /// webAppsProfile makes one when Qt WebEngine is first wanted).
        #[qobject]
        #[qml_element]
        type WebSso = super::WebSsoRust;
    }

    unsafe extern "RustQt" {
        /// Look for the broker (in the background) ahead of the first web
        /// page, for the account `upn` ("" before the first sign-in).
        #[qinvokable]
        fn prepare(self: Pin<&mut WebSso>, upn: &QString);
        /// `profile` (a WebEngineProfile) gets the broker's header once
        /// the broker has given one; nothing happens without the broker.
        #[qinvokable]
        unsafe fn attach(self: Pin<&mut WebSso>, profile: *mut QObject, upn: &QString);
    }

    #[auto_cxx_name]
    unsafe extern "RustQt" {
        /// Sign `profile` in to the tenant's SharePoint host `host` from
        /// OST's own token (SharePoint's NativeClient/Authenticate, its
        /// cookie put into the profile natively; sp_session.rs), whatever
        /// the session; answered by `share_point_signed_in`. Only the
        /// tenant's own SharePoint hosts. Without the plugin, answered at
        /// once with `ok` false (the caller signs in as before).
        #[qinvokable]
        unsafe fn sign_in_share_point(
            self: Pin<&mut WebSso>,
            profile: *mut QObject,
            host: &QString,
        );
        /// `sign_in_share_point`'s answer for `host`.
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
const REFRESH: Duration = Duration::from_secs(25 * 60);
const RETRY: Duration = Duration::from_secs(60);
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
    fn ost_websso_enable(path: *const c_char, name: *const c_char, value: *const c_char) -> bool;
    /// src/webengine.cpp, on the UI thread: no header from now on.
    fn ost_websso_disable();
    /// src/webengine.cpp, on the UI thread: SharePoint's cookie for `host`
    /// into the held profiles (sp_session.rs); false if none took it.
    fn ost_websso_set_cookie(
        path: *const c_char,
        name: *const c_char,
        value: *const c_char,
        host: *const c_char,
        cookie_path: *const c_char,
        http_only: bool,
    ) -> bool;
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
    match look {
        None => Step::Stop,
        Some(Ok(header)) => Step::Enable(header, REFRESH),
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
    /// SharePoint's sign-in for a device-code session (sp_session.rs).
    sharepoint: Option<tokio::task::AbortHandle>,
}

static SHARED: Mutex<Shared> = Mutex::new(Shared {
    broker: None,
    upn: None,
    task: None,
    sharepoint: None,
});

fn shared() -> std::sync::MutexGuard<'static, Shared> {
    SHARED.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Default)]
pub struct WebSsoRust;

impl qobject::WebSso {
    fn prepare(self: Pin<&mut Self>, upn: &QString) {
        start(self.qt_thread(), upn.to_string());
        // (After a device-code sign-in in this run, too: Main.qml asks
        // again once OST has its credentials.)
        start_sharepoint(self.qt_thread());
    }

    /// # Safety
    /// `profile` is null or a live QObject, on the UI thread (QML's call).
    unsafe fn attach(self: Pin<&mut Self>, profile: *mut cxx_qt::QObject, upn: &QString) {
        let sharepoint = crate::sp_session::wanted();
        if profile.is_null()
            || plugin().is_none()
            || (shared().broker == Some(false) && !sharepoint)
        {
            return;
        }
        // SAFETY: a live QObject on the UI thread (above); the C++ side
        // keeps only a QPointer to it.
        unsafe { ost_websso_hold(profile.cast()) };
        start(self.qt_thread(), upn.to_string());
        if sharepoint {
            start_sharepoint(self.qt_thread());
        }
    }
}

impl qobject::WebSso {
    /// # Safety
    /// `profile` is null or a live QObject, on the UI thread (QML's call).
    unsafe fn sign_in_share_point(
        mut self: Pin<&mut Self>,
        profile: *mut cxx_qt::QObject,
        host: &QString,
    ) {
        let host = host.to_string().to_ascii_lowercase();
        if profile.is_null() || plugin().is_none() || !crate::sp_session::sharepoint_host(&host) {
            self.as_mut()
                .share_point_signed_in(QString::from(host.as_str()), false);
            return;
        }
        // SAFETY: a live QObject on the UI thread (above); the C++ side
        // keeps only a QPointer to it.
        unsafe { ost_websso_hold(profile.cast()) };
        let thread = self.qt_thread();
        crate::backend::runtime().spawn(async move {
            let got = crate::sp_session::tenant_cookie(&host).await;
            if let Err(e) = &got {
                let why: String = format!("{e:#}").chars().take(160).collect();
                tracing::info!(host = %host, "SharePoint sign-in failed: {why}");
            }
            let _ = thread.queue(move |this| {
                let ok = got.as_ref().is_ok_and(set_cookie);
                this.share_point_signed_in(QString::from(host.as_str()), ok);
            });
        });
    }
}

/// Look for the broker for `upn` and keep its header fresh, unless that
/// is already under way (or there is no broker, or no plugin).
fn start(thread: CxxQtThread<qobject::WebSso>, upn: String) {
    if plugin().is_none() {
        return;
    }
    let mut s = shared();
    if s.broker == Some(false) {
        return;
    }
    let running = s.task.as_ref().is_some_and(|t| !t.is_finished());
    if running && s.upn.as_deref() == Some(upn.as_str()) {
        return;
    }
    if let Some(t) = s.task.take() {
        t.abort();
    }
    // Another account: the last one's header goes at once.
    if s.upn.as_deref().is_some_and(|u| u != upn) {
        // SAFETY: on the UI thread (QML's call).
        unsafe { ost_websso_disable() };
    }
    s.upn = Some(upn.clone());
    s.task = Some(
        crate::backend::runtime()
            .spawn(refresh(thread, upn))
            .abort_handle(),
    );
}

/// The refresher: look, set or clear the header, wait, again.
async fn refresh(thread: CxxQtThread<qobject::WebSso>, upn: String) {
    let upn = Some(upn.as_str()).filter(|u| !u.is_empty());
    loop {
        let look = match tokio::time::timeout(CALL_TIMEOUT, zbus::Connection::session()).await {
            Ok(Ok(conn)) => look_on(&conn, Some(BROKER), upn).await,
            _ => None,
        };
        if let Some(Err(e)) = &look {
            tracing::info!(failure = e.kind(), "identity broker: no web sign-in cookie");
        }
        let queued = match step(look) {
            Step::Stop => {
                shared().broker = Some(false);
                tracing::debug!("identity broker: not on the session bus; web sign-in as before");
                return;
            }
            Step::Enable(header, wait) => {
                shared().broker = Some(true);
                thread.queue(move |_| enable(&header)).map(|()| wait)
            }
            Step::Disable(wait) => {
                shared().broker = Some(true);
                // SAFETY: queued to the UI thread.
                thread
                    .queue(|_| unsafe { ost_websso_disable() })
                    .map(|()| wait)
            }
        };
        // (The WebSso is gone: OST is quitting.)
        let Ok(wait) = queued else { return };
        tokio::time::sleep(wait).await;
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
    // SAFETY: on the UI thread (queued there); the strings outlive the
    // call, and the plugin copies the header's before they go.
    let ok = unsafe { ost_websso_enable(path.as_ptr(), name.as_ptr(), value.as_ptr()) };
    if ok {
        tracing::info!("identity broker: web sign-in with the device's account");
    } else {
        tracing::warn!(
            "identity broker: the sign-in plugin couldn't be loaded; web sign-in as before"
        );
    }
}

/// SharePoint's sign-in for the web profile of a work account's
/// device-code session (sp_session.rs), fetched again every 30 minutes,
/// unless it is already under way (or there is no plugin).
fn start_sharepoint(thread: CxxQtThread<qobject::WebSso>) {
    if plugin().is_none() || !crate::sp_session::wanted() {
        return;
    }
    let mut s = shared();
    if s.sharepoint.as_ref().is_some_and(|t| !t.is_finished()) {
        return;
    }
    s.sharepoint = Some(
        crate::backend::runtime()
            .spawn(sharepoint(thread))
            .abort_handle(),
    );
}

/// The SharePoint refresher: the tenant's hosts' cookies, into the profile.
async fn sharepoint(thread: CxxQtThread<qobject::WebSso>) {
    loop {
        let cookies = match crate::sp_session::tenant_cookies().await {
            Ok(c) => c,
            Err(e) => {
                let why: String = format!("{e:#}").chars().take(160).collect();
                tracing::info!("SharePoint sign-in for the web pages: {why}");
                return;
            }
        };
        let queued = thread.queue(move |_| {
            for c in &cookies {
                set_cookie(c);
            }
        });
        if queued.is_err() {
            return;
        }
        tokio::time::sleep(crate::sp_session::REFRESH).await;
    }
}

/// On the UI thread: `c` into the held profiles' cookie stores; whether
/// one took it.
fn set_cookie(c: &crate::sp_session::SpCookie) -> bool {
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
    // call and the plugin copies them.
    let ok = unsafe {
        ost_websso_set_cookie(
            path.as_ptr(),
            name.as_ptr(),
            value.as_ptr(),
            host.as_ptr(),
            at.as_ptr(),
            c.http_only,
        )
    };
    tracing::info!(host = %c.host, set = ok, "SharePoint sign-in for the web pages");
    ok
}

#[cfg(test)]
#[path = "web_sso_tests.rs"]
mod tests;
