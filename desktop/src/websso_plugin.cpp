// Single sign-on through Microsoft's identity broker (TASK-0773): the
// request interceptor that gives OST's web profile the device's sign-in.
//
// This file is not part of ost-desktop. It needs Qt WebEngine's C++ API
// (QWebEngineUrlRequestInterceptor, QQuickWebEngineProfile), and OST
// doesn't link Qt WebEngine: QML loads it the first time a web page is
// shown (TASK-0492). So build.rs builds this as a plugin of its own,
// libost-websso.so, which the packages install in their private library
// folder (lib/ost-desktop beside bin). src/webengine.cpp loads it by path
// only once the broker has answered with a cookie (src/web_sso.rs), by
// which time Qt WebEngine is loaded and the plugin's Qt libraries resolve
// to the ones already in the process. Without the broker it is never
// loaded.
//
// The interceptor adds Microsoft's PRT SSO header, as Edge and Siemens'
// linux-entra-sso do, to the main- and sub-frame requests that go to
// https://login.microsoftonline.com and to nothing else: the header is a
// credential. The header's name and value come from src/web_sso.rs, which
// checks them; they are checked again here (visible ASCII only), so no
// value can add a line to the request.
#include <QtCore/QByteArray>
#include <QtCore/QMutex>
#include <QtCore/QMutexLocker>
#include <QtCore/QObject>
#include <QtCore/QString>
#include <QtCore/QUrl>
#include <QtNetwork/QNetworkCookie>
#include <QtWebEngineCore/QWebEngineCookieStore>
#include <QtWebEngineCore/QWebEngineUrlRequestInfo>
#include <QtWebEngineCore/QWebEngineUrlRequestInterceptor>
#include <QtWebEngineQuick/QQuickWebEngineProfile>

#define OST_WEBSSO_EXPORT extern "C" __attribute__((visibility("default")))

namespace {
// The header, set from the UI thread (src/webengine.cpp) and read by the
// interceptor (also on the UI thread in Qt 6; locked all the same).
QMutex headerLock;
QByteArray headerName;
QByteArray headerValue;

// Visible ASCII only (no space, no control character, no line break).
bool headerSafe(const QByteArray &bytes)
{
    if (bytes.isEmpty())
        return false;
    for (const char c : bytes) {
        const auto u = static_cast<unsigned char>(c);
        if (u < 0x21 || u > 0x7e)
            return false;
    }
    return true;
}

class SsoInterceptor final : public QWebEngineUrlRequestInterceptor
{
public:
    using QWebEngineUrlRequestInterceptor::QWebEngineUrlRequestInterceptor;

    void interceptRequest(QWebEngineUrlRequestInfo &info) override
    {
        const auto type = info.resourceType();
        if (type != QWebEngineUrlRequestInfo::ResourceTypeMainFrame
            && type != QWebEngineUrlRequestInfo::ResourceTypeSubFrame)
            return;
        const QUrl url = info.requestUrl();
        if (url.scheme() != QLatin1String("https") || url.host() != QLatin1String("login.microsoftonline.com")
            || url.port(443) != 443 || !url.userInfo().isEmpty())
            return;
        const QMutexLocker locker(&headerLock);
        if (headerName.isEmpty() || headerValue.isEmpty())
            return;
        info.setHttpHeader(headerName, headerValue);
    }
};
} // namespace

// Give `profile` (a QQuickWebEngineProfile, as WebEngineProfilePrototype's
// instance() returns it) the interceptor, once (OST sets no other one).
// False if it isn't a web profile. The interceptor is the profile's child,
// so it goes with the profile.
OST_WEBSSO_EXPORT bool ost_websso_plugin_attach(QObject *profile) noexcept
{
    auto *p = qobject_cast<QQuickWebEngineProfile *>(profile);
    if (!p)
        return false;
    const QString name = QStringLiteral("ost-websso");
    if (p->findChild<QWebEngineUrlRequestInterceptor *>(name, Qt::FindDirectChildrenOnly))
        return true;
    auto *interceptor = new SsoInterceptor(p);
    interceptor->setObjectName(name);
    p->setUrlRequestInterceptor(interceptor);
    return true;
}

// The header to add from now on; an empty or unsafe name or value clears
// it (the interceptor then adds nothing).
OST_WEBSSO_EXPORT void ost_websso_plugin_set(const char *name, const char *value) noexcept
{
    QByteArray n(name ? name : "");
    QByteArray v(value ? value : "");
    if (!headerSafe(n) || !headerSafe(v)) {
        n.clear();
        v.clear();
    }
    const QMutexLocker locker(&headerLock);
    headerName = n;
    headerValue = v;
}

// SharePoint's sign-in for a session signed in in the user's own browser
// (issue #402; src/sp_session.rs): the SPOIDCRL cookie SharePoint's
// NativeClient/Authenticate gave for OST's own token, put into `profile`'s
// cookie store for https://`host` (host-only, Secure, SameSite=None as
// SharePoint's own), so its pages load signed in with no page script. Only
// a *.sharepoint.com host, and a name and value of cookie characters. A
// session cookie: never written to the profile's disk (OST fetches it
// again in each run).
OST_WEBSSO_EXPORT bool ost_websso_plugin_set_cookie(QObject *profile, const char *name, const char *value,
                                                    const char *host, const char *path, bool httpOnly) noexcept
{
    auto *p = qobject_cast<QQuickWebEngineProfile *>(profile);
    if (!p || !name || !value || !host || !path)
        return false;
    const QByteArray n(name);
    const QByteArray v(value);
    const QString h = QString::fromUtf8(host).toLower();
    const QString at = QString::fromUtf8(path);
    const auto cookieSafe = [](const QByteArray &bytes) {
        return headerSafe(bytes) && !bytes.contains(';') && !bytes.contains(',') && !bytes.contains('"');
    };
    if (!cookieSafe(n) || !cookieSafe(v) || !h.endsWith(QLatin1String(".sharepoint.com")) || !at.startsWith(u'/'))
        return false;
    QNetworkCookie cookie(n, v);
    cookie.setPath(at);
    cookie.setSecure(true);
    cookie.setHttpOnly(httpOnly);
    cookie.setSameSitePolicy(QNetworkCookie::SameSite::None);
    QUrl origin;
    origin.setScheme(QStringLiteral("https"));
    origin.setHost(h);
    p->cookieStore()->setCookie(cookie, origin);
    return true;
}
