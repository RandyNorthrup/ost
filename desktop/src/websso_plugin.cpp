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
// only once the broker has answered with a cookie (src/web_sso.rs), by
// which time Qt WebEngine is loaded and the plugin's Qt libraries resolve
// to the ones already in the process. Without the broker it is never
// loaded.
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
#include <QtCore/QByteArray>
#include <QtCore/QList>
#include <QtCore/QObject>
#include <QtCore/QPointer>
#include <QtCore/QString>
#include <QtCore/QUrl>
#include <QtNetwork/QNetworkCookie>
#include <QtWebEngineCore/QWebEngineCookieStore>
#include <QtWebEngineQuick/QQuickWebEngineProfile>

#define OST_WEBSSO_EXPORT extern "C" __attribute__((visibility("default")))

namespace {
// The profiles that get the cookie, and the cookie now (UI thread only:
// both entry points are called there, by src/webengine.cpp).
QList<QPointer<QQuickWebEngineProfile>> profiles;
QByteArray cookieName;
QByteArray cookieValue;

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
    if (!profiles.contains(QPointer<QQuickWebEngineProfile>(p)))
        profiles.append(QPointer<QQuickWebEngineProfile>(p));
    apply(p, QByteArray());
    return true;
}

// The cookie from now on; an empty or unsafe name or value takes it out of
// every profile.
OST_WEBSSO_EXPORT void ost_websso_plugin_set(const char *name, const char *value) noexcept
{
    QByteArray n(name ? name : "");
    QByteArray v(value ? value : "");
    if (!cookieSafe(n) || !cookieSafe(v))
        v.clear();
    if (!cookieSafe(n))
        n = cookieName;
    const QByteArray previous = cookieName;
    cookieName = n;
    cookieValue = v;
    profiles.removeAll(QPointer<QQuickWebEngineProfile>());
    for (const QPointer<QQuickWebEngineProfile> &p : std::as_const(profiles))
        apply(p.data(), previous);
}
