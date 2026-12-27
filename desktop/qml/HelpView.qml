// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "focus_scroll.mjs" as FocusScroll
import "focus_within.mjs" as FocusWithin
import "key_press.mjs" as KeyPress

// Help (F1, and the Help app): Teams' Help (measured on winpc 2026-11-10:
// the Help app header and help.svc.cloud.microsoft's home) with OST's own
// articles (docs/help, compiled in) in Microsoft's place
// (docs/spec/feedback-and-help.md §4).
// - The header (61): the Help app's 32 px icon at 20, "Help" (18/700) at
//   72, More Help actions (···, 32 x 31.3, 39 from the right): Reload app,
//   About, Share app.
// - The page column: 727 wide, centred (91.5 in at 946). Back (34) and
//   Home (42) then Search help (660 x 40, radius 6, 16 px) at the top.
// - Home: "Help for OST" (22/700); three cards (a 229 x 145 picture, the
//   title 18/700, a 14 px brand link), 249 apart; "Browse all help"
//   (18/700) and Teams' nine categories in a 3 x 3 grid (a 64 px icon at
//   20, the name 14/600 brand 82.6 under it, the description 14 under
//   that, 189 wide; rows 204 apart); "Featured topics" (six links, 14/600
//   brand, with their descriptions, 3 x 2); then Licence | Privacy (12).
// - A category lists its articles; an article shows its text with "Was
//   this information helpful? Yes / No" (to the feedback forms) and "Edit
//   on GitHub"; Search help lists the matching articles.
// By keyboard (TASK-0857), as the web page it stands for: every link and
// button is a Tab stop, in the order they read, the page scrolling along. A
// link opened by Enter or Space takes its page away: the keyboard goes on
// from Previous page, at the top of the new one.
Rectangle {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    color: root.th.surface
    /// Pages: {page: "home"} | {page: "category", id} | {page: "article",
    /// id} | {page: "search", q}.
    property var current: ({ page: "home" })
    property var history: []
    property var library: []
    function load() { try { library = JSON.parse(Backends.core.helpLibrary()) } catch (e) { library = [] } }
    Component.onCompleted: load()
    function go(p) { history = history.concat([current]); show(p) }
    function back() { if (!history.length) return; const p = history[history.length - 1]; history = history.slice(0, -1); show(p) }
    function show(p) {
        const inside = keysInPage()
        current = p; scroller.contentY = 0
        // (A link hidden with its page would keep the focus unseen, and one
        // made anew loses it.)
        if (inside && !keysInPage()) previous.forceActiveFocus(Qt.OtherFocusReason)
    }
    /// Whether the keyboard is on something shown in the page.
    function keysInPage() { const f = root.Window.activeFocusItem; return !!f && f.visible && FocusWithin.within(f, page) }
    function home() { if (current.page !== "home") go({ page: "home" }) }
    function category(id) { return library.find(c => c.id === id) || null }
    function article(id) { for (const c of library) { const a = (c.articles || []).find(a => a.id === id); if (a) return a } return null }
    readonly property var featured: library.reduce((all, c) => all.concat((c.articles || []).filter(a => a.featured)), [])
    function openArticle(id) { go({ page: "article", id: id }) }
    function search(q) { q = q.trim(); if (q) go({ page: "search", q: q }) }
    readonly property var results: current.page === "search" ? (() => { try { return JSON.parse(Backends.core.helpSearch(current.q)) } catch (e) { return [] } })() : []
    readonly property string repoUrl: Backends.core.feedbackLink("repo")
    // The three cards on Help's home (Teams' "Change your background",
    // "Grow your network", "Set up Teams on mobile"), with OST's own.
    readonly property var heroes: [
        { title: qsTr("Find anything in a chat"), link: qsTr("Learn how"), image: "hero-find.png", article: "chat/find-in-a-chat" },
        { title: qsTr("Tell us what you think"), link: qsTr("Send feedback"), image: "hero-feedback.png", article: "troubleshoot/report-a-problem" },
        { title: qsTr("Find your way around OST"), link: qsTr("Get started"), image: "hero-tour.png", article: "get-started/find-your-way-around" }
    ]
    readonly property var categoryIcons: ({ "get-started": "rocket-20", chat: "chat-20", meetings: "video-20", "teams-and-channels": "people-team-20",
                                            "notifications-and-settings": "alert-20", "calls-and-devices": "call-20", files: "document-20",
                                            "apps-and-services": "apps-20", troubleshoot: "wrench-20" })

    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        border.width: 2; border.color: root.th.pick("#000000", "#FFFFFF", "#FFFFFF")
    }
    // A link of the page: 14 px brand, underlined on hover.
    component PageLink: Text {
        id: link
        signal opened()
        textFormat: Text.PlainText
        font.family: root.th.font; font.pixelSize: 14; color: root.th.brandLink
        font.underline: linkHover.hovered
        HoverHandler { id: linkHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: link.opened() }
        activeFocusOnTab: true
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) link.opened() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) link.opened() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) link.opened() }
        FocusOutline { anchors.margins: -2 }
        Accessible.role: Accessible.Link
        Accessible.name: text
        Accessible.onPressAction: link.opened()
    }

    // The header.
    Item {
        id: header
        width: parent.width; height: 61
        Rectangle {
            x: 20; anchors.verticalCenter: parent.verticalCenter
            width: 32; height: 32; radius: 6
            color: root.th.hc("#33344A", "#000000")
            FluentIcon { anchors.centerIn: parent; name: "question-circle-20"; size: 20; color: "#FFFFFF" }
        }
        Text {
            x: 72; anchors.verticalCenter: parent.verticalCenter
            text: qsTr("Help")
            font.family: root.th.font; font.pixelSize: 18; font.weight: Font.Bold; color: root.th.text
            Accessible.role: Accessible.Heading
        }
        Rectangle {
            id: moreHelp
            x: parent.width - 39; anchors.verticalCenter: parent.verticalCenter
            width: 32; height: 31.3; radius: 4
            color: mhh.hovered ? root.th.hover : "transparent"
            FluentIcon { anchors.centerIn: parent; name: "more-horizontal-20"; size: 20; color: root.th.onFill(moreHelp, helpMenu.opened ? root.th.brand : root.th.textStrong) }
            HoverHandler { id: mhh; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: helpMenu.open() }
            function openByKeys() { helpMenu.open(); helpMenu.focusRing = true }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) moreHelp.openByKeys() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) moreHelp.openByKeys() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) moreHelp.openByKeys() }
            FocusOutline {}
            Accessible.onPressAction: moreHelp.openByKeys()
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("More %1 actions").arg(qsTr("Help"))
            MenuPopup {
                id: helpMenu
                x: parent.width - width; y: parent.height + 4
                items: [{ label: qsTr("Reload app"), icon: "arrow-clockwise-20" }, { separator: true },
                        { label: qsTr("About"), icon: "info-20" }, { label: qsTr("Share app"), icon: "share-20" }]
                onPicked: i => {
                    close()
                    if (i === 0) { root.load(); root.history = []; root.current = { page: "home" } }
                    else if (i === 2) about.open()
                    else if (i === 3) { Backends.core.copyText(root.repoUrl + "/blob/main/SUPPORT.md") }
                }
            }
        }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: root.th.tableBorder; color: root.th.pick("#E0E0E0", "#3D3D3D", "#000000") }
    }

    // The page.
    Flickable {
        id: scroller
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        readonly property Item focusedItem: Window.activeFocusItem
        onFocusedItemChanged: FocusScroll.reveal(scroller, focusedItem)
        contentHeight: page.height + 40
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
        Column {
            id: page
            x: Math.max(16, (scroller.width - 763) / 2); width: Math.min(727, scroller.width - 32)
            // Back, Home and Search help.
            Item {
                width: parent.width; height: 74
                component NavButton: Rectangle {
                    id: nb
                    property string icon
                    property string label
                    property bool usable: true
                    signal clicked()
                    radius: 4
                    color: nbh.hovered && usable ? root.th.hover : "transparent"
                    FluentIcon { anchors.centerIn: parent; name: nb.icon; size: 20; color: root.th.onFill(nb, nb.usable ? root.th.brand : root.th.pick("#BDBDBD", "#5C5C5C", "#3FF23F")) }
                    HoverHandler { id: nbh; cursorShape: nb.usable ? Qt.PointingHandCursor : Qt.ArrowCursor }
                    TapHandler { enabled: nb.usable; onTapped: nb.clicked() }
                    // (The first page's Previous keeps the focus: Qt can't take
                    // a focused item out of the Tab order.)
                    activeFocusOnTab: usable || activeFocus
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e, nb.usable)) nb.clicked() }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e, nb.usable)) nb.clicked() }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e, nb.usable)) nb.clicked() }
                    FocusOutline {}
                    Accessible.role: Accessible.Button
                    Accessible.name: nb.label
                    Accessible.onPressAction: if (nb.usable) nb.clicked()
                }
                NavButton { id: previous; x: 5.5; y: 20; width: 34; height: 34; icon: "chevron-left-20"; label: qsTr("Previous page"); usable: root.history.length > 0; onClicked: root.back() }
                NavButton { x: 39.5; y: 16; width: 42; height: 42; icon: "home-20-filled"; label: qsTr("Home"); onClicked: root.home() }
                Rectangle {
                    x: 81.5; y: 17; width: Math.min(660, parent.width - 81.5); height: 40; radius: 6
                    color: root.th.surface
                    border.color: root.th.stroke; border.width: q.activeFocus ? 0 : 0.67
                    Rectangle { anchors.bottom: parent.bottom; x: 2; width: parent.width - 4; height: 2; radius: 1; color: root.th.brand; visible: q.activeFocus }
                    TextInput {
                        id: q
                        x: 16; width: parent.width - 16 - 48; anchors.verticalCenter: parent.verticalCenter
                        font.family: root.th.font; font.pixelSize: 16; color: root.th.text
                        clip: true
                        activeFocusOnTab: true
                        Keys.onReturnPressed: root.search(text)
                        Keys.onEnterPressed: root.search(text)
                        Text { visible: !q.text; text: qsTr("Search help"); font: q.font; color: root.th.textSecondary }
                        Accessible.role: Accessible.EditableText
                        Accessible.name: qsTr("Search help")
                    }
                    Rectangle {
                        id: hcFill1
                        anchors.right: parent.right; anchors.rightMargin: 4; anchors.verticalCenter: parent.verticalCenter
                        width: 40; height: 38.7; radius: 4
                        color: sbh.hovered ? root.th.hover : "transparent"
                        FluentIcon { anchors.centerIn: parent; name: "search-20"; size: 24; color: root.th.onFill(hcFill1, root.th.brand) }
                        HoverHandler { id: sbh; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: root.search(q.text) }
                        activeFocusOnTab: true
                        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.search(q.text) }
                        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.search(q.text) }
                        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.search(q.text) }
                        FocusOutline {}
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("Search")
                        Accessible.onPressAction: root.search(q.text)
                    }
                }
            }

            // Home.
            Column {
                visible: root.current.page === "home"
                width: parent.width
                Item { width: 1; height: 21 }
                Text { text: qsTr("Help for OST"); font.family: root.th.font; font.pixelSize: 22; font.weight: Font.Bold; color: root.th.text; Accessible.role: Accessible.Heading }
                Item { width: 1; height: 50 }
                Row {
                    spacing: 20
                    Repeater {
                        model: root.heroes
                        Column {
                            id: heroCard
                            required property var modelData
                            width: 229
                            Image {
                                width: 229; height: 145.3
                                source: "../assets/help/" + parent.modelData.image
                                fillMode: Image.PreserveAspectCrop; smooth: true
                                // keyboard: the link below it opens the same article
                                TapHandler { onTapped: root.openArticle(heroCard.modelData.article) }
                                HoverHandler { cursorShape: Qt.PointingHandCursor }
                            }
                            Item { width: 1; height: 36 }
                            Text { width: 229; wrapMode: Text.Wrap; textFormat: Text.PlainText; text: parent.modelData.title; font.family: root.th.font; font.pixelSize: 18; font.weight: Font.Bold; lineHeight: 24; lineHeightMode: Text.FixedHeight; color: root.th.text }
                            Item { width: 1; height: 12.6 }
                            PageLink {
                                text: parent.modelData.link
                                onOpened: root.openArticle(heroCard.modelData.article)
                                Accessible.name: parent.modelData.link + ": " + parent.modelData.title
                            }
                        }
                    }
                }
                Item { width: 1; height: 50 }
                Text { text: qsTr("Browse all help"); font.family: root.th.font; font.pixelSize: 18; font.weight: Font.Bold; color: root.th.text; Accessible.role: Accessible.Heading }
                Item { width: 1; height: 28 }
                Grid {
                    columns: 3; columnSpacing: 20; rowSpacing: 0
                    Repeater {
                        model: root.library
                        Item {
                            id: libraryTile
                            required property var modelData
                            width: 229; height: 204
                            Rectangle {
                                x: 20; width: 64; height: 64; radius: 32
                                color: root.th.brandTint
                                FluentIcon { anchors.centerIn: parent; name: root.categoryIcons[libraryTile.modelData.id] || "question-circle-20"; size: 32; color: root.th.brand }
                            }
                            PageLink {
                                x: 20; y: 82.6
                                text: parent.modelData.title; font.weight: Font.DemiBold
                                onOpened: root.go({ page: "category", id: libraryTile.modelData.id })
                            }
                            Text { x: 20; y: 116; width: 189; wrapMode: Text.Wrap; textFormat: Text.PlainText; text: parent.modelData.description; font.family: root.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight; color: root.th.text }
                        }
                    }
                }
                Item { width: 1; height: 22 }
                Text { text: qsTr("Featured topics"); font.family: root.th.font; font.pixelSize: 18; font.weight: Font.Bold; color: root.th.text; Accessible.role: Accessible.Heading }
                Item { width: 1; height: 28.6 }
                Grid {
                    columns: 3; columnSpacing: 20; rowSpacing: 18
                    Repeater {
                        model: root.featured.slice(0, 6)
                        Column {
                            id: featuredCard
                            required property var modelData
                            width: 229; spacing: 4
                            PageLink {
                                width: 229; wrapMode: Text.Wrap
                                text: parent.modelData.title; font.weight: Font.DemiBold
                                onOpened: root.openArticle(featuredCard.modelData.id)
                            }
                            Text { width: 229; wrapMode: Text.Wrap; textFormat: Text.PlainText; text: parent.modelData.description; font.family: root.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight; color: root.th.text }
                        }
                    }
                }
                Item { width: 1; height: 40 }
                Text {
                    width: parent.width; horizontalAlignment: Text.AlignHCenter
                    textFormat: Text.StyledText
                    text: "<a href=\"licence\">" + qsTr("Licence") + "</a> &nbsp;|&nbsp; <a href=\"privacy\">" + qsTr("Privacy") + "</a>"
                    linkColor: root.th.brandLink
                    font.family: root.th.font; font.pixelSize: 12; color: root.th.textSecondary
                    onLinkActivated: l => Backends.core.openExternal(l === "privacy" ? Backends.core.feedbackLink("privacy") : root.repoUrl + "/blob/main/LICENSE")
                    HoverHandler { cursorShape: parent.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
                }
            }

            // A list of articles (a category, or search results).
            Column {
                visible: root.current.page === "category" || root.current.page === "search"
                width: parent.width
                readonly property var cat: root.current.page === "category" ? root.category(root.current.id) : null
                readonly property var items: cat ? cat.articles : root.results
                Item { width: 1; height: 21 }
                Text {
                    width: parent.width; wrapMode: Text.Wrap
                    textFormat: Text.PlainText
                    text: parent.cat ? parent.cat.title : qsTr("Results for “%1”").arg(root.current.q || "")
                    font.family: root.th.font; font.pixelSize: 22; font.weight: Font.Bold; color: root.th.text
                    Accessible.role: Accessible.Heading
                }
                Item { width: 1; height: 8 }
                Text {
                    visible: !!parent.cat || parent.items.length === 0
                    width: parent.width; wrapMode: Text.Wrap
                    textFormat: Text.PlainText
                    text: parent.cat ? parent.cat.description : qsTr("We couldn't find any help for “%1”. Try other words, or browse all help.").arg(root.current.q || "")
                    font.family: root.th.font; font.pixelSize: 14; color: root.th.textSecondary
                }
                Item { width: 1; height: 28 }
                Repeater {
                    model: parent.items
                    Column {
                        id: articleRow
                        required property var modelData
                        width: parent.width; spacing: 4; bottomPadding: 22
                        PageLink {
                            text: parent.modelData.title; font.weight: Font.DemiBold
                            onOpened: root.openArticle(articleRow.modelData.id)
                        }
                        Text { width: parent.width; wrapMode: Text.Wrap; textFormat: Text.PlainText; text: parent.modelData.description; font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                    }
                }
            }

            // An article.
            Column {
                visible: root.current.page === "article"
                width: parent.width
                readonly property var art: root.current.page === "article" ? root.article(root.current.id) : null
                readonly property var cat: art ? root.category(art.category) : null
                Item { width: 1; height: 21 }
                Text {
                    textFormat: Text.StyledText
                    text: "<a href=\"home\">" + qsTr("Help") + "</a> &nbsp;›&nbsp; <a href=\"cat\">" + (parent.cat ? parent.cat.title : "") + "</a>"
                    linkColor: root.th.brandLink
                    font.family: root.th.font; font.pixelSize: 14; color: root.th.textSecondary
                    onLinkActivated: l => l === "home" ? root.home() : root.go({ page: "category", id: parent.cat.id })
                    HoverHandler { cursorShape: parent.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
                }
                Item { width: 1; height: 16 }
                Text {
                    width: parent.width; wrapMode: Text.Wrap
                    textFormat: Text.MarkdownText
                    text: parent.art ? parent.art.body : ""
                    font.family: root.th.font; font.pixelSize: 14; color: root.th.text
                    linkColor: root.th.brandLink
                    lineHeight: 1.2
                    onLinkActivated: l => Backends.core.openExternal(l)
                    HoverHandler { cursorShape: parent.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
                }
                Item { width: 1; height: 32 }
                Rectangle { width: parent.width; height: root.th.tableBorder; color: root.th.pick("#E0E0E0", "#3D3D3D", "#000000") }
                Item { width: 1; height: 20 }
                Row {
                    spacing: 12
                    Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Was this information helpful?"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.text }
                    Repeater {
                        model: [{ label: qsTr("Yes"), kind: "compliment" }, { label: qsTr("No"), kind: "problem" }]
                        Rectangle {
                            id: hcFill2
                            required property var modelData
                            width: 64; height: 32; radius: 4
                            color: yh.hovered ? root.th.pick("#F5F5F5", "#3D3D3D", "#1AEBFF") : root.th.surface
                            border.color: root.th.stroke; border.width: 0.67
                            Text { anchors.centerIn: parent; textFormat: Text.PlainText; text: parent.modelData.label; font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(hcFill2, root.th.text) }
                            HoverHandler { id: yh; cursorShape: Qt.PointingHandCursor }
                            function answer() { const a = root.article(root.current.id); Backends.core.requestFeedback(modelData.kind, "Help", a ? "Help article: " + a.title + " (docs/help/" + a.id + ".md)" : "Help") }
                            TapHandler { onTapped: hcFill2.answer() }
                            activeFocusOnTab: true
                            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) hcFill2.answer() }
                            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) hcFill2.answer() }
                            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) hcFill2.answer() }
                            FocusOutline {}
                            Accessible.role: Accessible.Button
                            Accessible.name: modelData.label
                            Accessible.onPressAction: hcFill2.answer()
                        }
                    }
                }
                Item { width: 1; height: 16 }
                Text {
                    textFormat: Text.StyledText
                    text: "<a href=\"edit\">" + qsTr("Edit on GitHub") + "</a>"
                    linkColor: root.th.brandLink
                    font.family: root.th.font; font.pixelSize: 14
                    onLinkActivated: Backends.core.openExternal(Backends.core.feedbackLink("docs") + "/" + root.current.id + ".md")
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                }
            }
        }
    }

    // About (More Help actions ▸ About).
    Popup {
        id: about
        anchors.centerIn: parent
        width: 420; padding: 24
        modal: true; focus: true
        onAboutToShow: contentItem.focus = true
        background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
        contentItem: Column {
            spacing: 12
            Text { text: qsTr("Help for OST"); font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; color: root.th.text }
            Text {
                width: 372; wrapMode: Text.Wrap
                textFormat: Text.StyledText
                linkColor: root.th.brandLink
                text: qsTr("Help articles for OST, built into the app so they work offline. They're written by the OST project; you can read and improve them on %1.")
                      .arg("<a href=\"docs\">GitHub</a>")
                font.family: root.th.font; font.pixelSize: 14; color: root.th.text
                onLinkActivated: Backends.core.openExternal(Backends.core.feedbackLink("docs"))
            }
            Rectangle {
                id: hcFill3
                anchors.right: parent.right
                width: 96; height: 32; radius: 4
                color: abh.hovered ? root.th.brandHover : root.th.brandFill
                Text { anchors.centerIn: parent; text: qsTr("Close"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(hcFill3, "#FFFFFF") }
                HoverHandler { id: abh; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: about.close() }
                activeFocusOnTab: true
                Keys.onReturnPressed: e => { if (KeyPress.acts(e)) about.close() }
                Keys.onEnterPressed: e => { if (KeyPress.acts(e)) about.close() }
                Keys.onSpacePressed: e => { if (KeyPress.acts(e)) about.close() }
                FocusOutline {}
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Close")
                Accessible.onPressAction: about.close()
            }
        }
    }

    // Test hooks.
    function openForTest(p) { go(p) }
}
