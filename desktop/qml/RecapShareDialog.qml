// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "focus_within.mjs" as FocusWithin
import "key_press.mjs" as KeyPress
import "mark_key.mjs" as MarkKey
import "roving.mjs" as Roving

// Teams' Share recap access (the recap card's and the recap window's
// Share > Share recap access), and its Copy link.
// Share recap access (measured): 600 x 280, the title 20/28 600, "People
// you specify will have access to the recap" 14 #616161, "Share access
// with" (12) over the people picker (#F5F5F5, "Enter name, email,
// group or tag"), "Notify them in chat" ticked, Give access (97 x 31.3).
// By keyboard (TASK-0857): it opens on the search box, which keeps the focus
// while Up and Down go through the people found (a screen reader hears each),
// Enter adding the one they are on and Esc closing them; before it the people
// picked, one Tab stop, Left and Right along them, Enter or Space taking one
// out; after it the check box, Give access (once somebody is picked) and
// Close. Esc closes the dialog.
Popup {
    id: root
    // (No meeting's people: the directory, to share a recap; what is typed in it stays when a
    // meeting's masking tightens. TASK-0642.)
    property bool keepOnMasking: true
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    // (Made here, before openFor gives the search box the focus.)
    onAboutToShow: inside.active = true
    /// The recap shared (api::recaps::RecapRef).
    property var recap: ({})
    readonly property string tag: "recapshare" + Math.floor(Math.random() * 1e9) + ":"
    property var picked: []
    property bool notify: true
    property bool busy: false
    property string error: ""
    property var suggestions: []
    /// The person found that Up and Down are on, by personKey ("": none), so
    /// that it stays with them when others come in (mark_key.mjs, TASK-1272);
    /// `closed`: Esc or Tab closed the people found, until more is typed.
    property string marked: ""
    property bool closed: false
    readonly property int markedAt: MarkKey.at(suggestions, marked, personKey)
    function personKey(p) { return String(p.object_id || p.email || p.name || p.displayName || "") }
    function pick(p) {
        const oid = p.object_id || ""
        if (oid && !picked.some(x => x.oid === oid)) picked = picked.concat([{ oid: oid, name: p.name || p.displayName || "" }])
        marked = ""
        queryRef.text = ""
    }
    function openFor(r) { recap = r; picked = []; notify = true; busy = false; error = ""; suggestions = []; marked = ""; closed = false; if (queryRef) queryRef.text = ""; open(); queryRef.forceActiveFocus() }
    // The search box, once the dialog's inside is made.
    property var queryRef: null
    parent: Overlay.overlay
    modal: true; focus: true
    anchors.centerIn: parent
    width: 600; height: 280; padding: 0
    background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
    // What it shows, made when it first opens (TASK-0492).
    Loader {
        id: inside
        active: false
        width: root.availableWidth; height: root.availableHeight
        sourceComponent: Component {
            Item {
                width: root.availableWidth; height: root.availableHeight
                Component.onCompleted: root.queryRef = query
                Text { x: 32.7; y: 32.7; text: qsTr("Share recap access"); lineHeight: 28; lineHeightMode: Text.FixedHeight; font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold; color: root.th.text }
                Text { x: 32.7; y: 60.7; text: qsTr("People you specify will have access to the recap"); lineHeight: 28; lineHeightMode: Text.FixedHeight; font.family: root.th.font; font.pixelSize: 14; color: root.th.textSecondary }
                IconBtn { stop: true; x: 527.3; y: 32.7; width: 40; height: 39.3; icon: "dismiss-20"; tip: qsTr("Close"); onClicked: root.close() }
                Text { x: 32.7; y: 109.7; text: qsTr("Share access with"); lineHeight: 20; lineHeightMode: Text.FixedHeight; font.family: root.th.font; font.pixelSize: 12; color: root.th.text }
                Rectangle {
                    x: 32.7; y: 135.3; width: 534.7; height: 32; radius: 4
                    color: root.th.pick("#F5F5F5", "#1F1F1F", "#000000")
                    Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: query.activeFocus ? 2 : 0; color: root.th.brand }
                    // (The people picked are the group's; the box, in the same
                    // row, is a Tab stop of its own.)
                    RovingRow {
                        id: chips
                        x: 12; anchors.verticalCenter: parent.verticalCenter; spacing: 6
                        activeFocusOnTab: root.picked.length > 0 || activeFocus
                        items: [chipRep]
                        /// Taken out: the chips are made anew, and the keyboard
                        /// goes on to the next one, or to the box.
                        function remove(i) {
                            const keys = FocusWithin.within(Window.activeFocusItem, chipRep.itemAt(i))
                            root.picked = root.picked.filter((x, k) => k !== i)
                            if (keys) (chipRep.count > 0 ? chipRep.itemAt(Math.min(i, chipRep.count - 1)) : query).forceActiveFocus(Qt.TabFocusReason)
                        }
                        Repeater {
                            id: chipRep
                            model: root.picked
                            Rectangle {
                                id: pill
                                required property var modelData
                                required property int index
                                height: 24; width: chipText.implicitWidth + 30; radius: 12; color: root.th.surface
                                Text { id: chipText; x: 8; anchors.verticalCenter: parent.verticalCenter; textFormat: Text.PlainText; text: pill.modelData.name; font.family: root.th.font; font.pixelSize: 14; color: root.th.text }
                                onActiveFocusChanged: if (activeFocus) chipRemove.forceActiveFocus(Qt.TabFocusReason)
                                IconBtn { id: chipRemove; x: parent.width - 20; anchors.verticalCenter: parent.verticalCenter; width: 16; height: 16; icon: "dismiss-12"; tip: qsTr("Remove"); Accessible.description: pill.modelData.name; onClicked: chips.remove(pill.index) }
                            }
                        }
                        TextInput {
                            id: query
                            width: 300; anchors.verticalCenter: parent.verticalCenter
                            font.family: root.th.font; font.pixelSize: 14; color: root.th.text; clip: true
                            Text { visible: !query.text && root.picked.length === 0; text: qsTr("Enter name, email, group or tag"); font: query.font; color: root.th.textSecondary }
                            activeFocusOnTab: true
                            function step(e) {
                                if (e.key === Qt.Key_Down) root.closed = false
                                e.accepted = found.visible
                                if (!found.visible) return
                                const at = Roving.gridStep(e.key, root.markedAt, root.suggestions.length, 1)
                                root.marked = root.personKey(root.suggestions[at])
                                found.positionViewAtIndex(at, ListView.Contain)
                                query.Accessible.announce(root.suggestions[at].name || root.suggestions[at].displayName || "")
                            }
                            Keys.onDownPressed: e => step(e)
                            Keys.onUpPressed: e => step(e)
                            // (Only the one Up and Down are on: the people of
                            // the text before may still be shown.)
                            // The one marked gone from a new answer: Enter
                            // only marks the first (announced), and a second
                            // Enter adds them (mark_key.mjs).
                            function take(e) {
                                const r = MarkKey.enter(root.suggestions, root.marked, root.personKey, false)
                                if (!KeyPress.acts(e, found.visible && !!r)) return
                                if (r.take !== undefined) { root.pick(root.suggestions[r.take]); return }
                                root.marked = root.personKey(root.suggestions[0])
                                found.positionViewAtIndex(0, ListView.Contain)
                                query.Accessible.announce(root.suggestions[0].name || root.suggestions[0].displayName || "")
                            }
                            Keys.onReturnPressed: e => take(e)
                            Keys.onEnterPressed: e => take(e)
                            Keys.onEscapePressed: e => { e.accepted = found.visible; root.closed = true }
                            // (Left open they would cover the next stop.)
                            Keys.onTabPressed: e => { e.accepted = false; root.closed = true }
                            Keys.onBacktabPressed: e => { e.accepted = false; root.closed = true }
                            onTextEdited: root.closed = false
                            onTextChanged: if (text.trim().length > 1) Backends.core.eventsRequest("searchPeople", root.tag + "people", JSON.stringify({ kind: "people", query: text.trim() }))
                            Accessible.role: Accessible.EditableText; Accessible.name: qsTr("Share access with")
                        }
                    }
                }
                ListView {
                    id: found
                    // keyboard-group: the search box's Up, Down, Enter and Esc go through the rows
                    visible: !root.closed && query.text.trim().length > 1 && count > 0
                    x: 32.7; y: 167.3; width: 534.7; height: Math.min(contentHeight, 260); z: 5
                    clip: true
                    model: root.suggestions
                    delegate: Rectangle {
                        id: shareRow
                        required property var modelData
                        required property int index
                        width: ListView.view.width; height: 52
                        color: sh.hovered ? root.th.rowHover : root.th.menu
                        Avatar { x: 16; anchors.verticalCenter: parent.verticalCenter; size: 32; name: shareRow.modelData.name || shareRow.modelData.displayName || "" }
                        Column {
                            x: 64; anchors.verticalCenter: parent.verticalCenter
                            Text { textFormat: Text.PlainText; text: shareRow.modelData.name || shareRow.modelData.displayName || ""; font.family: root.th.font; font.pixelSize: 14; color: root.th.onFill(shareRow, root.th.text) }
                            Text { textFormat: Text.PlainText; text: shareRow.modelData.email || ""; font.family: root.th.font; font.pixelSize: 12; color: root.th.onFill(shareRow, root.th.textSecondary) }
                        }
                        HoverHandler { id: sh; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: root.pick(shareRow.modelData) }
                        FocusOutline { visible: shareRow.index === root.markedAt }
                        Accessible.role: Accessible.ListItem
                        Accessible.name: shareRow.modelData.name || shareRow.modelData.displayName || ""
                        Accessible.description: shareRow.modelData.email || ""
                        Accessible.selected: shareRow.index === root.markedAt
                        Accessible.onPressAction: root.pick(shareRow.modelData)
                    }
                }
                CheckBox {
                    x: 32.7; y: 206; checked: root.notify
                    onToggled: root.notify = checked
                    text: qsTr("Notify them in chat")
                    font.family: root.th.font; font.pixelSize: 14
                    FocusOutline { visible: parent.visualFocus }
                    Accessible.name: text
                }
                Text { visible: !!root.error; x: 32.7; y: 244; textFormat: Text.PlainText; text: root.error; font.family: root.th.font; font.pixelSize: 12; color: root.th.danger }
                Rectangle {
                    id: give
                    readonly property bool on: root.picked.length > 0 && !root.busy
                    x: 470.3; y: 206.3; width: 97; height: 31.3; radius: 4
                    color: on ? (gh.hovered ? root.th.brandHover : root.th.brand) : root.th.pick("#F0F0F0", "#333333", "#000000")
                    Text { anchors.centerIn: parent; text: qsTr("Give access"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(give, give.on ? "#FFFFFF" : root.th.pick("#BDBDBD", "#5C5C5C", "#3FF23F")) }
                    HoverHandler { id: gh; enabled: parent.on; cursorShape: Qt.PointingHandCursor }
                    function share() {
                        root.busy = true; root.error = ""
                        const a = new Date(root.recap.start_ms || 0), b = new Date(root.recap.end_ms || 0)
                        const day = a.toLocaleDateString(Qt.locale(), "dddd, MMMM d")
                        Backends.core.eventsRequest("recapShare", root.tag + "share", JSON.stringify({ recap: root.recap, people: root.picked.map(p => p.oid), notify: root.notify,
                            day: day, when: day + " · " + root.th.time(a) + " - " + root.th.time(b) }))
                    }
                    TapHandler { enabled: parent.on; onTapped: give.share() }
                    // (Off while it is sent, it keeps the focus: Qt can't take
                    // a focused item out of the Tab order.)
                    activeFocusOnTab: on || activeFocus
                    Keys.onReturnPressed: e => { if (KeyPress.acts(e, on)) give.share() }
                    Keys.onEnterPressed: e => { if (KeyPress.acts(e, on)) give.share() }
                    Keys.onSpacePressed: e => { if (KeyPress.acts(e, on)) give.share() }
                    FocusOutline { anchors.margins: -3; radius: 7 }
                    Accessible.onPressAction: if (on) give.share()
                    Accessible.role: Accessible.Button; Accessible.name: qsTr("Give access")
                }
            }
        }
    }
    Connections {
        target: Backends.core
        function onEventsReply(id, json) {
            if (id !== root.tag + "people") return
            let v = []
            try { v = JSON.parse(json) } catch (e) {}
            root.suggestions = Array.isArray(v) ? v : (v.people || [])
        }
    }

    // Copy link: Teams' recap link (the meeting it belongs to is looked up
    // first).
    function copyLink(r) {
        recap = r
        Backends.core.eventsRequest("recapLink", root.tag + "link", JSON.stringify({ recap: r }))
    }
    Connections {
        target: Backends.core
        function onEventsReply(id, json) {
            if (id.indexOf(root.tag) !== 0) return
            let v = {}
            try { v = JSON.parse(json) } catch (e) {}
            const what = id.slice(root.tag.length)
            if (what === "link") {
                if (v.link) { Backends.core.copyText(v.link); console.info("RECAP link copied") }
            } else if (what === "share") {
                root.busy = false
                if (v.error) { root.error = v.error; return }
                root.close()
                console.info("RECAP shared", JSON.stringify(v.given || []))
            }
        }
    }

    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        border.width: 2; border.color: root.th.pick("#000000", "#FFFFFF", "#FFFFFF")
    }
    component IconBtn: Rectangle {
        id: ib
        /// A Tab stop of its own (not one of a group's).
        property bool stop: false
        property string icon
        property string tip
        signal clicked()
        radius: 4
        color: ibh.hovered ? root.th.rowHover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: ib.icon; size: 20; color: root.th.onFill(ib, root.th.pick("#424242", "#D6D6D6", "#FFFFFF")) }
        HoverHandler { id: ibh; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: ib.clicked() }
        activeFocusOnTab: stop  // focus-stop: fixed per button
        Keys.onReturnPressed: e => { if (KeyPress.acts(e)) ib.clicked() }
        Keys.onEnterPressed: e => { if (KeyPress.acts(e)) ib.clicked() }
        Keys.onSpacePressed: e => { if (KeyPress.acts(e)) ib.clicked() }
        FocusOutline {}
        Accessible.onPressAction: ib.clicked()
        ToolTip.visible: ibh.hovered && !!tip
        ToolTip.text: tip
        ToolTip.delay: 500
        Accessible.role: Accessible.Button; Accessible.name: tip
    }
}
