// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Adding a website as a tab and choosing the channels a post also goes to, by
// keyboard alone (TASK-1419). Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend; function websiteUrlError(u) { return u.startsWith("https://") ? "" : "not a URL" } }
    ChatBackend { id: chatBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.appHost = appHostBackend }

    Rectangle { id: opener; objectName: "opener"; width: 20; height: 20; activeFocusOnTab: true }
    Ost.TabConfigDialog { id: tab }
    Ost.CrossPostDialog { id: channels; source: "19:a1" }

    SignalSpy { id: updated; target: channels; signalName: "updated" }
    SignalSpy { id: about; target: tab; signalName: "about" }

    KeyTestCase {
        id: t
        name: "TabAndChannelPickersKeys"
        property var dlg: null

        function type(text) { for (const c of text) keyClick(c) }
        function field(name) { onStop(name); verify(focused() instanceof TextInput, name + " is a field") }
        /// Tab from here goes through `names`, a "_" before a field's.
        function round(names) {
            for (const n of names) { keyClick(Qt.Key_Tab); if (n.startsWith("_")) field(n.slice(1)); else on(n, "Tab") }
        }
        function shown(d) { dlg = d; tryVerify(() => d.opened) }

        function init() {
            guard()
            opener.forceActiveFocus()
            appHostBackend.mockCalls = []
            updated.clear(); about.clear()
            chatBackend.teamsJson = JSON.stringify([
                { id: "a", name: "Alpha", channels: [{ id: "19:a1", name: "x", general: true }, { id: "19:a2", name: "Plans" }] },
                { id: "b", name: "Beta", channels: [{ id: "19:b1", name: "x", general: true }, { id: "19:b2", name: "Shared", channel_type: "shared" }] }])
            dlg = null
        }
        function cleanup() {
            guarded()
            if (dlg) { dlg.close(); tryVerify(() => !dlg.visible) }
        }

        function test_a_website_as_a_tab() {
            const post = "Post to the chat about this tab"
            tab.start({ id: "com.microsoft.teamspace.tab.web", name: "Website" }, "19:c@thread.v2", "", false); shown(tab)
            field("URL")
            type("https://a.example")
            round([post, "Back", "Save", "About", "Close", "Close"])
            // (The second Close is the message's: gone, the keyboard goes on.)
            keyClick(Qt.Key_Space)
            compare(tab.opened, true)
            compare(tab.barShown, false)
            field("Tab name")
            keyClick(Qt.Key_Tab); field("URL")
            keyClick(Qt.Key_Tab); on(post)
            compare(focused().Accessible.checked, true)
            keyClick(Qt.Key_Space)
            compare(focused().Accessible.checked, false)
            keyClick(Qt.Key_Backtab); field("URL")
            keyClick(Qt.Key_Return)
            compare(appHostBackend.mockCalls.filter(c => c[0] === "addWebsiteTab").map(c => c.slice(1)), [["", "19:c@thread.v2", "Website", "https://a.example", false]])
        }
        function test_another_apps_tab() {
            tab.start({ id: "other", name: "Other" }, "19:c@thread.v2", "", false); shown(tab)
            round(["About"])
            keyClick(Qt.Key_Return)
            compare(about.count, 1)
            round(["Close", "Post to the chat about this tab", "Back"])
        }

        function test_the_channels_a_post_goes_to() {
            const general = "Channel, General"
            channels.selected = []
            channels.open(); shown(channels)
            field("Search")
            round(["Team, Alpha"])
            keyClick(Qt.Key_Up); on("Team, Alpha", "the first stays the first")
            keyClick(Qt.Key_Right); on(general + " (Source)")
            keyClick(Qt.Key_Space)
            compare(channels.selected, [], "the post's own channel stays as it is")
            keyClick(Qt.Key_Down); on("Channel, Plans")
            keyClick(Qt.Key_Space)
            compare(channels.selected, ["19:a2"])
            compare(focused().Accessible.checked, true)
            keyClick(Qt.Key_Left); on("Team, Alpha")
            keyClick(Qt.Key_Left)
            tryCompare(channels.rows, "length", 2)
            on("Team, Alpha", "closed, the keyboard is still on it")
            keyClick(Qt.Key_End); on("Team, Beta")
            keyClick(Qt.Key_Right)
            tryCompare(channels.rows, "length", 3)
            on("Team, Beta", "open, the keyboard is still on it")
            keyClick(Qt.Key_Right); on(general)
            keyClick(Qt.Key_Return)
            compare(channels.selected, ["19:a2", "19:b1"])
            round(["Cancel", "Update"])
            keyClick(Qt.Key_Backtab); keyClick(Qt.Key_Backtab); on(general, "back on the row it left")
            keyClick(Qt.Key_Home); on("Team, Alpha")
            round(["Cancel", "Update"])
            keyClick(Qt.Key_Return)
            compare(updated.count, 1)
            compare(updated.signalArguments[0][0], ["19:a2", "19:b1"])
        }
        function test_the_channels_are_searched() {
            channels.selected = []
            channels.open(); shown(channels)
            field("Search")
            type("plans")
            compare(channels.rows.length, 2)
            round(["Team, Alpha"])
            keyClick(Qt.Key_Enter)
            on("Team, Alpha")
            keyClick(Qt.Key_Down); on("Channel, Plans")
            round(["Cancel", "_Search"])
        }
    }
}
