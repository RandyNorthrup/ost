// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A dialog that opens again starts where it did the first time (TASK-1271),
// not on the button that closed it: an Enter typed at that moment would press
// Delete, Leave or Remove. The background does it for every popup
// (popup_start.mjs, in FluentSurface and PopupStart); that each modal one has
// such a background is tools/lint/qml_keyboard.py's to see.
Item {
    id: top
    width: 1200
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    CalendarBackend { id: calendarBackend }
    SettingsBackend { id: settingsBackend }
    AppHostBackend { id: appHost }
    QtObject { id: webAppsProfile }
    // (The app window's part the shortcuts' dialog reads.)
    QtObject { id: window; property bool active: true; property string shortcutProfile: ""; function setShortcutProfile() {} }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.appHost = appHost; Backends.settings = settingsBackend
    }

    TextInput { id: under; width: 300; height: 30; activeFocusOnTab: true }

    component Press: Rectangle {
        property int presses: 0
        width: 50; height: 20
        activeFocusOnTab: true
        Keys.onReturnPressed: presses++
        Keys.onEnterPressed: presses++
        Keys.onSpacePressed: presses++
    }
    component Field: TextInput { width: 50; height: 20; activeFocusOnTab: true }
    component Dialog_: Popup {
        property Item last
        modal: true; focus: true
        width: 300; height: 200
        background: Ost.FluentSurface {}
    }
    Component { id: press; Press {} }
    Component { id: plain; Dialog_ { last: b; Column { Press {} Press { id: b } } } }
    Component { id: ownField; Dialog_ { last: b; Column { Field { focus: true } Press { id: b } } } }
    Component { id: fieldAsItOpens; Dialog_ { last: b; onOpened: f.forceActiveFocus(); Column { Field { id: f } Press { id: b } } } }
    Component { id: contentFirst; Dialog_ { last: b; onAboutToShow: contentItem.focus = true; Column { Press {} Press { id: b } } } }
    // (Its content in a focus scope of its own: a Loader.)
    Component { id: loaded; Dialog_ {
        last: l.item ? l.item.children[1] : null
        Loader { id: l; focus: true; sourceComponent: Component { Column { Field { focus: true } Press {} } } }
    } }
    Component { id: madeAnew; Dialog_ {
        last: l.item ? l.item.children[1] : null
        onAboutToShow: l.active = true
        onClosed: l.active = false
        Loader { id: l; focus: true; active: false; sourceComponent: Component { Column { Field { focus: true } Press {} } } }
    } }
    // (Its first place left as it is used: next() turns the page, or empties
    // the list.)
    component Pages: Dialog_ { property Item start; property bool turned: false; function next() { turned = true } }
    Component { id: startHidden; Pages {
        id: hp
        start: s; last: b
        Column { Press { id: s; focus: true; visible: !hp.turned } Press { id: b } }
    } }
    Component { id: startOff; Pages {
        id: op
        start: s; last: b
        Column { Press { id: s; focus: true; enabled: !op.turned } Press { id: b } }
    } }
    Component { id: startGone; Pages {
        id: gp
        start: rows.count ? rows.itemAt(0) : null; last: b
        Column {
            Repeater { id: rows; model: gp.turned ? 0 : 2; Press { required property int index; focus: index === 0 } }
            Press { id: b }
        }
    } }
    // (A list has the keyboard in its current row.)
    Component { id: rowsOnly; Dialog_ {
        id: rd
        property var rows: 5
        readonly property ListView list: rl
        contentItem: ListView {
            id: rl
            focus: true
            model: rd.rows
            delegate: Row {
                readonly property Item press: rb
                activeFocusOnTab: true
                Press { id: rb }
            }
        }
    } }
    Component { id: otherBackground; Dialog_ { last: b; background: Rectangle { Ost.PopupStart {} } Column { Press {} Press { id: b } } } }

    TestCase {
        name: "PopupStart"
        when: windowShown

        function kind(item) { return String(item).split("(")[0] }
        function openIt(d) {
            under.forceActiveFocus()
            d.open()
            tryCompare(d, "opened", true)
            wait(0)
            return top.Window.activeFocusItem
        }
        function closeIt(d) {
            d.close()
            tryCompare(d, "visible", false)
            wait(0)
        }

        function test_each_kind_starts_again_data() {
            return [
                { tag: "nothing chosen", made: plain },
                { tag: "a field with focus: true", made: ownField, field: true },
                { tag: "a field focused as it opens", made: fieldAsItOpens, field: true },
                { tag: "its content focused as it opens", made: contentFirst },
                { tag: "content in a Loader", made: loaded, field: true },
                { tag: "content made anew each time", made: madeAnew, field: true },
                { tag: "another background", made: otherBackground }
            ]
        }
        function test_each_kind_starts_again(d) {
            const dlg = createTemporaryObject(d.made, top)
            for (let i = 0; i < 3; i++) {
                const at = openIt(dlg)
                compare(at instanceof TextInput, !!d.field, "opening " + i + ": " + at)
                for (const k of [Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space]) keyClick(k)
                compare(dlg.last.presses, 0, "Enter and Space press nothing")
                keyClick(Qt.Key_Tab)
                verify(top.Window.activeFocusItem !== at && top.Window.activeFocusItem.activeFocusOnTab, "Tab goes on from there")
                dlg.last.forceActiveFocus()
                compare(top.Window.activeFocusItem, dlg.last)
                closeIt(dlg)
                compare(top.Window.activeFocusItem, under, "back where it was")
            }
        }

        /// A wizard's first page, a list's first row: not there any more, the
        /// dialog itself has the keyboard, and nothing unseen is pressed.
        function test_a_first_place_that_is_gone_data() {
            const kinds = { "hidden": startHidden, "off": startOff, "gone": startGone }, rows = []
            for (const k in kinds) for (const open of [true, false])
                rows.push({ tag: k + (open ? " while it's open" : " while it's closed"), made: kinds[k], open: open })
            return rows
        }
        function test_a_first_place_that_is_gone(d) {
            failOnWarning(/TypeError/)
            const dlg = createTemporaryObject(d.made, top)
            compare(openIt(dlg), dlg.start, "its first place, the first time")
            dlg.last.forceActiveFocus()
            if (d.open) { dlg.next(); wait(0) }
            closeIt(dlg)
            if (!d.open) dlg.next()
            const at = openIt(dlg)
            compare(kind(at), "QQuickPopupItem", "the dialog itself")
            for (const k of [Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space]) keyClick(k)
            compare(dlg.last.presses, 0)
            if (dlg.start) compare(dlg.start.presses, 0, "nothing unseen is pressed")
            keyClick(Qt.Key_Tab)
            compare(top.Window.activeFocusItem, dlg.last, "Tab goes to the first one there is")
        }

        /// A list opens on its current row: not on the one that was current
        /// the first time, nor on the button used in one.
        function test_a_list_starts_at_its_current_row() {
            const dlg = createTemporaryObject(rowsOnly, top), l = dlg.list
            const at = (row, why) => { l.forceLayout(); verify(top.Window.activeFocusItem === l.itemAtIndex(row), why + ": " + top.Window.activeFocusItem) }
            openIt(dlg)
            at(0, "the first one")
            l.currentIndex = 2
            at(2, "another row")
            closeIt(dlg)
            openIt(dlg)
            at(2, "the row it is on")
            const used = l.itemAtIndex(1).press
            used.forceActiveFocus()
            closeIt(dlg)
            openIt(dlg)
            at(2, "not the button in another row")
            keyClick(Qt.Key_Return)
            compare(used.presses, 0)
            closeIt(dlg)
            l.currentIndex = 4
            openIt(dlg)
            at(4, "chosen while it was closed")
        }
        /// The row that had the keyboard is destroyed while the list is closed.
        function test_a_list_whose_rows_are_made_anew_data() {
            return [
                { tag: "all of them", change: (d, l) => { d.rows = ["c", "d", "e"]; l.currentIndex = 1 }, row: 1 },
                { tag: "in another order", change: d => { const m = d.rows.slice().reverse(); d.rows = []; d.rows = m }, row: 0 },
                { tag: "fewer", change: d => d.rows = ["a"], row: 0 },
                { tag: "none", change: d => d.rows = [] }
            ]
        }
        function test_a_list_whose_rows_are_made_anew(d) {
            failOnWarning(/TypeError/)
            const dlg = createTemporaryObject(rowsOnly, top, { rows: ["a", "b", "c", "d"] }), l = dlg.list
            for (const inRow of [false, true]) {
                dlg.rows = ["a", "b", "c", "d"]
                openIt(dlg)
                l.forceLayout()
                l.currentIndex = 2
                const used = inRow ? l.itemAtIndex(2).press : l.itemAtIndex(2)
                used.forceActiveFocus()
                compare(top.Window.activeFocusItem === used, true)
                closeIt(dlg)
                d.change(dlg, l)
                wait(0)
                openIt(dlg)
                l.forceLayout()
                const now = top.Window.activeFocusItem
                if (d.row === undefined) verify(now === l, "the list itself: " + now)
                else verify(now === l.itemAtIndex(l.currentIndex) && l.currentIndex === d.row, "row " + l.currentIndex + ": " + now)
                closeIt(dlg)
            }
        }
        function test_a_list_filled_after_it_opened() {
            const dlg = createTemporaryObject(rowsOnly, top, { rows: 0 }), l = dlg.list
            compare(openIt(dlg), l, "no rows yet")
            dlg.rows = 3
            tryVerify(() => l.currentItem && l.currentItem.activeFocus)
            closeIt(dlg)
            openIt(dlg)
            verify(l.currentItem.activeFocus, "its first row again: " + top.Window.activeFocusItem)
        }

        /// The app's own, each with a stand-in for its last button: most get
        /// theirs with TASK-0857's rounds. (WorkflowsDialog can't be made
        /// without its web page.)
        function test_the_apps_own_start_again_data() {
            const props = { GroupPictureDialog: { th: theme, app: appHost, chats: chatBackend }, TransferDialog: { look: theme } }
            for (const n of ["DiscardEventDialog", "RecordingConsentDialog", "RingOthersDialog", "SignOutDialog"]) props[n] = { th: theme }
            return dialogs.map(n => ({ tag: n, props: props[n] || {} }))
        }
        readonly property var dialogs: [
            "AboutBotDialog", "AddMembersDialog", "AddPeopleDialog", "AdmitSuspectedDialog",
            "AgentStore", "AiInterpreterDialog", "AiInterpreterModeDialog", "AppDetailsDialog",
            "AppPermissionsDialog", "AssignRoomsDialog", "AudioTestDialog", "AutoLocationDialog",
            "BannerImageDialog", "BreakoutCsvDialog", "BreakoutSettingsDialog", "BreakoutTextDialog",
            "CameraSettingsDialog", "CaptchaDialog", "ChannelEditDialog", "ChannelEmailDialog",
            "ChannelNotifyDialog", "CloudPicker", "ConfirmDialog", "ContactSyncQrDialog",
            "ContentCameraDialog", "ContextlessDialog", "CreateChannelDialog", "CreateTeamDialog",
            "CrossPostDialog", "CustomizeReactions", "CustomReminderDialog", "DeviceCartDialog",
            "DeviceDetailsDialog", "DiscardEventDialog", "DownloadsFlyout", "EditTeamDialog",
            "ExistingPageDialog", "FaceCaptureDialog", "ForwardDialog", "GreetingDialog",
            "GroupPictureDialog", "ImmersiveReader", "KeyboardShortcuts", "LeaveChatDialog",
            "LeaveSelectionDialog", "LiveMeetingsDialog", "LockMeetingDialog", "MeetingFileShareDialog",
            "MeetingOptionsDialog", "MeetingReportDialog", "MeetingTabDialog", "MobileAppDialog",
            "ModeratorsDialog", "OneDriveShare", "OutlookEditorSettings", "OutlookEmailReminder",
            "OutlookNewCategory", "OutlookUploadTo", "PauseNotificationsDialog", "PersonalCloudPicker",
            "PersonalRefusedDialog", "PlaylistPicker", "PreMeetingConsentDialog", "PremiumDialog",
            "ProfileCard", "ProfilePictureDialog", "RecapShareDialog", "RecapTemplateEditor",
            "RecapTemplateNameDialog", "RecordingConsentDialog", "RecordStartDialog", "RenameMyselfDialog", "ReportDialog",
            "ReportUserDialog", "RingOthersDialog", "RoleChangeDialog", "SectionDialog",
            "ShareChannelDialog", "ShareContactDialog", "ShareFileDialog", "ShareForm",
            "ShareMeetingInviteDialog", "SignOutDialog", "TabAboutDialog", "TabConfigDialog",
            "TagDialog", "TaskModuleDialog", "TeamActionDialog", "TeamPictureDialog", "TransferDialog",
            "UnparkDialog", "VideoClipRecorder", "VoiceCaptureDialog", "WebAuthDialog"
        ]
        function test_the_apps_own_start_again(d) {
            const made = Qt.createComponent("../qml/" + d.tag + ".qml")
            compare(made.status, Component.Ready, made.errorString())
            const dlg = createTemporaryObject(made, top, d.props)
            verify(dlg)
            const first = kind(openIt(dlg))
            const last = createTemporaryObject(press, dlg.contentItem)
            last.forceActiveFocus()
            compare(top.Window.activeFocusItem, last)
            closeIt(dlg)
            const again = openIt(dlg)
            verify(again !== last, "not on the button that had it last")
            compare(kind(again), first)
            keyClick(Qt.Key_Return)
            compare(last.presses, 0)
            closeIt(dlg)
        }
    }
}
