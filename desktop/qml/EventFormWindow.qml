// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import com.ost.desktop
import QtQuick.Window
import QtQuick.Controls.Basic

// The calendar's New ▸ Webinar and New ▸ Town hall: Teams' classic event
// form in a window of its own (TASK-0831; Teams desktop 26304 on testpc2,
// 2026-12-15): "New webinar" / "New town hall", 1225 x 712 as Channel
// meeting's window.
// - The header, 64 tall: the event type's icon and name; Share event, View
//   draft (a webinar's) and Publish site (Publish for a town hall).
// - At the left the navigation: a webinar's Setup (Details, Presenter bios,
//   Theming), Registration (Configuration, Attendee status), Emails,
//   Reports and Connect apps; a town hall's Details, Theming, Emails and
//   Reports.
// - Over the page a bar: Save, Manage apps (a webinar's), Meeting options.
// - The page: the banner and the form, or what the navigation picked. It is
//   the Events app's own form and event page (EventsView, `classic`), with
//   its requests, pickers and dialogs.
// Save keeps the window open on the draft it made; a save that fails says so
// over the form and leaves it as it is. Before the first Save the navigation
// asks to save the details first. Closing asks "Unsaved changes" first
// when something isn't saved (UnsavedChangesDialog).
Window {
    id: win
    /// "webinar" or "townhall" (EventsView's template keys).
    required property string template
    readonly property bool webinar: template === "webinar"
    /// The app's theme.
    required property Theme th
    /// The banner's Try new experience: the Events app's form, in the main
    /// window (this one stays, what is typed with it).
    signal newExperience(string key)
    /// Manage apps: the event's meeting in Calendar, where its apps are.
    signal openMeetingDetails(string joinUrl, string start)
    /// Closed for good.
    signal gone()
    title: webinar ? qsTr("New webinar") : qsTr("New town hall")
    width: 1225; height: 712
    minimumWidth: 960; minimumHeight: 480
    color: events.color

    /// Close without asking (Discard changes, another account).
    property bool leaving: false
    function leave() { leaving = true; close() }
    onClosing: close => {
        if (!leaving && events.formChanged()) {
            close.accepted = false
            unsaved.open()
            return
        }
        win.gone()
    }
    // Another account, or a refused sign-in (accountGone): the form is the
    // account before's, so the window goes with it, nothing asked.
    Connections { target: Backends.chat; function onAccountGone() { win.leave() } }
    // A refused sign-in, before anything is sealed: what isn't saved is kept
    // for the same account's next sign-in (EventFormWindows brings it back).
    // Another account's sign-in doesn't say this, so it never gets it.
    Connections { target: Backends.chat; function onDraftsDue() { if (events.formChanged()) Backends.core.keepEventForm(win.template, events.formKept()) } }
    /// What was kept of this window's form (EventsView.formKept), or "".
    property string back: ""
    Component.onCompleted: {
        events.startFormKey(win.template)
        if (!win.back) return
        events.giveFormBack(win.back)
        say({ text: qsTr("Your sign-in ended before this was saved. Here is what you had typed."), intent: "info" })
    }

    /// What was saved, or why it wasn't, or that a form came back ({text,
    /// intent}); a success goes after 5 s, as a toast.
    property var notice: null
    Timer { id: noticeTimer; interval: 5000; onTriggered: win.notice = null }
    function say(d) {
        notice = d
        if (d.intent === "success") noticeTimer.restart(); else noticeTimer.stop()
        noticeText.Accessible.announce(d.text)
        unsaved.answered(d.intent !== "error", d.text)
        saveFirst.answered(d.intent !== "error", d.text)
    }
    /// A page of the navigation; before the event is saved it asks to save
    /// it first, as Teams' form (`next`: the page asked for).
    property string next: ""
    function go(part) {
        if (part === events.part) return
        if (events.formSaved) { events.showPart(part); return }
        next = part
        saveFirst.open()
    }

    Item {
        anchors.fill: parent
        Rectangle {
            id: header
            width: parent.width; height: 64
            color: win.th.surface
            FluentIcon { id: typeIcon; x: 20; anchors.verticalCenter: parent.verticalCenter; name: win.webinar ? "board-person-20" : "megaphone-loud-20"; size: 24; color: win.th.brand }
            Text {
                anchors { left: typeIcon.right; leftMargin: 12; verticalCenter: parent.verticalCenter }
                text: win.webinar ? qsTr("Webinar") : qsTr("Town hall")
                font.family: win.th.font; font.pixelSize: 18; font.weight: Font.DemiBold; color: win.th.text
                Accessible.role: Accessible.Heading; Accessible.name: text
            }
            Row {
                id: headerButtons
                anchors { right: parent.right; rightMargin: 20; verticalCenter: parent.verticalCenter }
                spacing: 8
                readonly property bool published: !!events.current && events.current.state === "Published"
                TipButton { objectName: "shareEvent"; icon: "share-20"; text: qsTr("Share event"); usable: headerButtons.published; why: qsTr("Event sharing is available after publishing."); onClicked: events.shareEvent() }
                TipButton { objectName: "viewDraft"; visible: win.webinar; icon: "eye-20"; text: qsTr("View draft"); outlined: true; usable: events.formSaved; why: qsTr("Available after you save."); onClicked: events.showPart("draft") }
                TipButton { objectName: "publishEvent"; primary: true; text: win.webinar ? qsTr("Publish site") : qsTr("Publish"); usable: events.formSaved && events.formNamed && !events.formSaving && !headerButtons.published; why: events.formSaved ? "" : qsTr("Available after you save."); onClicked: events.publishForm() }
            }
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: win.th.divider }
        }
        Rectangle {
            id: nav
            anchors { top: header.bottom; bottom: parent.bottom; left: parent.left }
            width: 224
            color: win.th.surface
            readonly property var entries: win.webinar
                ? [{ heading: qsTr("Setup") }, { part: "details", label: qsTr("Details") }, { part: "bios", label: qsTr("Presenter bios") }, { part: "theming", label: qsTr("Theming") },
                   { heading: qsTr("Registration") }, { part: "registration", label: qsTr("Configuration") }, { part: "attendees", label: qsTr("Attendee status") },
                   { part: "emails", label: qsTr("Emails"), top: true }, { part: "reports", label: qsTr("Reports"), top: true }, { part: "apps", label: qsTr("Connect apps"), top: true }]
                : [{ part: "details", label: qsTr("Details"), top: true }, { part: "theming", label: qsTr("Theming"), top: true }, { part: "emails", label: qsTr("Emails"), top: true }, { part: "reports", label: qsTr("Reports"), top: true }]
            // (A short window scrolls it.)
            Flickable {
                anchors.fill: parent; anchors.margins: 12
                contentHeight: navColumn.height
                clip: contentHeight > height
                boundsBehavior: Flickable.StopAtBounds
                // One Tab stop, the arrows through its pages (RovingColumn).
                RovingColumn {
                    id: navColumn
                    width: parent.width
                    spacing: 2
                    items: [navRows]
                    current: { for (let i = 0; i < navRows.count; i++) { const it = navRows.itemAt(i) as NavRow; if (it && it.chosen) return it } return null }
                    Accessible.role: Accessible.PageTabList
                    Accessible.name: qsTr("Navigation")
                    Repeater { id: navRows; model: nav.entries; NavRow {} }
                }
            }
            Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: win.th.divider }
        }
        Rectangle {
            id: bar
            anchors { top: header.bottom; left: nav.right; right: parent.right }
            height: 48
            color: win.th.surface
            Row {
                x: 12; anchors.verticalCenter: parent.verticalCenter
                spacing: 4
                TipButton { objectName: "saveEvent"; icon: "save-20"; text: events.formSaving ? qsTr("Saving...") : qsTr("Save"); usable: events.formNamed && !events.formSaving; onClicked: events.saveForm() }
                TipButton {
                    objectName: "manageApps"
                    visible: win.webinar
                    icon: "apps-20"; text: qsTr("Manage apps"); usable: events.formSaved && !!events.current && !!events.current.join_url; why: qsTr("Available after you save.")
                    onClicked: win.openMeetingDetails(events.current.join_url, events.current.start || "")
                }
                TipButton { objectName: "meetingOptions"; icon: "settings-20"; text: qsTr("Meeting options"); onClicked: events.openAllOptions() }
            }
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: win.th.divider }
        }
        Rectangle {
            id: noticeBar
            anchors { top: bar.bottom; left: nav.right; right: parent.right }
            readonly property bool bad: !!win.notice && win.notice.intent === "error"
            visible: !!win.notice
            height: visible ? Math.max(36, noticeText.implicitHeight + 16) : 0
            color: bad ? win.th.pick("#FDF6F6", "#3F1011", "#000000") : win.th.pick("#F1FAF1", "#052505", "#000000")
            border.width: 1; border.color: bad ? win.th.pick("#EEACB2", "#6E0811", "#FFFFFF") : win.th.pick("#9FD89F", "#107C10", "#FFFFFF")
            FluentIcon { x: 12; anchors.verticalCenter: parent.verticalCenter; size: 20; name: noticeBar.bad ? "dismiss-circle-20-filled" : "checkmark-circle-20-filled"
                         color: noticeBar.bad ? win.th.pick("#D13438", "#DC626D", "#FFFFFF") : win.th.pick("#107C10", "#54B054", "#FFFFFF") }
            Text {
                id: noticeText
                objectName: "eventNotice"
                x: 40; width: parent.width - 88; anchors.verticalCenter: parent.verticalCenter
                wrapMode: Text.Wrap; textFormat: Text.PlainText
                text: win.notice ? win.notice.text : ""
                font.family: win.th.font; font.pixelSize: 14; color: win.th.text
                Accessible.role: Accessible.AlertMessage; Accessible.name: text
            }
            EventButton { th: win.th; anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter; width: 28; height: 28; pad: 4; icon: "dismiss-20"; Accessible.name: qsTr("Dismiss"); onClicked: win.notice = null }
        }
        EventsView {
            id: events
            anchors { top: noticeBar.bottom; left: nav.right; right: parent.right; bottom: parent.bottom }
            classic: true
            onToast: d => win.say(d)
            onNewExperience: key => win.newExperience(key)
            onOpenMeetingDetails: (url, start) => win.openMeetingDetails(url, start)
        }
        UnsavedChangesDialog { id: saveFirst; first: true; th: win.th; canSave: events.formNamed && !events.formSaving; onSave: events.saveForm(); onSaved: Qt.callLater(() => events.showPart(win.next)) }
        UnsavedChangesDialog { id: unsaved; th: win.th; canSave: events.formNamed && !events.formSaving; onSave: events.saveForm(); onDiscarded: win.leave() }
    }
    /// For the tests: the form's view and the question on closing.
    readonly property alias view: events
    readonly property alias question: unsaved
    readonly property alias saveQuestion: saveFirst

    // A button that says why it can't be used yet.
    component TipButton: EventButton {
        id: tb
        th: win.th
        property string why: ""
        ToolTip.visible: !usable && why !== "" && tipHover.hovered; ToolTip.text: why
        HoverHandler { id: tipHover }
        Accessible.description: usable ? "" : why
    }
    // A page of the navigation, or a group's title.
    component NavRow: Rectangle {
        id: row
        required property var modelData
        readonly property bool heading: !!modelData.heading
        readonly property bool chosen: !heading && events.part === modelData.part
        width: navColumn.width; height: 36; radius: 4
        enabled: !heading
        color: chosen || rowHover.hovered && !heading ? win.th.pick("#F0F0F0", "#3D3D3D", win.th.hcHighlight) : "transparent"
        Rectangle { visible: row.chosen; x: 0; anchors.verticalCenter: parent.verticalCenter; width: 3; height: 18; radius: 2; color: win.th.onFill(row, win.th.brand) }
        Text {
            x: row.heading || row.modelData.top ? 12 : 28
            anchors.verticalCenter: parent.verticalCenter; width: parent.width - x - 8; elide: Text.ElideRight
            textFormat: Text.PlainText; text: row.modelData.heading || row.modelData.label
            font.family: win.th.font; font.pixelSize: 14; font.weight: row.heading || row.chosen ? Font.DemiBold : Font.Normal
            color: win.th.onFill(row, row.heading ? win.th.textSecondary : win.th.text)
        }
        HoverHandler { id: rowHover; enabled: !row.heading; cursorShape: Qt.PointingHandCursor }
        TapHandler { enabled: !row.heading; onTapped: win.go(row.modelData.part) }
        Rectangle { visible: row.activeFocus; anchors.fill: parent; radius: 4; color: "transparent"; border.width: 2; border.color: win.th.text }
        Accessible.role: heading ? Accessible.Heading : Accessible.PageTab
        Accessible.name: heading ? modelData.heading : modelData.label
        Accessible.selected: chosen
        Accessible.onPressAction: if (!row.heading) win.go(row.modelData.part)
    }
}
