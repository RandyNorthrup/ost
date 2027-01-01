// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Your post for several channels that didn't reach each of them says so
// (missed_channels, TASK-1335), in the channel's window and the post's:
// "Failed to post in 2 channels." on its name line with those channels'
// names, and under it Retry, while that may help, and Cancel. Driven as the
// backend and a person would. Offscreen, with the backends' stand-ins
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1100
    height: 900

    Ost.Theme { id: theme }
    Backend {
        id: backend
        mockReturns: ({ picture: "", numericDate: "",
                        regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d",
                                                             longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) })
    }
    ChatBackend { id: chatBackend; mockReturns: ({ sendRefusal: "" }) }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    CalendarBackend { id: calendarBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    // (What the views still read from Main.qml's context.)
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.calendar = calendarBackend
        Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    readonly property string channel: "19:own@thread.tacv2"
    function msg(id, text, extra) {
        return Object.assign({ id: id, kind: "message", text: text, html: "<p>" + text + "</p>", sender: "OST Test 1",
                               sender_mri: "8:orgid:me", mine: true, time: "2026-12-20T10:00:00.000Z", root_id: "100",
                               reactions: [], files: [] }, extra || {})
    }
    function show(post) {
        const rows = [msg("100", "the post", post), msg("101", "first reply")]
        const all = {}
        all["win:" + channel] = rows
        all[channel + ";messageid=100"] = rows
        chatBackend.setThreadWindowsJson(JSON.stringify(all))
    }
    function missed(extra) {
        return Object.assign({ id: "cp1", channel: channel, post: "100", edit: false, can_retry: true,
                               channels: ["19:plans@thread.tacv2", "19:gone@thread.tacv2"] }, extra || {})
    }

    Component { id: channelWindow; Ost.ChannelWindow { channelId: top.channel; channelName: "General"; teamName: "OST Test Team" } }
    Component { id: threadWindow; Ost.ThreadWindow { channelId: top.channel; rootId: "100"; channelName: "General"; teamName: "OST Test Team" } }

    TestCase {
        name: "MissedChannels"
        when: windowShown

        function init() {
            chatBackend.missedChannelsJson = ""
            chatBackend.teamsJson = JSON.stringify([{ id: "t1", name: "OST Test Team", channels: [
                { id: top.channel, name: "General", general: true }, { id: "19:plans@thread.tacv2", name: "Plans" }] }])
            top.show()
            chatBackend.mockCalls = []
        }

        function all(item, test, out) {
            if (!item || item.visible === false) return out
            if (test(item)) out.push(item)
            for (let i = 0; i < item.children.length; ++i) all(item.children[i], test, out)
            return out
        }
        /// What a view says about it: the texts drawn that start so.
        function said(view) {
            return all(view, o => typeof o.text === "string" && o.font !== undefined && o.width > 0 && /^(Failed to|Retry|Cancel) /.test(o.text), []).map(o => o.text)
        }
        function drawn(view, text) { return all(view, o => o.text === text && o.font !== undefined && o.width > 0, [])[0] }
        function body(view, text) { return all(view, o => o.message !== undefined && o.message && o.message.text === text && o.implicitHeight > 0, [])[0] }
        function top_(view, o) { return o.mapToItem(view, 0, 0).y }
        function asked() { return chatBackend.mockCalls.filter(c => /MissedChannels$/.test(c[0])) }

        function check(view) {
            compare(said(view), [], "nothing to say")
            const gap = () => top_(view, body(view, "first reply")) - top_(view, body(view, "the post"))
            const before = gap()

            // Another channel's post with the same id isn't this one.
            chatBackend.missedChannelsJson = JSON.stringify([top.missed({ channel: "19:else@thread.tacv2" })])
            compare(said(view), [])

            chatBackend.missedChannelsJson = JSON.stringify([top.missed()])
            compare(said(view), ["Failed to post in 2 channels.", "Retry post in 2 channels", "Cancel post in 2 channels"])
            const line = drawn(view, "Failed to post in 2 channels.")
            compare(String(line.color).toUpperCase(), String(theme.redForeground3).toUpperCase())
            compare(line.names, ["OST Test Team - Plans", "Unknown Channel"])
            compare(line.Accessible.name, "Failed to post in 2 channels. OST Test Team - Plans Unknown Channel")
            verify(top_(view, line) + line.height <= top_(view, body(view, "the post")) + 1, "on the name line, over the text")
            tryVerify(() => gap() > before + 30, 2000, "the buttons have a row of their own")
            const retry = drawn(view, "Retry post in 2 channels")
            verify(top_(view, retry) > top_(view, body(view, "the post")), "under the post")
            verify(top_(view, retry) < top_(view, body(view, "first reply")), "over its replies")
            mouseClick(retry)
            compare(asked(), [["retryMissedChannels", "cp1"]])
            mouseClick(drawn(view, "Cancel post in 2 channels"))
            compare(asked(), [["retryMissedChannels", "cp1"], ["dismissMissedChannels", "cp1"]])

            // No Retry where it can't help; an edit has its own words.
            chatBackend.missedChannelsJson = JSON.stringify([top.missed({ can_retry: false })])
            compare(said(view), ["Failed to post in 2 channels.", "Cancel post in 2 channels"])
            chatBackend.missedChannelsJson = JSON.stringify([top.missed({ edit: true })])
            compare(said(view), ["Failed to edit to 2 channels.", "Retry for 2 channels", "Cancel for 2 channels"])

            // Deleted, it's only the tombstone; and nothing once it's over.
            top.show({ deleted: true })
            compare(said(view), [])
            top.show()
            tryVerify(() => said(view).length === 3, 2000, "as it was")
            chatBackend.missedChannelsJson = "[]"
            compare(said(view), [])
            tryVerify(() => Math.abs(gap() - before) < 0.5, 2000, "what follows is back in its place")
        }

        function test_in_the_channel() {
            const w = createTemporaryObject(channelWindow, top)
            w.show()
            tryVerify(() => !!body(w.contentItem, "first reply"), 3000, "the channel's posts")
            check(w.contentItem)
        }
        function test_in_the_posts_own_window() {
            const w = createTemporaryObject(threadWindow, top)
            w.show()
            tryVerify(() => !!body(w.contentItem, "first reply"), 3000, "the thread")
            check(w.contentItem)
        }
    }
}
