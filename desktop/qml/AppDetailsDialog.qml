pragma ComponentBehavior: Bound
// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import QtQuick.Controls.Basic

// Teams' app details dialog (app-details-northstar-dialog), measured on
// winpc 2026-11-09 (Help) and Teams 26304 on testpc1 2026-12-12 (Jira;
// spec docs/spec/app-details.md; TASK-0673):
// - 900 x 720 (max 95vw / 95vh), radius 8. A 60 px footer ("By using {app},
//   you agree to the privacy policy, terms of use, and permissions.") is
//   fixed under the scrolling page.
// - The page: the app's tile (64), name (20/28.57 semibold), optional agent
//   sparkle badge and developer; "Add" and share for an app you haven't
//   added; a stats row (rating, installs in the last month, "Includes an
//   agent and uses AI", Works in, pricing); the screenshots carousel; the
//   short and long descriptions; "Capabilities in Teams"; Reviews (AppSource
//   rating, histogram, the two best reviews); Permissions overview; Details;
//   More like this.
// - Scrolled more than 80 px, a sticky 80 px header shows the tile (40),
//   name and close, with a brand scroll-progress line under it. A section
//   jumped to stands right below it.
// - Views: All reviews (sort, report), Permissions, and Write a review.
//   Each has a Back button and the app's name over the view's title.
//   Opening an app from More like this adds Back to the main view.
Popup {
    id: root
    // (No meeting's people: an app; what is typed in it stays when a
    // meeting's masking tightens. TASK-0642.)
    property bool keepOnMasking: true
    /// Teams' Share form for this app (the share button).
    signal shareApp(string appId)
    /// Open the app (offered for apps you have, where the dialog was opened
    /// from the Store or a chat).
    signal openApp(string appId, string name)
    property bool offerOpen: false
    /// Opened from "Add agent" for a conversation ({id, channel}): Add puts
    /// the app there, and Back returns to that Store.
    property var addTo: null
    signal backToStore()
    /// The app was added to `addTo` (the Add's result).
    signal addedTo(var result)
    readonly property var adding: { const a = Backends.appHost.appAddedJson ? JSON.parse(Backends.appHost.appAddedJson) : null; return a && a.app === appId ? a : null }
    modal: true; focus: true
    // Teams 26304 (testpc1 2026-12-12, CDP): 900 x 720, at most 95 % of
    // the window each way (95vw / 95vh, not the view that opens it).
    readonly property real winW: Overlay.overlay && Overlay.overlay.width > 0 ? Overlay.overlay.width : (parent && parent.width > 0 ? parent.width : 900)
    readonly property real winH: Overlay.overlay && Overlay.overlay.height > 0 ? Overlay.overlay.height : (parent && parent.height > 0 ? parent.height : 720)
    width: Math.floor(Math.min(900, winW * 0.95))
    height: Math.floor(Math.min(720, winH * 0.95))
    readonly property real marginX: width >= 840 ? 56 : 32
    readonly property real colW: Math.min(773, Math.max(240, width - 2 * marginX))
    readonly property color ring: root.ui.pick("#000000", "#FFFFFF", root.ui.hcHighlight)
    anchors.centerIn: Overlay.overlay
    padding: 0
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 8; color: root.ui.surface }
    Overlay.modal: Rectangle { color: root.ui.dialogScrim }

    property string appId: ""
    /// Apps opened before this one from More like this.
    property var history: []
    /// "main", "reviews", "permissions", "write" or "report".
    property string view: "main"
    property bool languagesOpen: false
    property string sort: "recent"
    property int rating: 0

    readonly property var info: { const r = Backends.appHost.appDetailsJson ? JSON.parse(Backends.appHost.appDetailsJson) : null; return r && r.app === appId ? r : null }
    readonly property var d: info && info.details ? info.details : null
    readonly property var revs: { const r = Backends.appHost.appReviewsJson ? JSON.parse(Backends.appHost.appReviewsJson) : null; return r && r.app === appId ? r : null }
    /// The best reviews, kept while they are asked for again: back from all
    /// reviews the page has them, and See all, at once.
    property var bestReviews: []
    onRevsChanged: if (revs && revs.sort === "highest") bestReviews = revs.reviews || []
    readonly property var similar: { const r = Backends.appHost.appSimilarJson ? JSON.parse(Backends.appHost.appSimilarJson) : null; return r && r.app === appId ? (r.apps || []) : [] }
    readonly property string name: d ? d.name : ""
    /// The window's theme and appHostBackend (Main.qml's ids), named once
    /// so the request code below reads them qualified.
    readonly property Theme ui: theme
    readonly property var host: Backends.appHost
    // ---- A blocked app: Teams' Request access (TASK-0640) ----
    // Teams 26304's app details for an app your org blocks for you (its
    // code and en-us strings; docs/spec/store.md §10): an info bar, Request
    // access, and a page in the dialog for the reason (200 characters at
    // most) and Submit request. Once sent: Requested, and the bar says so;
    // a request already open when the details opened: Request in review.
    readonly property bool blocked: !!d && !!d.blocked && !d.installed
    /// This app's request state, as last answered for it ({busy} while one
    /// goes; {request: {status, …} | null, sent} or {error}). Kept here, so
    /// a late answer for another app can't replace it.
    property var request: null
    /// The request was asked for since this app's details opened.
    property bool requestLoaded: false
    // A denied (or failed) request can be made again, as in Teams.
    readonly property bool requested: root.justRequested || !!request && !!request.request && ["denied", "failed", "rejected"].indexOf(String(request.request.status || "").toLowerCase()) < 0
    readonly property bool requestBusy: !!request && !!request.busy
    /// Sent from this dialog just now (the bar reads "Request sent").
    property bool justRequested: false
    property bool requestFailed: false
    /// A request from the page is on its way.
    property bool submitting: false
    // Teams: Requested once sent from here, Request in review for one
    // already open.
    function requestLabel() { return root.justRequested ? qsTr("Requested") : root.requested ? qsTr("Request in review") : qsTr("Request access") }
    function openRequest() { if (root.requested || root.requestBusy) return; requestReason.text = ""; root.requestFailed = false; root.view = "request"; requestReason.forceActiveFocus() }
    function submitRequest() {
        if (root.requestBusy) return
        root.requestFailed = false
        root.submitting = true
        root.host.requestApp(root.appId, requestReason.text.trim())
    }
    Connections {
        target: root.host
        function onAppRequestJsonChanged() {
            let r = null
            try { r = JSON.parse(root.host.appRequestJson) } catch (e) { return }
            if (!r || r.app !== root.appId) return
            root.request = r
            if (r.busy || !root.submitting) return
            root.submitting = false
            if (r.error || !r.sent) { root.requestFailed = true; return }
            root.justRequested = true
            if (root.view === "request") root.view = "main"
        }
        function onAppDetailsJsonChanged() { if (root.blocked && !root.requestLoaded) { root.requestLoaded = true; root.host.loadAppRequest(root.appId) } }
    }

    /// Back with no history returns to the Store it came from (not when
    /// opened from elsewhere, as a meeting's Apps pane).
    property bool storeBack: true
    function show(id, target) { history = []; addTo = target || null; storeBack = true; load(id); open() }
    function load(id) {
        if (id !== appId) bestReviews = []
        appId = id; view = "main"; languagesOpen = false; rating = 0; justRequested = false; requestFailed = false; submitting = false; request = null; requestLoaded = false
        Backends.appHost.appDetailsLoad(id)
        Backends.appHost.appReviewsLoad(id, "highest", 2, false)
        Backends.appHost.appSimilarLoad(id)
        mainFlick.contentY = 0
    }
    function addOrOpen() {
        if (root.adding && root.adding.busy) return
        if (root.blocked) { root.openRequest(); return }
        // Teams' Add: for you, and into the conversation it was opened for.
        if (root.addTo) Backends.appHost.addApp(root.appId, root.addTo.id, root.addTo.channel)
        else if (root.d && root.d.installed) { root.openApp(root.appId, root.name); root.close() }
        else Backends.appHost.addApp(root.appId, "", false)
    }
    Connections {
        target: Backends.appHost
        function onAppAddedJsonChanged() {
            const a = root.adding
            if (!a || !a.ok) return
            if (root.addTo && a.conversation === root.addTo.id) { root.close(); root.addedTo(a) }
            else if (!root.addTo) Backends.appHost.appDetailsLoad(root.appId)
        }
    }
    function leaveToStore() { root.close(); root.backToStore() }
    function openSimilar(id) { history = history.concat([appId]); load(id) }
    function back() {
        if (view === "report") { view = "reviews"; return }
        if (view === "request") { view = "main"; return }
        if (view !== "main") {
            const from = view
            view = "main"
            if (from === "reviews") Backends.appHost.appReviewsLoad(appId, "highest", 2, false)
            return
        }
        if (history.length > 0) { const h = history.slice(); const id = h.pop(); history = h; load(id) }
    }
    function showReviews() { view = "reviews"; sort = "recent"; Backends.appHost.appReviewsLoad(appId, sort, 10, false); reviewsFlick.contentY = 0 }
    function sortReviews(s) { sort = s; Backends.appHost.appReviewsLoad(appId, s, 10, false); reviewsFlick.contentY = 0 }
    function showWrite() { view = "write"; rating = 0; reviewTitle.text = ""; reviewBody.text = ""; publicBox.checked = false }
    property var reportReview: null
    property string reportReason: "OffensiveContent"
    function showReport(r) { reportReview = r; reportReason = "OffensiveContent"; reportComment.text = ""; view = "report" }
    function stars(n) { return [qsTr("1 star"), qsTr("2 stars"), qsTr("3 stars"), qsTr("4 stars"), qsTr("5 stars")][n - 1] || qsTr("%1 stars").arg(n) }
    // Teams' "By using <app>, you agree to the privacy policy, terms of use,
    // and permissions." with the parts that are links.
    function agreement(permissionsLink) {
        // An app's own links (its manifest): as attributes, and only ones
        // OST would open (issue #34).
        const link = u => u ? Backends.core.linkHref(String(u)) : ""
        const p = link(root.d && root.d.privacy_url), t = link(root.d && root.d.terms_url)
        return qsTr("By using %1, you agree to the <1>%2</1>, <2>%3</2>, and <3>%4</3>.").arg(root.ui.esc(root.name)).arg(qsTr("privacy policy")).arg(qsTr("terms of use")).arg(qsTr("permissions"))
            .replace("<1>", p ? '<a href="' + p + '">' : "").replace("</1>", p ? "</a>" : "")
            .replace("<2>", t ? '<a href="' + t + '">' : "").replace("</2>", t ? "</a>" : "")
            .replace("<3>", permissionsLink ? '<a href="#permissions">' : "").replace("</3>", permissionsLink ? "</a>" : "")
    }
    // Test hooks.
    function viewForTest(v) { if (v === "reviews") showReviews(); else if (v === "write") showWrite(); else if (v === "request") openRequest(); else view = v }
    function requestStateForTest() { return { blocked: root.blocked, requested: root.requested, justRequested: root.justRequested, failed: root.requestFailed, view: root.view, busy: root.requestBusy } }
    function typeReasonForTest(t) { requestReason.text = t }
    function submitRequestForTest() { root.submitRequest() }
    function scrollForTest(y) { mainFlick.contentY = Math.min(y, Math.max(0, mainFlick.contentHeight - mainFlick.height)) }
    function languagesForTest() { languagesOpen = !languagesOpen }
    function sortMenuForTest() { sortMenu.open() }
    property alias sortMenuForTest_: sortMenu

    onClosed: { view = "main"; history = [] }

    // The keyboard goes along when what it is on is hidden (Qt leaves it
    // there): a view opened from a button starts on its Back, going back
    // returns to that button, and a button that goes hands it to Close. The
    // mouse takes no focus, and a view may take a field of its own.
    property string viewWas: "main"
    property var openedFrom: Object.create(null)
    property ViewHeader head: null
    onViewChanged: {
        const from = viewWas, back = view === "main" || from === "report"
        viewWas = view
        if (!back) openedFrom[view] = contentItem.Window.activeFocusItem
        Qt.callLater(root.takeKeyboardAlong, back ? openedFrom[from] || null : null)
    }
    function takeKeyboardAlong(to) {
        const at = contentItem.Window.activeFocusItem
        if (!opened || !at || at.visible || !isInside(contentItem, at)) return
        const next = to && to.visible ? to : view !== "main" && head ? head.back : heroClose
        next.forceActiveFocus(Qt.OtherFocusReason)
    }

    function isInside(ancestor, item) {
        for (let p = item; p; p = p.parent) if (p === ancestor) return true
        return false
    }
    // The sticky header covers the top of the page once that is scrolled
    // further than the header is high (Teams 26334, 571721: 80 px).
    readonly property int stickyHeight: 80
    readonly property bool stickyShown: mainFlick.contentY > stickyHeight
    function revealIn(flick, item) {
        if (!flick || !item || !isInside(flick.contentItem, item)) return
        const p = item.mapToItem(flick.contentItem, 0, 0)
        const topPad = flick === mainFlick && stickyShown ? stickyHeight + 16 : 16
        const maxY = Math.max(0, flick.contentHeight - flick.height)
        if (p.y < flick.contentY + topPad) flick.contentY = Math.max(0, p.y - topPad)
        else if (p.y + item.height > flick.contentY + flick.height - 16) flick.contentY = Math.min(maxY, p.y + item.height - flick.height + 16)
    }
    // A fact's tile and the footer's "permissions" bring their section right
    // under the sticky header, as Teams' scrollToSection; the focus stays.
    function goToSection(section) {
        const y = section.mapToItem(mainFlick.contentItem, 0, 0).y - stickyHeight
        mainFlick.contentY = Math.max(0, Math.min(y, mainFlick.contentHeight - mainFlick.height))
    }
    function revealFocused(item) {
        if (root.view === "main") revealIn(mainFlick, item)
        else if (root.view === "reviews") revealIn(reviewsFlick, item)
        else if (root.view === "permissions") revealIn(permsFlick, item)
        else if (root.view === "report") revealIn(reportFlick, item)
        else if (root.view === "request") revealIn(requestFlick, item)
        else if (root.view === "write") revealIn(writeFlick, item)
    }

    // Tab leaves a box of several lines, as in a browser (Ctrl+Tab isn't
    // the box's).
    function leaveBox(box, e) {
        if (e.modifiers & Qt.ControlModifier) { e.accepted = false; return }
        const back = e.key === Qt.Key_Backtab || !!(e.modifiers & Qt.ShiftModifier)
        const to = box.nextItemInFocusChain(!back)
        if (to && to !== box) to.forceActiveFocus(back ? Qt.BacktabFocusReason : Qt.TabFocusReason)
    }

    // The footer's sentence (agreement()). Each of its links is a Tab stop
    // of its own, laid over the link's words: a Text only takes clicks.
    component Agreement: Text {
        id: ag
        /// "permissions" is a link too.
        property bool permissionsLink: false
        signal permissions()
        /// The links in order: {name, href, boxes: a rectangle for each line
        /// it runs over}.
        property var links: []
        width: root.width - 2 * root.marginX
        wrapMode: Text.Wrap
        textFormat: Text.StyledText
        linkColor: root.ui.brandLink
        text: root.agreement(ag.permissionsLink)
        font.family: root.ui.font; font.pixelSize: 14; color: root.ui.text
        function follow(link) { if (link === "#permissions") ag.permissions(); else Backends.core.openExternal(link) }
        // Where the links are: Text only says which link is at a point.
        function findLinks() {
            const names = (ag.text.match(/<a [^>]*>.*?<\/a>/g) || []).map(a => a.replace(/<[^>]*>/g, ""))
            const step = ag.contentHeight / Math.max(1, ag.lineCount), runs = []
            for (let line = 0; line < ag.lineCount && names.length > 0; line++) {
                let run = null, first = true
                for (let x = 0; x <= ag.width; x++) {
                    const href = ag.linkAt(x, (line + 0.5) * step)
                    if (run && href !== run.href) run = null
                    if (!href) continue
                    if (!run) { run = { href: href, line: line, first: first, box: { x: x, y: line * step, width: 0, height: step } }; runs.push(run); first = false }
                    run.box.width = x - run.box.x + 1
                }
            }
            // A link that wraps goes on at the start of the next line.
            const out = []
            let over = runs.length - names.length, last = null
            for (const run of runs) {
                if (over > 0 && last && run.first && run.href === last.href && run.line === last.line + 1) { out[out.length - 1].boxes.push(run.box); over-- }
                else if (out.length < names.length) out.push({ name: names[out.length], href: run.href, boxes: [run.box] })
                last = run
            }
            if (JSON.stringify(out) !== JSON.stringify(ag.links)) ag.links = out
        }
        Component.onCompleted: Qt.callLater(ag.findLinks)
        onTextChanged: Qt.callLater(ag.findLinks)
        onWidthChanged: Qt.callLater(ag.findLinks)
        onContentSizeChanged: Qt.callLater(ag.findLinks)
        onLinkActivated: link => ag.follow(link)
        HoverHandler { cursorShape: ag.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
        Repeater {
            model: ag.links
            Item {
                id: stop
                required property var modelData
                objectName: "agreement-link"
                x: Math.min(...stop.modelData.boxes.map(b => b.x)); y: stop.modelData.boxes[0].y
                width: Math.max(...stop.modelData.boxes.map(b => b.x + b.width)) - x
                height: stop.modelData.boxes.length * stop.modelData.boxes[0].height
                activeFocusOnTab: true
                Repeater {
                    model: stop.activeFocus ? stop.modelData.boxes : []
                    Rectangle {
                        required property var modelData
                        x: modelData.x - stop.x - 2; y: modelData.y - stop.y - 2
                        width: modelData.width + 4; height: modelData.height + 4
                        radius: 4; color: "transparent"; border.width: 2; border.color: root.ring
                    }
                }
                Keys.onReturnPressed: e => { e.accepted = true; ag.follow(stop.modelData.href) }
                Keys.onEnterPressed: e => { e.accepted = true; ag.follow(stop.modelData.href) }
                Keys.onSpacePressed: e => { e.accepted = true; ag.follow(stop.modelData.href) }
                Accessible.role: Accessible.Link
                Accessible.name: stop.modelData.name
                Accessible.onPressAction: ag.follow(stop.modelData.href)
            }
        }
    }
    // A text link in the brand link colour.
    component LinkText: Text {
        id: lt
        property string url
        signal activated()
        function trigger() { if (lt.url) Backends.core.openExternal(lt.url); lt.activated() }
        font.family: root.ui.font; font.pixelSize: 14
        color: root.ui.brandLink
        font.underline: ltHover.hovered || lt.activeFocus
        Rectangle { visible: lt.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 4; color: "transparent"; border.width: 2; border.color: root.ring }
        HoverHandler { id: ltHover; cursorShape: Qt.PointingHandCursor }
        // On an Item over the words: on the Text itself the page under it
        // takes the press back, and the click is lost.
        // keyboard: the Text around it has the focus, the keys, the role and the name
        Item { anchors.fill: parent; TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: lt.trigger() } }
        activeFocusOnTab: true
        onActiveFocusChanged: if (activeFocus) root.revealFocused(lt)
        Keys.onReturnPressed: e => { e.accepted = true; lt.trigger() }
        Keys.onEnterPressed: e => { e.accepted = true; lt.trigger() }
        Keys.onSpacePressed: e => { e.accepted = true; lt.trigger() }
        Accessible.role: Accessible.Link
        Accessible.name: text
        Accessible.onPressAction: lt.trigger()
    }
    // Teams' secondary (outline) button: 31 tall, radius 4, 14/20 semibold.
    component OutlineButton: Rectangle {
        id: ob
        property string label
        signal clicked()
        width: obText.implicitWidth + 32; height: 31.33; radius: 4
        color: obHover.hovered ? root.ui.menuHover : root.ui.surface
        border.width: 0.67; border.color: obHover.hovered ? root.ui.strokeHover : root.ui.stroke
        Text { id: obText; anchors.centerIn: parent; textFormat: Text.PlainText; text: ob.label; font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.onFill(ob, root.ui.text) }
        Rectangle { visible: ob.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 6; color: "transparent"; border.width: 2; border.color: root.ring }
        HoverHandler { id: obHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: ob.clicked() }
        activeFocusOnTab: true
        onActiveFocusChanged: if (activeFocus) root.revealFocused(ob)
        Keys.onReturnPressed: e => { e.accepted = true; ob.clicked() }
        Keys.onEnterPressed: e => { e.accepted = true; ob.clicked() }
        Keys.onSpacePressed: e => { e.accepted = true; ob.clicked() }
        Accessible.role: Accessible.Button
        Accessible.name: ob.label
        Accessible.onPressAction: ob.clicked()
    }
    component IconButton: Rectangle {
        id: ib
        property string icon
        property string tip
        property int glyph: 20
        signal clicked()
        width: 32; height: 31.33; radius: 4
        color: ibHover.hovered ? root.ui.menuHover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: ib.icon; size: ib.glyph; color: root.ui.onFill(ib, root.ui.textStrong) }
        Rectangle { visible: ib.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 6; color: "transparent"; border.width: 2; border.color: root.ring }
        HoverHandler { id: ibHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: ib.clicked() }
        activeFocusOnTab: true
        onActiveFocusChanged: if (activeFocus) root.revealFocused(ib)
        Keys.onReturnPressed: e => { e.accepted = true; ib.clicked() }
        Keys.onEnterPressed: e => { e.accepted = true; ib.clicked() }
        Keys.onSpacePressed: e => { e.accepted = true; ib.clicked() }
        ToolTip.visible: ibHover.hovered && ib.tip.length > 0
        ToolTip.delay: 500
        ToolTip.text: ib.tip
        Accessible.role: Accessible.Button
        Accessible.name: ib.tip
        Accessible.onPressAction: ib.clicked()
    }
    // An app tile as Teams draws it: a squircle (corner-shape
    // superellipse(2), radius 50%) on #FAFAFA.
    component AppTile: Item {
        id: at
        property string src
        property color background: root.ui.surface
        Rectangle { anchors.fill: parent; color: root.ui.quoteFill }
        Image {
            anchors.fill: parent
            source: { Backends.core.emoticonsVersion; return Backends.core.appPicture(at.src) }
            sourceSize: Qt.size(at.width * 2, at.height * 2)
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            smooth: true
        }
        RoundedCorners { anchors.fill: parent; squircle: true; background: at.background }
    }
    // Five stars, filled up to `value`.
    component StarRow: Row {
        id: sr
        property int value
        property int size: 16
        spacing: 1
        Repeater {
            model: 5
            FluentIcon { required property int index; size: sr.size; name: index < sr.value ? "star-16-filled" : "star-16"; color: root.ui.brand }
        }
        Accessible.role: Accessible.StaticText
        Accessible.name: qsTr("Rating %1 out of 5").arg(sr.value)
    }
    // The rating summary: big average, counts and the 5..1 histogram.
    component RatingSummary: Item {
        id: rs
        property real barWidth: 157
        width: 30 + barWidth + 2; height: 200
        readonly property var r: root.d ? root.d.rating : null
        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: 10
            FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "star-20-filled"; size: 20; color: root.ui.brand }
            Text { textFormat: Text.PlainText; text: rs.r ? rs.r.average : ""; font.family: root.ui.font; font.pixelSize: 28; font.weight: Font.DemiBold; color: root.ui.textStrong; height: 36; verticalAlignment: Text.AlignVCenter }
        }
        Text { y: 40; anchors.horizontalCenter: parent.horizontalCenter; textFormat: Text.PlainText; text: rs.r ? qsTr("%1 ratings").arg(rs.r.count_text) : ""; font.family: root.ui.font; font.pixelSize: 10; color: root.ui.textStrong }
        Text { y: 56; anchors.horizontalCenter: parent.horizontalCenter; textFormat: Text.PlainText; text: qsTr("%1 installs in the last month").arg(root.d ? root.d.installs_text : "0"); font.family: root.ui.font; font.pixelSize: 10; color: root.ui.textStrong }
        Repeater {
            model: 5
            Item {
                required property int index
                y: 85 + index * 20; width: rs.width; height: 12
                readonly property int n: rs.r ? rs.r.stars[index] : 0
                Text { x: 0; textFormat: Text.PlainText; text: 5 - parent.index; font.family: root.ui.font; font.pixelSize: 10; color: root.ui.textStrong; height: 12; verticalAlignment: Text.AlignVCenter }
                FluentIcon { x: 7; y: 1; size: 10; name: "star-12-filled"; color: root.ui.brand }
                Rectangle {
                    x: 28; y: 2; width: rs.barWidth; height: 8; radius: 4; color: root.ui.brandTint
                    Rectangle {
                        height: 8; radius: 4; color: root.ui.brand
                        width: rs.r && rs.r.count > 0 ? parent.width * Math.round(parent.parent.n * 100 / rs.r.count) / 100 : 0
                    }
                }
                Accessible.role: Accessible.StaticText
                Accessible.name: root.stars(5 - index) + " " + (rs.r && rs.r.count > 0 ? Math.round(n * 100 / rs.r.count) : 0) + "%"
            }
        }
    }
    // A review as Teams lists it.
    component ReviewItem: Column {
        id: ri
        property var review
        property bool reportable: false
        spacing: 0
        Text {
            width: parent.width
            textFormat: Text.PlainText
            text: ri.review.title || qsTr("%1 review").arg(root.name)
            wrapMode: Text.Wrap
            font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.text
            lineHeight: 20; lineHeightMode: Text.FixedHeight
        }
        Item { width: 1; height: 10 }
        Row {
            height: 16; spacing: 8
            StarRow { value: ri.review.rating }
            Rectangle { width: 1; height: 12; y: 2; color: root.ui.stroke }
            Text { textFormat: Text.PlainText; text: ri.review.author; height: 16; verticalAlignment: Text.AlignVCenter; font.family: root.ui.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: root.ui.textSecondary }
            Rectangle { width: 1; height: 12; y: 2; color: root.ui.stroke }
            Text { textFormat: Text.PlainText; text: ri.review.when; height: 16; verticalAlignment: Text.AlignVCenter; font.family: root.ui.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: root.ui.textSecondary }
        }
        Item { width: 1; height: 10 }
        Text {
            width: parent.width
            visible: text.length > 0
            textFormat: Text.PlainText
            text: ri.review.content
            wrapMode: Text.Wrap
            font.family: root.ui.font; font.pixelSize: 14; color: root.ui.text
            lineHeight: 20; lineHeightMode: Text.FixedHeight
        }
        Column {
            visible: !!ri.review.developer_reply
            width: parent.width
            topPadding: 8
            Text { text: qsTr("Developer Response"); font.family: root.ui.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: root.ui.textSecondary }
            Text { width: parent.width; textFormat: Text.PlainText; text: ri.review.developer_reply || ""; wrapMode: Text.Wrap; font.family: root.ui.font; font.pixelSize: 14; color: root.ui.text }
        }
        Item { width: 1; height: ri.reportable ? 10 : 0 }
        Rectangle {
            id: hcFill1
            visible: ri.reportable
            width: 103; height: 21; radius: 4
            color: rpHover.hovered ? root.ui.menuHover : "transparent"
            Row {
                x: 3; anchors.verticalCenter: parent.verticalCenter; spacing: 4
                FluentIcon { name: "flag-16"; size: 16; color: root.ui.onFill(hcFill1, root.ui.textStrong) }
                Text { text: qsTr("Report review"); font.family: root.ui.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: root.ui.onFill(hcFill1, root.ui.textStrong) }
            }
            Rectangle { visible: hcFill1.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 6; color: "transparent"; border.width: 2; border.color: root.ring }
            HoverHandler { id: rpHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: root.showReport(ri.review) }
            activeFocusOnTab: true
            onActiveFocusChanged: if (activeFocus) root.revealFocused(hcFill1)
            Keys.onReturnPressed: e => { e.accepted = true; root.showReport(ri.review) }
            Keys.onEnterPressed: e => { e.accepted = true; root.showReport(ri.review) }
            Keys.onSpacePressed: e => { e.accepted = true; root.showReport(ri.review) }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Report review")
            Accessible.onPressAction: root.showReport(ri.review)
        }
    }
    // A sub-view's header: Back, the tile, the app's name and the view.
    component ViewHeader: Rectangle {
        id: vh
        property string subtitle
        readonly property Item back: vhBack
        onVisibleChanged: if (visible) root.head = vh
        readonly property real tileX: Math.max(48, root.marginX)
        width: parent.width; height: 80
        color: "transparent"
        IconButton { id: vhBack; x: Math.max(12, vh.tileX - 42); y: 24; icon: "chevron-left-20"; tip: qsTr("Back"); onClicked: root.back() }
        AppTile { x: vh.tileX; y: 20; width: 40; height: 40; src: root.d ? root.d.icon : "" }
        Text { x: vh.tileX + 50; y: 21; width: Math.max(80, vhClose.x - x - 12); height: 22; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight; textFormat: Text.PlainText; text: root.name; font.family: root.ui.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.ui.text }
        Text { x: vh.tileX + 50; y: 43; width: Math.max(80, vhClose.x - x - 12); elide: Text.ElideRight; textFormat: Text.PlainText; text: vh.subtitle; font.family: root.ui.font; font.pixelSize: 12; color: root.ui.textStrong }
        IconButton { id: vhClose; objectName: "view-header-close"; x: parent.width - root.marginX - 32; y: 24; icon: "dismiss-20"; tip: qsTr("Close"); onClicked: root.close() }
        Rectangle { x: root.ui.highContrast ? 1 : 0; anchors.bottom: parent.bottom; width: parent.width - (root.ui.highContrast ? 2 : 0); height: root.ui.tableBorder; color: root.ui.divider }
    }
    // "Powered by Microsoft AppSource | View Terms".
    // Teams' one sentence (app_details_reviews_powered_by), split at its
    // two links.
    component PoweredBy: Row {
        spacing: 0
        readonly property var parts: (/^([^]*)<0>([^]*)<\/0>([^]*)<1>([^]*)<\/1>([^]*)$/.exec(qsTr("Powered by <0>Microsoft AppSource</0> | <1>View Terms</1>")) || ["", "Powered by ", "Microsoft AppSource", " | ", "View Terms", ""]).slice(1)
        Text { textFormat: Text.PlainText; text: parent.parts[0]; font.family: root.ui.font; font.pixelSize: 14; color: root.ui.textStrong }
        LinkText { textFormat: Text.PlainText; text: parent.parts[1]; url: "https://appsource.microsoft.com/en-us/?exp=ubp8" }
        Text { textFormat: Text.PlainText; text: parent.parts[2]; font.family: root.ui.font; font.pixelSize: 14; color: root.ui.textStrong }
        LinkText { textFormat: Text.PlainText; text: parent.parts[3]; url: "https://learn.microsoft.com/en-us/legal/marketplace/marketplace-terms" }
        Text { visible: text !== ""; textFormat: Text.PlainText; text: parent.parts[4]; font.family: root.ui.font; font.pixelSize: 14; color: root.ui.textStrong }
    }

    contentItem: Item {
        clip: true

        // ---- The main view ----
        Item {
            id: mainView
            anchors.fill: parent
            visible: root.view === "main"

            Flickable {
                id: mainFlick
                objectName: "app-details-flick"
                x: root.ui.highContrast ? 1 : 0; y: root.ui.highContrast ? 1 : 0
                width: parent.width - (root.ui.highContrast ? 2 : 0); height: parent.height - 60 - (root.ui.highContrast ? 1 : 0)
                contentWidth: width
                contentHeight: page.height + 36
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }

                Item {
                    id: page
                    width: mainFlick.width
                    height: moreLike.y + moreLike.height
                    readonly property bool canAdd: !!root.d && (!root.d.installed || root.offerOpen || !!root.addTo)
                    onCanAddChanged: if (!canAdd) Qt.callLater(root.takeKeyboardAlong, null)
                    readonly property bool hasBack: root.history.length > 0 || (!!root.addTo && root.storeBack)
                    readonly property real heroX: root.marginX + (hasBack ? 32 : 0)
                    readonly property real statsX: Math.max(16, root.marginX - 16)
                    readonly property real statsW: Math.min(806, page.width - 2 * statsX)

                    IconButton { visible: page.hasBack; x: root.marginX; y: 24; icon: "chevron-left-20"; tip: qsTr("Back"); onClicked: root.history.length > 0 ? root.back() : root.leaveToStore() }
                    AppTile { id: heroTile; x: page.heroX; y: 24; width: 64; height: 64; src: root.d ? root.d.icon : "" }
                    Text {
                        id: heroName
                        x: page.heroX + 86; y: heroTile.y + 4; height: 29
                        width: Math.max(80, heroClose.x - 12 - x - (agentBadge.visible ? 24 : 0))
                        elide: Text.ElideRight
                        textFormat: Text.PlainText
                        text: root.name
                        font.family: root.ui.font; font.pixelSize: 20; font.weight: Font.DemiBold; color: root.ui.text
                        Accessible.role: Accessible.Heading; Accessible.name: text
                    }
                    // An app with an agent: Teams' sparkle (agent-details-
                    // header-sparkle-icon, 14 px, NeutralForeground1, 10
                    // after the name; not read out).
                    FluentIcon {
                        id: agentBadge
                        objectName: "hero-agent-badge"
                        visible: !!root.d && !!root.d.agent
                        x: heroName.x + Math.min(heroName.implicitWidth, heroName.width) + 10; y: heroName.y + 5.3
                        size: 14; name: "sparkle-20"; color: root.ui.text
                        Accessible.ignored: true
                    }
                    Text { x: page.heroX + 86; y: heroTile.y + 33; width: Math.max(80, heroClose.x - 12 - x); elide: Text.ElideRight; textFormat: Text.PlainText; text: root.d ? root.d.developer : ""; font.family: root.ui.font; font.pixelSize: 12; color: root.ui.textSecondary }
                    Row {
                        visible: page.canAdd
                        x: page.heroX + 86; y: heroTile.y + 74
                        spacing: 8
                        Rectangle {
                            id: hcFill2
                            objectName: "hero-add"
                            height: 32; radius: 4
                            width: root.blocked ? Math.max(96, addLabel.implicitWidth + 24) : 96
                            color: root.blocked && root.requested ? root.ui.pick("#F0F0F0", "#3D3D3D", "#000000") : addTap.pressed ? root.ui.brandPressed : addHover.hovered ? root.ui.brandHover : root.ui.brandFill
                            Text { id: addLabel; anchors.centerIn: parent; textFormat: Text.PlainText; text: root.blocked ? root.requestLabel() : root.d && root.d.installed && !root.addTo ? qsTr("Open") : qsTr("Add"); opacity: root.adding && root.adding.busy ? 0.6 : 1; font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.blocked && root.requested ? root.ui.pick("#BDBDBD", "#5C5C5C", "#3FF23F") : root.ui.onFill(hcFill2, root.ui.textOnBrand) }
                            Rectangle { visible: hcFill2.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 6; color: "transparent"; border.width: 2; border.color: root.ring }
                            HoverHandler { id: addHover; cursorShape: root.blocked && root.requested ? Qt.ArrowCursor : Qt.PointingHandCursor }
                            TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; id: addTap; onTapped: root.addOrOpen() }
                            activeFocusOnTab: true
                            onActiveFocusChanged: if (activeFocus) root.revealFocused(hcFill2)
                            Keys.onReturnPressed: e => { e.accepted = true; root.addOrOpen() }
                            Keys.onEnterPressed: e => { e.accepted = true; root.addOrOpen() }
                            Keys.onSpacePressed: e => { e.accepted = true; root.addOrOpen() }
                            Accessible.role: Accessible.Button; Accessible.name: addLabel.text
                            Accessible.onPressAction: root.addOrOpen()
                        }
                        IconButton { width: 32; height: 32; icon: "share-20"; tip: qsTr("Share"); onClicked: root.shareApp(root.appId) }
                    }
                    IconButton { id: heroClose; objectName: "hero-close"; x: page.width - root.marginX - 32; y: 24; icon: "dismiss-20"; tip: qsTr("Close"); onClicked: root.close() }

                    // A blocked app's bar (Teams' message bar: info, or success
                    // once sent).
                    Rectangle {
                        id: requestBar
                        visible: root.blocked
                        x: root.marginX; y: heroTile.y + 122; width: root.colW
                        height: Math.max(36, barText.implicitHeight + 16); radius: 4
                        readonly property bool success: root.justRequested
                        color: success ? root.ui.pick("#F1FAF1", "#052505", "#000000") : root.ui.pick("#F5F5F5", "#292929", "#000000")
                        border.width: 0.67; border.color: success ? root.ui.pick("#9FD89F", "#107C10", "#FFFFFF") : root.ui.pick("#E0E0E0", "#3D3D3D", "#FFFFFF")
                        FluentIcon { x: 12; y: 10; size: 16; name: requestBar.success ? "checkmark-circle-20-filled" : "info-20-filled"; color: requestBar.success ? root.ui.pick("#107C10", "#54B054", "#FFFFFF") : root.ui.pick("#616161", "#ADADAD", "#FFFFFF") }
                        Text {
                            id: barText
                            x: 36; y: 8; width: parent.width - 48
                            wrapMode: Text.Wrap; textFormat: Text.PlainText
                            text: root.justRequested ? qsTr("Request sent. You’ll be notified when your IT admin has approved or denied it.")
                                : root.requested ? qsTr("Your request is being reviewed. It might take some time for your IT admin to review, but you’ll be notified when it’s approved or denied.")
                                : qsTr("You don't have access to this app. Select Request access then follow your org's guidance on how to get access.")
                            font.family: root.ui.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight; color: root.ui.text
                        }
                        Accessible.role: Accessible.AlertMessage; Accessible.name: barText.text
                    }
                    Rectangle { id: heroRule; x: root.marginX; y: root.blocked ? requestBar.y + requestBar.height + 16 : page.canAdd ? 180 : 148; width: root.colW; height: 1; color: root.ui.quoteBorder }

                    // Stats: rating, installs, agent (when present), Works in, pricing.
                    Row {
                        id: stats
                        objectName: "app-stats"
                        x: page.statsX; y: heroRule.y + 13
                        readonly property var items: {
                            if (!root.d) return []
                            const out = []
                            if (root.d.rating.count > 0) out.push({ kind: "rating", value: root.d.rating.average, lines: [qsTr("%1 ratings").arg(root.d.rating.count_text)].concat(root.d.reviews_count > 1 ? [qsTr("%1 reviews").arg(root.d.reviews_count_text)] : []) })
                            out.push({ kind: "installs", value: root.d.installs_text, lines: [qsTr("Installs in the last month")] })
                            if (root.d.agent) out.push({ kind: "agent", value: "", lines: [qsTr("Includes an agent and uses AI")] })
                            out.push({ kind: "works", value: qsTr("Works in"), lines: [root.d.works_in] })
                            out.push({ kind: "pricing", value: root.d.pricing_label, lines: [root.d.pricing_sublabel] })
                            return out
                        }
                        visible: items.length >= 3
                        // (Teams 26304: the tiles share 806 evenly at 900 wide,
                        // each 100 wide in the middle of its share and as tall as
                        // its text.)
                        Repeater {
                            model: stats.items
                            Item {
                                id: statTile
                                objectName: "stat-tile"
                                required property var modelData
                                required property int index
                                width: page.statsW / Math.max(1, stats.items.length)
                                height: Math.max(63, statCol.implicitHeight + 12)
                                Rectangle { visible: statTile.index > 0; x: 0; y: 20; width: 1; height: 24; color: root.ui.quoteBorder }
                                Column {
                                    id: statCol
                                    width: Math.min(100, Math.max(64, statTile.width - 8))
                                    x: (statTile.width - width) / 2; y: 6
                                    Row {
                                        anchors.horizontalCenter: statCol.horizontalCenter
                                        height: 20; spacing: 4
                                        FluentIcon { visible: statTile.modelData.kind === "rating" || statTile.modelData.kind === "agent"; anchors.verticalCenter: parent.verticalCenter; name: statTile.modelData.kind === "agent" ? "sparkle-20" : "star-16"; size: 16; color: root.ui.textSecondary }
                                        Text { visible: text !== ""; textFormat: Text.PlainText; text: statTile.modelData.value; height: 20; font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.textSecondary }
                                    }
                                    Item { width: 1; height: 4 }
                                    Repeater {
                                        model: statTile.modelData.lines
                                        Text {
                                            required property string modelData
                                            width: Math.min(75, statCol.width); anchors.horizontalCenter: statCol.horizontalCenter
                                            horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
                                            textFormat: Text.PlainText
                                            text: modelData; font.family: root.ui.font; font.pixelSize: 10; font.weight: Font.DemiBold; color: root.ui.textSecondary
                                            lineHeight: 14; lineHeightMode: Text.FixedHeight
                                        }
                                    }
                                }
                                // Teams' tiles are buttons scrolling to their section
                                // (571721 t6): rating (and installs, with a rating) to
                                // Reviews, agent and Works in to Capabilities, pricing
                                // to Details.
                                readonly property Item target: statTile.modelData.kind === "rating" || (statTile.modelData.kind === "installs" && reviewsHead.shown) ? reviewsHead
                                    : statTile.modelData.kind === "agent" || statTile.modelData.kind === "works" ? (caps.visible ? caps : null)
                                    : statTile.modelData.kind === "pricing" ? detailsSec : null
                                function go() { if (target) root.goToSection(target) }
                                HoverHandler { cursorShape: statTile.target ? Qt.PointingHandCursor : Qt.ArrowCursor }
                                TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; enabled: !!statTile.target; onTapped: statTile.go() }
                                activeFocusOnTab: !!target || statTile.activeFocus
                                onActiveFocusChanged: if (activeFocus) root.revealFocused(statTile)
                                Keys.onReturnPressed: e => { if (statTile.target) { e.accepted = true; statTile.go() } }
                                Keys.onEnterPressed: e => { if (statTile.target) { e.accepted = true; statTile.go() } }
                                Keys.onSpacePressed: e => { if (statTile.target) { e.accepted = true; statTile.go() } }
                                Rectangle { visible: statTile.activeFocus; x: statCol.x - 2; y: 0; width: statCol.width + 4; height: statTile.height; radius: 4; color: "transparent"; border.width: 2; border.color: root.ring }
                                Accessible.role: target ? Accessible.Button : Accessible.StaticText
                                Accessible.name: [statTile.modelData.value].concat(statTile.modelData.lines).filter(x => !!x).join(" ")
                                Accessible.onPressAction: go()
                            }
                        }
                    }

                    // The screenshots carousel (Teams 26304: 24 under the tiles,
                    // the short description 36 under the dots).
                    AppScreenshots {
                        id: shots
                        th: root.ui
                        appName: root.name
                        x: root.marginX; y: stats.y + stats.height + 24
                        width: root.colW
                        shots: root.d && root.d.screenshots ? root.d.screenshots : []
                        onFocusedItem: item => root.revealFocused(item)
                    }

                    Text {
                        id: shortDesc
                        objectName: "app-short-desc"
                        x: root.marginX; y: shots.visible ? shots.y + shots.height + 36 : stats.visible ? stats.y + stats.height + 24 : heroRule.y + 24
                        width: root.colW; height: Math.max(36, implicitHeight)
                        wrapMode: Text.Wrap
                        verticalAlignment: Text.AlignVCenter
                        textFormat: Text.PlainText
                        text: root.d ? root.d.short_description : ""
                        font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.text
                        Accessible.role: Accessible.Heading; Accessible.name: text
                    }
                    Text {
                        id: longDesc
                        objectName: "app-long-desc"
                        x: root.marginX; y: shortDesc.y + shortDesc.height + 8; width: root.colW
                        wrapMode: Text.Wrap
                        textFormat: Text.RichText
                        text: root.d ? root.ui.linkCss(linkColor) + root.d.description : ""
                        font.family: root.ui.font; font.pixelSize: 14; color: root.ui.textStrong
                        lineHeight: 20; lineHeightMode: Text.FixedHeight
                        linkColor: root.ui.brandLink
                        onLinkActivated: link => Backends.core.openExternal(link)
                    }

                    // Capabilities in Teams.
                    Rectangle {
                        id: caps
                        objectName: "app-caps"
                        visible: !!root.d && root.d.capabilities.length > 0
                        x: root.marginX; y: longDesc.y + longDesc.height + 48; width: root.colW
                        height: visible ? 62 + 1 + capList.height + 16 : 0
                        radius: 12; color: root.ui.quoteFill
                        border.width: root.ui.highContrast ? 1 : 0; border.color: root.ui.transparentStroke
                        Text { x: 16; height: 62; verticalAlignment: Text.AlignVCenter; text: qsTr("Capabilities in Teams"); font.family: root.ui.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.ui.text }
                        Rectangle { x: 16; y: 62; width: parent.width - 32; height: 1; color: root.ui.divider }
                        Column {
                            id: capList
                            x: 18; y: 79; width: parent.width - 36
                            spacing: 16
                            Repeater {
                                model: root.d ? root.d.capabilities : []
                                Item { id: itemDel2;
                                    required property var modelData
                                    width: capList.width; height: 44
                                    FluentIcon { y: 2; name: itemDel2.modelData.icon; size: 20; color: root.ui.textStrong }
                                    Text { x: 32; width: parent.width - 32; elide: Text.ElideRight; textFormat: Text.PlainText; text: itemDel2.modelData.title; font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.text; height: 20 }
                                    Text { x: 32; y: 24; width: parent.width - 32; textFormat: Text.PlainText; text: itemDel2.modelData.description; font.family: root.ui.font; font.pixelSize: 12; color: root.ui.textStrong; height: 20; elide: Text.ElideRight }
                                }
                            }
                        }
                    }

                    // Reviews (only for apps with ratings).
                    Item {
                        id: reviewsHead
                        readonly property bool shown: !!root.d && root.d.rating.count > 0
                        x: root.marginX; y: caps.y + caps.height + 13; width: root.colW
                        height: shown ? Math.max(rightCol.y + rightCol.height, 302) : 0
                        visible: shown
                        Text { height: 22; text: qsTr("Reviews"); font.family: root.ui.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.ui.text }
                        PoweredBy { y: 42 }
                        RatingSummary { x: reviewsHead.width >= 720 ? 32 : 8; y: 114 }
                        Column {
                            id: rightCol
                            x: reviewsHead.width >= 720 ? 264 : 228; y: 82; width: Math.max(200, reviewsHead.width - x)
                            spacing: 20
                            readonly property var list: root.bestReviews
                            Repeater {
                                model: rightCol.list.slice(0, 2)
                                ReviewItem { required property var modelData; width: rightCol.width; review: modelData }
                            }
                            // Teams' empty state, until reviews come.
                            Column {
                                visible: rightCol.list.length === 0
                                width: rightCol.width
                                spacing: 4
                                Text { anchors.horizontalCenter: parent.horizontalCenter; text: qsTr("Be the first to write a review"); font.family: root.ui.font; font.pixelSize: 14; font.bold: true; color: root.ui.text }
                                Text { anchors.horizontalCenter: parent.horizontalCenter; text: qsTr("Share your experience to help others learn about this app."); font.family: root.ui.font; font.pixelSize: 12; color: root.ui.text }
                                Item { width: 1; height: 8 }
                                OutlineButton { anchors.horizontalCenter: parent.horizontalCenter; label: qsTr("Write a review"); onClicked: root.showWrite() }
                            }
                            Row {
                                visible: rightCol.list.length > 0
                                spacing: 10
                                OutlineButton { label: qsTr("Write a review"); onClicked: root.showWrite() }
                                OutlineButton { label: qsTr("See all reviews"); onClicked: root.showReviews() }
                            }
                        }
                    }

                    // Permissions overview.
                    Item {
                        id: perms
                        x: root.marginX; y: reviewsHead.y + reviewsHead.height + (reviewsHead.shown ? 49 : 13); width: root.colW
                        visible: !!root.d && root.d.permissions.length > 0
                        height: visible ? 46 + permCards.height : 0
                        Text { height: 26; verticalAlignment: Text.AlignVCenter; text: qsTr("Permissions overview"); font.family: root.ui.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.ui.text }
                        LinkText { anchors.right: parent.right; height: 20; y: 3; text: qsTr("View detailed permissions"); color: root.ui.brand; onActivated: root.view = "permissions" }
                        Row {
                            id: permCards
                            y: 46; spacing: 20
                            readonly property real cardW: Math.floor((perms.width - 20) / 2)
                            Repeater {
                                model: root.d ? root.d.permissions : []
                                Rectangle { id: rectangleDel1;
                                    required property var modelData
                                    width: permCards.cardW; height: Math.max(120, 80 + modelData.groups.length * 28 + 12)
                                    radius: 12; color: root.ui.quoteFill
                                    border.width: root.ui.highContrast ? 1 : 0; border.color: root.ui.transparentStroke
                                    Rectangle {
                                        id: hcFill3
                                        x: 20; y: 20; width: parent.width - 40; height: 27; radius: 4
                                        color: phHover.hovered ? root.ui.menuHover : "transparent"
                                        Text { x: 1; width: parent.width - 24; elide: Text.ElideRight; height: 24; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: rectangleDel1.modelData.title; font.family: root.ui.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.ui.onFill(hcFill3, root.ui.text) }
                                        FluentIcon { x: parent.width - 21; y: 6; name: "chevron-right-16"; size: 14; color: root.ui.onFill(hcFill3, root.ui.textStrong) }
                                        Rectangle { visible: hcFill3.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 6; color: "transparent"; border.width: 2; border.color: root.ring }
                                        HoverHandler { id: phHover; cursorShape: Qt.PointingHandCursor }
                                        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: root.view = "permissions" }
                                        activeFocusOnTab: true
                                        onActiveFocusChanged: if (activeFocus) root.revealFocused(hcFill3)
                                        Keys.onReturnPressed: e => { e.accepted = true; root.view = "permissions" }
                                        Keys.onEnterPressed: e => { e.accepted = true; root.view = "permissions" }
                                        Keys.onSpacePressed: e => { e.accepted = true; root.view = "permissions" }
                                        Accessible.role: Accessible.Button; Accessible.name: rectangleDel1.modelData.title
                                        Accessible.onPressAction: root.view = "permissions"
                                    }
                                    Rectangle { x: 20; y: 59; width: parent.width - 40; height: 1; color: root.ui.divider }
                                    Column {
                                        id: permGroupsCol
                                        x: 20; y: 80; width: parent.width - 40; spacing: 8
                                        Repeater {
                                            model: rectangleDel1.modelData.groups
                                            Row { id: rowDel1;
                                                required property var modelData
                                                width: permGroupsCol.width; spacing: 4
                                                FluentIcon { name: rowDel1.modelData.icon === "ost" ? "" : rowDel1.modelData.icon + "-20"; visible: rowDel1.modelData.icon !== "ost"; size: 20; color: root.ui.text }
                                                Image { visible: rowDel1.modelData.icon === "ost"; source: "../assets/logo.png"; width: 20; height: 20; sourceSize: Qt.size(40, 40) }
                                                Text { width: Math.max(40, rowDel1.width - 24); elide: Text.ElideRight; textFormat: Text.PlainText; text: rowDel1.modelData.title; height: 20; font.family: root.ui.font; font.pixelSize: 14; color: root.ui.text }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Details.
                    Item {
                        id: detailsSec
                        x: root.marginX; y: perms.y + perms.height + 60; width: root.colW
                        height: langCell.y + langCell.height
                        readonly property real cellW: Math.min(244, Math.floor((width - 32) / 3))
                        readonly property real stepX: width >= 771 ? 263 : cellW + 16
                        Text { height: 22; text: qsTr("Details"); font.family: root.ui.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.ui.text }
                        Column {
                            y: 42; width: detailsSec.cellW; spacing: 8
                            visible: !!root.d && !!root.d.developer && !!root.d.developer_url
                            Text { text: qsTr("Created by"); font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.text }
                            LinkText { width: parent.width; elide: Text.ElideRight; textFormat: Text.PlainText; text: root.d ? root.d.developer : ""; url: root.d ? root.d.developer_url : "" }
                        }
                        Column {
                            x: detailsSec.stepX; y: 42; width: detailsSec.cellW; spacing: 8
                            Text { text: qsTr("Version"); font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.text }
                            Text { width: parent.width; elide: Text.ElideRight; textFormat: Text.PlainText; text: root.d ? root.d.version : ""; font.family: root.ui.font; font.pixelSize: 14; color: root.ui.text }
                        }
                        Column {
                            x: detailsSec.width >= 771 ? 527 : detailsSec.stepX * 2; y: 42; width: detailsSec.cellW; spacing: 8
                            Text { text: qsTr("Pricing"); font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.text }
                            Text { width: parent.width; wrapMode: Text.Wrap; textFormat: Text.PlainText; text: root.d ? root.d.pricing_details : ""; font.family: root.ui.font; font.pixelSize: 14; color: root.ui.text }
                        }
                        Column {
                            id: langCell
                            y: 113; width: detailsSec.cellW; spacing: 8
                            visible: !!root.d && root.d.languages.length > 0
                            readonly property var all: root.d ? root.d.languages : []
                            Text { text: qsTr("Languages"); font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.text }
                            Text {
                                width: langCell.width; wrapMode: Text.Wrap
                                textFormat: Text.PlainText
                                text: {
                                    const a = langCell.all
                                    if (a.length <= 1) return a[0] || ""
                                    if (root.languagesOpen) return a.length === 2 ? qsTr("%1 and %2").arg(a[0]).arg(a[1]) : qsTr("%1, and %2").arg(a.slice(0, -1).join(", ")).arg(a[a.length - 1])
                                    return qsTr("%1 and").arg(root.d.language_first)
                                }
                                font.family: root.ui.font; font.pixelSize: 14; color: root.ui.text
                                lineHeight: 20; lineHeightMode: Text.FixedHeight
                            }
                            Row {
                                visible: langCell.all.length > 1
                                spacing: 0
                                LinkText { textFormat: Text.PlainText; text: root.languagesOpen ? qsTr("See less") : qsTr("%1 more").arg(langCell.all.length - 1); onActivated: root.languagesOpen = !root.languagesOpen }
                                FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: root.languagesOpen ? "chevron-up-16" : "chevron-down-16"; size: 14; color: root.ui.brandLink }
                            }
                        }
                    }

                    // More like this.
                    Item {
                        id: moreLike
                        x: root.marginX; y: detailsSec.y + detailsSec.height + 52; width: root.colW
                        visible: root.similar.length > 0
                        height: visible ? 42 + Math.ceil(root.similar.length / 2) * 100 - 16 : 0
                        readonly property real cardW: Math.floor((width - 16) / 2)
                        Text { height: 22; text: qsTr("More like this"); font.family: root.ui.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.ui.text }
                        Grid {
                            y: 42; columns: 2; columnSpacing: 16; rowSpacing: 16
                            Repeater {
                                model: root.similar
                                Rectangle {
                                    id: hcFill4
                                    required property var modelData
                                    width: moreLike.cardW; height: 84; radius: 8
                                    color: mlHover.hovered ? root.ui.menuHover : root.ui.surface
                                    border.width: 0.67; border.color: root.ui.quoteBorder
                                    AppTile { x: 16; y: 16; width: 52; height: 52; src: hcFill4.modelData.icon; background: parent.color }
                                    Text { x: 80; y: 23; width: parent.width - 96; textFormat: Text.PlainText; text: hcFill4.modelData.name; elide: Text.ElideRight; font.family: root.ui.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.ui.onFill(hcFill4, root.ui.text) }
                                    Text { x: 80; y: 45; width: parent.width - 96; textFormat: Text.PlainText; text: hcFill4.modelData.short; elide: Text.ElideRight; font.family: root.ui.font; font.pixelSize: 12; color: root.ui.onFill(hcFill4, root.ui.textSecondary) }
                                    Rectangle { visible: hcFill4.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 10; color: "transparent"; border.width: 2; border.color: root.ring }
                                    HoverHandler { id: mlHover; cursorShape: Qt.PointingHandCursor }
                                    TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: root.openSimilar(hcFill4.modelData.id) }
                                    activeFocusOnTab: true
                                    onActiveFocusChanged: if (activeFocus) root.revealFocused(hcFill4)
                                    Keys.onReturnPressed: e => { e.accepted = true; root.openSimilar(hcFill4.modelData.id) }
                                    Keys.onEnterPressed: e => { e.accepted = true; root.openSimilar(hcFill4.modelData.id) }
                                    Keys.onSpacePressed: e => { e.accepted = true; root.openSimilar(hcFill4.modelData.id) }
                                    Accessible.role: Accessible.Button; Accessible.name: modelData.name + ", " + modelData.short
                                    Accessible.onPressAction: root.openSimilar(hcFill4.modelData.id)
                                }
                            }
                        }
                    }
                }
            }

            // The sticky header, once the hero has scrolled away.
            Rectangle {
                x: root.ui.highContrast ? 1 : 0; y: root.ui.highContrast ? 1 : 0
                width: parent.width - (root.ui.highContrast ? 2 : 0); height: root.stickyHeight - (root.ui.highContrast ? 1 : 0)
                radius: root.ui.highContrast ? 7 : 8
                color: root.ui.surface
                visible: root.stickyShown
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 8; color: root.ui.surface }
                IconButton { visible: page.hasBack; x: root.marginX; y: 24; icon: "chevron-left-20"; tip: qsTr("Back"); onClicked: root.history.length > 0 ? root.back() : root.leaveToStore() }
                AppTile { id: stickyTile; x: root.marginX + (page.hasBack ? 42 : 0); y: 20; width: 40; height: 40; src: root.d ? root.d.icon : "" }
                Text { x: stickyTile.x + 50; y: 29; width: Math.max(80, (page.canAdd ? hcFill5.x : stickyClose.x) - x - 12); height: 22; elide: Text.ElideRight; textFormat: Text.PlainText; text: root.name; font.family: root.ui.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.ui.text }
                Rectangle {
                    id: hcFill5
                    visible: page.canAdd
                    width: root.blocked ? Math.max(96, addLabel2.implicitWidth + 24) : 96; x: stickyClose.x - 8 - width; y: 24; height: 32; radius: 4
                    color: root.blocked && root.requested ? root.ui.pick("#F0F0F0", "#3D3D3D", "#000000") : addTap2.pressed ? root.ui.brandPressed : addHover2.hovered ? root.ui.brandHover : root.ui.brandFill
                    Text { id: addLabel2; anchors.centerIn: parent; textFormat: Text.PlainText; text: root.blocked ? root.requestLabel() : root.d && root.d.installed && !root.addTo ? qsTr("Open") : qsTr("Add"); font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.blocked && root.requested ? root.ui.pick("#BDBDBD", "#5C5C5C", "#3FF23F") : root.ui.onFill(hcFill5, root.ui.textOnBrand) }
                    Rectangle { visible: hcFill5.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 6; color: "transparent"; border.width: 2; border.color: root.ring }
                    HoverHandler { id: addHover2; cursorShape: root.blocked && root.requested ? Qt.ArrowCursor : Qt.PointingHandCursor }
                    TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; id: addTap2; onTapped: root.addOrOpen() }
                    activeFocusOnTab: true
                    Keys.onReturnPressed: e => { e.accepted = true; root.addOrOpen() }
                    Keys.onEnterPressed: e => { e.accepted = true; root.addOrOpen() }
                    Keys.onSpacePressed: e => { e.accepted = true; root.addOrOpen() }
                    Accessible.role: Accessible.Button; Accessible.name: addLabel2.text
                    Accessible.onPressAction: root.addOrOpen()
                }
                IconButton { id: stickyClose; objectName: "sticky-close"; x: parent.width - root.marginX - 32; y: 24; icon: "dismiss-20"; tip: qsTr("Close"); onClicked: root.close() }
                Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: root.ui.tableBorder; color: root.ui.divider }
                // Teams' scroll progress.
                Rectangle {
                    y: parent.height - 3; height: 2; color: root.ui.brand
                    width: parent.width * Math.min(1, mainFlick.contentY / Math.max(1, mainFlick.contentHeight - mainFlick.height))
                }
            }

            // Footer: terms and privacy.
            Rectangle {
                anchors.bottom: parent.bottom; width: parent.width; height: 60
                color: "transparent"
                Rectangle { x: root.ui.highContrast ? 1 : 0; width: parent.width - (root.ui.highContrast ? 2 : 0); height: root.ui.tableBorder; color: root.ui.divider }
                Agreement {
                    objectName: "agreement"
                    x: root.marginX; anchors.verticalCenter: parent.verticalCenter
                    permissionsLink: true
                    onPermissions: root.goToSection(perms)
                }
            }

            // Loading and failure.
            Text {
                anchors.centerIn: parent
                visible: !root.d
                text: root.info && root.info.error ? qsTr("You can't view this app right now.") : ""
                font.family: root.ui.font; font.pixelSize: 14; color: root.ui.textSecondary
            }
            BusyIndicator { anchors.centerIn: parent; running: !root.d && !(root.info && root.info.error); visible: running }
        }

        // ---- All reviews ----
        Item {
            id: reviewsView
            anchors.fill: parent
            visible: root.view === "reviews"
            readonly property bool compact: width < 820
            readonly property real listX: compact ? 268 : 325
            readonly property real listW: Math.max(240, width - listX - root.marginX)
            ViewHeader { subtitle: qsTr("Reviews") }
            RatingSummary { id: allRatingSummary; x: root.marginX; y: 122; barWidth: reviewsView.compact ? 176 : 221 }
            OutlineButton { x: allRatingSummary.x + Math.round((allRatingSummary.width - width) / 2); y: 379; label: qsTr("Write a review"); onClicked: root.showWrite() }
            Text {
                x: reviewsView.listX; y: 102; height: 20
                textFormat: Text.PlainText
                text: root.revs && root.revs.count !== undefined ? qsTr("%n reviews", "", root.revs.count) : ""
                font.family: root.ui.font; font.pixelSize: 14; font.bold: true; color: root.ui.text
            }
            Rectangle {
                id: sortButton
                x: parent.width - root.marginX - width; y: 96; width: 96; height: 31.33; radius: 4
                color: sbHover.hovered || sortMenu.opened ? root.ui.menuHover : "transparent"
                Row {
                    anchors.centerIn: parent; spacing: 6
                    FluentIcon { name: "arrow-sort-20"; size: 20; color: root.ui.onFill(sortButton, root.ui.textStrong) }
                    Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Sort"); font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.onFill(sortButton, root.ui.textStrong) }
                }
                Rectangle { visible: sortButton.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 6; color: "transparent"; border.width: 2; border.color: root.ring }
                HoverHandler { id: sbHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: sortMenu.open() }
                activeFocusOnTab: true
                Keys.onReturnPressed: e => { e.accepted = true; sortMenu.open() }
                Keys.onEnterPressed: e => { e.accepted = true; sortMenu.open() }
                Keys.onSpacePressed: e => { e.accepted = true; sortMenu.open() }
                Accessible.role: Accessible.Button; Accessible.name: qsTr("Sort")
                Accessible.onPressAction: sortMenu.open()
                MenuPopup {
                    id: sortMenu
                    x: sortButton.width - implicitWidth; y: sortButton.height + 20
                    readonly property var keys: ["recent", "highest", "lowest"]
                    items: [
                        { label: qsTr("Most recent"), icon: "calendar-ltr-20", endCheck: root.sort === "recent" },
                        { label: qsTr("Highest rating"), icon: "star-20", endCheck: root.sort === "highest" },
                        { label: qsTr("Lowest rating"), icon: "star-20", endCheck: root.sort === "lowest" }
                    ]
                    onPicked: i => root.sortReviews(keys[i])
                }
            }
            Rectangle { x: reviewsView.listX; y: 133; width: reviewsView.listW; height: 1; color: root.ui.divider }
            Flickable {
                id: reviewsFlick
                x: reviewsView.listX; y: 152; width: reviewsView.listW + 16; height: parent.height - 152 - 61
                contentHeight: reviewList.height + 24
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                // Teams loads the next page as you reach the end.
                onContentYChanged: if (root.revs && root.revs.more && contentY + height > contentHeight - 200 && !pageTimer.running) { pageTimer.start(); Backends.appHost.appReviewsLoad(root.appId, root.sort, 10, true) }
                Timer { id: pageTimer; interval: 800 }
                Column {
                    id: reviewList
                    width: reviewsView.listW
                    spacing: 36
                    Repeater {
                        model: root.revs && root.revs.sort === root.sort ? (root.revs.reviews || []) : []
                        ReviewItem { required property var modelData; width: reviewList.width; review: modelData; reportable: modelData.author !== "You" }
                    }
                    Text {
                        visible: !!root.revs && root.revs.count === 0
                        text: qsTr("No results found"); font.family: root.ui.font; font.pixelSize: 14; color: root.ui.textSecondary
                    }
                }
            }
            Rectangle {
                anchors.bottom: parent.bottom; width: parent.width; height: 61
                color: "transparent"
                Rectangle { x: root.ui.highContrast ? 1 : 0; width: parent.width - (root.ui.highContrast ? 2 : 0); height: root.ui.tableBorder; color: root.ui.divider }
                PoweredBy { x: root.marginX; y: 21 }
            }
        }

        // ---- Permissions ----
        Item {
            anchors.fill: parent
            visible: root.view === "permissions"
            ViewHeader { subtitle: qsTr("Permissions") }
            Flickable {
                id: permsFlick
                y: 80; width: parent.width; height: parent.height - 80 - 60
                contentWidth: width
                contentHeight: permL2.height + 24
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                Column {
                    id: permL2
                    x: root.marginX; y: 12; width: root.colW; spacing: 20
                    Repeater {
                        model: root.d ? root.d.permissions : []
                        Rectangle { id: rectangleDel2;
                            required property var modelData
                            width: permL2.width; height: l2Groups.y + l2Groups.height + 36
                            radius: 12; color: root.ui.quoteFill
                            border.width: root.ui.highContrast ? 1 : 0; border.color: root.ui.transparentStroke
                            Text { x: 20; y: 20; width: parent.width - 40; elide: Text.ElideRight; height: 26; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: rectangleDel2.modelData.title; font.family: root.ui.font; font.pixelSize: 18; font.weight: Font.DemiBold; color: root.ui.text }
                            Rectangle { x: 20; y: 66; width: parent.width - 40; height: 1; color: root.ui.divider }
                            Column {
                                id: l2Groups
                                x: 44; y: 95; width: parent.width - 64; spacing: 20
                                Repeater {
                                    model: rectangleDel2.modelData.groups
                                    Column { id: columnDel1;
                                        required property var modelData
                                        width: l2Groups.width; spacing: 4
                                        Item {
                                            width: columnDel1.width; height: 24
                                            FluentIcon { visible: columnDel1.modelData.icon !== "ost"; y: 4; name: columnDel1.modelData.icon === "cursor-click" ? "cursor-click-20" : (columnDel1.modelData.icon === "ost" ? "" : columnDel1.modelData.icon + "-16"); size: 16; color: root.ui.textStrong }
                                            Image { visible: columnDel1.modelData.icon === "ost"; y: 4; source: "../assets/logo.png"; width: 16; height: 16; sourceSize: Qt.size(32, 32) }
                                            Text { x: 24; width: parent.width - 24; elide: Text.ElideRight; height: 24; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: columnDel1.modelData.title; font.family: root.ui.font; font.pixelSize: 16; font.weight: Font.DemiBold; color: root.ui.textStrong }
                                        }
                                        Repeater {
                                            model: columnDel1.modelData.items
                                            Text {
                                                required property string modelData
                                                x: 24; width: columnDel1.width - 24; wrapMode: Text.Wrap
                                                textFormat: Text.PlainText
                                                text: modelData; font.family: root.ui.font; font.pixelSize: 14; color: root.ui.textStrong
                                                lineHeight: 24; lineHeightMode: Text.FixedHeight
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Rectangle {
                anchors.bottom: parent.bottom; width: parent.width; height: 60
                color: "transparent"
                Rectangle { x: root.ui.highContrast ? 1 : 0; width: parent.width - (root.ui.highContrast ? 2 : 0); height: root.ui.tableBorder; color: root.ui.divider }
                Agreement {
                    objectName: "agreement-permissions"
                    x: root.marginX; anchors.verticalCenter: parent.verticalCenter
                }
            }
        }

        // ---- Report review (Teams' reasons, sent to AppSource) ----
        Item {
            anchors.fill: parent
            visible: root.view === "report"
            ViewHeader { subtitle: qsTr("Report review") }
            Flickable {
                id: reportFlick
                y: 80; width: parent.width; height: parent.height - 80 - 61
                contentWidth: width
                contentHeight: reportCol.height + 48
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                Column {
                    id: reportCol
                    x: root.marginX; y: 24; width: root.colW
                    Text { width: parent.width; wrapMode: Text.Wrap; height: Math.max(22, implicitHeight); text: qsTr("Provide a reason for reporting this review"); font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.text }
                    Item { width: 1; height: 18 }
                    // Teams' radio group: one Tab stop, the arrows choose, round.
                    RovingColumn {
                        id: reasons
                        width: parent.width
                        wrap: true
                        items: Array.from({ length: reasonRep.count }, (_, i) => reasonRep.itemAt(i) ? reasonRep.itemAt(i).children[0] : null)
                        Repeater {
                            id: reasonRep
                            model: [["OffensiveContent", qsTr("Offensive content")], ["SpamAndAdvertising", qsTr("Spam or advertising")], ["InvalidReview", qsTr("Invalid review")], ["Other", qsTr("Other")]]
                            Column { id: columnDel2;
                                required property var modelData
                                required property int index
                                readonly property bool on: root.reportReason === modelData[0]
                                width: reportCol.width
                                Item {
                                    id: reportRadio
                                    objectName: "report-reason-" + columnDel2.index
                                    readonly property bool chosen: columnDel2.on
                                    onChosenChanged: if (chosen) reasons.current = reportRadio
                                    Component.onCompleted: if (chosen) reasons.current = reportRadio
                                    width: columnDel2.width; height: 40
                                    Rectangle {
                                        x: 8; y: 12; width: 16; height: 16; radius: 8
                                        color: "transparent"
                                        border.width: 0.67; border.color: columnDel2.on ? root.ui.brand : root.ui.textSecondary
                                        Rectangle { anchors.centerIn: parent; visible: columnDel2.on; width: 10; height: 10; radius: 5; color: root.ui.brand }
                                    }
                                    Text { x: 32; width: parent.width - 36; elide: Text.ElideRight; height: 40; verticalAlignment: Text.AlignVCenter; textFormat: Text.PlainText; text: columnDel2.modelData[1]; font.family: root.ui.font; font.pixelSize: 14; color: columnDel2.on ? root.ui.text : root.ui.textSecondary }
                                    Rectangle { visible: reportRadio.activeFocus; anchors.fill: parent; radius: 4; color: "transparent"; border.width: 2; border.color: root.ring }
                                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                                    TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: root.reportReason = columnDel2.modelData[0] }
                                    // (Tab lands on the chosen one, so this only chooses by arrow.)
                                    onActiveFocusChanged: if (activeFocus) { root.reportReason = columnDel2.modelData[0]; root.revealFocused(reportRadio) }
                                    Accessible.role: Accessible.RadioButton
                                    Accessible.name: columnDel2.modelData[1]
                                    Accessible.checked: columnDel2.on
                                    Accessible.onPressAction: root.reportReason = columnDel2.modelData[0]
                                }
                                // The comment box sits under the chosen reason.
                                Rectangle {
                                    visible: columnDel2.on
                                    width: columnDel2.width; height: visible ? 120 : 0; radius: 4; color: root.ui.inputFilled; border.color: root.ui.transparentStroke
                                    TextArea {
                                        id: reportArea
                                        anchors.fill: parent
                                        placeholderText: qsTr("Add a comment"); placeholderTextColor: root.ui.textTertiary
                                        wrapMode: TextArea.Wrap; background: null
                                        font.family: root.ui.font; font.pixelSize: 14; color: root.ui.text
                                        text: reportComment.text
                                        onTextChanged: if (reportComment.text !== text) reportComment.text = text
                                        onActiveFocusChanged: if (activeFocus) root.revealFocused(reportArea)
                                        Keys.onTabPressed: e => root.leaveBox(reportArea, e)
                                        Keys.onBacktabPressed: e => root.leaveBox(reportArea, e)
                                    }
                                }
                                Item { visible: columnDel2.on; width: 1; height: 8 }
                            }
                        }
                    }
                    Item { width: 1; height: 20 }
                    Rectangle {
                        id: hcFill6
                        width: 124; height: 31.33; radius: 4
                        function submit() {
                            Backends.appHost.reportAppReview(root.appId, root.reportReview ? root.reportReview.id : "", root.reportReason, reportComment.text)
                            root.view = "reviews"
                        }
                        color: rsTap.pressed ? root.ui.brandPressed : rsHover.hovered ? root.ui.brandHover : root.ui.brandFill
                        Text { anchors.centerIn: parent; text: qsTr("Submit"); font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.onFill(hcFill6, root.ui.textOnBrand) }
                        Rectangle { visible: hcFill6.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 6; color: "transparent"; border.width: 2; border.color: root.ring }
                        HoverHandler { id: rsHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; id: rsTap; onTapped: hcFill6.submit() }
                        activeFocusOnTab: true
                        onActiveFocusChanged: if (activeFocus) root.revealFocused(hcFill6)
                        Keys.onReturnPressed: e => { e.accepted = true; hcFill6.submit() }
                        Keys.onEnterPressed: e => { e.accepted = true; hcFill6.submit() }
                        Keys.onSpacePressed: e => { e.accepted = true; hcFill6.submit() }
                        Accessible.role: Accessible.Button; Accessible.name: qsTr("Submit")
                        Accessible.onPressAction: hcFill6.submit()
                    }
                }
            }
            // The comment, kept while the reason changes.
            TextEdit { id: reportComment; visible: false }
            Rectangle {
                anchors.bottom: parent.bottom; width: parent.width; height: 61
                color: "transparent"
                Rectangle { x: root.ui.highContrast ? 1 : 0; width: parent.width - (root.ui.highContrast ? 2 : 0); height: root.ui.tableBorder; color: root.ui.divider }
                PoweredBy { x: root.marginX; y: 21 }
            }
        }

        // ---- Request access (a blocked app; Teams' request detail page) ----
        Item {
            anchors.fill: parent
            visible: root.view === "request"
            ViewHeader { subtitle: root.d ? root.d.developer : "" }
            Flickable {
                id: requestFlick
                y: 80; width: parent.width; height: parent.height - 80
                contentWidth: width
                contentHeight: requestCol.y + requestCol.height + 24
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                // "Something went wrong." above the form when the request failed.
                Rectangle {
                    id: requestError
                    visible: root.requestFailed
                    x: root.marginX; y: 16; width: root.colW; height: 52; radius: 4
                    color: root.ui.pick("#FDF3F4", "#3B1F22", "#000000")
                    border.width: 0.67; border.color: root.ui.pick("#EEACB2", "#C50F1F", "#FFFFFF")
                    FluentIcon { x: 12; y: 10; size: 16; name: "dismiss-circle-20-filled"; color: root.ui.pick("#C50F1F", "#DC626D", "#FFFFFF") }
                    Text { x: 36; y: 7; textFormat: Text.PlainText; text: qsTr("Something went wrong."); font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.text }
                    Text { x: 36; y: 27; width: parent.width - 80; elide: Text.ElideRight; textFormat: Text.PlainText; text: qsTr("We couldn't submit your request. Please try again."); font.family: root.ui.font; font.pixelSize: 14; color: root.ui.text }
                    IconButton { x: parent.width - 36; y: 10; width: 24; height: 24; icon: "dismiss-20"; tip: qsTr("Close"); onClicked: root.requestFailed = false }
                    Accessible.role: Accessible.AlertMessage; Accessible.name: qsTr("We couldn't submit your request. Please try again.")
                }
                Column {
                    id: requestCol
                    x: root.marginX; y: root.requestFailed ? 84 : 24; width: root.colW
                    spacing: 8
                    Text {
                        width: parent.width; wrapMode: Text.Wrap; textFormat: Text.PlainText
                        text: qsTr("Submit the request for %1 app").arg(root.name)
                        font.family: root.ui.font; font.pixelSize: 20; font.weight: Font.DemiBold; lineHeight: 28; lineHeightMode: Text.FixedHeight; color: root.ui.text
                        Accessible.role: Accessible.Heading; Accessible.name: text
                    }
                    Text {
                        width: parent.width; wrapMode: Text.Wrap; textFormat: Text.PlainText
                        text: qsTr("It will be reviewed by the request approver in your org. You’ll be notified when it’s approved or denied.")
                        font.family: root.ui.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight; color: root.ui.textStrong
                    }
                    Item { width: 1; height: 8 }
                    Text { textFormat: Text.PlainText; text: qsTr("Reason for requesting access (optional)"); font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.text }
                    Rectangle {
                        width: parent.width; height: 96; radius: 4
                        color: root.ui.inputFilled
                        border.width: requestReason.activeFocus ? 2 : 0.67; border.color: requestReason.activeFocus ? root.ui.brand : root.ui.transparentStroke
                        ScrollView {
                            anchors.fill: parent
                            TextArea {
                                id: requestReason
                                leftPadding: 10; topPadding: 6; rightPadding: 10
                                placeholderText: qsTr("This will help with my work")
                                placeholderTextColor: root.ui.textTertiary
                                wrapMode: TextArea.Wrap
                                enabled: !root.requestBusy
                                background: null
                                font.family: root.ui.font; font.pixelSize: 14; color: root.ui.text
                                // Teams' box takes 200 characters.
                                onTextChanged: if (length > 200) remove(200, length)
                                onActiveFocusChanged: if (activeFocus) root.revealFocused(requestReason)
                                Keys.onTabPressed: e => root.leaveBox(requestReason, e)
                                Keys.onBacktabPressed: e => root.leaveBox(requestReason, e)
                                Accessible.name: qsTr("Reason for requesting access (optional)")
                                Accessible.description: qsTr("Maximum %1 characters").arg(200)
                            }
                        }
                    }
                    Text {
                        width: parent.width; horizontalAlignment: Text.AlignRight; textFormat: Text.PlainText
                        text: qsTr("%1/%2").arg(requestReason.length).arg(200)
                        font.family: root.ui.font; font.pixelSize: 12; color: root.ui.textSecondary
                    }
                    Rectangle {
                        id: submitRequestButton
                        width: submitText.implicitWidth + 24 + (root.requestBusy ? 24 : 0); height: 32; radius: 4
                        color: reqSubmitTap.pressed ? root.ui.brandPressed : reqSubmitHover.hovered ? root.ui.brandHover : root.ui.brandFill
                        opacity: root.requestBusy ? 0.8 : 1
                        BusyIndicator { visible: root.requestBusy; running: visible; x: 8; anchors.verticalCenter: parent.verticalCenter; width: 16; height: 16 }
                        Text { id: submitText; x: root.requestBusy ? 32 : 12; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: root.requestBusy ? qsTr("Submitting") : qsTr("Submit request"); font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.onFill(submitRequestButton, root.ui.textOnBrand) }
                        Rectangle { visible: submitRequestButton.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 6; color: "transparent"; border.width: 2; border.color: root.ring }
                        HoverHandler { id: reqSubmitHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; id: reqSubmitTap; onTapped: root.submitRequest() }
                        activeFocusOnTab: true
                        onActiveFocusChanged: if (activeFocus) root.revealFocused(submitRequestButton)
                        Keys.onReturnPressed: e => { e.accepted = true; root.submitRequest() }
                        Keys.onEnterPressed: e => { e.accepted = true; root.submitRequest() }
                        Keys.onSpacePressed: e => { e.accepted = true; root.submitRequest() }
                        Accessible.role: Accessible.Button; Accessible.name: submitText.text
                        Accessible.onPressAction: root.submitRequest()
                    }
                }
            }
        }
        // ---- Write a review ----
        Item {
            anchors.fill: parent
            visible: root.view === "write"
            ViewHeader { subtitle: qsTr("Write a review") }
            Flickable {
                id: writeFlick
                y: 80; width: parent.width; height: parent.height - 80 - 61
                contentWidth: width
                contentHeight: writePage.height
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                Item {
                    id: writePage
                    width: writeFlick.width; height: hcFill8.y + 84
                    Row {
                        x: root.marginX; y: 24; spacing: 0
                        Text { text: qsTr("Rating"); font.family: root.ui.font; font.pixelSize: 12; color: root.ui.textSecondary }
                        Text { text: " *"; font.family: root.ui.font; font.pixelSize: 12; color: root.ui.redForeground3 }
                    }
                    RovingRow {
                        id: starPicker
                        x: root.marginX; y: 48; spacing: 1.5
                        items: [starRep]
                        Repeater {
                            id: starRep
                            model: 5
                            Rectangle { id: rectangleDel3;
                                required property int index
                                width: 28; height: 28; radius: 4
                                color: "transparent"
                                FluentIcon { anchors.fill: parent; size: 28; name: rectangleDel3.index < (starHover.hovered ? root.hoverStar : root.rating) ? "star-28-filled" : "star-28"; color: rectangleDel3.index < (starHover.hovered ? root.hoverStar : root.rating) ? root.ui.brand : root.ui.textStrong }
                                Rectangle { visible: rectangleDel3.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 6; color: "transparent"; border.width: 2; border.color: root.ring }
                                HoverHandler { id: starHover; cursorShape: Qt.PointingHandCursor; onHoveredChanged: if (hovered) root.hoverStar = rectangleDel3.index + 1 }
                                TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; onTapped: root.rating = rectangleDel3.index + 1 }
                                onActiveFocusChanged: if (activeFocus) root.revealFocused(rectangleDel3)
                                Accessible.role: Accessible.RadioButton
                                Accessible.name: root.stars(index + 1)
                                Accessible.checked: root.rating === index + 1
                                Accessible.onPressAction: root.rating = rectangleDel3.index + 1
                            }
                        }
                    }
                    Text { x: root.marginX; y: 96; text: qsTr("Title"); font.family: root.ui.font; font.pixelSize: 12; color: root.ui.textSecondary }
                    Rectangle {
                        x: root.marginX; y: 120; width: root.colW; height: 32; radius: 4; color: root.ui.inputFilled; border.color: root.ui.transparentStroke
                        TextField {
                            id: reviewTitle
                            anchors.fill: parent; leftPadding: 10
                            placeholderText: qsTr("Give your review a title (optional)")
                            placeholderTextColor: root.ui.textTertiary
                            background: null
                            font.family: root.ui.font; font.pixelSize: 14; color: root.ui.text
                            onActiveFocusChanged: if (activeFocus) root.revealFocused(reviewTitle)
                        }
                    }
                    Text { x: root.marginX; y: 172; text: qsTr("Description"); font.family: root.ui.font; font.pixelSize: 12; color: root.ui.textSecondary }
                    Rectangle {
                        x: root.marginX; y: 196; width: root.colW; height: 200; radius: 4; color: root.ui.inputFilled; border.color: root.ui.transparentStroke
                        ScrollView {
                            anchors.fill: parent
                            TextArea {
                                id: reviewBody
                                leftPadding: 10; topPadding: 6
                                placeholderText: qsTr("Share your experience with this app (optional)")
                                placeholderTextColor: root.ui.textTertiary
                                wrapMode: TextArea.Wrap
                                background: null
                                font.family: root.ui.font; font.pixelSize: 14; color: root.ui.text
                                onActiveFocusChanged: if (activeFocus) root.revealFocused(reviewBody)
                                Keys.onTabPressed: e => root.leaveBox(reviewBody, e)
                                Keys.onBacktabPressed: e => root.leaveBox(reviewBody, e)
                            }
                        }
                    }
                    CheckBox {
                        id: publicBox
                        x: root.marginX; y: 404; width: root.colW
                        onActiveFocusChanged: if (activeFocus) root.revealFocused(publicBox)
                        indicator: Rectangle {
                            id: hcFill7
                            x: 8; y: 10; width: 16; height: 16; radius: 2
                            color: publicBox.checked ? root.ui.checkedFill : "transparent"
                            border.width: publicBox.checked ? 0 : 0.67; border.color: root.ui.textSecondary
                            FluentIcon { anchors.centerIn: parent; visible: publicBox.checked; name: "checkmark-12-filled"; size: 12; color: root.ui.onFill(hcFill7, root.ui.textOnBrand) }
                            Rectangle { visible: publicBox.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 4; color: "transparent"; border.width: 2; border.color: root.ring }
                        }
                        contentItem: Column {
                            leftPadding: 32
                            Text { width: Math.max(80, root.colW - 36); wrapMode: Text.Wrap; textFormat: Text.PlainText; text: qsTr("Post my review publicly as %1.").arg(Backends.core.userMail || Backends.core.userName); font.family: root.ui.font; font.pixelSize: 14; color: root.ui.textSecondary }
                            Text { width: Math.max(80, root.colW - 36); wrapMode: Text.Wrap; leftPadding: 4; text: qsTr("(If unchecked, the review will be posted as Anonymous.)"); font.family: root.ui.font; font.pixelSize: 14; color: root.ui.textSecondary }
                        }
                    }
                    Rectangle {
                        id: hcFill8
                        objectName: "review-submit"
                        // (Lower where a long translation wraps.)
                        x: root.marginX; y: Math.max(476, publicBox.y + publicBox.height + 8); width: 124; height: 31.33; radius: 4
                        readonly property bool on: root.rating > 0
                        function submit() {
                            if (!on) return
                            Backends.appHost.postAppReview(root.appId, root.rating, reviewTitle.text, reviewBody.text, !publicBox.checked)
                            root.view = "main"
                        }
                        color: !on ? root.ui.bgDisabled : submitTap.pressed ? root.ui.brandPressed : submitHover.hovered ? root.ui.brandHover : root.ui.checkedFill
                        border.width: !on && root.ui.highContrast ? 1 : 0; border.color: root.ui.disabled
                        Text { anchors.centerIn: parent; text: qsTr("Submit"); font.family: root.ui.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.ui.onFill(hcFill8, hcFill8.on ? root.ui.textOnBrand : root.ui.disabled) }
                        Rectangle { visible: hcFill8.activeFocus; anchors.fill: parent; anchors.margins: -2; radius: 6; color: "transparent"; border.width: 2; border.color: root.ring }
                        HoverHandler { id: submitHover; cursorShape: hcFill8.on ? Qt.PointingHandCursor : Qt.ArrowCursor }
                        TapHandler { gesturePolicy: TapHandler.ReleaseWithinBounds; id: submitTap; enabled: hcFill8.on; onTapped: hcFill8.submit() }
                        activeFocusOnTab: on || hcFill8.activeFocus
                        onActiveFocusChanged: if (activeFocus) root.revealFocused(hcFill8)
                        Keys.onReturnPressed: e => { if (hcFill8.on) { e.accepted = true; hcFill8.submit() } }
                        Keys.onEnterPressed: e => { if (hcFill8.on) { e.accepted = true; hcFill8.submit() } }
                        Keys.onSpacePressed: e => { if (hcFill8.on) { e.accepted = true; hcFill8.submit() } }
                        Accessible.role: Accessible.Button; Accessible.name: qsTr("Submit")
                        Accessible.onPressAction: hcFill8.submit()
                    }
                }
            }
            Rectangle {
                anchors.bottom: parent.bottom; width: parent.width; height: 61
                color: "transparent"
                Rectangle { x: root.ui.highContrast ? 1 : 0; width: parent.width - (root.ui.highContrast ? 2 : 0); height: root.ui.tableBorder; color: root.ui.divider }
                PoweredBy { x: root.marginX; y: 21 }
            }
        }
    }
    property int hoverStar: 0

}
