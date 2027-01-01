// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// More's rows on the call bar (CallWindow.qml, barMoreItems) as the window is
// made for a call that is already connected, as Main.qml makes it: what makes
// the rows reads whether the call is live, that loads the meeting's app tabs,
// and an empty list put in place of an empty one changed the bar under it
// ("Binding loop detected for property barMoreItems", TASK-1409).
Item {
    id: top
    width: 400; height: 300

    /// Teams' bar for a width (backend's ubarArrange, teams_cli::calling::ubar):
    /// everything on it, or only its end and the rest in More.
    readonly property var controls: ["ChatButton", "RosterButton", "RaiseHandsButton", "ReactionButton", "ViewModeButton"]
    function arrange(facts, room) {
        const wide = room > 700, apps = JSON.parse(facts).appTabs > 0 ? ["PlatformTabSection"] : []
        const rest = controls.concat(apps), always = ["MoreButton", "VideoButton", "MicrophoneButton", "ShareButton"]
        return JSON.stringify({
            bar: wide ? rest.concat(always) : always, end: [], overflowed: wide ? [] : rest, disabled: {}, movable: [],
            more: [
                { items: [{ name: "RecordingMenuControl", sections: [{ items: [{ name: "RecordingButton" }, { name: "TranscriptButton" }] }] }] },
                { items: [{ name: "MeetingInfoButton" }, { name: "AudioSettingsButton" }] },
                { items: [{ name: "CallHealth" }, { name: "MeetingFacilitatorTimerButton" }] }
            ]
        })
    }

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }), shareGate: JSON.stringify({ enabled: true, tip: "" }), ubarArrange: (facts, widths, divider, room) => top.arrange(facts, room) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ phoneNumberCheck: JSON.stringify({ enabled: false }) }) }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CalendarBackend { id: calendarBackend }
    QtObject { id: window; property var appTheme: theme; property bool callsDark: false; property var syncedProps: ({}); property bool zoomShortcuts: false }
    Ost.VideoEffectsState { id: videoEffects }
    Ost.AvatarHost { id: avatarHost }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend; Backends.calendar = calendarBackend
    }
    // (As Main.qml's: the state bound, so it's first read while the window's
    // other bindings are worked out.)
    Component { id: call; Ost.CallWindow { state: callBackend.callState; width: 1400 } }
    Component { id: meeting; Ost.CallWindow { state: callBackend.callState; width: 1400; meeting: true } }

    TestCase {
        name: "CallWindowMoreRows"
        when: windowShown

        function init() {
            failOnWarning(/Binding loop|ReferenceError|TypeError|Unable to assign \[undefined\]/)
            callBackend.callState = "connected"
        }
        /// More's rows by name, "-" a divider, a submenu's rows in brackets.
        function rows(w) {
            return w.barMoreItems.map(r => r.separator ? "-" : r.name + (r.submenu ? "(" + r.submenu.map(s => s.separator ? "-" : s.name).join(" ") + ")" : "")).join(" ")
        }
        /// (The bar is laid out at the window's next turn.)
        function soon(what, want, why) { tryVerify(() => what() === want, 2000, why); compare(what(), want, why) }
        readonly property string record: "RecordingMenuControl(RecordingButton TranscriptButton)"
        readonly property string overflowed: "ChatButton RosterButton RaiseHandsButton ReactionButton ViewModeButton"

        function test_made_for_a_connected_call_data() {
            return [
                { tag: "a 1:1 call", what: call, own: record + " MeetingInfoButton AudioSettingsButton - CallHealth" },
                { tag: "a meeting", what: meeting, own: record + " MeetingInfoButton AudioSettingsButton - CallHealth MeetingFacilitatorTimerButton" }
            ]
        }
        function test_made_for_a_connected_call(d) {
            const w = createTemporaryObject(d.what, top)
            verify(w)
            compare(w.live, true, "connected from the start")
            compare(rows(w), d.own, "the whole bar has room")
            w.width = 600
            soon(() => rows(w), overflowed + " - " + d.own, "what the bar has no room for comes first")
            w.width = 1400
            soon(() => rows(w), d.own, "and back")
        }

        function test_the_app_tabs_of_the_meeting_before_go() {
            const w = createTemporaryObject(meeting, top)
            verify(w)
            w.width = 600
            w.meetingAppTabs = [{ id: "t1", name: "Test app", icon: "" }]
            soon(() => rows(w).split(" - ")[0], overflowed + " app:t1", "the meeting's app in More")
            w.loadAppTabs()
            compare(w.meetingAppTabs.length, 0, "none from the meeting before")
            soon(() => rows(w).split(" - ")[0], overflowed, "nor in More")
        }
    }
}
