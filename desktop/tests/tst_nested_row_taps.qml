// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A switch or check box inside a row that has a TapHandler of its own acts
// on one click once (TASK-1207). Qt 6 gives one click to every TapHandler
// under it when the inner one keeps the default (drag threshold) policy, so
// a click on Keyboard shortcuts' View options switch flipped the setting
// twice (no change), an Outlook option's switch in a meeting's form did the
// same, and a file's check box in a chat's Files tab selected the file and
// opened it. Each click below (the switch, the name, the row's empty part)
// must count exactly one change. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000; height: 700

    Ost.Theme { id: theme }
    QtObject { id: window; property string shortcutProfile: "default"; property var appTheme: theme }
    Backend { id: backend }
    QtObject {
        id: filesBackend
        signal driveActionDone(string op, string result, string error)
        function driveAction(op, args, extra) {}
    }
    QtObject { id: chatBackend; signal accountGone() }
    Component.onCompleted: { Backends.core = backend; Backends.files = filesBackend; Backends.chat = chatBackend }

    Component { id: shortcutsComponent; Ost.KeyboardShortcuts { } }
    Component { id: outlookMenuComponent; Ost.MeetingForm.OutlookSwitchMenu { } }
    Component { id: filesComponent; Ost.PersonalFilesTab { anchors.fill: parent } }
    Component { id: switchRowComponent; Ost.SettingsParts.SwitchRow { width: 600; label: "Read receipts"; sublabel: "Let people know you've seen their messages."; link: "Learn more" } }

    TestCase {
        name: "NestedRowTaps"
        when: windowShown

        function find(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = find(item.children[i], pred)
                if (f) return f
            }
            return null
        }
        function named(item, name) { return find(item, i => i.visible && i.Accessible.name === name && i.Accessible.role !== Accessible.StaticText) }

        // Keyboard shortcuts > View options: "Highlight shortcuts from other
        // apps" (a SettingsParts.Toggle in a row that toggles the same).
        function test_view_options_switch_name_and_row_each_change_once() {
            const ks = createTemporaryObject(shortcutsComponent, top, { width: 900, height: 600 })
            verify(ks)
            ks.open()
            tryCompare(ks, "opened", true)
            ks.chosen = "chats_alt"
            const viewBtn = named(ks.contentItem, "View options")
            verify(viewBtn, "the View options button")
            mouseClick(viewBtn)
            const label = "Highlight shortcuts from other apps"
            let row = null
            tryVerify(() => { row = find(ks.contentItem.Window.window ? ks.contentItem.Window.window.contentItem : ks.contentItem, i => i.visible && i.Accessible.role === Accessible.CheckBox && i.Accessible.name === label && i.width === 291); return !!row }, 3000, "the View options row")
            const sw = find(row, i => i !== row && i.accessibleName === label)
            verify(sw, "the row's switch")
            let changes = 0
            const count = () => changes++
            ks.highlightChangesChanged.connect(count)
            const before = ks.highlightChanges
            mouseClick(sw, sw.width / 2, sw.height / 2)        // the switch
            compare(changes, 1, "a click on the switch: one change")
            compare(ks.highlightChanges, !before)
            mouseClick(row, 60, 16)                            // the name
            compare(changes, 2, "a click on the name: one change")
            compare(ks.highlightChanges, before)
            mouseClick(row, 15, 44)                            // the row's empty part
            compare(changes, 3, "a click on the row's empty part: one change")
            compare(ks.highlightChanges, !before)
            ks.highlightChangesChanged.disconnect(count)
            ks.close()
        }

        // A meeting's Outlook options (MeetingForm's OutlookSwitchMenu): the
        // switch and its row both ask for the same toggle.
        function test_outlook_option_switch_and_row_each_toggle_once() {
            const m = createTemporaryObject(outlookMenuComponent, top, { rows: [{ label: "Request responses", on: true }, { label: "Allow forwarding", on: false }] })
            verify(m)
            m.open()
            tryCompare(m, "opened", true)
            const got = []
            m.toggled.connect(i => got.push(i))
            let row = null
            tryVerify(() => { row = find(m.contentItem, i => i.visible && i.Accessible.role === Accessible.CheckBox && i.Accessible.name === "Allow forwarding" && i.width > 60); return !!row }, 3000, "the row")
            const sw = find(row, i => i !== row && i.Accessible.name === "Allow forwarding")
            verify(sw, "the row's switch")
            mouseClick(sw, sw.width / 2, sw.height / 2)
            compare(got, [1], "a click on the switch: one toggle")
            mouseClick(row, 10, row.height / 2)
            compare(got, [1, 1], "a click on the name: one toggle")
            m.close()
        }

        // A chat's Files tab: a file's check box selects it and doesn't open
        // it; More opens its menu and doesn't open it; the row opens it.
        function test_file_check_box_selects_without_opening() {
            const tab = createTemporaryObject(filesComponent, top, { chatId: "19:ost-nested@thread.v2", loaded: true,
                files: [{ name: "a.txt", file_type: "txt", object_url: "https://example.invalid/a.txt", share_url: "https://example.invalid/a.txt", id: "a", time: 0, sender: "OST Test 2" }] })
            verify(tab)
            waitForRendering(tab)
            let row = null
            tryVerify(() => { row = find(tab, i => i.visible && i.Accessible.role === Accessible.Row && i.Accessible.name === "a.txt"); return !!row }, 3000, "the file row")
            mouseMove(row, row.width / 2, row.height / 2)
            const opens = () => backend.mockCalls.filter(c => c[0] === "openExternal").length
            backend.mockCalls = []
            let box = null
            tryVerify(() => { box = find(row, i => i !== row && i.visible && i.Accessible.role === Accessible.CheckBox); return !!box }, 3000, "the check box")
            mouseClick(box, box.width / 2, box.height / 2)
            compare(tab.selectedFiles.length, 1, "the check box selects the file")
            compare(opens(), 0, "the check box doesn't open the file")
            const more = named(row, "More options")
            verify(more, "More options")
            mouseClick(more, more.width / 2, more.height / 2)
            compare(opens(), 0, "More doesn't open the file")
            keyClick(Qt.Key_Escape)
            mouseClick(row, 180, row.height / 2)
            compare(opens(), 1, "a click on the row opens the file once")
        }
        // A settings switch row (TASK-1182's taps on the name and the On/Off
        // text, with TASK-1207's policy on the switch): the link at the end
        // of its description opens and changes nothing; the name and the
        // switch change it once each.
        function test_switch_row_link_opens_without_a_change() {
            const sr = createTemporaryObject(switchRowComponent, top, { on: false })
            verify(sr)
            waitForRendering(sr)
            const got = [], links = []
            sr.toggled.connect(v => { got.push(v); sr.on = v })
            sr.linkActivated.connect(() => links.push(1))
            const desc = find(sr, i => i.visible && i.linkColor !== undefined && String(i.text).indexOf("href") >= 0)
            verify(desc, "the description")
            let at = null
            for (let x = desc.width - 1; x >= 0 && !at; x -= 2)
                for (let y = 2; y < desc.height && !at; y += 4) if (desc.linkAt(x, y) === "link") at = Qt.point(x, y)
            verify(at, "the link's place in the description")
            mouseClick(desc, at.x, at.y)
            compare(links.length, 1, "the link opens once")
            compare(got, [], "the link changes nothing")
            mouseClick(sr, 10, 16)
            compare(got, [true], "a click on the name: one change")
            const sw = find(sr, i => i !== sr && i.accessibleName !== undefined && i.Accessible.role === Accessible.CheckBox)
            verify(sw, "the switch")
            mouseClick(sw, sw.width - 20, 10)
            compare(got, [true, false], "a click on the switch: one change")
        }
    }
}
