// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Picking a recent meeting app in a call's Apps pane (TASK-1092): one whose
// own tab is a side panel opens there with its tab added, no setup page; the
// others go as before. The real CallWindow and its pane, the backends'
// stand-ins: a pick's outcome is channelTabResult's "meetingApp", the tabs
// meetingTabsJson's. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 300
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), shareGate: JSON.stringify({ enabled: true, tip: "" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ phoneNumberCheck: JSON.stringify({ enabled: false }) }) }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHost }
    CalendarBackend { id: calendarBackend }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property var syncedProps: ({}); property bool zoomShortcuts: false }
    Ost.VideoEffectsState { id: videoEffects }
    Ost.AvatarHost { id: avatarHost }
    // (No webAppsProfile: an app's page stops there, before a web engine,
    // which QML tests don't start.)
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHost; Backends.calendar = calendarBackend
    }

    readonly property string chat: "19:meeting_pick@thread.v2"
    readonly property string channel: "19:pick@thread.tacv2"

    TestCase {
        id: tc
        name: "MeetingAppPick"
        when: windowShown
        property var w: null
        property var pane: null
        property int answers: 0

        function init() {
            failOnWarning(/ReferenceError: (?!webAppsProfile)|TypeError|is not a function|Unable to assign \[undefined\]/)
            backend.mockCalls = []; appHost.mockCalls = []
            appHost.channelTabResult = ""; appHost.meetingTabsJson = ""; appHost.agentStoreJson = ""
            chatBackend.teamsJson = ""
            callBackend.callThreadId = top.chat
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/CallWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            w = createTemporaryObject(c, top, { meeting: true, state: "connected" })
            verify(w)
            compare(w.appsThread, top.chat)
            openPane()
        }
        function openPane() { w.side = "apps"; pane = w.appsPaneForTest(); verify(pane) }
        function cleanup() { if (w) w.side = ""; w = null; pane = null }

        // An app as the tab store gives it: `own` its own side panel tab,
        // `setup` its setup page.
        function app(id, own, setup) {
            const p = { config_url: setup ? "https://apps.example.test/setup" : "", url: own ? "about:blank" : "", entity: own ? "e" : "" }
            return { id: id, name: "App " + id, icon: "", installed: true, meeting: true, config_url: p.config_url, chat_panel: p, team_panel: p }
        }
        // The pane's grid of recent apps, once its tab store has them.
        function recents(list) {
            appHost.agentStoreJson = ""
            appHost.agentStoreJson = JSON.stringify({ conversation: pane.thread, mode: "tab", kind: pane.kind, installed: list, collections: [] })
            compare(pane.recentApps.length, list.length)
            return pane.recentApps
        }
        function calls(name) { return appHost.mockCalls.filter(c => c[0] === name) }
        function tab(id, appId, page) {
            return { id: id, name: "Tab " + id, kind: "Extension", app_id: appId, entity_id: "", content_template: page, meeting_side_panel: true, icon: "" }
        }
        // (The backend says it's loading before each answer.)
        function tabs(list, more) {
            appHost.meetingTabsJson = JSON.stringify({ channel: top.chat, kind: "chat", loading: true })
            appHost.meetingTabsJson = JSON.stringify(Object.assign({ channel: top.chat, kind: "chat", tabs: list }, more || {}))
        }
        function result(appId, tabId, more) {
            appHost.channelTabResult = JSON.stringify(Object.assign({ op: "meetingApp", count: ++answers, conversation: top.chat, app: appId, name: "App " + appId, ok: true, open: true, tab: tabId }, more || {}))
        }
        // What is open in the side panel: its tab's id.
        function open() { return w.side === "app" && w.meetingAppTab ? w.meetingAppTab.id : "" }
        // The setup dialog's app (it opens in the window's overlay).
        function setUp() { return w.pendingAppAdd }

        function test_a_pick_opens_with_the_read_that_has_its_tab() {
            // Clicked in the pane's grid of recent apps.
            pane.openRecent(recents([app("a", true, true)])[0])
            compare(calls("openMeetingAppTab"), [["openMeetingAppTab", top.chat, "a", "App a"]])
            compare(setUp(), "", "no setup, though it has a setup page")
            // Read before the tab was added: the pane stays.
            tabs([])
            compare(open(), "")
            result("a", "t1")
            compare(open(), "")
            // The thread's tabs, shown first, don't have it.
            tabs([], { early: true })
            compare(open(), "")
            tabs([tab("t1", "A", "")])
            compare(open(), "t1")
            compare(w.meetingAppTab.content_template, "about:blank", "its own page, the tab has no address")
            compare(w.meetingAppTab.entity_id, "e")
            compare(w.meetingAppTabs.map(t => t.id), ["t1"], "the bar's button")
            compare(calls("openMeetingAppTab").length, 1)
        }

        function test_its_page_opens_when_the_read_fails_or_lacks_the_tab() {
            for (const more of [{ error: "HTTP 503" }, {}]) {
                openPane()
                pane.addApp(app("a", true, false))
                result("a", "t1")
                tabs([], more)
                compare(open(), "static:a")
                compare(w.meetingAppTab.content_template, "about:blank")
                compare(w.meetingAppTabs.length, 0)
                // The button comes with the next read, the page stays.
                tabs([tab("t1", "a", "")])
                compare(w.meetingAppTabs.length, 1)
                compare(open(), "static:a")
                w.loadAppTabs()
            }
            // A tab taken without its id opens so too.
            openPane()
            pane.addApp(app("a", true, false))
            result("a", "")
            tabs([tab("t1", "a", "")])
            compare(open(), "static:a")
        }

        function test_the_app_picked_last_opens() {
            pane.addApp(app("a", true, false))
            pane.addApp(app("b", true, false))
            result("a", "ta")
            tabs([tab("ta", "a", "")])
            compare(open(), "", "not the first one's")
            compare(w.meetingAppTabs.length, 1)
            result("b", "tb")
            tabs([tab("ta", "a", ""), tab("tb", "b", "")])
            compare(open(), "tb")
            // A late answer for the first opens nothing over it.
            result("a", "ta")
            tabs([tab("ta", "a", ""), tab("tb", "b", "")])
            compare(open(), "tb")
        }

        function test_a_second_click_goes_on_waiting_for_the_first() {
            pane.addApp(app("a", true, false))
            result("a", "t1")
            pane.addApp(app("a", true, false))
            tabs([tab("t1", "a", "")])
            compare(open(), "t1")
        }

        function test_an_app_set_up_or_opened_after_the_pick_stays() {
            pane.addApp(app("a", true, false))
            pane.openApp(tab("other", "o", "about:blank"))
            result("a", "t1")
            tabs([tab("t1", "a", "")])
            compare(open(), "other")
            openPane()
            pane.addApp(app("a", true, false))
            pane.addApp(app("s", false, true))
            compare(setUp(), "s")
            result("a", "t1")
            tabs([tab("t1", "a", "")])
            compare(open(), "")
        }

        function test_a_failure_says_so_and_a_duplicate_doesnt() {
            const said = () => backend.mockCalls.filter(c => c[0] === "showToast")
            pane.addApp(app("a", true, false))
            result("a", "", { ok: true, open: false })
            tabs([])
            compare(open(), ""); compare(said().length, 0)
            pane.addApp(app("a", true, false))
            result("a", "", { ok: false, open: false, error: "HTTP 403" })
            tabs([])
            compare(open(), "")
            // (Teams' title and text, in the toast's one line.)
            compare(said(), [["showToast", "Something went wrong. We couldn't save your tab. Please try again", "error"]])
            // An app the organization blocks was never asked for: its own words.
            backend.mockCalls = []
            pane.addApp(app("a", true, false))
            result("a", "", { ok: false, open: false, blocked: true, error: "Blocked here" })
            compare(said(), [["showToast", "Blocked here", "error"]])
        }

        function test_nothing_opens_once_the_call_is_over_or_another() {
            // Over while the tab is added, and while the tabs are read.
            for (const saved of [false, true]) {
                pane.addApp(app("a", true, false))
                if (saved) result("a", "t1")
                w.state = "ended"
                if (!saved) result("a", "t1")
                tabs([tab("t1", "a", "")])
                compare(open(), "")
                // The same meeting again: nothing either.
                w.state = "connected"
                tabs([tab("t1", "a", "about:blank")])
                compare(open(), "")
                openPane()
            }
            // Another meeting.
            pane.addApp(app("a", true, false))
            callBackend.callThreadId = "19:meeting_next@thread.v2"
            result("a", "t1", { ok: false, open: false })
            tabs([tab("t1", "a", "about:blank")])
            compare(open(), "")
            compare(backend.mockCalls.filter(c => c[0] === "showToast").length, 0)
        }

        function test_the_others_go_as_before() {
            // Only a setup page.
            pane.addApp(app("s", false, true))
            compare(setUp(), "s")
            // Not installed here: with a setup page that, else its details.
            pane.addApp(Object.assign(app("n", true, true), { installed: false }))
            compare(setUp(), "n")
            pane.addApp(Object.assign(app("d", true, false), { installed: false }))
            compare(w.pendingStaticPanel.tab.id, "static:d")
            // A channel meeting: set up, or its page at once, no tab added.
            callBackend.callThreadId = top.channel
            w.scheduled = true
            w.optionsUrl = "https://x.example/?threadId=" + encodeURIComponent(top.channel) + "&messageId=1700000000123"
            compare(w.appsThread, top.channel + ";messageid=1700000000123")
            for (const teams of ["", JSON.stringify([{ id: "team", thread_id: "19:team@thread.tacv2", channels: [{ id: top.channel }] }])]) {
                chatBackend.teamsJson = teams
                openPane()
                pane.addApp(app("c", true, true))
                compare(setUp(), "c")
                pane.addApp(app("p", true, false))
                compare(open(), "static:p")
            }
            compare(calls("openMeetingAppTab").length, 0)
        }

        // A recent app that was set up in the meeting: one that needs no
        // setup gets its own tab beside that one, and then opens its own;
        // one with a setup page only opens the tab there.
        function test_a_tab_that_was_set_up_isnt_an_apps_own() {
            const made = (id, appId) => Object.assign(tab(id, appId, "about:blank"), { set_up: true })
            const both = [app("a", true, true), app("s", false, true)]
            tabs([made("t0", "a"), made("t1", "s")])
            pane.openRecent(recents(both)[1])
            compare(open(), "t1")
            compare(setUp(), "")
            compare(calls("openMeetingAppTab").length, 0)
            openPane()
            pane.openRecent(recents(both)[0])
            compare(calls("openMeetingAppTab"), [["openMeetingAppTab", top.chat, "a", "App a"]])
            result("a", "t2")
            tabs([made("t0", "a"), made("t1", "s"), tab("t2", "a", "about:blank")])
            compare(open(), "t2")
            openPane()
            pane.openRecent(recents(both)[0])
            compare(open(), "t2")
            compare(calls("openMeetingAppTab").length, 1, "its own tab is there: nothing asked for")
            // A channel meeting: any tab of the app, as before.
            const legacy = "19:pick@thread.skype"
            callBackend.callThreadId = legacy
            chatBackend.teamsJson = JSON.stringify([{ id: "team", thread_id: "19:team@thread.skype", channels: [{ id: legacy }] }])
            openPane()
            tabs([made("t3", "a")], { channel: legacy })
            pane.openRecent(recents(both)[0])
            compare(open(), "t3")
            compare(calls("openMeetingAppTab").length, 1)
        }

        // A legacy "@thread.skype" id is a channel's when the teams list has
        // it, else a chat's.
        function test_a_legacy_channels_meeting_adds_no_tab() {
            const legacy = "19:pick@thread.skype"
            callBackend.callThreadId = legacy
            compare(w.appsThread, legacy)
            for (const listed of [true, false]) {
                chatBackend.teamsJson = JSON.stringify([{ id: "team", thread_id: "19:team@thread.skype", channels: [{ id: listed ? legacy : "19:other@thread.skype" }] }])
                openPane()
                pane.addApp(app("c", true, true))
                compare(setUp(), listed ? "c" : "")
                compare(calls("openMeetingAppTab").length, listed ? 0 : 1)
            }
        }

        // Of the picked app's listed tabs without an address, its own side
        // panel tab gets the page and a call bar button; another tab of the
        // app doesn't, nor one that was set up (TASK-1354).
        function test_the_picked_apps_page_is_only_its_own_tabs() {
            pane.openRecent(recents([app("a", true, true)])[0])
            result("a", "t1")
            const listed = (id, entity, page, setUp) => Object.assign(tab(id, "a", page), { entity_id: entity, set_up: setUp, meeting_side_panel: false })
            tabs([listed("t1", "", "", false), listed("t2", "e", "", false), listed("t3", "chat", "", false),
                  listed("t4", "", "", true), listed("t5", "chat", "about:blank", false)])
            compare(open(), "t1")
            compare(w.meetingAppTabs.map(t => t.id), ["t1", "t2"])
        }
    }
}
