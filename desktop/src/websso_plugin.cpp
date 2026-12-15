// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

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
//
// Qt WebEngine follows a redirect with the headers its request had, the
// interceptor's among them, and asks the interceptor again for each hop.
// So every request is checked: one that isn't exactly
// https://login.microsoftonline.com (scheme, host, port 443, no user
// info; no suffix or lookalike) loses the credential, under every name it
// was ever added with (Codex P1). --websso-redirect-test proves it against
// an off-origin redirect, an http:// downgrade and lookalike hosts.
#include <QtCore/QByteArray>
#include <QtCore/QHash>
#include <QtCore/QList>
#include <QtCore/QMutex>
#include <QtCore/QMutexLocker>
#include <QtCore/QObject>
#include <QtCore/QString>
#include <QtCore/QUrl>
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
// Every name the header was added under (lower case): a hop off the
// sign-in host loses any of them, even after the header changed.
QList<QByteArray> namesUsed;

// The credential's one destination.
bool signInHost(const QUrl &url)
{
    return url.scheme() == QLatin1String("https") && url.host() == QLatin1String("login.microsoftonline.com")
            && url.port(443) == 443 && url.userInfo().isEmpty();
}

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
        const QMutexLocker locker(&headerLock);
        if (!signInHost(info.requestUrl())) {
            // A redirect hop off the sign-in host carries the headers its
            // request had: the credential goes (an empty value, which is
            // what Qt's interceptor can set; a request that never had it
            // is left alone).
            const auto headers = info.httpHeaders();
            for (auto it = headers.cbegin(); it != headers.cend(); ++it)
                if (namesUsed.contains(it.key().toLower()))
                    info.setHttpHeader(it.key(), QByteArray());
            return;
        }
        const auto type = info.resourceType();
        if (type != QWebEngineUrlRequestInfo::ResourceTypeMainFrame
            && type != QWebEngineUrlRequestInfo::ResourceTypeSubFrame)
            return;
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
    if (!n.isEmpty() && !namesUsed.contains(n.toLower()))
        namesUsed.append(n.toLower());
}
