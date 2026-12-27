// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A backstop for markup in Qt's rich text and for QML's own network use
// (TASK-0583), under OST's HTML sanitizer (src/html_safe.rs) and the rule
// that QML shows remote content only from the engine's checked fetch
// (desktop/tests/qml_remote_image.mjs).
//
// Qt's Text and TextEdit load a document's <img>, its CSS background-image
// and a table's background through QQuickPixmap, the same path as an
// Image, so whatever slips past the sanitizer would be fetched at once.
// Two guards make that class of slip harmless:
//
// - The QML engine's network access manager (QQmlNetworkAccessManagerFactory,
//   used by images, rich text and XMLHttpRequest) reads local resources
//   only (file:, qrc:, data:) and refuses every other request: QML opens no
//   connection of its own, to any host.
// - Rich text's file: pictures are read only from OST's own folders (its
//   cache and runtime folder, given at start). QTextDocument reads file:
//   resources itself, past the network manager: each QTextDocument that a
//   Text or TextEdit makes is given a parent of ours whose loadResource
//   (QTextDocument asks its parent first, and reads no file itself when the
//   parent is a QTextDocument) answers an empty picture for any other file
//   and hands everything else to the item, as before.
// - Rich text's http(s) pictures are answered the same way,
//   by that parent, before the item sees them (TASK-0651): the item would
//   start a download that the network guard then fails, and Qt's Text
//   (6.10 to at least dev, QQuickText::resourceRequestFinished) reads a
//   freed download when the first of two or more of a document's
//   downloads fails before the others finish: a crash. So a refused
//   picture never becomes a download at all. (The network guard still
//   refuses it should anything else ask.) An item with an
//   `ostPicture(url)` (every rich editor: emoji, stickers) gets the engine's
//   cached copy instead, once it has landed.
//
// And HTML pasted or dropped into an editable rich TextEdit (the compose
// box, a meeting's details, a status note) goes in only as OST's HTML
// sanitizer leaves it (Q25 round 5 #9): Qt would otherwise insert the
// clipboard's HTML as it is, pictures and all.
#include <QtCore/QCoreApplication>
#include <QtCore/QDir>
#include <QtCore/QFile>
#include <QtCore/QFileInfo>
#include <QtCore/QLoggingCategory>
#include <QtCore/QMetaObject>
#include <QtCore/QMimeData>
#include <QtCore/QMutex>
#include <QtCore/QPointer>
#include <QtCore/QSet>
#include <QtCore/QStringList>
#include <QtCore/QUrl>
#include <QtGui/QAbstractTextDocumentLayout>
#include <QtGui/QClipboard>
#include <QtGui/QDropEvent>
#include <QtGui/QGuiApplication>
#include <QtGui/QImage>
#include <QtGui/QKeyEvent>
#include <QtGui/QMouseEvent>
#include <QtGui/QTextBlock>
#include <QtGui/QTextDocument>
#include <QtNetwork/QNetworkAccessManager>
#include <QtNetwork/QNetworkReply>
#include <QtNetwork/QNetworkRequest>
#include <QtQml/QQmlEngine>
#include <QtQml/QQmlNetworkAccessManagerFactory>

#include <atomic>
#include <cstddef>
#include <cstdint>

// OST's HTML sanitizer for pasted HTML (desktop/src/main.rs): the result
// in UTF-8 written to `out`, its length returned (larger than `cap`: call
// again with that much room).
extern "C" std::size_t ost_sanitize_pasted_html(const char *html, char *out, std::size_t cap) noexcept;

Q_LOGGING_CATEGORY(lcOstNet, "ost.net", QtInfoMsg)

namespace {

std::atomic<std::uint64_t> netRefused {0};
// Rich text's http(s) pictures refused before any download (TASK-0651).
std::atomic<std::uint64_t> picturesRefused {0};
std::atomic<std::uint64_t> filesRefused {0};

// Logs a refusal once per host (or folder), not per picture.
void noteOnce(const char *what, const QString &where)
{
    static QMutex lock;
    static QSet<QString> seen;
    QMutexLocker l(&lock);
    if (seen.size() > 256 || seen.contains(where))
        return;
    seen.insert(where);
    qCInfo(lcOstNet, "refused %s: %s", what, qPrintable(where));
}

// Whether the network manager reads `url` without the network. Every other
// scheme is refused, not only http and https: Qt has more that connect
// (preconnect-https, unix+http).
bool localResource(const QUrl &url)
{
    const QString scheme = url.scheme().toLower();
    return scheme == QLatin1String("file") || scheme == QLatin1String("qrc") || scheme == QLatin1String("data");
}

// Whether `url` names something on the network: http, https, and Qt's
// variants of them.
bool networkAddress(const QUrl &url)
{
    return url.scheme().contains(QLatin1String("http"), Qt::CaseInsensitive);
}

// The answer to a refused request: nothing is sent, and the reply fails
// at once with ContentAccessDenied (an Image logs why its picture is
// missing). Finished from the start, its signals queued, as Qt's own
// failed replies are.
class RefusedReply : public QNetworkReply
{
public:
    RefusedReply(QObject *parent, QNetworkAccessManager::Operation op, const QNetworkRequest &request)
        : QNetworkReply(parent)
    {
        setRequest(request);
        setUrl(request.url());
        setOperation(op);
        QIODevice::open(QIODevice::ReadOnly | QIODevice::Unbuffered);
        setError(ContentAccessDenied, QStringLiteral("QML opens no connection of its own"));
        setFinished(true);
        QMetaObject::invokeMethod(
                this,
                [this] {
                    emit errorOccurred(ContentAccessDenied);
                    emit finished();
                },
                Qt::QueuedConnection);
    }
    void abort() override { }

protected:
    qint64 readData(char *, qint64) override { return -1; }
};

class GuardedNetworkAccessManager : public QNetworkAccessManager
{
public:
    using QNetworkAccessManager::QNetworkAccessManager;

protected:
    QNetworkReply *createRequest(Operation op, const QNetworkRequest &request, QIODevice *outgoingData) override
    {
        if (localResource(request.url()))
            return QNetworkAccessManager::createRequest(op, request, outgoingData);
        netRefused.fetch_add(1, std::memory_order_relaxed);
        noteOnce("a request from QML to",
                 request.url().host().isEmpty() ? request.url().scheme() : request.url().host());
        return new RefusedReply(this, op, request);
    }
};

class GuardedNetworkAccessManagerFactory : public QQmlNetworkAccessManagerFactory
{
public:
    // Called on the engine's threads (the image reader's too); keeps no state.
    QNetworkAccessManager *create(QObject *parent) override { return new GuardedNetworkAccessManager(parent); }
};

// OST's own folders, canonical, each ending in '/'.
QStringList &allowedRoots()
{
    static QStringList roots;
    return roots;
}

bool allowedFile(const QUrl &url)
{
    const QString path = url.toLocalFile();
    if (path.isEmpty() || !QFileInfo(path).isAbsolute())
        return false;
    // (Symbolic links and "..": the file's real place counts.)
    const QString real = QFileInfo(path).canonicalFilePath();
    if (real.isEmpty())
        return false;
    for (const QString &root : allowedRoots())
        if (real.startsWith(root))
            return true;
    return false;
}

// What a document gets for a refused resource: something that isn't null,
// so nothing loads it after us (and the document keeps it, so it isn't
// asked again): a transparent dot, or an empty style sheet.
QVariant refusedResource(int type)
{
    if (type == QTextDocument::ImageResource) {
        QImage dot(1, 1, QImage::Format_ARGB32_Premultiplied);
        dot.fill(Qt::transparent);
        return dot;
    }
    return QStringLiteral("/* */");
}

// The parent we give a Text's or TextEdit's document: see the top.
class RichTextResources : public QTextDocument
{
public:
    explicit RichTextResources(QObject *item)
        : m_item(item)
    { }

    ~RichTextResources() override { waiting().remove(this); }

    // Documents with pictures the engine hasn't handed over yet.
    static QSet<RichTextResources *> &waiting()
    {
        static QSet<RichTextResources *> all;
        return all;
    }

    // Calls a method of the item's that is known by its name only. False
    // when it isn't there (a Qt without that slot, say): logged once.
    template<typename... Args>
    bool call(const char *method, Args &&...args)
    {
        if (QMetaObject::invokeMethod(m_item.data(), method, Qt::DirectConnection, std::forward<Args>(args)...))
            return true;
        static QSet<QByteArray> said;
        if (const QByteArray name(method); !said.contains(name)) {
            said.insert(name);
            qCWarning(lcOstNet, "%s has no %s to call", m_item->metaObject()->className(), method);
        }
        return false;
    }

    // Asks for the missing pictures again and shows those that are here
    // (on the GUI thread: when one was missed, and when one has landed).
    void takePictures()
    {
        auto *doc = findChild<QTextDocument *>(QString(), Qt::FindDirectChildrenOnly);
        if (!m_item || !doc)
            return;
        bool took = false;
        for (const QUrl &name : QList<QUrl>(m_missing.cbegin(), m_missing.cend())) {
            QVariant answer;
            if (!call("ostPicture", Q_RETURN_ARG(QVariant, answer), Q_ARG(QVariant, name.toString(QUrl::FullyEncoded))))
                break;
            const QUrl url(answer.toString());
            if (!url.isLocalFile() || !allowedFile(url))
                continue;
            m_missing.remove(name);
            const QImage picture(url.toLocalFile());
            if (picture.isNull())
                continue;
            doc->addResource(QTextDocument::ImageResource, name, picture);
            took = true;
        }
        if (m_missing.isEmpty())
            waiting().remove(this);
        // Qt's own redraw for a picture that came later, a private slot of
        // Text and TextEdit. Without it the document is laid out again and
        // drawn anew: TextEdit draws the blocks its layout names, Text has
        // forceLayout for it.
        if (took && !call("resourceRequestFinished")) {
            doc->markContentsDirty(0, doc->characterCount());
            for (QTextBlock b = doc->begin(); b.isValid(); b = b.next())
                emit doc->documentLayout()->updateBlock(b);
            if (m_item->metaObject()->indexOfMethod("forceLayout()") >= 0)
                call("forceLayout");
        }
    }

protected:
    QVariant loadResource(int type, const QUrl &name) override
    {
        // (`name` is already resolved against the document's base URL.)
        if (name.isLocalFile() || name.scheme().isEmpty()) {
            if (!allowedFile(name)) {
                filesRefused.fetch_add(1, std::memory_order_relaxed);
                noteOnce("a rich-text file outside OST's folders in", QFileInfo(name.toLocalFile()).path());
                return refusedResource(type);
            }
            QFile f(name.toLocalFile());
            if (f.open(QIODevice::ReadOnly))
                return f.readAll();
            return QVariant();
        }
        // A picture (or style sheet) on the network: answered here, never
        // handed to the item as a download (see the top).
        if (networkAddress(name)) {
            // The message box's emoji and stickers: nothing for now, then
            // the engine's cached copy. (Noted and asked for later, on the
            // GUI thread: this may be the one that draws.)
            if (type == QTextDocument::ImageResource && m_item
                && m_item->metaObject()->indexOfMethod("ostPicture(QVariant)") >= 0) {
                QMetaObject::invokeMethod(
                        this,
                        [this, name] {
                            m_missing.insert(name);
                            waiting().insert(this);
                            takePictures();
                        },
                        Qt::QueuedConnection);
                return refusedResource(type);
            }
            picturesRefused.fetch_add(1, std::memory_order_relaxed);
            noteOnce("a rich-text picture from", name.host().isEmpty() ? name.scheme() : name.host());
            return refusedResource(type);
        }
        QVariant r;
        if (m_item)
            QMetaObject::invokeMethod(m_item.data(), "loadResource", Qt::DirectConnection, Q_RETURN_ARG(QVariant, r),
                                      Q_ARG(int, type), Q_ARG(QUrl, name));
        return r;
    }

private:
    QPointer<QObject> m_item;
    QSet<QUrl> m_missing;
};

// `html` as OST's sanitizer leaves it.
QString sanitizedHtml(const QString &html)
{
    const QByteArray in = html.toUtf8();
    QByteArray out(in.size() + 256, Qt::Uninitialized);
    std::size_t n = ost_sanitize_pasted_html(in.constData(), out.data(), std::size_t(out.size()));
    if (n > std::size_t(out.size())) {
        out.resize(qsizetype(n));
        n = ost_sanitize_pasted_html(in.constData(), out.data(), std::size_t(out.size()));
        if (n > std::size_t(out.size()))
            return QString();
    }
    out.truncate(qsizetype(n));
    return QString::fromUtf8(out);
}

// Whether `o` is a TextEdit that takes rich text from a paste or a drop:
// editable, and not plain text only.
bool editableRichText(QObject *o)
{
    return o->inherits("QQuickTextEdit") && !o->property("readOnly").toBool()
            && o->property("textFormat").toInt() != int(Qt::PlainText);
}

// Puts `mime`'s HTML into the TextEdit `edit` at `position` (-1: the
// cursor, replacing the selection), sanitized; false when there is no HTML
// (Qt's own handling stays).
bool insertSanitized(QObject *edit, const QMimeData *mime, int position)
{
    if (!mime || !mime->hasHtml())
        return false;
    const QString html = sanitizedHtml(mime->html());
    if (position < 0) {
        const int from = edit->property("selectionStart").toInt();
        const int to = edit->property("selectionEnd").toInt();
        if (to > from)
            QMetaObject::invokeMethod(edit, "remove", Qt::DirectConnection, Q_ARG(int, from), Q_ARG(int, to));
        position = edit->property("cursorPosition").toInt();
    }
    if (!html.isEmpty())
        QMetaObject::invokeMethod(edit, "insert", Qt::DirectConnection, Q_ARG(int, position), Q_ARG(QString, html));
    return true;
}

// The character position under a point in the TextEdit.
int positionAt(QObject *edit, const QPointF &p)
{
    int pos = -1;
    QMetaObject::invokeMethod(edit, "positionAt", Qt::DirectConnection, Q_RETURN_ARG(int, pos), Q_ARG(qreal, p.x()),
                              Q_ARG(qreal, p.y()));
    return pos;
}

// A paste (the keys), a middle-click paste or a drop with HTML into an
// editable rich TextEdit: sanitized, then inserted as Qt would have. A
// keyboard paste first asks the item's `ostBeforePaste()`, if it has one
// (the compose box takes a picture itself, and links what's pasted).
bool pastedIntoRichText(QObject *watched, QEvent *event)
{
    switch (event->type()) {
    case QEvent::KeyPress: {
        auto *key = static_cast<QKeyEvent *>(event);
        if (!key->matches(QKeySequence::Paste) || !editableRichText(watched))
            return false;
        QClipboard *clipboard = QGuiApplication::clipboard();
        // (What OST itself copied, mentions and emoji included, pastes as
        // Qt pastes it.)
        const QMimeData *mime = clipboard->mimeData(QClipboard::Clipboard);
        if (!mime || !mime->hasHtml() || clipboard->ownsClipboard())
            return false;
        if (watched->metaObject()->indexOfMethod("ostBeforePaste()") >= 0) {
            QVariant took;
            QMetaObject::invokeMethod(watched, "ostBeforePaste", Qt::DirectConnection, Q_RETURN_ARG(QVariant, took));
            if (took.toBool())
                return true;
        }
        return insertSanitized(watched, mime, -1);
    }
    case QEvent::MouseButtonRelease: {
        auto *mouse = static_cast<QMouseEvent *>(event);
        if (mouse->button() != Qt::MiddleButton)
            return false;
        QClipboard *clipboard = QGuiApplication::clipboard();
        if (!clipboard->supportsSelection() || clipboard->ownsSelection() || !editableRichText(watched))
            return false;
        const int at = positionAt(watched, mouse->position());
        return at >= 0 && insertSanitized(watched, clipboard->mimeData(QClipboard::Selection), at);
    }
    case QEvent::Drop: {
        auto *drop = static_cast<QDropEvent *>(event);
        // (A drag within OST has a source; it drops as Qt drops it.)
        if (drop->source() || !editableRichText(watched))
            return false;
        const int at = positionAt(watched, drop->position());
        if (at < 0 || !insertSanitized(watched, drop->mimeData(), at))
            return false;
        drop->acceptProposedAction();
        return true;
    }
    default:
        return false;
    }
}

// Sees each QTextDocument a Text or TextEdit makes, before any text is set
// in it (Qt adds the document's image handler as its child right after
// making it), and puts our resource loader above it; and pastes into rich
// TextEdits (`pastedIntoRichText`).
class RichTextGuard : public QObject
{
public:
    bool eventFilter(QObject *watched, QEvent *event) override
    {
        const QEvent::Type type = event->type();
        if (type == QEvent::KeyPress || type == QEvent::MouseButtonRelease || type == QEvent::Drop)
            return pastedIntoRichText(watched, event);
        if (type != QEvent::ChildAdded)
            return false;
        auto *doc = qobject_cast<QTextDocument *>(watched);
        if (!doc)
            return false;
        QObject *item = doc->parent();
        if (!item || !(item->inherits("QQuickText") || item->inherits("QQuickTextEdit")))
            return false;
        // Made without a parent, then put in between: neither step looks
        // like a Text's document to this filter.
        auto *resources = new RichTextResources(item);
        doc->setParent(resources);
        resources->setParent(item);
        return false;
    }
};

} // namespace

// Whether the QML engine reads `url` at all: a local resource.
extern "C" bool ost_net_local(const char *url) noexcept
{
    return localResource(QUrl(QString::fromUtf8(url)));
}

// A picture has landed in the engine's cache: the message boxes that wait
// for one ask again (on the GUI thread).
extern "C" void ost_rich_pictures_landed() noexcept
{
    // (A copy: each may leave the list, or go with its box, as another's
    // picture shows.)
    const auto all = RichTextResources::waiting();
    for (RichTextResources *r : all)
        if (RichTextResources::waiting().contains(r))
            r->takePictures();
}

// Installs both guards: the engine's network access (before it loads any
// QML) and, on the application, rich text's file guard with OST's own
// folders (`roots`: newline-separated paths, NUL-terminated).
extern "C" void ost_install_net_guard(void *engine, const char *roots) noexcept
{
    QStringList &allowed = allowedRoots();
    for (const QString &r : QString::fromUtf8(roots).split(QLatin1Char('\n'), Qt::SkipEmptyParts)) {
        const QString canonical = QDir(r).canonicalPath();
        QString root = canonical.isEmpty() ? QDir::cleanPath(QDir(r).absolutePath()) : canonical;
        if (!root.endsWith(QLatin1Char('/')))
            root += QLatin1Char('/');
        if (root != QLatin1String("/"))
            allowed << root;
    }
    static GuardedNetworkAccessManagerFactory factory;
    if (engine)
        static_cast<QQmlEngine *>(engine)->setNetworkAccessManagerFactory(&factory);
    static RichTextGuard guard;
    if (QCoreApplication *app = QCoreApplication::instance())
        app->installEventFilter(&guard);
}

// How many requests (the network manager's), rich-text http(s) pictures
// (refused before any download) and rich-text files the guards refused so
// far.
extern "C" void ost_net_guard_counts(std::uint64_t *requests, std::uint64_t *pictures, std::uint64_t *files) noexcept
{
    if (requests)
        *requests = netRefused.load(std::memory_order_relaxed);
    if (pictures)
        *pictures = picturesRefused.load(std::memory_order_relaxed);
    if (files)
        *files = filesRefused.load(std::memory_order_relaxed);
}
