// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Single sign-on through Microsoft's identity broker (TASK-0773): the
// plugin that gives OST's web profile the device's sign-in.
//
// This file is not part of ost-desktop. It needs Qt WebEngine's C++ API
// (QWebEngineCookieStore, QQuickWebEngineProfile), and OST doesn't link
// Qt WebEngine: QML loads it the first time a web page is shown
// (TASK-0492). So build.rs builds this as a plugin of its own,
// libost-websso.so, which the packages install in their private library
// folder (lib/ost-desktop beside bin). src/webengine.cpp loads it by path
// only once there is a cookie to set (src/web_sso.rs): the broker's, or
// SharePoint's for OST's own token (src/sp_session.rs, issue #402).
// Without either it is never loaded.
//
// The broker's PRT SSO cookie (x-ms-RefreshTokenCredential, as Microsoft's
// acquirePrtSsoCookie names it) is a credential, so it must reach
// https://login.microsoftonline.com and nothing else. It is set in the
// profile's cookie store as a host-only cookie of that origin: Secure,
// HttpOnly, SameSite=None (the sign-in page in an app's frame), and for
// the session only (never written to disk). Chromium's own cookie rules
// then send it to that exact host over https and nowhere else: not to a
// lookalike or longer host, not over http, and not along a redirect off
// the host. A request header (as Edge and linux-entra-sso add it) can't
// be kept there in Qt WebEngine: a redirect carries the request's headers
// on to its next hop whatever the interceptor does there, which
// --websso-redirect-test showed (Codex P1); it now proves the cookie's
// reach instead. The cookie's name and value come from src/web_sso.rs,
// which checks them; they are checked again here (visible ASCII only).
//
// And it stays in the store only as long as it is wanted: a sign-in
// request it was set for (a page or frame going to the sign-in host) takes
// it out a few seconds later, and its lifetime (src/web_sso.rs: its own
// expiry, at most ten minutes) takes it out if none comes. So whatever
// the profile writes for crash recovery (Qt before 6.11 writes session
// cookies there) holds at most one such short-lived value. A request
// interceptor watches for that sign-in request; it adds nothing.
#include <atomic>

#include <QtCore/QByteArray>
#include <QtCore/QList>
#include <QtCore/QObject>
#include <QtCore/QPointer>
#include <QtCore/QString>
#include <QtCore/QTimer>
#include <QtCore/QUrl>
#include <QtNetwork/QNetworkCookie>
#include <QtWebEngineCore/QWebEngineCookieStore>
#include <QtWebEngineCore/QWebEngineUrlRequestInfo>
#include <QtWebEngineCore/QWebEngineUrlRequestInterceptor>
#include <QtWebEngineQuick/QQuickWebEngineProfile>

#define OST_WEBSSO_EXPORT extern "C" __attribute__((visibility("default")))

namespace {
// The profiles that get the cookie, and the cookie now (UI thread only:
// both entry points are called there, by src/webengine.cpp).
QList<QPointer<QQuickWebEngineProfile>> profiles;
QByteArray cookieName;
QByteArray cookieValue;
// How long after its sign-in request the cookie goes (that request is on
// its way by then; Microsoft's own session takes over from it).
constexpr int afterUseMs = 3000;
// Sign-in requests that used a cookie since the refresher last asked
// (ost_websso_plugin_take_used): it fetches the next one at once, so the
// next sign-in has one too (Codex). Read from the refresher's thread.
std::atomic<int> used {0};

// SharePoint's cookies now, each with its site (UI thread only).
struct SiteCookie
{
    QNetworkCookie cookie;
    QUrl site;
};
QList<SiteCookie> siteCookies;

// The credential's one destination, exactly.
bool signInHost(const QUrl &url)
{
    return url.scheme() == QLatin1String("https") && url.host() == QLatin1String("login.microsoftonline.com")
            && url.port(443) == 443 && url.userInfo().isEmpty();
}

// The credential's one origin.
const QUrl &signInOrigin()
{
    static const QUrl origin(QStringLiteral("https://login.microsoftonline.com"));
    return origin;
}

// Visible ASCII only (no space, no control character, no line break), and
// nothing that would end the cookie's name or value.
bool cookieSafe(const QByteArray &bytes)
{
    if (bytes.isEmpty())
        return false;
    for (const char c : bytes) {
        const auto u = static_cast<unsigned char>(c);
        if (u < 0x21 || u > 0x7e || c == ';' || c == ',')
            return false;
    }
    return true;
}

// The cookie as the store keeps it: host-only (no domain), Secure,
// HttpOnly, SameSite=None, no expiry (the session's).
QNetworkCookie credential(const QByteArray &name, const QByteArray &value)
{
    QNetworkCookie c(name, value);
    c.setPath(QStringLiteral("/"));
    c.setSecure(true);
    c.setHttpOnly(true);
    c.setSameSitePolicy(QNetworkCookie::SameSite::None);
    return c;
}

// `profile`'s store with the cookie now: set, or taken out when there is
// none (or it was another).
void apply(QQuickWebEngineProfile *profile, const QByteArray &previous)
{
    QWebEngineCookieStore *store = profile->cookieStore();
    if (!store)
        return;
    if (!previous.isEmpty() && previous != cookieName)
        store->deleteCookie(credential(previous, QByteArray()), signInOrigin());
    if (cookieName.isEmpty())
        return;
    if (cookieValue.isEmpty())
        store->deleteCookie(credential(cookieName, QByteArray()), signInOrigin());
    else
        store->setCookie(credential(cookieName, cookieValue), signInOrigin());
}

// Takes the cookie out of every profile when it fires: its lifetime, or a
// few seconds after its sign-in request.
QTimer &dropTimer()
{
    static QTimer *timer = [] {
        auto *t = new QTimer();
        t->setSingleShot(true);
        QObject::connect(t, &QTimer::timeout, [] {
            cookieValue.clear();
            profiles.removeAll(QPointer<QQuickWebEngineProfile>());
            for (const QPointer<QQuickWebEngineProfile> &p : std::as_const(profiles))
                apply(p.data(), cookieName);
        });
        return t;
    }();
    return *timer;
}

// Watches for the sign-in request the cookie was set for: a page or frame
// going to the sign-in host while it is set. Adds and changes nothing.
class SignInWatch final : public QWebEngineUrlRequestInterceptor
{
public:
    using QWebEngineUrlRequestInterceptor::QWebEngineUrlRequestInterceptor;

    void interceptRequest(QWebEngineUrlRequestInfo &info) override
    {
        const auto type = info.resourceType();
        if (cookieValue.isEmpty() || !signInHost(info.requestUrl())
            || (type != QWebEngineUrlRequestInfo::ResourceTypeMainFrame
                && type != QWebEngineUrlRequestInfo::ResourceTypeSubFrame))
            return;
        // (The UI thread in Qt 6.) Sooner than its lifetime only.
        QTimer &t = dropTimer();
        if (!t.isActive() || t.remainingTime() > afterUseMs) {
            t.start(afterUseMs);
            used.fetch_add(1);
        }
    }
};
} // namespace

// `profile` (a QQuickWebEngineProfile, as WebEngineProfilePrototype's
// instance() returns it) gets the cookie, now and whenever it changes.
// False if it isn't a web profile, or is Qt's default profile: only the
// profiles OST's WebSso names get it, never the one any other web view
// falls back to.
OST_WEBSSO_EXPORT bool ost_websso_plugin_attach(QObject *profile) noexcept
{
    auto *p = qobject_cast<QQuickWebEngineProfile *>(profile);
    if (!p || p == QQuickWebEngineProfile::defaultProfile())
        return false;
    profiles.removeAll(QPointer<QQuickWebEngineProfile>());
    if (!profiles.contains(QPointer<QQuickWebEngineProfile>(p))) {
        profiles.append(QPointer<QQuickWebEngineProfile>(p));
        // (The watch is the profile's child, and goes with it; OST sets
        // no other interceptor on it.)
        auto *watch = new SignInWatch(p);
        p->setUrlRequestInterceptor(watch);
        // (Its cookie policy was set as OST held it, before any page
        // loaded: ost_websso_hold, src/webengine.cpp.)
        for (const SiteCookie &c : std::as_const(siteCookies))
            p->cookieStore()->setCookie(c.cookie, c.site);
    }
    apply(p, QByteArray());
    return true;
}

// The cookie from now on, for `lifetimeMs` at most (and until its sign-in
// request); an empty or unsafe name or value, or no lifetime, takes it out
// of every profile.
OST_WEBSSO_EXPORT void ost_websso_plugin_set(const char *name, const char *value, int lifetimeMs) noexcept
{
    QByteArray n(name ? name : "");
    QByteArray v(value ? value : "");
    if (!cookieSafe(n) || !cookieSafe(v))
        v.clear();
    if (!cookieSafe(n))
        n = cookieName;
    if (lifetimeMs <= 0)
        v.clear();
    const QByteArray previous = cookieName;
    cookieName = n;
    cookieValue = v;
    if (v.isEmpty())
        dropTimer().stop();
    else
        dropTimer().start(lifetimeMs);
    profiles.removeAll(QPointer<QQuickWebEngineProfile>());
    for (const QPointer<QQuickWebEngineProfile> &p : std::as_const(profiles))
        apply(p.data(), previous);
}

// How many sign-in requests used a cookie since the last call (and the
// count back to 0): the refresher fetches a fresh one when there were any.
// Any thread.
OST_WEBSSO_EXPORT int ost_websso_plugin_take_used() noexcept
{
    return used.exchange(0);
}

// SharePoint's sign-in for a session that has no Microsoft web session
// (issue #402; src/sp_session.rs): the SPOIDCRL cookie that SharePoint's
// NativeClient/Authenticate gave for OST's own token, kept for
// https://`host` in every profile, those attached later too. As SharePoint
// sets it: host-only, Secure, SameSite=None, for the session. Only that
// cookie, and only for a <name>.sharepoint.com host. False when it isn't
// one, or no profile has it yet.
OST_WEBSSO_EXPORT bool ost_websso_plugin_set_site(const char *name, const char *value, const char *host,
                                                  const char *path, bool httpOnly) noexcept
{
    const QByteArray n(name ? name : "");
    const QByteArray v(value ? value : "");
    const QString h = QString::fromUtf8(host ? host : "").toLower();
    const QString at = QString::fromUtf8(path ? path : "");
    if (n != "SPOIDCRL" || !cookieSafe(v) || v.contains('"') || v.contains('\\') || !at.startsWith(u'/')
        || !h.endsWith(QLatin1String(".sharepoint.com")) || h.startsWith(u'.') || h.count(u'.') != 2)
        return false;
    QUrl site;
    site.setScheme(QStringLiteral("https"));
    site.setHost(h);
    if (!site.isValid() || site.host() != h)
        return false;
    QNetworkCookie cookie(n, v);
    cookie.setPath(at);
    cookie.setSecure(true);
    cookie.setHttpOnly(httpOnly);
    cookie.setSameSitePolicy(QNetworkCookie::SameSite::None);
    profiles.removeAll(QPointer<QQuickWebEngineProfile>());
    siteCookies.removeIf([&site, &at](const SiteCookie &c) { return c.site == site && c.cookie.path() == at; });
    siteCookies.append({cookie, site});
    for (const QPointer<QQuickWebEngineProfile> &p : std::as_const(profiles))
        p->cookieStore()->setCookie(cookie, site);
    return !profiles.isEmpty();
}

// SharePoint's cookies out of every profile, and none for a later one.
OST_WEBSSO_EXPORT void ost_websso_plugin_clear_sites() noexcept
{
    profiles.removeAll(QPointer<QQuickWebEngineProfile>());
    for (const SiteCookie &c : std::as_const(siteCookies))
        for (const QPointer<QQuickWebEngineProfile> &p : std::as_const(profiles))
            p->cookieStore()->deleteCookie(c.cookie, c.site);
    siteCookies.clear();
}
