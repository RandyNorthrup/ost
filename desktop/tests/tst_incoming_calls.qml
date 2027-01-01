// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The calls ringing in (IncomingCalls.qml, TASK-1138): two at once have a
// toast each, whose buttons are its own call's, and ring until none is left
// or each was dismissed. The first gone, the second is the ringing call; the
// second accepted, the first is the waiting one: a toast stays as it is
// while its call changes places, also under the pointer, and the ring
// doesn't stop in between. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400; height: 600
    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend; Backends.settings = settingsBackend }

    // Wired as Main.qml wires them.
    Component {
        id: callsComponent
        Item {
            id: made
            property alias banners: banners
            property alias calls: calls
            property var pressed: []
            Ost.NotificationBanners {
                id: banners
                onAcceptCall: video => made.pressed.push(video ? "accept video" : "accept")
                onDeclineCall: made.pressed.push("decline")
                onAcceptWaitingCall: video => made.pressed.push(video ? "accept waiting video" : "accept waiting")
                onDeclineWaitingCall: made.pressed.push("decline waiting")
                onIgnoreCall: id => calls.ignore(id)
            }
            Ost.IncomingCalls { id: calls; banners: banners }
        }
    }

    TestCase {
        name: "IncomingCalls"
        when: windowShown

        function init() {
            callBackend.callState = ""
            callBackend.callToastJson = ""
            callBackend.callWaitingJson = ""
            callBackend.callPeer = ""
            callBackend.callVideoOffered = false
            callBackend.mockCalls = []
            backend.peopleNamesJson = ""
            backend.mockCalls = []
            settingsBackend.settingsJson = ""
        }
        function make() {
            const w = createTemporaryObject(callsComponent, top)
            verify(w)
            callBackend.mockCalls = []
            return w
        }
        function toast(key, more) { return Object.assign({ title: "", subtitle: "is calling you", key: key, ringtone: "Regular", videoAllowed: true }, more || {}) }
        // As call_waiting.rs shows them (Rung::show, show_waiting).
        function rings(id, name, more) {
            callBackend.callPeer = name
            callBackend.callToastJson = JSON.stringify(toast(id, more))
            callBackend.callState = "ringing"
        }
        function waits(id, name, more) { callBackend.callWaitingJson = JSON.stringify({ name: name, id: "8:orgid:" + id, video: false, toast: toast(id, more) }) }
        function noneWaits() { callBackend.callWaitingJson = "" }

        function find(item, pred) {
            if (!item) return null
            if (pred(item)) return item
            for (const k of item.children) { const f = find(k, pred); if (f) return f }
            return null
        }
        function card(w, id) { return find(w.banners.contentItem, it => it.tid === id) }
        function button(w, id, name) { return find(card(w, id), it => it.Accessible && it.Accessible.role === Accessible.Button && it.Accessible.name === name && it.visible) }
        function press(w, id, name) {
            const b = button(w, id, name)
            verify(b, name + " on " + id)
            w.pressed = []
            b.clicked()
            return w.pressed
        }
        function says(w, id, text) { return !!find(card(w, id), it => it.text === text && it.visible) }
        function ringer() { return callBackend.mockCalls.filter(c => c[0] === "setRinger").map(c => c[1]) }
        function ringsNow() { const r = ringer(); return r.length > 0 && r[r.length - 1] }

        function test_one_call() {
            const w = make()
            rings("a", "Ada")
            compare(w.banners.onScreen, ["call:a"])
            verify(says(w, "call:a", "Ada"))
            verify(ringsNow())
            compare(w.calls.ringtone, "Ring")
            compare(press(w, "call:a", "Accept with audio"), ["accept"])
            callBackend.callState = "ended"
            compare(w.banners.onScreen, [])
            verify(!ringsNow())
        }

        function test_two_calls_have_a_toast_each() {
            const w = make()
            rings("a", "Ada")
            waits("b", "Bob")
            compare(w.banners.onScreen, ["call:a", "call:b"])
            verify(says(w, "call:a", "Ada") && says(w, "call:b", "Bob"))
            compare(press(w, "call:a", "Decline call"), ["decline"])
            compare(press(w, "call:b", "Decline call"), ["decline waiting"])
            compare(press(w, "call:b", "Accept with video"), ["accept waiting video"])
            compare(w.calls.ringtone, "Ring", "no call is on: the ringtone, not the beep")
            // The second gone: the first rings on.
            noneWaits()
            compare(w.banners.onScreen, ["call:a"])
            verify(ringsNow())
            compare(ringer().indexOf(false), -1, "the ring never stopped")
        }

        function held_data() {
            return [{ tag: "its card left alone", held: false }, { tag: "the pointer on its card", held: true }]
        }
        function test_the_first_gone_the_second_rings_on_data() { return held_data() }
        function test_the_first_gone_the_second_rings_on(data) {
            const w = make()
            rings("a", "Ada")
            waits("b", "Bob")
            const before = card(w, "call:b")
            if (data.held) w.banners.pin("call:b")
            callBackend.callState = "ended"
            compare(w.banners.onScreen, ["call:b"])
            callBackend.callState = ""
            rings("b", "Bob")
            compare(w.banners.onScreen, ["call:b"], "one toast while it is both")
            noneWaits()
            compare(w.banners.onScreen, ["call:b"])
            compare(card(w, "call:b"), before, "the same card")
            verify(says(w, "call:b", "Bob"))
            compare(press(w, "call:b", "Decline call"), ["decline"], "its button is the ringing call's now")
            compare(ringer().indexOf(false), -1, "the ring never stopped")
            // A third beside it.
            waits("c", "Cat")
            compare(w.banners.onScreen, ["call:b", "call:c"])
        }

        function test_the_second_accepted_the_first_waits_data() { return held_data() }
        function test_the_second_accepted_the_first_waits(data) {
            const w = make()
            rings("a", "Ada")
            waits("b", "Bob")
            const before = card(w, "call:a")
            if (data.held) w.banners.pin("call:a")
            // (accept_waiting_call: the toast goes as it's pressed, the calls
            // change places, the window turns to the second.)
            noneWaits()
            waits("a", "Ada")
            callBackend.callPeer = "Bob"
            callBackend.callVideoOffered = true
            verify(says(w, "call:a", "Ada"), "not the second's caller")
            callBackend.callState = "connecting"
            compare(w.banners.onScreen, ["call:a"])
            compare(card(w, "call:a"), before, "the same card")
            verify(says(w, "call:a", "Ada"), "with its own caller")
            compare(press(w, "call:a", "Accept with audio"), ["accept waiting"])
            verify(ringsNow())
            compare(w.calls.ringtone, "Beep", "over a call it beeps")
            // Its caller gave up.
            noneWaits()
            compare(w.banners.onScreen, [])
            verify(!ringsNow())
        }

        function test_the_first_accepted_the_second_rings_on_over_it() {
            const w = make()
            rings("a", "Ada")
            waits("b", "Bob")
            callBackend.callState = "connecting"
            callBackend.callState = "connected"
            compare(w.banners.onScreen, ["call:b"])
            verify(ringsNow())
            compare(ringer().indexOf(false), -1, "the ring never stopped")
            compare(w.calls.ringtone, "Beep")
        }

        function test_a_dismissed_toast_stops_only_its_own_call() {
            const w = make()
            rings("a", "Ada")
            waits("b", "Bob", { ringtone: "Delegate" })
            settingsBackend.settingsJson = JSON.stringify({ mt: { voice: { ringtoneSettings: { assignments: { ringToneAssignments: [{ type: "Delegate", value: "Bounce" }] } } } } })
            press(w, "call:a", "Dismiss notification")
            compare(w.banners.onScreen, ["call:b"])
            verify(ringsNow(), "the other rings on")
            compare(w.calls.ringtone, "Bounce", "with its own ringtone")
            // What comes for the dismissed one doesn't bring its toast back.
            callBackend.callVideoOffered = true
            compare(w.banners.onScreen, ["call:b"])
            press(w, "call:b", "Dismiss notification")
            compare(w.banners.onScreen, [])
            verify(!ringsNow(), "both dismissed")
            // Nor does its changing places.
            callBackend.callState = "ended"
            rings("b", "Bob")
            noneWaits()
            compare(w.banners.onScreen, [])
            verify(!ringsNow())
            // The next call rings.
            callBackend.callState = "ended"
            rings("c", "Cat")
            compare(w.banners.onScreen, ["call:c"])
            verify(ringsNow())
        }

        function test_a_queues_call_taken_by_someone_else_says_who() {
            const w = make()
            rings("q", "Support")
            waits("b", "Bob")
            callBackend.callToastJson = JSON.stringify(toast("q", { answered: "Answered by Ann", videoAllowed: false }))
            callBackend.callState = "ended"
            compare(w.banners.onScreen.slice().sort(), ["call:b", "call:q"])
            verify(!button(w, "call:q", "Decline call"), "no buttons")
            rings("b", "Bob")
            noneWaits()
            compare(w.banners.onScreen.slice().sort(), ["call:b", "call:q"], "it stays its 4 s")
            tryCompare(w.banners, "onScreen", ["call:b"], 6000)
        }

        // Each says so for its own 4 s.
        function test_two_queue_calls_taken_within_seconds() {
            const w = make()
            const taken = id => {
                callBackend.callToastJson = JSON.stringify(toast(id, { answered: "Answered by Ann", videoAllowed: false }))
                callBackend.callState = "ended"
            }
            rings("q", "Support")
            waits("r", "Sales")
            taken("q")
            rings("r", "Sales")
            noneWaits()
            wait(1500)
            taken("r")
            compare(w.banners.onScreen.slice().sort(), ["call:q", "call:r"])
            tryCompare(w.banners, "onScreen", ["call:r"], 3500)
            wait(500)
            compare(w.banners.onScreen, ["call:r"], "its 4 s began later")
            tryCompare(w.banners, "onScreen", [], 3000)
        }

        function test_a_name_and_video_known_late() {
            const w = make()
            rings("a", "Ada", { headerTitle: "Forwarded by", headerMri: "8:orgid:Gra" })
            waits("b", "Bob", { headerTitle: "Forwarded by", headerMri: "8:orgid:gra" })
            verify(!says(w, "call:a", "Grace") && !says(w, "call:b", "Grace"))
            verify(backend.mockCalls.some(c => c[0] === "resolveNames"), "asked for")
            backend.peopleNamesJson = JSON.stringify({ "8:orgid:gra": "Grace" })
            verify(says(w, "call:a", "Grace") && says(w, "call:b", "Grace"))
            callBackend.callVideoOffered = true
            verify(w.banners.toasts["call:a"].video)
            verify(!w.banners.toasts["call:b"].video)
        }

        function test_a_rooms_device_rings_on_its_home_screen() {
            const w = make()
            w.calls.roomMode = true
            rings("a", "Ada")
            compare(w.banners.onScreen, [])
            verify(ringsNow())
        }

        // (However the calls are named: each invitation has its own key.)
        function test_another_call_in_its_place_has_its_own_card_data() { return held_data() }
        function test_another_call_in_its_place_has_its_own_card(data) {
            const w = make()
            rings(1, "Ada")
            waits(2, "Bob")
            if (data.held) w.banners.pin("call:2")
            // Bob's caller gave up as Cat's call came.
            waits(3, "Cat")
            compare(w.banners.onScreen, ["call:1", "call:3"])
            verify(says(w, "call:3", "Cat") && !says(w, "call:3", "Bob"))
            press(w, "call:3", "Dismiss notification")
            waits(4, "Dan")
            compare(w.banners.onScreen, ["call:1", "call:4"], "only Cat's was dismissed")
        }
    }
}
