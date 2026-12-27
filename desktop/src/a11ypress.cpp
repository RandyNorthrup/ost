// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// A screen reader's press on every button (TASK-1225).
//
// Qt Quick answers an accessible press (AT-SPI "click", UIA Invoke) in
// three ways only (qaccessiblequickitem.cpp, QAccessibleQuickItem::doAction):
// the item's `Accessible.onPressAction` if one is connected; else an
// `accessiblePressAction()` method (Controls' AbstractButton: a real click);
// else, for CheckBox and RadioButton roles, `checked = !checked`. A
// Rectangle, Item or Text made into a button with a TapHandler and an
// `Accessible.role` gets none of them: Orca's "activate" did nothing on
// about 1,350 of OST's items, and flipped a bound `checked` on 148 more
// without running what a click runs.
//
// So, in one place: a factory that never makes an interface itself. Qt asks
// it for an item's interface once, then caches what Qt Quick's factory
// made, and the first time is when the item's `Accessible` attached object
// is made (its constructor sends ObjectCreated, whose interface Qt looks up
// at once, qaccessible.cpp's updateAccessibility): the role is not set yet
// and no handler is connected. So the factory only hooks the attached
// object: when the item's component is complete, and again whenever its
// role changes, the item is looked at. One with a press-type role, no
// accessiblePressAction and something to press gets its attached object's
// pressAction (and, when checkable, toggleAction) connected here. Qt then
// lists Press for it and emits the signal, and this file presses, unless
// something else (the item's own `Accessible.onPressAction`) is connected
// to it by then:
// - the item's own TapHandler (enabled, taking the left button, the only
//   one that does): its `tapped` is emitted as a tap would, with the point
//   at the item's centre in the item's coordinates (a menu that opens at
//   the pointer opens at the item), and `singleTapped` after it when
//   something listens to it;
// - otherwise a left click at the item's centre (a MouseArea, or a handler
//   on the item's parent).
// Either way only as a click there would: the item is scrolled into view,
// and the first item that would take a left click at its centre (top
// down in drawing order, through decorations that take none) must be the
// item, its own MouseArea or its holder; another button inside it, a
// toast or a dialog over it refuses. Never on an invisible or disabled
// item, one whose own click handlers are all switched off, or one outside
// the topmost visible modal popup. An open non-modal popup that closes on
// a press outside (a menu) is closed first, as the click would.
//
// Only public Qt API. One trick, named, used twice: QObject's
// isSignalConnected and QQuickItem's isComponentComplete are protected,
// and the only way to ask whether QML connected an item's
// `Accessible.onPressAction`, or has finished making it, is through a
// pointer to that member taken in a derived class (Peek and PeekItem
// below). The pointer's type is the base class's own, so calling it on
// any QObject or QQuickItem is well defined; nothing is cast.

#include <QtCore/QElapsedTimer>
#include <QtCore/QMetaMethod>
#include <QtCore/QPointer>
#include <QtCore/QTimer>
#include <QtCore/QVariant>
#include <QtGui/QAccessible>
#include <QtGui/QAction>
#include <QtGui/QEventPoint>
#include <QtGui/QGuiApplication>
#include <QtGui/QMouseEvent>
#include <QtGui/QPointingDevice>
#include <QtGui/QStyleHints>
#include <QtQuick/QQuickItem>
#include <QtQuick/QQuickWindow>
#include <algorithm>
#include <cstring>

namespace {

// QObject::isSignalConnected, reached through a derived class (above).
struct Peek : QObject
{
    static auto connected() { return &Peek::isSignalConnected; }
};

// QQuickItem::isComponentComplete, the same way.
struct PeekItem : QQuickItem
{
    static auto complete() { return &PeekItem::isComponentComplete; }
};

QMetaMethod signalOf(const QObject *o, const char *signature)
{
    const int i = o->metaObject()->indexOfSignal(signature);
    return i < 0 ? QMetaMethod() : o->metaObject()->method(i);
}

bool signalConnected(const QObject *o, const char *signature)
{
    const QMetaMethod m = signalOf(o, signature);
    return m.isValid() && (o->*Peek::connected())(m);
}

constexpr const char *PressSignal = "pressAction()";
constexpr const char *ToggleSignal = "toggleAction()";
constexpr const char *PressRelay = "ostA11yPressRelay";
constexpr const char *ToggleRelay = "ostA11yToggleRelay";
constexpr const char *Settle = "ostA11yPressSettle";

// The item's `Accessible` attached object (parented to the item, made when
// its QML first used `Accessible.`), or null.
QObject *attachedOf(const QQuickItem *item)
{
    for (QObject *c : item->children())
        if (std::strcmp(c->metaObject()->className(), "QQuickAccessibleAttached") == 0)
            return c;
    return nullptr;
}

int roleOf(const QQuickItem *item)
{
    const QObject *attached = attachedOf(item);
    return attached ? attached->property("role").toInt() : QAccessible::NoRole;
}

bool pressRole(int role)
{
    switch (role) {
    case QAccessible::Button: // = PushButton
    case QAccessible::Link:
    case QAccessible::MenuItem:
    case QAccessible::CheckBox:
    case QAccessible::RadioButton:
    case QAccessible::PageTab:
    case QAccessible::ButtonMenu:
    case QAccessible::ButtonDropDown:
    case QAccessible::ComboBox:
    case QAccessible::ListItem:
    case QAccessible::TreeItem:
        return true;
    default:
        return false;
    }
}

bool checkable(int role)
{
    return role == QAccessible::CheckBox || role == QAccessible::RadioButton;
}

// Qt lists Press for these by itself; the others only once a handler is
// connected, so they get one only when there is something to press.
bool listedByQt(int role)
{
    return role == QAccessible::Button || role == QAccessible::Link || role == QAccessible::MenuItem || checkable(role);
}

bool leftButton(const QObject *o)
{
    return o->property("acceptedButtons").toInt() & Qt::LeftButton;
}

bool isTapHandler(const QObject *o)
{
    return o->inherits("QQuickTapHandler") && leftButton(o);
}

bool isMouseArea(const QObject *o)
{
    return o->inherits("QQuickMouseArea") && leftButton(o);
}

bool on(const QObject *o)
{
    return o->property("enabled").toBool();
}

// What a left click on the item itself reaches: its TapHandlers, and a
// MouseArea that is the item or one of its child items.
struct Targets
{
    int all = 0;
    int live = 0;
    int liveTaps = 0;
    int liveAreas = 0;
    QObject *tap = nullptr; // the only live TapHandler, when there is one
};

Targets targetsOf(const QQuickItem *item)
{
    Targets t;
    auto count = [&t](QObject *o, bool tap) {
        ++t.all;
        if (!on(o))
            return;
        ++t.live;
        if (tap) {
            ++t.liveTaps;
            t.tap = o;
        } else {
            ++t.liveAreas;
        }
    };
    for (QObject *c : item->children())
        if (isTapHandler(c))
            count(c, true);
    if (isMouseArea(item))
        count(const_cast<QQuickItem *>(item), false);
    for (QQuickItem *c : item->childItems())
        if (isMouseArea(c))
            count(c, false);
    if (t.liveTaps != 1)
        t.tap = nullptr;
    return t;
}

// The parent that holds the item and takes its click (a role on a child
// Text, a sibling MouseArea filling the parent).
QQuickItem *holderOf(const QQuickItem *item)
{
    QQuickItem *p = item->parentItem();
    return p && targetsOf(p).all ? p : nullptr;
}

bool hasTarget(const QQuickItem *item)
{
    return targetsOf(item).all || holderOf(item);
}

void logOnce(QQuickItem *item, const char *why)
{
    if (item->property("ostA11yPressSaid").toBool())
        return;
    item->setProperty("ostA11yPressSaid", true);
    const QString name = item->objectName();
    qInfo("a11y press: not pressed (%s): %s%s%s", why, item->metaObject()->className(), name.isEmpty() ? "" : " ",
          qPrintable(name));
}

// The window's visible popups, bottom to top: (popup, its item). A popup
// still opening is already in the mouse's way, so `visible`, not `opened`.
QList<QPair<QPointer<QObject>, QPointer<QQuickItem>>> visiblePopups(QQuickWindow *w)
{
    QList<QPair<QPointer<QObject>, QPointer<QQuickItem>>> out;
    QQuickItem *overlay = nullptr;
    for (QQuickItem *c : w->contentItem()->childItems())
        if (c->inherits("QQuickOverlay"))
            overlay = c;
    if (!overlay)
        return out;
    QList<QQuickItem *> items = overlay->childItems();
    std::stable_sort(items.begin(), items.end(), [](QQuickItem *a, QQuickItem *b) { return a->z() < b->z(); });
    for (QQuickItem *pi : items) {
        QObject *popup = pi->parent(); // QQuickPopupItem's QObject parent is its popup
        if (popup && popup->inherits("QQuickPopup") && popup->property("visible").toBool())
            out.append({popup, pi});
    }
    return out;
}

bool inside(const QQuickItem *outer, const QQuickItem *item)
{
    return outer == item || outer->isAncestorOf(item);
}

constexpr int CloseOnPressOutside = 0x1;       // QQuickPopup::CloseOnPressOutside
constexpr int CloseOnPressOutsideParent = 0x2; // QQuickPopup::CloseOnPressOutsideParent

using Popups = QList<QPair<QPointer<QObject>, QPointer<QQuickItem>>>;

QPointF centreOf(const QQuickItem *item)
{
    return item->mapToScene(QPointF(item->width() / 2, item->height() / 2));
}

// What QQuickPopupPrivate::tryClose does with a mouse press at `scene` that
// lies outside the popup: a Drawer that isn't interactive stays; one that
// closes on a press outside closes; one that closes on a press outside its
// parent closes when the press is outside that parent too, and with both
// flags the parent rule wins (a press in the parent leaves it open). A
// Dialog is rejected, as Qt does. (Qt also asks the popup's dimmer; it
// covers the whole window, so it always holds the press.) True: it closes.
bool tryClose(QObject *popup, QPointF scene)
{
    const QVariant interactive = popup->property("interactive"); // a Drawer's; other popups always are
    if (interactive.isValid() && !interactive.toBool())
        return false;
    const int policy = popup->property("closePolicy").toInt();
    const bool onOutside = policy & CloseOnPressOutside;
    const bool onOutsideParent = policy & CloseOnPressOutsideParent;
    auto *parent = popup->property("parent").value<QQuickItem *>();
    const bool outsideParent = parent && !parent->contains(parent->mapFromScene(scene));
    if (!onOutside && !(onOutsideParent && outsideParent))
        return false;
    if (onOutsideParent && parent && !outsideParent)
        return false;
    QMetaObject::invokeMethod(popup, popup->inherits("QQuickDialog") ? "reject" : "close");
    return true;
}

// As a mouse press at `scene` would (QQuickOverlay's filter): top down, each
// popup it lies outside of tries to close (tryClose; a closed one's item goes
// into `closing`, which the click passes through); the first popup it lies in
// stops it there (false), and the click then reaches that popup, not the
// item under it. Non-modal popups never block the press itself.
bool closeOutside(const Popups &above, QPointF scene, QList<QPointer<QQuickItem>> *closing)
{
    for (const auto &[popup, pi] : above) {
        if (!popup || !pi)
            continue;
        if (pi->contains(pi->mapFromScene(scene)))
            return false;
        if (tryClose(popup, scene))
            closing->append(pi);
    }
    return true;
}

// Refused under a modal popup the item isn't in: as for a mouse press, the
// popups above it and the modal popup itself still close if their close
// policies say so (closeOutside, tryClose), and the press doesn't go
// through. The non-modal popups above the item go into `above`, top first,
// for closeOutside() once the item's centre is known. True: go on.
bool popupsAllow(QQuickItem *item, Popups *above)
{
    const auto popups = visiblePopups(item->window());
    for (qsizetype i = popups.size() - 1; i >= 0; --i) {
        const auto &[popup, pi] = popups[i];
        if (!popup || !pi)
            continue;
        if (inside(pi, item))
            return true; // the item is in this popup: the ones below don't matter
        if (popup->property("modal").toBool()) {
            const QPointF scene = centreOf(item);
            QList<QPointer<QQuickItem>> unused;
            if (closeOutside(*above, scene, &unused) && popup && pi && !pi->contains(pi->mapFromScene(scene)))
                tryClose(popup, scene);
            logOnce(item, "under a modal popup");
            return false;
        }
        above->append(popups[i]);
    }
    return true;
}

// Scroll the nearest Flickable so the item lies inside it.
void scrollIntoView(QQuickItem *item)
{
    for (QQuickItem *p = item->parentItem(); p; p = p->parentItem()) {
        if (!p->inherits("QQuickFlickable"))
            continue;
        const QRectF r = item->mapRectToItem(p, QRectF(0, 0, item->width(), item->height()));
        qreal x = p->property("contentX").toReal();
        qreal y = p->property("contentY").toReal();
        if (r.top() < 0)
            y += r.top();
        else if (r.bottom() > p->height())
            y += r.bottom() - p->height();
        if (r.left() < 0)
            x += r.left();
        else if (r.right() > p->width())
            x += r.right() - p->width();
        p->setProperty("contentX", x);
        p->setProperty("contentY", y);
        return;
    }
}

bool takesClick(const QQuickItem *i)
{
    if (i->acceptedMouseButtons() & Qt::LeftButton)
        return true;
    const auto &kids = i->children();
    return std::any_of(kids.begin(), kids.end(), [](const QObject *c) { return isTapHandler(c) && on(c); });
}

// The first item a left click at `scene` would reach: top down in drawing
// order (z, then the order of the children), into children that lie
// outside a parent without a size, but not outside a parent that clips;
// past hidden or disabled items, ones that take no click (a border, a
// hover highlight), the popups being closed and the popups' overlay.
QQuickItem *clickTarget(QQuickItem *at, QPointF scene, const QList<QPointer<QQuickItem>> &closing)
{
    if (!at->isVisible() || !at->isEnabled())
        return nullptr;
    if (std::any_of(closing.begin(), closing.end(), [at](const QPointer<QQuickItem> &c) { return c == at; }))
        return nullptr;
    const QPointF local = at->mapFromScene(scene);
    const bool here = at->contains(local);
    if (at->clip() && !here)
        return nullptr;
    QList<QQuickItem *> kids = at->childItems();
    std::stable_sort(kids.begin(), kids.end(), [](QQuickItem *a, QQuickItem *b) { return a->z() < b->z(); });
    for (auto it = kids.crbegin(); it != kids.crend(); ++it)
        if (QQuickItem *hit = clickTarget(*it, scene, closing))
            return hit;
    // The popups' overlay takes every button while a popup is open, but only
    // to let the popups close themselves; a press no popup blocks goes on
    // to what lies under it (QQuickOverlayPrivate::handlePress ignores it).
    return here && takesClick(at) && !at->inherits("QQuickOverlay") ? at : nullptr;
}

// The point a click on the item takes, when the item would get it: null
// (and why, logged once) when something else would.
bool clickReachesItem(QQuickItem *item, const QList<QPointer<QQuickItem>> &closing, QPointF *scene)
{
    QQuickWindow *w = item->window();
    *scene = item->mapToScene(QPointF(item->width() / 2, item->height() / 2));
    if (!w->contentItem()->contains(w->contentItem()->mapFromScene(*scene))) {
        logOnce(item, "outside the window");
        return false;
    }
    QQuickItem *hit = clickTarget(w->contentItem(), *scene, closing);
    if (!hit) {
        logOnce(item, "nothing takes a click there");
        return false;
    }
    QQuickItem *holder = holderOf(item);
    if (hit == item || (hit->parentItem() == item && isMouseArea(hit)))
        return true;
    if (holder && (hit == holder || (hit->parentItem() == holder && isMouseArea(hit))))
        return true;
    logOnce(item, item->isAncestorOf(hit) ? "another button on its centre" : "covered");
    return false;
}

// A click's time stamp: real (milliseconds), and further from the last one
// than a double click, so two presses never make a double tap.
quint64 clickTime()
{
    static QElapsedTimer clock;
    static qint64 last = -1;
    if (!clock.isValid())
        clock.start();
    const qint64 gap = QGuiApplication::styleHints()->mouseDoubleClickInterval() + 1;
    qint64 t = clock.elapsed() + gap;
    if (last >= 0 && t - last < gap)
        t = last + gap;
    last = t + 1; // its release
    return quint64(t);
}

bool emitTapSignal(QObject *handler, const char *signature, const QEventPoint &point)
{
    const QMetaMethod m = signalOf(handler, signature);
    if (!m.isValid())
        return false;
    return m.invoke(handler, Qt::DirectConnection, Q_ARG(QEventPoint, point), Q_ARG(Qt::MouseButton, Qt::LeftButton));
}

void emitTap(const QPointer<QObject> &handler, QQuickItem *item)
{
    const QPointF centre(item->width() / 2, item->height() / 2);
    const QPointF scene = item->mapToScene(centre);
    const QPointF global = item->mapToGlobal(centre);
    // The point as a released mouse button hands it to a handler: its
    // position the centre in the item's own coordinates (what the handlers
    // read, `point.position`). QEventPoint's public constructor sets only
    // the scene and global positions; a mouse event's point has all three.
    QMouseEvent release(QEvent::MouseButtonRelease, centre, scene, global, Qt::LeftButton, Qt::NoButton, Qt::NoModifier,
                        QPointingDevice::primaryPointingDevice());
    const QEventPoint point = release.point(0);
    if (!emitTapSignal(handler, "tapped(QEventPoint,Qt::MouseButton)", point))
        return;
    // `tapped` may have removed the item and its handler.
    constexpr const char *single = "singleTapped(QEventPoint,Qt::MouseButton)";
    if (handler && signalConnected(handler, single))
        emitTapSignal(handler, single, point);
}

void click(QQuickWindow *window, QPointF scene)
{
    QPointer<QQuickWindow> w(window);
    const QPointF global = w->mapToGlobal(scene);
    const auto *mouse = QPointingDevice::primaryPointingDevice();
    const quint64 at = clickTime();
    QMouseEvent down(QEvent::MouseButtonPress, scene, scene, global, Qt::LeftButton, Qt::LeftButton, Qt::NoModifier,
                     mouse);
    down.setTimestamp(at);
    QGuiApplication::sendEvent(w, &down);
    if (!w)
        return;
    QMouseEvent up(QEvent::MouseButtonRelease, scene, scene, global, Qt::LeftButton, Qt::NoButton, Qt::NoModifier,
                   mouse);
    up.setTimestamp(at + 1);
    QGuiApplication::sendEvent(w, &up);
}

void press(const QPointer<QQuickItem> &item)
{
    if (!item || !item->window() || !item->isVisible() || !item->isEnabled()) {
        if (item)
            logOnce(item, "hidden or disabled");
        return;
    }
    if (!pressRole(roleOf(item)))
        return;
    const Targets own = targetsOf(item);
    if (own.all && !own.live) {
        // A switched-off button: a click at its centre would reach what
        // lies under it (the row or card holding it).
        logOnce(item, "its click handlers are off");
        return;
    }
    Popups above;
    if (!popupsAllow(item, &above))
        return;
    scrollIntoView(item);
    if (!item || !item->window())
        return;
    QList<QPointer<QQuickItem>> closing;
    closeOutside(above, centreOf(item), &closing);
    if (!item || !item->window())
        return;
    QPointF scene;
    if (!clickReachesItem(item, closing, &scene))
        return;
    // (Counted again: closing popups and scrolling run QML.)
    const Targets now = targetsOf(item);
    if (now.tap && !now.liveAreas)
        emitTap(now.tap, item);
    else
        click(item->window(), scene);
}

// Connected to the attached object's `signal` only while nothing else is:
// the item's own `Accessible.onPressAction` handles it then.
bool othersConnected(QObject *attached, const char *signal, QAction *relay)
{
    if (!relay)
        return signalConnected(attached, signal);
    const QMetaMethod sig = signalOf(attached, signal);
    const QMetaMethod trigger = relay->metaObject()->method(relay->metaObject()->indexOfSlot("trigger()"));
    QObject::disconnect(attached, sig, relay, trigger);
    const bool others = signalConnected(attached, signal);
    QObject::connect(attached, sig, relay, trigger);
    return others;
}

void relayPress(QQuickItem *item, const char *signal, const char *name)
{
    QObject *attached = attachedOf(item);
    auto *relay = item->findChild<QAction *>(QLatin1StringView(name), Qt::FindDirectChildrenOnly);
    if (!attached || !relay || othersConnected(attached, signal, relay))
        return;
    press(item);
}

// Connect (`want`) or drop the relay from `signal` to a press. QAction's
// trigger() is a slot reachable by its QMetaMethod and its triggered a
// public signal, so the relay needs no moc of its own.
void setRelay(QQuickItem *item, QObject *attached, const char *signal, const char *name, bool want)
{
    auto *relay = item->findChild<QAction *>(QLatin1StringView(name), Qt::FindDirectChildrenOnly);
    if (want && othersConnected(attached, signal, relay))
        want = false;
    if (!want) {
        // Not `delete`: this can run from the settle timer while the relay's
        // own triggered() is still on the stack (a press handler that turns
        // an event loop: a file dialog, a portal wait). Taken off the
        // attached object and nameless, so relayPress no longer finds it,
        // it goes once control is back in the event loop.
        if (relay) {
            QObject::disconnect(attached, nullptr, relay, nullptr);
            relay->setObjectName(QString());
            relay->deleteLater();
        }
        return;
    }
    if (relay)
        return;
    relay = new QAction(item);
    relay->setObjectName(QLatin1StringView(name));
    const QMetaMethod trigger = relay->metaObject()->method(relay->metaObject()->indexOfSlot("trigger()"));
    QObject::connect(attached, signalOf(attached, signal), relay, trigger);
    QObject::connect(relay, &QAction::triggered, item, [item, signal, name] { relayPress(item, signal, name); });
}

void wire(QQuickItem *item)
{
    QObject *attached = attachedOf(item);
    if (!attached)
        return;
    const int role = attached->property("role").toInt();
    // Controls' buttons press themselves (accessiblePressAction: trigger()).
    const bool own = item->metaObject()->indexOfMethod("accessiblePressAction()") >= 0;
    const bool want = pressRole(role) && !own && (listedByQt(role) || hasTarget(item));
    setRelay(item, attached, PressSignal, PressRelay, want);
    setRelay(item, attached, ToggleSignal, ToggleRelay, want && checkable(role));
}

// Look at the item once its component is complete (its handlers
// connected, its children made, also when a view makes it bit by bit).
void settle(QQuickItem *item, QTimer *timer)
{
    if ((item->*PeekItem::complete())()) {
        wire(item);
        return;
    }
    const int tries = timer->property("tries").toInt();
    if (tries >= 500)
        return; // never completed: left as Qt has it
    timer->setProperty("tries", tries + 1);
    timer->start(10);
}

QAccessibleInterface *pressFactory(const QString &, QObject *object)
{
    auto *item = qobject_cast<QQuickItem *>(object);
    QObject *attached = item ? attachedOf(item) : nullptr;
    if (!attached || item->findChild<QTimer *>(QLatin1StringView(Settle), Qt::FindDirectChildrenOnly))
        return nullptr;
    // Asked while the attached object is made (no role yet): hook it, and
    // look at the item when the event loop next runs and whenever its role
    // changes.
    auto *timer = new QTimer(item);
    timer->setObjectName(QLatin1StringView(Settle));
    timer->setSingleShot(true);
    timer->setInterval(0);
    QObject::connect(timer, &QTimer::timeout, item, [item, timer] { settle(item, timer); });
    const QMetaMethod roleChanged = signalOf(attached, "roleChanged()");
    const QMetaMethod start = timer->metaObject()->method(timer->metaObject()->indexOfSlot("start()"));
    if (roleChanged.isValid())
        QObject::connect(attached, roleChanged, timer, start);
    timer->start();
    return nullptr; // Qt Quick's own factory makes the interface
}

} // namespace

/// Install the factory, newest: before the QML engine loads its first
/// file (Qt looks up each item's interface as the item is made, and caches
/// it), and again after it (Qt asks factories newest first, and loading
/// installs Qt Quick Templates' own, which answers for a plain Control or
/// Page before this one is asked). The Qt thread.
extern "C" void ost_install_a11y_press() noexcept
{
    QAccessible::removeFactory(&pressFactory);
    QAccessible::installFactory(&pressFactory);
}

#ifdef OST_TEST_HARNESS
#include <QtCore/QEventLoop>

namespace {

void wait(int ms)
{
    QEventLoop loop;
    QTimer::singleShot(ms, &loop, &QEventLoop::quit);
    loop.exec();
}

QString call(QObject *c, const char *fn)
{
    if (c->metaObject()->indexOfMethod(QByteArray(fn) + "()") < 0)
        return {};
    QVariant out;
    QMetaObject::invokeMethod(c, fn, Qt::DirectConnection, Q_RETURN_ARG(QVariant, out));
    return out.toString();
}

// As Qt's AT-SPI bridge does with a screen reader listening
// (atspiadaptor.cpp, AtSpiAdaptor::notify): every object made is looked
// up at once, so the factory sees each item before its role is set.
void lookUpCreated(QAccessibleEvent *event)
{
    if (event->type() == QAccessible::ObjectCreated)
        (void)event->accessibleInterface();
}

// The cases of src/a11y_press_test.qml, in their names' order, each
// through its target's accessible interface as a screen reader reaches it.
int runCases()
{
    QQuickWindow *win = nullptr;
    for (QWindow *w : QGuiApplication::topLevelWindows())
        if (w->objectName() == QLatin1String("a11yPressTest"))
            win = qobject_cast<QQuickWindow *>(w);
    if (!win) {
        qInfo("A11Y FAIL no test window");
        return 1;
    }
    QList<QPointer<QObject>> cases;
    for (QObject *o : win->findChildren<QObject *>())
        if (o->objectName().startsWith(QLatin1String("case_")))
            cases.append(o);
    std::sort(cases.begin(), cases.end(),
              [](const QPointer<QObject> &a, const QPointer<QObject> &b) { return a->objectName() < b->objectName(); });
    int failures = cases.isEmpty() ? 1 : 0;
    for (const QPointer<QObject> &c : cases) {
        if (!c)
            continue;
        const QByteArray name = c->objectName().toUtf8();
        call(c, "setup");
        wait(100);
        QPointer<QQuickItem> item = qvariant_cast<QQuickItem *>(c->property("target"));
        const QVariant actionProp = c->property("action");
        const QString action = actionProp.isValid() ? actionProp.toString() : QStringLiteral("Press");
        const QVariant listedProp = c->property("listed");
        const bool wantListed = !listedProp.isValid() || listedProp.toBool();
        const QVariant timesProp = c->property("times");
        const int times = timesProp.isValid() ? timesProp.toInt() : 1;
        QAccessibleInterface *iface = item ? QAccessible::queryAccessibleInterface(item) : nullptr;
        QAccessibleActionInterface *act = iface ? iface->actionInterface() : nullptr;
        const QStringList names = act ? act->actionNames() : QStringList();
        QString fail;
        if (!act)
            fail = QStringLiteral("no accessible action interface");
        else if (names.contains(action) != wantListed)
            fail = QStringLiteral("%1 %2 among its actions (%3)")
                           .arg(action, wantListed ? QStringLiteral("not") : QStringLiteral("wrongly"),
                                names.join(u','));
        else if (wantListed) {
            for (int n = 0; n < times && item; ++n) {
                // (Looked up again: a press may have removed the item.)
                if (QAccessibleInterface *now = QAccessible::queryAccessibleInterface(item))
                    if (QAccessibleActionInterface *a = now->actionInterface())
                        a->doAction(action);
            }
            wait(150);
        }
        if (fail.isEmpty() && c)
            fail = call(c, "check");
        if (fail.isEmpty()) {
            qInfo("A11Y ok %s", name.constData());
        } else {
            qInfo("A11Y FAIL %s %s", name.constData(), qPrintable(fail));
            ++failures;
        }
    }
    qInfo("A11Y done, %d case(s), failures: %d", int(cases.size()), failures);
    return failures ? 1 : 0;
}

} // namespace

/// Test harness (--a11y-press-test): look up every object made, as a
/// screen reader's bridge does, from before the QML loads.
extern "C" void ost_a11y_press_test_prepare() noexcept
{
    QAccessible::installUpdateHandler(&lookUpCreated);
}

/// Test harness (--a11y-press-test): run src/a11y_press_test.qml's cases
/// once its window shows, then quit with their status (0: all passed).
/// The Qt thread, after the QML loaded.
extern "C" void ost_a11y_press_test_start() noexcept
{
    QTimer::singleShot(500, QCoreApplication::instance(), [] { QCoreApplication::exit(runCases()); });
}
#endif
