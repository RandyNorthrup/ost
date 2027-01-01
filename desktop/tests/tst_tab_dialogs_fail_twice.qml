// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A tab change that fails the same way twice (TASK-1329): each dialog that
// waits for the outcome shows the failure both times and can be used again.
// AppHostBackend gives each outcome a number of its own (its
// the_same_failure_twice_is_two_answers), as `tell` does here; without it
// the second one is the text the property has, and nobody hears of it.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: "{}", websiteUrlError: "" }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    readonly property string channel: "19:general@thread.tacv2"

    TestCase {
        name: "TabDialogsFailTwice"
        when: windowShown

        property int told: 0
        function made(file, props) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/" + file))
            compare(c.status, Component.Ready, c.errorString())
            const o = createTemporaryObject(c, root, props || {})
            verify(o)
            return o
        }
        function tell(outcome) { appHostBackend.channelTabResult = JSON.stringify(Object.assign({ count: ++told }, outcome)) }
        function asked(name) { return appHostBackend.mockCalls.filter(c => c[0] === name).length }
        // The shown item with this accessible name.
        function named(item, name) {
            if (!item || !item.visible) return null
            if (item.Accessible.name === name && item.Accessible.role === Accessible.Button) return item
            for (let i = 0; i < item.children.length; i++) { const f = named(item.children[i], name); if (f) return f }
            return null
        }
        // `act` asks for the change, `outcome` is how it fails: twice over.
        function failsTwice(call, act, outcome, busy, failure) {
            for (let n = 1; n <= 2; n++) {
                act()
                compare(asked(call), n, "asked, time " + n)
                verify(busy(), "waits, time " + n)
                tell(outcome)
                verify(!busy(), "heard of failure " + n)
                verify(failure(), "says so, time " + n)
            }
        }

        function init() {
            appHostBackend.channelTabResult = ""; appHostBackend.pageLinkJson = ""
            appHostBackend.channelTabsJson = ""; appHostBackend.mockCalls = []
        }

        function test_adding_a_website() {
            const d = made("TabConfigDialog.qml")
            d.start({ id: "com.microsoft.teamspace.tab.web", name: "Website" }, root.channel, "team-1", true)
            tryCompare(d, "opened", true)
            d.urlField.text = "https://example.com"
            failsTwice("addWebsiteTab", () => d.save(), { op: "add", conversation: root.channel, tab: "", name: "Website", ok: false },
                       () => d.saving, () => d.failure !== "")
            d.close()
        }

        function test_a_meetings_tab_data() { return [{ tag: "rename" }, { tag: "remove" }] }
        function test_a_meetings_tab(data) {
            const d = made("MeetingTabDialog.qml")
            d.start(data.tag, { id: "tab::1", name: "Plan" }, "19:meeting_x@thread.v2", [])
            tryCompare(d, "opened", true)
            if (data.tag === "rename") d.setNameForTest("Plan B")
            failsTwice("channelTabChange", () => d.commit(), { op: data.tag, tab: "tab::1", ok: false, root: "" },
                       () => d.busy, () => d.failure !== "")
            d.close()
        }

        function test_a_channels_tab_data() { return [{ tag: "rename", button: "Save" }, { tag: "remove", button: "Remove" }] }
        function test_a_channels_tab(data) {
            const conv = made("Conversation.qml", { width: 900, height: 700, isChannel: true, teamId: "team-1", chatId: root.channel, chatName: "General" })
            appHostBackend.channelTabsJson = JSON.stringify({ channel: root.channel, kind: "channel", tabs: [{ id: "tab::1", name: "Plan", kind: "Extension", menu: [], context_menu: [] }] })
            verify(conv.tabDialogForTest(data.tag, "Plan"))
            let button = null
            tryVerify(() => (button = named(root.Overlay.overlay, data.button)) !== null)
            waitForRendering(conv)
            // (While it waits its button is off, or says Removing.)
            failsTwice("channelTabChange", () => mouseClick(button), { op: data.tag, tab: "tab::1", ok: false, root: "" },
                       () => !button.enabled, () => button.enabled && button.Accessible.name === data.button)
            conv.tabDialogCloseForTest()
        }

        function test_an_existing_page() {
            const d = made("ExistingPageDialog.qml")
            d.start("team-1", root.channel)
            tryCompare(d, "opened", true)
            const link = "https://loop.cloud.microsoft/p/x"
            d.fillForTest(link)
            // The link that can't be read, then the page that can't be added.
            const read = answer => { appHostBackend.pageLinkJson = JSON.stringify(Object.assign({ count: ++told, link: link }, answer)) }
            for (let n = 1; n <= 2; n++) {
                d.next()
                compare(asked("resolvePageLink"), n)
                verify(d.busy)
                read({ error: "HTTP 404" })
                verify(!d.busy, "heard of failure " + n)
                compare(d.failure, "HTTP 404")
            }
            d.next()
            read({ page: { name: "Plan" } })
            verify(d.confirming)
            failsTwice("addExistingPage", () => d.next(), { op: "add", conversation: root.channel, tab: "", ok: false, error: "HTTP 500" },
                       () => d.busy, () => d.failure === "HTTP 500")
            d.close()
        }

        function test_a_tabs_conversation() {
            const p = made("TabConversationPane.qml", {
                width: 360, height: 700, tab: { id: "tab-2", name: "Wiki", conversation: "" }, teamId: "team-1", teamName: "Team",
                channelId: root.channel, myName: "Me", channelTabs: [{ id: "tab-2", name: "Wiki" }]
            })
            failsTwice("channelTabChange", () => p.startForTest(), { op: "converse", tab: "tab-2", ok: false, root: "" },
                       () => p.starting, () => p.failed)
        }
    }
}
