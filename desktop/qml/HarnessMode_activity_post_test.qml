// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --activity-post-test
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --activity-post-test: Activity's channel items open Teams' post view
    // beside the feed (TASK-0409): POSTVIEW lines for the first channel
    // reply (or mention / reaction) item: the header, Go to channel, the
    // card, the deep link's state and banner, the replies; the banner
    // closed; a Threads channel's item (when the feed has one) as a chat
    // under the header; then Go to channel (Chat, the channel, at the
    // post); a "deleted" report deep-linked to the thread's deleted reply
    // (when it has one); a "narrow" report with the window 166 narrower
    // (the view under 720). Pictures -post, -closed, -deleted, -threads,
    // -channel. Opening items
    // marks them read, as in Teams; nothing is sent.
    Timer {
        running: Qt.application.arguments.indexOf("--activity-post-test") >= 0 && backend.signedIn && chatBackend.activityJson.length > 2 && chatBackend.teamsJson.length > 2
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        property var item: null
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png"))) }
        function report(tag) {
            console.warn("POSTVIEW", tag, "item", JSON.stringify(item ? [item.kind, item.title, item.reply_chain, item.message_id, item.threaded] : null),
                         "pick", JSON.stringify(window.activityPost), "visible", needActivityPost().visible, "chat", activityChat.visible,
                         "conversation", conversation.visible, "state", JSON.stringify(needActivityPost().stateForTest()))
        }
        onTriggered: {
            const items = activityView.items
            const channelItems = items.filter(i => !!window.activityPostOf(i))
            if (step === 0) { rail.current = "activity"; step++; return }
            if (step === 1) {
                item = channelItems.find(i => i.kind === "reply" && !window.activityPostOf(i).threaded) || channelItems.find(i => !window.activityPostOf(i).threaded) || null
                console.warn("POSTVIEW channel items", channelItems.length, "of", items.length)
                if (!item) { console.warn("POSTVIEW no channel item"); Qt.quit(); return }
                activityView.selectedId = item.id
                activityView.openItem(item)
                step++; return
            }
            if (step === 2) {
                const st = needActivityPost().stateForTest()
                if ((!st.post || !st.state) && waited++ < 12) return
                report("open"); console.warn("POSTVIEW thread", JSON.stringify(needActivityPost().thread.map(m => [m.id, m.kind, !!m.deleted, (m.text || "").slice(0, 24)]))); shot("post"); step++; return
            }
            if (step === 3) {
                needActivityPost().deeplinkBannerClosed = true
                step++; return
            }
            if (step === 4) { report("closed"); shot("closed"); step = 41; return }
            // (A deep link to a deleted reply: its banner.)
            if (step === 41) {
                const gone = needActivityPost().replies.find(m => m.deleted)
                if (gone) { window.activityPost = Object.assign({}, window.activityPost, { messageId: gone.id }); step = 42; return }
                step = 43; return
            }
            if (step === 42) { report("deleted"); shot("deleted"); step = 43; return }
            // (Narrow: the view under 720, as Teams' Activity window at 946.)
            if (step === 43) { window.width = window.width - 166; step = 40; return }
            if (step === 40) { report("narrow"); window.width = window.width + 166; step = 5; return }
            if (step === 5) {
                const t = channelItems.find(i => window.activityPostOf(i).threaded)
                if (!t) { console.warn("POSTVIEW no threads item"); step = 7; return }
                item = t
                activityView.selectedId = t.id
                activityView.openItem(t)
                waited = 0
                step++; return
            }
            if (step === 6) {
                if (needActivityPost().thread.length === 0 && waited++ < 12) return
                report("threads"); console.warn("POSTVIEW threads chat", activityChat.visible, activityChat.messages.length, JSON.stringify(needActivityPost().headerTitle), JSON.stringify(needActivityPost().thread.map(m => [m.id, m.kind, !!m.deleted, m.client_id || "", (m.text || "").slice(0, 24)]))); shot("threads"); step++; return
            }
            if (step === 7) {
                const it = channelItems.find(i => !window.activityPostOf(i).threaded)
                activityView.selectedId = it.id
                activityView.openItem(it)
                step++; return
            }
            if (step === 8) { needActivityPost().goToChannel(); step++; waited = 0; return }
            if (step === 9) {
                if (conversation.seekId && waited++ < 8) return
                console.warn("POSTVIEW go to channel", rail.current, JSON.stringify(chatBackend.currentChatId), "pick", JSON.stringify(window.activityPost), "seek", JSON.stringify(conversation.seekId), "posts", conversation.channelPostsForTest().posts.length)
                shot("channel"); step++; return
            }
            Qt.quit()
        }
    }
    ]
}
