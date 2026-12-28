// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Nested TapHandlers in ActivityView, SettingsView, TitleBar, and
// MeetingPeoplePicker (TASK-1235):
// - ActivityView.qml:520 missed-call Call and Chat buttons inside openItem
// - SettingsView.qml:4050 green-screen color swatch inside preview picker
// - SettingsView.qml:6272 MemberRow Delete button inside toggle()
// - TitleBar.qml:2060 status note box Edit button inside showPage("note")
// - MeetingPeoplePicker.qml:117 attendee tag Remove inside open/focus box
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 900

    Ost.Theme { id: theme }
    Backend {
        id: backend
        userMri: "8:orgid:me"
        mockReturns: ({
            regionalFormatsJson: "{}",
            ecsSetting: "",
            numericDate: "",
            picture: "",
            appPicture: "",
            previewColorAt: "#00ff00",
            greenScreenDetected: "#00ff00"
        })
    }
    SettingsBackend {
        id: settingsBackend
        mockReturns: ({ settingsSearch: "[]" })
    }
    ChatBackend { id: chatBackend }
    CallBackend {
        id: callBackend
        mockReturns: ({
            audioDevices: "{\"inputs\":[],\"outputs\":[]}",
            betterTogetherDevices: "[]",
            videoDevices: "{\"devices\":[{\"id\":\"cam0\",\"name\":\"Cam\"}],\"opens\":\"cam0\"}",
            setCameraPreview: true,
            cameraPreviewRunning: true
        })
    }
    AppHostBackend { id: appHostBackend }
    FilesBackend { id: filesBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.settings = settingsBackend
        Backends.chat = chatBackend
        Backends.call = callBackend
        Backends.appHost = appHostBackend
        Backends.files = filesBackend
    }

    QtObject {
        id: window
        property var copilotState: ({})
        property bool copilotInstalled: false
        property bool darkCallSetting: false
        property bool appBarNames: true
        property bool appBarAutoCollapse: false
        property bool splitView: false
        property bool singlePointReordering: false
        property string plansUrl: ""
        property var md: null
        property Item activeFocusItem: null
    }
    QtObject {
        id: videoEffects
        property real brightness: 0
        property bool denoising: false
        property color detectedColor: "green"
        property bool greenScreen: true
        property color greenScreenColor: "green"
        property bool greenScreenShown: true
        property bool mirror: true
        property bool softFocus: false
        property var colorSets: []
        function setBrightness(v) {}
        function setDenoising(v) {}
        function setGreenScreen(v) {}
        function setGreenScreenColor(v) { colorSets = colorSets.concat([v]); greenScreenColor = v }
        function setMirror(v) {}
        function setSoftFocus(v) {}
    }
    QtObject { id: callWindow; property var meeting: null; function showMutedNotice() {} }
    QtObject { id: titleBar; property string presence: "Available" }
    Ost.QuickMessageSender { id: sender; chats: chatBackend; me: "8:orgid:me" }

    NestedTapCase {
        name: "NestedTapsControls"

        function ownTapHandlers(item) {
            const out = []
            if (!item || !item.resources) return out
            for (let i = 0; i < item.resources.length; ++i) {
                if (item.resources[i] instanceof TapHandler) out.push(item.resources[i])
            }
            return out
        }

        function test_activity_view_missed_call_buttons_do_not_open_item() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ActivityView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const items = [{
                id: "act1", kind: "missedCall", title: "Ann Lee",
                preview: "Missed call", time: "2026-12-20T10:00:00Z", unread: true,
                context: "Calls"
            }]
            const v = createTemporaryObject(c, top, { width: 379, height: 600, items: items })
            verify(v)
            let row = null, callBtn = null, chatBtn = null
            tryVerify(() => {
                row = find(v, i => i.visible && i.Accessible.role === Accessible.ListItem && i.Accessible.name === "Ann Lee")
                if (!row) return false
                callBtn = find(row, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Call")
                chatBtn = find(row, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Chat")
                return !!callBtn && !!chatBtn
            }, 3000, "ActivityView missed-call row and buttons")
            waitForRendering(v)

            let opens = 0, calls = 0, chats = 0
            v.openItem.connect(() => opens++)
            v.callBack.connect(() => calls++)
            v.chatWith.connect(() => chats++)

            // Clicking Call calls back once without opening the item.
            mouseClick(callBtn, callBtn.width / 2, callBtn.height / 2)
            compare(calls, 1, "Call emitted callBack once")
            compare(opens, 0, "Call button must not also emit openItem")

            // Clicking Chat opens chat once without opening the item.
            mouseClick(chatBtn, chatBtn.width / 2, chatBtn.height / 2)
            compare(chats, 1, "Chat emitted chatWith once")
            compare(opens, 0, "Chat button must not also emit openItem")

            // Double click, long press, drag away on Call do not emit openItem.
            calls = 0; opens = 0
            mouseDoubleClickSequence(callBtn, callBtn.width / 2, callBtn.height / 2)
            compare(opens, 0, "double click on Call must not emit openItem")
            calls = 0; opens = 0
            longPress(callBtn, callBtn.width / 2, callBtn.height / 2)
            compare(calls, 0); compare(opens, 0)
            dragAway(callBtn, callBtn.width / 2, callBtn.height / 2, 120, 0)
            compare(calls, 0); compare(opens, 0)

            // Outer row click beside buttons opens item once.
            mouseClick(row, 20, 20)
            compare(opens, 1, "clicking row beside buttons emits openItem once")

            // Keyboard Enter opens selected item once.
            opens = 0
            v.enterToOpen = true
            v.forceActiveFocus()
            keyClick(Qt.Key_Return)
            compare(opens, 1, "Return opens activity item once")
        }

        function test_settings_green_screen_swatch_does_not_pick_preview_color() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/SettingsView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            videoEffects.greenScreen = true
            videoEffects.greenScreenShown = true
            videoEffects.colorSets = []
            const v = createTemporaryObject(c, top, { width: 1100, height: 800 })
            verify(v)
            v.pageForTest("devices")
            let swatch = null
            tryVerify(() => !!(swatch = find(v, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Select a color" && i.width > 0)), 3000, "green-screen swatch")
            waitForRendering(v)
            for (let f = swatch.parent; f; f = f.parent) {
                if (f.contentY !== undefined && f.contentItem) {
                    const pt = swatch.mapToItem(f.contentItem, 0, 0)
                    f.contentY = Math.max(0, pt.y - 300)
                    break
                }
            }
            waitForRendering(v)
            const sp = swatch.mapToItem(top, swatch.width / 2, swatch.height / 2)
            verify(sp.y > 0 && sp.y < top.height, "swatch scrolled into view: y=" + sp.y)

            // First click enters picking mode.
            backend.mockCalls = []
            mouseClick(swatch, swatch.width / 2, swatch.height / 2)
            verify(backend.mockCalls.some(x => x[0] === "setGreenScreenPicking" && x[1] === true), "first swatch click starts picking")

            // Second click on swatch while picking cancels picking without calling previewColorAt.
            backend.mockCalls = []
            videoEffects.colorSets = []
            mouseClick(swatch, swatch.width / 2, swatch.height / 2)
            compare(backend.mockCalls.filter(x => x[0] === "previewColorAt").length, 0, "clicking swatch while picking must not sample previewColorAt")
            compare(videoEffects.colorSets.length, 0, "clicking swatch while picking must not setGreenScreenColor")
            verify(backend.mockCalls.some(x => x[0] === "setGreenScreenPicking" && x[1] === false), "second swatch click stops picking")

            // Enter picking again: double click, long press, drag away on swatch never sample previewColorAt.
            mouseClick(swatch, swatch.width / 2, swatch.height / 2)
            backend.mockCalls = []
            longPress(swatch, swatch.width / 2, swatch.height / 2)
            compare(backend.mockCalls.filter(x => x[0] === "previewColorAt").length, 0)
            compare(backend.mockCalls.filter(x => x[0] === "setGreenScreenPicking").length, 0)
            dragAway(swatch, swatch.width / 2, swatch.height / 2, -100, -40)
            compare(backend.mockCalls.filter(x => x[0] === "previewColorAt").length, 0)
            compare(backend.mockCalls.filter(x => x[0] === "setGreenScreenPicking").length, 0)
            mouseDoubleClickSequence(swatch, swatch.width / 2, swatch.height / 2)
            compare(backend.mockCalls.filter(x => x[0] === "previewColorAt").length, 0)

            // Outer preview click beside swatch while picking DOES sample previewColorAt once.
            // (Double click toggled picking false->true, or ensure picking is true by checking.)
            if (!backend.mockCalls.length || backend.mockCalls[backend.mockCalls.length - 1][1] === false) {
                mouseClick(swatch, swatch.width / 2, swatch.height / 2)
            }
            const preview = swatch.parent.parent
            backend.mockCalls = []
            videoEffects.colorSets = []
            mouseClick(preview, 60, 60)
            compare(backend.mockCalls.filter(x => x[0] === "previewColorAt").length, 1, "clicking preview beside swatch samples previewColorAt once")
            compare(videoEffects.colorSets.length, 1, "clicking preview sets green screen color once")
        }

        function test_settings_delegate_member_row_delete_does_not_toggle() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/SettingsView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            backend.peopleNamesJson = JSON.stringify({ "8:orgid:ann": "Ann Lee" })
            settingsBackend.settingsJson = JSON.stringify({
                props: {},
                mt: { delegation: { userDelegates: { delegates: [{ userMri: "8:orgid:ann", allowedActions: {} }] } } }
            })
            const v = createTemporaryObject(c, top, { width: 1100, height: 800 })
            verify(v)
            v.pageForTest("calls")
            v.subPage = "delegates"
            let mr = null, delBtn = null
            tryVerify(() => {
                mr = find(v, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Ann Lee" && i.expander === true)
                if (!mr) return false
                delBtn = find(mr, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Delete")
                return !!delBtn
            }, 3000, "MemberRow and Delete button")
            waitForRendering(v)

            // Clicking Delete removes delegate once and must not expand the row.
            settingsBackend.mockCalls = []
            compare(mr.expanded, false, "delegate row starts collapsed")
            mouseClick(delBtn, delBtn.width / 2, delBtn.height / 2)
            compare(settingsBackend.mockCalls.filter(x => x[0] === "changeSetting").length, 1, "Delete called changeSetting once")
            compare(mr.expanded, false, "clicking MemberRow Delete must not toggle expansion")

            // Double click, long press, drag away on Delete do not toggle expansion.
            mouseDoubleClickSequence(delBtn, delBtn.width / 2, delBtn.height / 2)
            compare(mr.expanded, false, "double click on Delete must not toggle expansion")
            settingsBackend.mockCalls = []
            longPress(delBtn, delBtn.width / 2, delBtn.height / 2)
            compare(settingsBackend.mockCalls.filter(x => x[0] === "changeSetting").length, 0)
            compare(mr.expanded, false)
            dragAway(delBtn, delBtn.width / 2, delBtn.height / 2, -100, 0)
            compare(settingsBackend.mockCalls.filter(x => x[0] === "changeSetting").length, 0)
            compare(mr.expanded, false)

            // Clicking MemberRow beside Delete expands it once.
            mouseClick(mr, 80, mr.height / 2)
            compare(mr.expanded, true, "clicking MemberRow beside Delete expands row")
        }

        function test_title_bar_status_note_edit_fires_once() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/TitleBar.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const bar = createTemporaryObject(c, top, { width: 1200, statusNote: "In a meeting", quickSender: sender })
            verify(bar)
            waitForRendering(bar)

            // Open profile flyout.
            const prof = find(bar, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Your profile")
            verify(prof, "profile button")
            mouseClick(prof, prof.width / 2, prof.height / 2)

            let noteBox = null
            tryVerify(() => !!(noteBox = find(top.Window.contentItem, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Your current status message: In a meeting")), 3000, "status note box")

            // Hover noteBox to reveal Edit button.
            mouseMove(noteBox, noteBox.width / 2, noteBox.height / 2)
            let editBtn = null
            tryVerify(() => !!(editBtn = find(noteBox, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Set status message")), 2000, "Edit status message button")

            const outerHandlers = ownTapHandlers(noteBox)
            const innerHandlers = ownTapHandlers(editBtn)
            compare(outerHandlers.length, 1, "noteBox outer TapHandler")
            compare(innerHandlers.length, 1, "editBtn inner TapHandler")
            let outerCount = 0, innerCount = 0
            outerHandlers[0].tapped.connect(() => outerCount++)
            innerHandlers[0].tapped.connect(() => innerCount++)

            // Long press & drag away on Edit fire neither handler.
            longPress(editBtn, editBtn.width / 2, editBtn.height / 2)
            compare(innerCount, 0); compare(outerCount, 0)
            dragAway(editBtn, editBtn.width / 2, editBtn.height / 2, -80, 0)
            compare(innerCount, 0); compare(outerCount, 0)

            // Clicking Edit fires inner once and MUST NOT also fire outer noteBox TapHandler.
            mouseClick(editBtn, editBtn.width / 2, editBtn.height / 2)
            compare(innerCount, 1, "Edit button TapHandler fired once")
            compare(outerCount, 0, "Edit button click must not also fire outer noteBox TapHandler")

            // Reopen flyout on main page: clicking noteBox beside Edit fires outer once.
            keyClick(Qt.Key_Escape)
            mouseClick(prof, prof.width / 2, prof.height / 2)
            tryVerify(() => !!(noteBox = find(top.Window.contentItem, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Your current status message: In a meeting")), 3000, "status note box reopened")
            outerCount = 0
            mouseClick(noteBox, 24, noteBox.height / 2)
            compare(outerCount, 1, "clicking noteBox beside Edit fires outer handler once")
            keyClick(Qt.Key_Escape)
        }

        function test_meeting_people_picker_tag_remove_does_not_open_dropdown() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/MeetingPeoplePicker.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const ann = { mri: "8:orgid:ann", displayName: "Ann Lee" }
            const bob = { mri: "8:orgid:bob", displayName: "Bob Kim" }
            const p = createTemporaryObject(c, top, { x: 40, y: 40, picked: [ann], candidates: [ann, bob] })
            verify(p)
            let tag = null
            tryVerify(() => !!(tag = find(p, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Remove Ann Lee")), 2000, "attendee tag")
            waitForRendering(p)

            let changes = []
            p.changed.connect(list => { changes.push(list); p.picked = list })

            // Long press & drag away on tag do not remove or open dropdown.
            top.forceActiveFocus()
            p.open = false
            longPress(tag, tag.width / 2, tag.height / 2)
            compare(changes.length, 0); compare(p.open, false)
            dragAway(tag, tag.width / 2, tag.height / 2, 120, 0)
            compare(changes.length, 0); compare(p.open, false)

            // Clicking tag removes attendee once and must not open the dropdown.
            mouseClick(tag, tag.width / 2, tag.height / 2)
            compare(changes.length, 1, "tag click emitted changed once")
            compare(changes[0].length, 0, "tag click removed attendee")
            compare(p.open, false, "clicking tag to remove must not also open the picker dropdown")

            // Double click on a tag does not open the dropdown either.
            p.picked = [ann, bob]
            tryVerify(() => !!(tag = find(p, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name === "Remove Ann Lee")), 2000)
            p.open = false
            mouseDoubleClickSequence(tag, tag.width / 2, tag.height / 2)
            compare(p.open, false, "double click on tag must not open dropdown")

            // Clicking picker box beside tags DOES open the dropdown.
            p.picked = [ann]
            p.open = false
            mouseClick(p, p.width - 40, p.height / 2)
            compare(p.open, true, "clicking picker box beside tags opens dropdown")

            // Keyboard Backspace in empty field removes the picked attendee once.
            changes = []
            keyClick(Qt.Key_Backspace)
            compare(changes.length, 1, "Backspace removed attendee once")
            compare(changes[0].length, 0)
        }
    }
}
