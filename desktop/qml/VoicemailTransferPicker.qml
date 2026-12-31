// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
// (Mri, a singleton of the app's module: a test loads this file from its
// folder, where only this import finds it as one; qmllint finds it there.)
import com.ost.desktop // qmllint disable unused-imports
import "focus_within.mjs" as FocusWithin
import "key_press.mjs" as KeyPress
import "mark_key.mjs" as MarkKey

// Teams' voicemail transfer target (settings-app `rg`, measured on winpc
// 2026-11-19): with no target, its people picker ("Type a name or number",
// a 294 x 33.3 filled box, #F0F0F0, radius 4, the text 12 in) whose
// suggestions open right under it (Fluent's surface, padding 4, rows 50
// tall: a 32 px picture at 12, 9, the name 14/20 at 60 with the typed part
// bold, its second line 12/16 #616161); a number typed (letters count as
// a phone keypad's, as Teams' phone parser reads them) is offered first as
// an External phone number. With a target, a 294 x 48 box of the same fill:
// its picture (32, presence) at 12, 8, the name at 52, Delete (32 x 31.3,
// delete-20) at 255, 8.3.
// By keyboard (TASK-0857) the box is a Tab stop that keeps the focus while Up
// and Down go through the suggestions (a screen reader hears each), Enter
// picks one, and Esc or Tab closes them; with a target, Delete is one. The
// box and the target taking each other's place hand the keyboard on.
Item {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// The saved target's MRI ("" for none) and its name, if known.
    property string targetMri: ""
    property string targetName: ""
    property string targetPresence: ""
    /// [{id (object id), name, sub, upn, guest}] for `query`.
    property var people: []
    property string peopleQuery: ""
    /// Teams' other pickers of this kind (Manage interpreters: 600 wide,
    /// "Add someone as an interpreter", people only).
    property string placeholder: qsTr("Type a name or number")
    property string accessibleName: placeholder
    property bool phoneSuggestions: true
    /// MRIs left out (already chosen).
    property var exclude: []
    signal search(string query)
    /// mri, object id ("" for a phone number), name.
    signal picked(string mri, string oid, string name)
    signal removed()
    width: 294
    height: targetMri ? 48 : 33.33

    readonly property string query: field.text.trim()
    /// The number Teams offers for the typed text: digits (a keypad's for
    /// letters, once there are 3) of a possible phone number, with the
    /// country code +1.
    readonly property string phone: {
        const q = query
        if (!q) return ""
        const letters = (q.match(/[A-Za-z]/g) || []).length
        const keypad = "22233344455566677778889999"
        let digits = ""
        for (const c of q.toUpperCase()) {
            if (c >= "0" && c <= "9") digits += c
            else if (letters >= 3 && c >= "A" && c <= "Z") digits += keypad[c.charCodeAt(0) - 65]
            else if (!/[\s\-().+]/.test(c)) return ""
        }
        if (digits.length < 7 || digits.length > 15) return ""
        if (q.startsWith("+")) return "+" + digits
        // A whole US number is shown as Teams formats it ("+1 425-555-0100",
        // measured 2026-11-19); a shorter one as typed ("+1 6788378").
        const national = digits.length === 11 && digits[0] === "1" ? digits.slice(1) : digits
        if (national.length === 10) return "+1 " + national.slice(0, 3) + "-" + national.slice(3, 6) + "-" + national.slice(6)
        return "+1 " + digits
    }
    readonly property var rows: {
        const out = []
        if (phone && phoneSuggestions) out.push({ kind: "pstn", name: phone, mri: "4:+" + phone.replace(/[^0-9]/g, ""), oid: "" })
        if (peopleQuery === query)
            for (const p of people.filter(p => exclude.indexOf(Mri.work(p.id)) < 0).slice(0, 8)) out.push({ kind: "person", name: p.name || "", sub: p.sub || "", mri: Mri.work(p.id), oid: p.id })
        return out
    }
    /// The row the arrows (or the pointer's own move) went to, by its MRI
    /// (mark_key.mjs): when people come in, the mark stays on it, so that
    /// Enter doesn't choose whatever took the place; gone (-1), Enter only
    /// marks the first.
    property string markedMri: ""
    readonly property int current: markedMri ? MarkKey.at(rows, markedMri, r => r.mri) : 0
    onCurrentChanged: if (current < 0) ring = false
    /// The pointer's place the list saw last (MarkKey.moved).
    property var hoverSeen: null
    onTargetMriChanged: { wanted = false; field.text = ""; Qt.callLater(root.leaveHidden) }
    /// The keyboard was on the one that went. (Hidden items keep the focus.)
    function leaveHidden() {
        const f = root.Window.activeFocusItem
        if (f && !f.visible && root.visible && FocusWithin.within(f, root)) (targetMri ? del : field).forceActiveFocus(Qt.OtherFocusReason)
    }
    /// The suggestions are asked for: they show once there are some.
    property bool wanted: false
    /// The arrows are in use on the suggestions.
    property bool ring: false
    function move(step) {
        if (!rows.length) return
        wanted = true
        const to = Math.max(0, Math.min(current + step, rows.length - 1))
        markedMri = rows[to].mri
        ring = true
        field.Accessible.announce(rowName(rows[to]))
    }
    function chooseCurrent(e) {
        if (!KeyPress.acts(e) || !list.opened) return
        const m = MarkKey.enter(rows, markedMri, r => r.mri)
        if (!m) return
        if (m.take !== undefined) { choose(rows[m.take]); return }
        markedMri = rows[0].mri
        ring = true
        field.Accessible.announce(rowName(rows[0]))
    }
    function rowName(r) { return r.name + (r.kind === "pstn" ? ", " + qsTr("External") : "") }
    // Fluent's keyboard outline (strokeFocus2, 2 px) on what has the focus.
    component FocusOutline: Rectangle {
        anchors.fill: parent; radius: 4
        visible: parent.activeFocus
        color: "transparent"
        /// What it is drawn on (Theme.focusRing).
        property var over: parent
        border.width: 2; border.color: root.th.focusRing(over)
    }
    function typeForTest(q) { field.forceActiveFocus(); field.text = q; root.markedMri = ""; root.search(q.trim()); wanted = !!q.trim() }
    function rowsForTest() { return { open: list.opened, rows: rows.map(r => [r.kind, r.name, r.sub || "", r.mri]), list: list.opened ? [list.x, list.y, list.width, list.height] : null } }
    function choose(r) {
        root.picked(r.mri, r.oid, r.kind === "pstn" ? r.name : r.name)
        field.text = ""
        wanted = false
    }
    // The typed text in bold where it matches the name (Teams' <b>).
    function marked(name) {
        const esc = s => root.th.esc(s)
        const i = query ? name.toLowerCase().indexOf(query.toLowerCase()) : -1
        if (i < 0) return esc(name)
        return esc(name.slice(0, i)) + "<b>" + esc(name.slice(i, i + query.length)) + "</b>" + esc(name.slice(i + query.length))
    }

    // ---- No target: the picker ----
    Rectangle {
        id: box
        visible: !root.targetMri
        anchors.fill: parent; radius: 4
        color: root.th.pick("#F0F0F0", "#0A0A0A", "#000000")
        border.color: root.th.highContrast ? "#FFFFFF" : "transparent"; border.width: 0.67
        Rectangle { visible: field.activeFocus; anchors.bottom: parent.bottom; x: 1; width: parent.width - 2; height: 2; radius: 1; color: root.th.brand }
        TextInput {
            id: field
            x: 12; width: parent.width - (text ? 42 : 24); anchors.verticalCenter: parent.verticalCenter
            font.family: root.th.font; font.pixelSize: 14; color: root.th.text; clip: true
            selectByMouse: true
            activeFocusOnTab: true
            onTextEdited: { root.markedMri = ""; root.ring = false; searchDelay.restart(); root.wanted = !!text.trim() }
            Text { visible: !field.text; textFormat: Text.PlainText; text: root.placeholder; font: field.font; color: root.th.pick("#424242", "#D6D6D6", "#FFFFFF") }
            Keys.onDownPressed: root.move(1)
            Keys.onUpPressed: root.move(-1)
            Keys.onReturnPressed: e => root.chooseCurrent(e)
            Keys.onEnterPressed: e => root.chooseCurrent(e)
            // (With nothing typed Esc isn't the box's.)
            Keys.onEscapePressed: e => { e.accepted = list.opened || text !== ""; text = ""; root.wanted = false }
            Keys.onTabPressed: e => { root.wanted = false; e.accepted = false }
            Keys.onBacktabPressed: e => { root.wanted = false; e.accepted = false }
            Accessible.role: Accessible.EditableText
            Accessible.name: root.accessibleName
        }
        FluentIcon { visible: !!field.text; anchors.right: parent.right; anchors.rightMargin: 10; anchors.verticalCenter: parent.verticalCenter; name: "chevron-down-20"; size: 20; color: root.th.textSecondary }
        Timer { id: searchDelay; interval: 300; onTriggered: if (root.query) root.search(root.query) }
        Popup {
            id: list
            y: box.height; width: box.width; padding: 4
            // (Bound to `opened`, which depends on it, it ran in a loop.)
            visible: root.wanted && root.rows.length > 0
            // (Closed by a press outside, not for want of people to show.)
            onClosed: if (root.rows.length > 0) root.wanted = false
            // (Where the pointer went while it was shut, the list didn't see.)
            onAboutToShow: root.hoverSeen = null
            closePolicy: Popup.CloseOnPressOutsideParent | Popup.CloseOnEscape
            background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }
            contentItem: Column {
                // keyboard-group: the box's Up, Down, Enter and Esc go through the rows
                Repeater {
                    model: root.rows
                    Rectangle {
                        id: row
                        required property var modelData
                        required property int index
                        width: list.width - 8; height: 50; radius: 4
                        color: rowHover.hovered || root.current === index ? root.th.menuHover : "transparent"
                        Rectangle {
                            visible: row.modelData.kind === "pstn"
                            x: 12; y: 9; width: 32; height: 32; radius: 16
                            color: root.th.pick("#48D1CC", "#48D1CC", "#000000")
                            border.color: root.th.highContrast ? "#FFFFFF" : "transparent"
                            FluentIcon { anchors.centerIn: parent; name: "person-20"; size: 20; color: "#FFFFFF" }
                        }
                        Avatar { visible: row.modelData.kind !== "pstn"; x: 12; y: 9; size: 32; name: row.modelData.name || "?"; photoId: row.modelData.oid || "" }
                        Text {
                            id: rowName
                            x: 60; y: row.modelData.sub ? 6.5 : 11.5
                            width: row.modelData.kind === "pstn" ? implicitWidth : row.width - 68; elide: Text.ElideRight
                            textFormat: Text.StyledText
                            text: row.modelData.kind === "pstn" ? root.th.esc(row.modelData.name) : root.marked(row.modelData.name)
                            font.family: root.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight
                            color: root.th.onFill(row, root.th.pick("#424242", "#D6D6D6", "#FFFFFF"))
                        }
                        // Teams' External badge on a phone number.
                        Rectangle {
                            visible: row.modelData.kind === "pstn"
                            x: rowName.x + rowName.width + 4; y: 9.5
                            width: extRow.width + 8; height: 24; radius: 4
                            color: root.th.pick("#616161", "#ADADAD", "#FFFFFF")
                            Row {
                                id: extRow
                                x: 4; anchors.verticalCenter: parent.verticalCenter; spacing: 4
                                FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "people-error-16-filled"; size: 16; color: root.th.pick("#FFFFFF", "#000000", "#000000") }
                                Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("External"); font.family: root.th.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: root.th.pick("#FFFFFF", "#000000", "#000000") }
                            }
                        }
                        Text {
                            visible: !!row.modelData.sub
                            x: 60; y: 27.5; width: row.width - 68; elide: Text.ElideRight
                            textFormat: Text.PlainText
                            text: row.modelData.sub || ""
                            font.family: root.th.font; font.pixelSize: 12; lineHeight: 16; lineHeightMode: Text.FixedHeight
                            color: root.th.onFill(row, root.th.textSecondary)
                        }
                        HoverHandler {
                            id: rowHover; cursorShape: Qt.PointingHandCursor
                            // (Only the pointer's own move marks: not a row
                            // made or shown under it.)
                            onPointChanged: {
                                const p = point.scenePosition
                                if (hovered && MarkKey.moved(root.hoverSeen, p)) { root.markedMri = row.modelData.mri; root.ring = false }
                                root.hoverSeen = p
                            }
                        }
                        TapHandler { onTapped: root.choose(row.modelData) }
                        FocusOutline { visible: root.ring && root.current === row.index }
                        Accessible.role: Accessible.ListItem
                        Accessible.name: root.rowName(row.modelData)
                        Accessible.selected: root.current === index
                    }
                }
            }
        }
    }

    // ---- A target ----
    Rectangle {
        id: chosen
        visible: !!root.targetMri
        anchors.fill: parent; radius: 4
        color: root.th.pick("#F0F0F0", "#0A0A0A", "#000000")
        border.color: root.th.highContrast ? "#FFFFFF" : "transparent"; border.width: 0.67
        Rectangle {
            visible: root.targetMri.startsWith("4:")
            x: 12; y: 8; width: 32; height: 32; radius: 16
            color: root.th.pick("#48D1CC", "#48D1CC", "#000000")
            FluentIcon { anchors.centerIn: parent; name: "person-20"; size: 20; color: "#FFFFFF" }
        }
        Avatar {
            visible: !root.targetMri.startsWith("4:")
            x: 12; y: 8; size: 32
            name: root.targetName || "?"; photoId: root.targetMri.replace(/^8:orgid:/, "")
            presence: root.targetPresence
        }
        Text {
            x: 52; anchors.verticalCenter: parent.verticalCenter; width: 255 - 52 - 8; elide: Text.ElideRight
            textFormat: Text.PlainText
            text: root.targetName || (root.targetMri.startsWith("4:") ? root.targetMri.slice(2) : "")
            font.family: root.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight; color: root.th.text
        }
        Rectangle {
            id: del
            x: 255; y: 8.33; width: 32; height: 31.33; radius: 4
            color: delHover.hovered ? root.th.pick("#F5F5F5", "#3D3D3D", "#1AEBFF") : "transparent"
            FluentIcon { anchors.centerIn: parent; name: "delete-20"; size: 20; color: root.th.onFill(del, root.th.pick("#424242", "#D6D6D6", "#FFFFFF")) }
            HoverHandler { id: delHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: root.removed() }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) root.removed() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) root.removed() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) root.removed() }
            FocusOutline {}
            Accessible.onPressAction: root.removed()
            ToolTip {
                visible: delHover.hovered; delay: 500
                y: -height - 4; padding: 8
                background: FluentSurface { depth: 16; radius: 4 }
                contentItem: Text { text: qsTr("Delete"); font.family: root.th.font; font.pixelSize: root.th.small; color: root.th.text }
            }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Delete")
        }
    }
}
