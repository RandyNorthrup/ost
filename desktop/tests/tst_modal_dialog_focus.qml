// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// An open dialog has the keyboard (TASK-1271): a letter doesn't go into the
// field under it, Tab reaches its buttons, Esc closes it, and the field under
// it has the focus again. A dialog that starts on a field of its own does
// that still. (tools/lint/qml_keyboard.py wants `focus: true` on every modal
// popup; these are real ones of each kind.)
Item {
    id: top
    width: 1100
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    AppHostBackend { id: appHost }
    // (The app window's part the shortcuts' dialog reads.)
    QtObject { id: window; property string shortcutProfile: ""; function setShortcutProfile() {} }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.appHost = appHost; Backends.settings = settingsBackend }

    TextInput { id: under; width: 300; height: 30; activeFocusOnTab: true }

    Component { id: teamAction; Ost.TeamActionDialog { function go() { start("archive", "Team") } } }
    Component { id: teamPicture; Ost.TeamPictureDialog { function go() { start() } } }
    Component { id: channelEdit; Ost.ChannelEditDialog { function go() { start({ id: "19:c", name: "Plans", description: "" }) } } }
    Component { id: channelNotify; Ost.ChannelNotifyDialog { function go() { start({ id: "19:c", name: "Plans" }) } } }
    Component { id: tabAbout; Ost.TabAboutDialog { function go() { start({ app_id: "a1" }) } } }
    Component { id: bannerImage; Ost.BannerImageDialog { function go() { open() } } }
    Component { id: editTeam; Ost.EditTeamDialog { function go() { start({ name: "Team", description: "" }) } } }
    Component { id: unpark; Ost.UnparkDialog { function go() { start() } } }
    Component { id: newCategory; Ost.OutlookNewCategory { function go() { openNew() } } }
    Component { id: recapShare; Ost.RecapShareDialog { function go() { openFor({}) } } }
    Component { id: shortcuts; Ost.KeyboardShortcuts { function go() { open() } } }
    Component { id: moderators; Ost.ModeratorsDialog { function go() { start() } } }
    // (Those that open with an answer, not under the click that asked.)
    SettingsBackend { id: settingsBackend }
    QtObject { id: webAppsProfile }
    Component { id: lastOwner; Ost.TeamActionDialog { function go() { start("lastOwner", "Team") } } }
    Component { id: addMembers; Ost.AddMembersDialog { function go() { start("g1", "19:t", "Team") } } }
    Component { id: joinTeam; Ost.JoinTeamPage {
        function go() { chatBackend.channelActionResult = JSON.stringify({ op: "team-join-code", channel: "", ok: false, error: "404", n: 1 }) }
    } }
    Component { id: events; Ost.EventsView {
        width: 1100; height: 900
        property bool preview: false
        function go() { if (preview) emailEditorForTest(0, true); else shareForTest(true) }
    } }
    Component { id: people; Ost.PeopleView {
        width: 1100; height: 900
        function go() { addPhoneContact("5550100") }
    } }

    TestCase {
        id: t
        name: "ModalDialogFocus"
        when: windowShown

        function init() {
            under.text = ""
            under.forceActiveFocus()
        }
        function inside(d) {
            let i = top.Window.activeFocusItem
            while (i && i !== d.contentItem.parent) i = i.parent
            return !!i
        }

        // (stops: its buttons take the focus; the others' do as TASK-0857's
        // batches reach them. field: it starts on a field of its own.)
        function test_the_keyboard_is_in_the_dialog_data() {
            return [
                { tag: "TeamPictureDialog", made: teamPicture },
                { tag: "ChannelNotifyDialog", made: channelNotify, stops: true },
                { tag: "TeamActionDialog", made: teamAction },
                { tag: "ChannelEditDialog", made: channelEdit },
                { tag: "TabAboutDialog", made: tabAbout },
                { tag: "BannerImageDialog", made: bannerImage },
                { tag: "RecapShareDialog", made: recapShare, field: true, stops: true },
                { tag: "KeyboardShortcuts", made: shortcuts, field: true, stops: true },
                { tag: "EditTeamDialog", made: editTeam, field: true },
                { tag: "UnparkDialog", made: unpark, field: true },
                { tag: "OutlookNewCategory", made: newCategory, field: true },
                { tag: "ModeratorsDialog", made: moderators, field: true }
            ]
        }
        function test_the_keyboard_is_in_the_dialog(d) {
            const dlg = createTemporaryObject(d.made, top)
            keyClick("a")
            compare(under.text, "a", "the field under it has the keyboard first")
            dlg.go()
            tryCompare(dlg, "opened", true)
            wait(0)
            verify(inside(dlg), "the focus is in the dialog")
            const first = top.Window.activeFocusItem
            compare(first instanceof TextInput, !!d.field, "on its own field, if it starts on one")
            keyClick("b")
            compare(under.text, "a", "a letter doesn't go into the page under it")
            if (d.field) {
                compare(first.text.slice(-1), "b")
                first.clear()
            }
            keyClick(Qt.Key_Tab)
            const next = top.Window.activeFocusItem
            verify(inside(dlg), "Tab stays in the dialog")
            if (d.stops) verify(next !== first, "Tab reaches a button")
            keyClick(Qt.Key_Escape)
            tryCompare(dlg, "visible", false)
            compare(top.Window.activeFocusItem, under, "back where it was")
            keyClick("c")
            compare(under.text, "ac")
        }

        /// Somebody types a message while the answer comes in: their next
        /// Enter or Space meets the dialog, and must press nothing in it.
        function test_enter_presses_nothing_in_one_that_opens_by_itself_data() {
            return [
                { tag: "leaving a team: you're the last owner", made: lastOwner },
                { tag: "a team was made: add members", made: addMembers, field: true },
                { tag: "joining by code failed", made: joinTeam },
                { tag: "an event was published: share it", made: events, props: { current: { id: "e1", title: "Event", state: "Published" } } },
                { tag: "an event's email", made: events, props: { preview: true, current: { id: "e1", title: "Event" }, emailTemplateList: [{ templateId: "t1", templateType: "EventRecording" }] } },
                { tag: "add to contacts", made: people, field: true }
            ]
        }
        function test_enter_presses_nothing_in_one_that_opens_by_itself(d) {
            const it = createTemporaryObject(d.made, top, d.props || {})
            under.forceActiveFocus()
            keyClick("a")
            it.go()
            tryVerify(() => top.Window.activeFocusItem !== under, 2000, "it opened, with the keyboard")
            wait(0)
            const first = top.Window.activeFocusItem
            compare(first instanceof TextInput, !!d.field, "" + first)
            const asked = [chatBackend.mockCalls.length, backend.mockCalls.length]
            for (const k of [Qt.Key_Return, Qt.Key_Space, Qt.Key_Enter]) keyClick(k)
            wait(0)
            compare(top.Window.activeFocusItem, first, "still open, with the focus where it was")
            compare([chatBackend.mockCalls.length, backend.mockCalls.length], asked, "nothing was asked for")
            compare(under.text, "a")
        }
    }
}
