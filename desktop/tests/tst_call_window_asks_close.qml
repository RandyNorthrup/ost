// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The call window's questions ("Mute everyone?", "Lock the meeting?",
// "Remove rooms?"), pickers and menus belong to the call they were opened
// in: when a held call comes back into the window, a waiting one is
// accepted over it, a transfer puts another in its place or it ends, they
// close, so an answer never reaches a call nobody meant (CallWindow.qml's
// closeCallAsks). Every popup of a real CallWindow: found by looking
// through all it holds, each opened and the call changed. One added later
// is found here too. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1280; height: 760
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), shareGate: JSON.stringify({ enabled: true, tip: "" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ phoneNumberCheck: JSON.stringify({ enabled: false }) }) }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CalendarBackend { id: calendarBackend }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property var syncedProps: ({}); property bool zoomShortcuts: false }
    Ost.VideoEffectsState { id: videoEffects }
    QtObject { id: avatarHost; property var app: ({}) }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend; Backends.calendar = calendarBackend
    }
    Component {
        id: callWindow
        Ost.CallWindow {
            width: 1280; height: 760; visible: true
            state: "connected"; meeting: true
        }
    }

    TestCase {
        id: root
        name: "CallWindowAsksClose"
        when: windowShown
        /// The popups that may stay over a change of call, by the end of
        /// their path, and why.
        readonly property var stays: [
            [/InfoButton\/Popup$/, "an explanation beside a setting"],
            [/EffectTile\/Popup$/, "your own backgrounds: remove one, or its name"],
            [/VideoEffectsPane\/QFileDialogOptions$/, "your own backgrounds: add a picture"],
            [/OutlineDropdown\/Popup$/, "your own microphone, speaker and camera"],
            [/CaptionStylesPane\/Dropdown\/Popup$/, "how captions look, on this device"],
            [/ChildWindowTitleBar\/MenuPopup$/, "the window's own menu: pin, zoom, report a problem"],
        ]
        /// What closing one may ask of the backends, and why: none of it goes
        /// to a call.
        readonly property var harmless: [
            [/^(micLevel|speakerVolume|audioDevices|cameraCountQuietly|callMediaPathAgeMs)$/, "only read"],
            [/^setSpatialState$/, "where you hear the voices from"],
            [/^contentCameraClose$/, "lets go of your camera"],
        ]
        property var w: null

        function type(o) { return String(o).split("(")[0].replace(/_QML(TYPE)?_.*/, "").replace("QQuick", "") }
        function label(o) { return o.title ? " \"" + o.title + "\"" : o.items && o.items.length ? " [" + o.items.map(i => i.label || "-").join(",").slice(0, 40) + "]" : "" }
        /// Every popup under `o` (or a dialog that is none, but opens and
        /// closes as one): {it, path, inside: those it is in, outermost first}.
        function popups(o, path, seen, out, inside) {
            if (!o || typeof o !== "object" || seen.has(o)) return out
            seen.add(o)
            const here = path + "/" + type(o)
            if (typeof o.open === "function" && typeof o.close === "function") {
                out.push({ it: o, path: here, what: label(o), inside: inside })
                inside = inside.concat([o])
            }
            for (const l of [o.resources, o.children, o.data]) for (let i = 0; l && i < l.length; i++) popups(l[i], here, seen, out, inside)
            popups(o.contentItem, here, seen, out, inside)
            popups(o.item, here, seen, out, inside)
            return out
        }
        function find(end) { return popups(w, "", new Set(), [], []).find(p => p.path.endsWith(end)).it }
        /// The alert in the window with this title.
        function popupsNamed(title, o = w.contentItem) {
            if (o.title === title) return o
            for (let i = 0; i < o.children.length; i++) { const at = popupsNamed(title, o.children[i]); if (at) return at }
            return null
        }
        /// The text fields in `o`.
        function fields(o, out, seen) {
            if (!o || typeof o !== "object" || seen.has(o)) return out
            seen.add(o)
            if (o.cursorPosition !== undefined && o.text !== undefined && !o.readOnly) { out.push(o); return out }
            for (let i = 0; o.children && i < o.children.length; i++) fields(o.children[i], out, seen)
            fields(o.contentItem, out, seen); fields(o.item, out, seen)
            return out
        }
        function shown(o) { return o.closePolicy !== undefined ? o.opened : o.visible }
        function connected() { callBackend.callState = "connected"; w.state = "connected" }
        /// What was asked of the calls and chats: [["muteAll"], …].
        function sent() { return callBackend.mockCalls.concat(chatBackend.mockCalls) }
        function forget() { callBackend.mockCalls = []; chatBackend.mockCalls = [] }

        function init() {
            callBackend.callBreakoutRoomsJson = JSON.stringify({ rooms: [{ name: "Room 1", thread: "19:room-1@thread.v2", open: false, participants: [] }] })
            w = createTemporaryObject(callWindow, top)
            verify(w)
            connected()
            // The panes and pickers made on first use or in the background.
            w.warmParts = true
            tryVerify(() => w.lazyLoadingForTest() === 0, 20000)
        }

        readonly property var changes: ({
            "a held call comes back": () => callBackend.callSwitched(),
            "a waiting call is accepted": () => { callBackend.callState = "connecting"; w.state = "connecting" },
            "a transfer puts another call there": () => callBackend.callPeerId = "8:orgid:" + Math.random(),
            "the call ends": () => { callBackend.callState = "ended"; w.state = "ended" },
        })
        function everyChange() { return Object.keys(changes).map(tag => ({ tag: tag })) }

        function test_every_popup_closes_with_its_call_data() { return everyChange() }
        function test_every_popup_closes_with_its_call(row) {
            // What the window's timers and the change itself ask for, with
            // nothing open.
            forget(); wait(1100); changes[row.tag](); wait(0)
            const usual = new Set(sent().map(c => c[0]))
            const stayed = [], shut = [], asked = [], named = {}
            let tried = 0
            for (const p of popups(w, "", new Set(), [], [])) {
                // (A tip follows the pointer, not the call.)
                if (/Tip(Below)?$/.test(p.path)) continue
                connected()
                for (const o of p.inside.concat([p.it])) { try { o.open() } catch (e) { console.log(p.path, e) } }
                wait(0)
                if (!shown(p.it)) { shut.push(p.path + p.what); continue }
                tried++
                forget(); changes[row.tag](); wait(0)
                for (const c of sent()) if (!usual.has(c[0]) && !harmless.some(h => h[0].test(c[0]))) asked.push(p.path + p.what + ": " + JSON.stringify(c))
                if (!shown(p.it)) continue
                const why = stays.find(s => s[0].test(p.path))
                if (why) named[why[1]] = true; else stayed.push(p.path + p.what)
                p.it.close()
            }
            console.log("tried", tried)
            compare(stayed.join("\n"), "", "open over the next call")
            compare(shut.join("\n"), "", "never opened here, so not looked at")
            compare(asked.join("\n"), "", "sent by closing")
            compare(Object.keys(named).length, stays.length, "a reason in `stays` that nothing needs")
            verify(tried > 90, "only " + tried + " popups found: the test would prove little")
        }

        /// What was asked of the backends, of `names`.
        function sentOf(names) { return sent().filter(c => names.includes(c[0])).map(c => c[0]) }

        function test_a_typed_topic_is_not_saved_in_the_next_call() {
            // (Closing it saves the title, as leaving the field does.)
            w.timerData = { adhoc: { state: "Cancelled" }, agenda: { state: "InProgress", remainingDuration: 600000, sections: [{ title: "Budget", originalDuration: 300000 }] } }
            const editor = find("/AgendaTimerRow/Popup")
            const type = title => {
                connected(); forget()
                editor.openFor(0); wait(0)
                verify(editor.opened)
                compare(editor.title, "Budget", "it opens with its own title")
                editor.title = title
            }
            type("Salaries")
            editor.close()
            compare(sentOf(["agendaEdit"]), ["agendaEdit"], "closed by you, it is saved")
            for (const change in changes) {
                type("Layoffs")
                changes[change](); wait(20)
                verify(!editor.opened, change)
                compare(sentOf(["agendaEdit"]), [], "saved in the next call's agenda: " + change)
            }
        }

        function test_people_picked_open_no_chat_in_the_next_call() {
            const picker = find("/MeetingChatPicker"), chats = ["createMeetingPrivateChat", "oneOnOneChatId"]
            const pick = () => {
                connected(); forget()
                picker.cancelled = false   // (as openFor)
                picker.open()
                picker.selected = [{ id: "8:orgid:a", name: "Ann" }, { id: "8:orgid:b", name: "Bea" }]
            }
            pick()
            picker.close(); wait(0)
            compare(sentOf(chats), ["createMeetingPrivateChat"], "closed by you, the chat opens")
            for (const change in changes) {
                pick()
                changes[change](); wait(20)
                verify(!picker.opened, change)
                compare(sentOf(chats), [], "a chat opened over the next call: " + change)
            }
        }

        SignalSpy { id: hand; target: root.w; signalName: "toggleHand" }
        function test_the_hand_raised_in_the_next_call_stays_up() {
            const alert = popupsNamed("Lowering your hand in a few seconds")
            const timer = Array.from(alert.data).find(o => o.interval !== undefined && typeof o.restart === "function")
            verify(timer)
            timer.interval = 40
            const due = () => { connected(); w.handRaised = true; hand.clear(); alert.kept = false; alert.visible = true; timer.restart() }
            due()
            tryCompare(hand, "count", 1, 5000, "in the same call it goes down")
            for (const change in changes) {
                due()
                changes[change](); w.handRaised = true
                verify(!timer.running, "still to come: " + change)
                wait(80)
                verify(!alert.visible, change)
                compare(hand.count, 0, "lowered in the next call: " + change)
            }
        }

        function test_a_question_on_a_card_closes_too() {
            // Copilot's "Start transcription to use Copilot", and what was
            // to come once that runs.
            const ask = w.copilotAskForTest()
            for (const change in changes) {
                connected()
                ask.visible = true
                w.copilotAfterTranscript = true; w.openTranscriptWhenStarted = true
                w.recorderFailure = "Couldn't start recording"
                changes[change](); wait(0)
                verify(!ask.visible, change)
                verify(!w.copilotAfterTranscript && !w.openTranscriptWhenStarted, "the next call's start would open a pane: " + change)
                compare(w.recorderFailure, "", "told in the next call: " + change)
            }
        }

        function test_what_was_typed_or_chosen_is_gone() {
            // As the window opens them.
            const announce = find("/BreakoutTextDialog"), assign = find("/AssignRoomsDialog"), record = find("/RecordStartDialog")
            const transfer = find("/TransferDialog"), phone = w.phoneDialogForTest()
            const field = o => fields(o, [], new Set())
            const texts = o => field(o).map(f => f.text).join("")
            const open = () => { announce.initial = ""; announce.show(); assign.show(); record.ask("recording"); transfer.openAs("transfer"); phone.open(); wait(0) }
            connected(); open()
            const fresh = [announce, assign, transfer, phone].map(texts), all = [announce, assign, transfer, phone]
            verify(all.every(o => field(o).length > 0), "a field in each")
            for (const change in changes) {
                for (const o of all) for (const f of field(o)) f.text = "typed"
                assign.assignment = { "8:orgid:a": "19:room-1@thread.v2" }; assign.ticked = ["8:orgid:a"]
                record.audioOnly = true; record.moreOptions = false
                changes[change](); wait(0)
                verify(all.concat([record]).every(o => !shown(o)), change)
                connected(); open()
                compare(all.map(texts), fresh, change)
                compare(JSON.stringify([assign.assignment, assign.ticked, record.audioOnly, record.moreOptions]), JSON.stringify([{}, [], false, true]), change)
            }
        }
    }
}
