// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Endless animations stand still while their item is hidden (TASK-1230). A
// bare `parent` inside an animation isn't the animated item: the name is
// looked up in the component and gives the parent of the component's root.
// The loading skeletons of Analytics and of the Loop header, and the spinner
// of a reasoning step, ran on behind what had replaced them, and the chat
// list's typing dots behind the other pages. Counted here by what moves: each
// item's opacity, rotation and color, read twice. An event card's clock (a
// 30 s Timer) stops too, and is right again as the card comes back; so does
// the caret of a clip's text when the recorder closes on it. Offscreen
// (tools/ci/qml-tests.sh); desktop/tests/hidden_animations.test.mjs reads
// every other endless animation's `running`.
Item {
    id: root
    width: 900
    height: 700

    // What these read from Main.qml's context.
    QtObject { id: webAppsProfile }
    Ost.Theme { id: theme }
    // (ecsSetting: a reasoning statement's own steps, enableChainOfThoughtNaturalLanguage.)
    Backend { id: backend; mockReturns: ({ ecsSetting: "true", regionalFormatsJson: "{}" }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend; Backends.appHost = appHostBackend
    }

    // The test's own pulse: once it has moved this far, a running one has too,
    // however slow the machine is.
    Rectangle {
        id: clock
        property real travelled: 0
        property real last: 1
        width: 1; height: 1
        onOpacityChanged: { travelled += Math.abs(opacity - last); last = opacity }
        SequentialAnimation on opacity { running: clock.visible; loops: Animation.Infinite; NumberAnimation { to: 0.4; duration: 700 } NumberAnimation { to: 1; duration: 700 } }
    }

    Component { id: analytics; Ost.AnalyticsView { width: 800 } }
    Component { id: loopHeader; Ost.LoopChromeBar { width: 600; title: "Notes" } }
    Component { id: chats; Ost.ChatList { width: 420; height: 600 } }
    Component { id: events; Ost.EventsView { width: 900; height: 540 } }
    Component { id: clipOverlay; Ost.ClipEditOverlay { width: 400; height: 300; canvasItems: ({ count: 0 }) } }
    Ost.ClipEffectsState { id: clipFx }
    Component { id: reasoning; Ost.ReasoningBlock { width: 600; open: true; arrival: new Date().toISOString() } }

    TestCase {
        id: tc
        name: "HiddenAnimations"
        when: windowShown

        function all(item, out) {
            out.push(item)
            for (let i = 0; i < item.children.length; i++) tc.all(item.children[i], out)
            return out
        }
        /// How many of the view's items move by themselves: { hidden, shown },
        /// while the test's pulse moves by `pulse` (0.6 is 700 ms), and until
        /// `expected` of them did (a slow machine reads them seldom).
        function moving(view, expected = 0, pulse = 0.3) {
            const items = tc.all(view, [])
            const before = items.map(i => [i.opacity, i.rotation, String(i.color)])
            const moved = new Set()
            const from = clock.travelled
            // (A spinner's Animator turns it without telling its rotation: it says so itself.)
            tc.tryVerify(() => {
                items.forEach((i, k) => { if (i.opacity !== before[k][0] || i.rotation !== before[k][1] || String(i.color) !== before[k][2] || i.turning === true) moved.add(i) })
                return clock.travelled - from > pulse && moved.size >= expected
            }, 20000, "the test's own pulse moves, and " + expected + " of the view's items")
            const n = { hidden: 0, shown: 0 }
            moved.forEach(i => { n[i.visible ? "shown" : "hidden"]++ })
            return n
        }

        function test_analytics_skeleton() {
            const v = createTemporaryObject(analytics, root)
            verify(v)
            v.loading = true
            const on = tc.moving(v, 1)
            verify(on.shown > 0, "a shown skeleton pulses")
            compare(on.hidden, 0, "nothing hidden moves while it loads")
            v.loading = false
            const off = tc.moving(v)
            compare(off.hidden, 0, "a hidden skeleton stands still")
            compare(off.shown, 0)
        }

        function test_loop_header_skeleton() {
            const v = createTemporaryObject(loopHeader, root, { iconState: "pending" })
            verify(v)
            const on = tc.moving(v, 1)
            compare(on.shown, 1, "the icon's skeleton pulses")
            compare(on.hidden, 0)
            v.iconState = "failed"
            const off = tc.moving(v)
            compare(off.hidden, 0, "a hidden skeleton stands still")
            compare(off.shown, 0)
        }

        function test_typing_dots() {
            // (The dots take the message preview's place.)
            settingsBackend.settingsJson = JSON.stringify({ props: { simpleCollabUserSettings: { hasUserEnabledMessagePreviews: true } } })
            const chat = { id: "19:c1@thread.v2", title: "Chat 1", kind: "group", time: "2026-12-23T10:01:00Z", unread: false, preview: "Hello" }
            const v = createTemporaryObject(chats, root, { chats: [chat] })
            verify(v)
            tc.tryVerify(() => !!v.rowsForTest[chat.id], 5000, "the chat's row")
            chatBackend.typingChatsJson = JSON.stringify([chat.id])
            verify(v.rowsForTest[chat.id].typingHere, "someone types there")
            // (The third dot starts 400 ms after the first.)
            const on = tc.moving(v, 3, 1.2)
            compare(on.shown, 3, "the three dots pulse")
            compare(on.hidden, 0)
            // Another page of the app is open: Main.qml hides the list.
            v.visible = false
            const off = tc.moving(v, 0, 1.2)
            compare(off.hidden, 0, "a hidden list's dots stand still")
            compare(off.shown, 0)
            v.visible = true
            compare(tc.moving(v, 3, 1.2).shown, 3, "and pulse again as the list comes back")
            chatBackend.typingChatsJson = "[]"
        }

        function test_event_card_clock() {
            const v = createTemporaryObject(events, root)
            verify(v)
            v.welcome = false
            v.tab = "discover"
            const at = min => new Date(Date.now() + min * 60000).toISOString()
            v.discoverData = { filtered: [{ id: "ev1", title: "Town hall", state: "Published", role: "Attendee", start: at(-1), end: at(60) }] }
            let card = null
            tc.tryVerify(() => !!(card = tc.all(v, []).find(i => i.published === true && i.now !== undefined)), 5000, "the event's card")
            card.now = 0
            v.visible = false
            v.visible = true
            // (Its next tick is up to 30 s away: only a clock that had stopped starts again.)
            tc.tryVerify(() => card.now > 0, 5000, "the card's clock is right again as it comes back")
        }

        function test_clip_caret() {
            const v = createTemporaryObject(clipOverlay, root, { fx: clipFx })
            verify(v)
            clipFx.items = [{ kind: "text", text: "A", fill: "#FFFFFF", cx: 100, cy: 100, s: 1, a: 0 }]
            clipFx.selected = 0
            clipFx.editing = 0
            let blink = null
            for (const i of tc.all(v, [])) for (const o of i.resources) if (o.interval === 530) blink = o
            verify(blink, "the caret's timer")
            verify(blink.running, "it blinks while a text is typed")
            v.visible = false
            verify(!blink.running, "and not in a closed recorder")
            v.visible = true
            verify(blink.running, "and again as it comes back")
        }

        function test_reasoning_spinner() {
            const steps = [{ title: "One", active: false }, { title: "Two", active: false }, { title: "Three", active: true }]
            const v = createTemporaryObject(reasoning, root, { reasoning: { active: true, steps: steps } })
            verify(v)
            const on = tc.moving(v, 1)
            compare(on.shown, 1, "the active step's spinner turns")
            compare(on.hidden, 0, "the finished steps' spinners stand still")
        }
    }
}
