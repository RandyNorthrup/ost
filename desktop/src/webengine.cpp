// QtWebEngine must be set up before the QGuiApplication exists (it
// shares an OpenGL context with Qt Quick); cxx-qt-lib has no binding for
// it, so this one call is plain C++.
#include <QtWebEngineQuick/qtwebenginequickglobal.h>
#include <QtCore/QCoreApplication>
#include <QtCore/QPointer>
#include <QtCore/QTimer>
#include <QtGui/QKeyEvent>
#include <QtGui/QMouseEvent>
#include <QtQuick/QQuickItem>
#include <QtQuick/QQuickWindow>

extern "C" void ost_webengine_initialize()
{
    QtWebEngineQuick::initialize();
}

#include <QtCore/QList>
#include <QtCore/QSet>
#include <QtGui/QGuiApplication>
#include <QtQml/QQmlApplicationEngine>
#include <QtWebEngineQuick/QQuickWebEngineProfile>

// Quitting in order (TASK-0510). A WebEngineView's runJavaScript (and
// printToPdf) callback calls qmlEngine(view)->toScriptValue(result). Qt
// WebEngine runs the replies still queued in Chromium when the
// application is destroyed (WebEngineContext::destroy flushes the UI
// message loop from ~QCoreApplication), so a view still alive after the
// QML engine has gone gets its reply with no engine: a null QJSEngine in
// QJSEngine::create (segfault at 0x10 in libQt6Qml, seen on 1 in 3 to 1 in
// 20 harness quits). OST's views poll pages with runJavaScript (the video
// filter host every 250 ms, Loop, Copilot, web apps), so a reply is often
// on its way when OST quits. The quit therefore:
//  1. (before the engine goes) deletes what deleteLater() left pending
//     when the event loop ended, while QML can still handle it, and notes
//     every web view and web profile there is;
//  2. (after the engine went) deletes the views that outlived it (no
//     callback runs as a view goes: its replies go with its page), then
//     the web profiles, and what that left to delete later;
// so when the application goes, no view is left for a reply to reach.
namespace {
QList<QPointer<QObject>> quitViews;
QList<QPointer<QObject>> quitProfiles;

void noteWeb(QObject *o, QSet<QObject *> &seen)
{
    if (!o || seen.contains(o))
        return;
    seen.insert(o);
    if (o->inherits("QQuickWebEngineView"))
        quitViews.append(o);
    else if (o->inherits("QQuickWebEngineProfile") && o != QQuickWebEngineProfile::defaultProfile())
        quitProfiles.append(o);
    for (QObject *c : o->children())
        noteWeb(c, seen);
    // Items shown in another item (a Loader's, a window's) are its child
    // items, not always its QObject children.
    if (auto *item = qobject_cast<QQuickItem *>(o))
        for (QQuickItem *c : item->childItems())
            noteWeb(c, seen);
}
} // namespace

// Step 1, after the event loop has ended and before the QML engine is
// destroyed. Returns how many web views there are.
extern "C" int ost_quit_web_begin(void *engine)
{
    QCoreApplication::sendPostedEvents(nullptr, QEvent::DeferredDelete);
    quitViews.clear();
    quitProfiles.clear();
    QSet<QObject *> seen;
    auto *e = static_cast<QQmlApplicationEngine *>(engine);
    noteWeb(e, seen);
    for (QObject *o : e->rootObjects())
        noteWeb(o, seen);
    for (QWindow *w : QGuiApplication::allWindows()) {
        noteWeb(w, seen);
        if (auto *qw = qobject_cast<QQuickWindow *>(w))
            noteWeb(qw->contentItem(), seen);
    }
    // Nothing more loads (no new script, no new reply).
    for (const QPointer<QObject> &v : std::as_const(quitViews))
        if (v)
            QMetaObject::invokeMethod(v.data(), "stop");
    return int(quitViews.size());
}

// Step 2, after the QML engine is destroyed and before the application
// is. `left` gets how many views had outlived the engine, `profiles` how
// many web profiles were still there.
extern "C" void ost_quit_web_finish(int *left, int *profiles)
{
    int views = 0;
    for (const QPointer<QObject> &v : std::as_const(quitViews))
        if (v) {
            ++views;
            delete v.data();
        }
    int kept = 0;
    for (const QPointer<QObject> &p : std::as_const(quitProfiles))
        if (p) {
            ++kept;
            delete p.data();
        }
    quitViews.clear();
    quitProfiles.clear();
    // Pages and adapters those deletions handed to deleteLater().
    QCoreApplication::sendPostedEvents(nullptr, QEvent::DeferredDelete);
    if (left)
        *left = views;
    if (profiles)
        *profiles = kept;
}

// Type text into the window of `item` (a KeyTyper) as real key presses:
// what has focus there (a web view) gets them as typing.
extern "C" void ost_type_keys(void *item, const char *utf8)
{
    auto *it = static_cast<QQuickItem *>(item);
    QQuickWindow *window = it ? it->window() : nullptr;
    if (!window)
        return;
    for (const QChar c : QString::fromUtf8(utf8)) {
        int key = c.toUpper().unicode();
        QString text(c);
        Qt::KeyboardModifiers mods = Qt::NoModifier;
        if (c == u'\u0001') {
            // Ctrl+End: to the end of the document.
            key = Qt::Key_End;
            mods = Qt::ControlModifier;
            text.clear();
        } else if (c == u'\u0002') {
            // Shift+Home: select to the start of the line.
            key = Qt::Key_Home;
            mods = Qt::ShiftModifier;
            text.clear();
        } else if (c == u'\u0003') {
            // Shift+F10: the context menu.
            key = Qt::Key_F10;
            mods = Qt::ShiftModifier;
            text.clear();
        } else if (c == u'\u0016') {
            // Ctrl+V: paste.
            key = Qt::Key_V;
            mods = Qt::ControlModifier;
            text.clear();
        } else if (c == u'\u001a') {
            // Ctrl+Z: undo.
            key = Qt::Key_Z;
            mods = Qt::ControlModifier;
            text.clear();
        } else if (c == u'\u001b') {
            key = Qt::Key_Escape;
            text = QStringLiteral("\x1b");
        } else if (c == u'\b') {
            key = Qt::Key_Backspace;
            text = QStringLiteral("\b");
        } else if (c == u'\n') {
            key = Qt::Key_Return;
            text = QStringLiteral("\r");
        } else if (c == u'/') {
            key = Qt::Key_Slash;
        } else if (c == u' ') {
            key = Qt::Key_Space;
        }
        QKeyEvent press(QEvent::KeyPress, key, mods, text);
        QCoreApplication::sendEvent(window, &press);
        QKeyEvent release(QEvent::KeyRelease, key, mods, text);
        QCoreApplication::sendEvent(window, &release);
    }
}

// Drag the mouse with the left button held across `item`'s window, from
// (x1, y1) to (x2, y2) in the item's coordinates, as a mouse would (a
// press, moves, a release): a text selection in a web view. Only this
// window gets the events.
extern "C" void ost_mouse_drag(void *item, double x1, double y1, double x2, double y2)
{
    auto *it = static_cast<QQuickItem *>(item);
    QQuickWindow *window = it ? it->window() : nullptr;
    if (!window)
        return;
    // Spread over time as a hand does (press, eight moves, release, 30 ms
    // apart): sent all at once, the page can see the press and release in
    // one frame and miss the drag.
    QPointer<QQuickItem> guard(it);
    auto send = [guard](QEvent::Type type, QPointF local, Qt::MouseButton button, Qt::MouseButtons buttons) {
        QQuickWindow *w = guard ? guard->window() : nullptr;
        if (!w)
            return;
        const QPointF scene = guard->mapToScene(local);
        QMouseEvent e(type, scene, scene, w->mapToGlobal(scene), button, buttons, Qt::NoModifier);
        QCoreApplication::sendEvent(w, &e);
    };
    send(QEvent::MouseMove, QPointF(x1, y1), Qt::NoButton, Qt::NoButton);
    QTimer::singleShot(30, window, [=] { send(QEvent::MouseButtonPress, QPointF(x1, y1), Qt::LeftButton, Qt::LeftButton); });
    for (int i = 1; i <= 8; ++i)
        QTimer::singleShot(30 + 30 * i, window, [=] { send(QEvent::MouseMove, QPointF(x1 + (x2 - x1) * i / 8, y1 + (y2 - y1) * i / 8), Qt::NoButton, Qt::LeftButton); });
    QTimer::singleShot(30 + 30 * 9 + 60, window, [=] { send(QEvent::MouseButtonRelease, QPointF(x2, y2), Qt::LeftButton, Qt::NoButton); });
}

// Move the mouse to (x, y) in `item`'s coordinates (`press`: 0 none, 1
// press the left button there, 2 release it): the window's items see a
// hover, or a click from a press and a release. Only this window gets them.
extern "C" void ost_mouse_move(void *item, double x, double y, int press)
{
    auto *it = static_cast<QQuickItem *>(item);
    QQuickWindow *window = it ? it->window() : nullptr;
    if (!window)
        return;
    static quint64 stamp = 1;
    stamp += 20;
    const QPointF scene = it->mapToScene(QPointF(x, y));
    const QEvent::Type type = press == 1 ? QEvent::MouseButtonPress : press == 2 ? QEvent::MouseButtonRelease : QEvent::MouseMove;
    const Qt::MouseButton button = press ? Qt::LeftButton : Qt::NoButton;
    const Qt::MouseButtons buttons = press == 1 ? Qt::LeftButton : Qt::NoButton;
    QMouseEvent e(type, scene, scene, window->mapToGlobal(scene), button, buttons, Qt::NoModifier);
    e.setTimestamp(stamp);
    QCoreApplication::sendEvent(window, &e);
}

