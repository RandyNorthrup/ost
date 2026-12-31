// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Settings > Calls before the calling settings were read, or when a part of
// them can't be. The service saves each of them as one whole, made from what
// was read: a choice made without it wrote defaults over the rest (a call
// group, for one). So nothing that saves is offered there until its part was
// read; a line says why.
Item {
    id: top
    width: 1100
    height: 900

    // What SettingsView reads from Main.qml's context.
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ ecsSetting: "", numericDate: "", picture: "", appPicture: "" }) }
    SettingsBackend { id: settingsBackend; mockReturns: ({ settingsSearch: "[]" }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ audioDevices: "{\"inputs\":[],\"outputs\":[]}", betterTogetherDevices: "[]" }) }
    AppHostBackend { id: appHostBackend }
    FilesBackend { id: filesBackend }
    QtObject {
        id: window
        property var copilotState: ({})
        property bool copilotInstalled: false
        property string plansUrl: ""
        property var md: null
        property Item activeFocusItem: null
    }
    QtObject {
        id: videoEffects
        property real brightness: 0
        property bool denoising: false
        property color detectedColor: "green"
        property bool greenScreen: false
        property color greenScreenColor: "green"
        property bool greenScreenShown: false
        property bool mirror: true
        property bool softFocus: false
    }
    QtObject { id: callWindow; property var meeting: null }
    QtObject { id: titleBar; property string presence: "Available" }

    TestCase {
        name: "SettingsCallsNotRead"
        when: windowShown

        readonly property var rules: ({
            callForwardingSettings: { isEnabled: false, forwardingType: "Simultaneous", targetType: "DoNothing", target: null, delaySeconds: 0 },
            unansweredCallSettings: { isEnabled: true, targetType: "Voicemail", target: null, delaySeconds: 20, safeForward: false },
            callGroupDetails: { callOrder: "simultaneous", delaySeconds: 0, targets: ["8:orgid:a"] },
            favoriteTargets: { targets: [] }
        })
        readonly property var plainRows: ["Forward all calls to voicemail", "When you can't answer a call", "Ring for this many seconds before redirecting"]
        readonly property var phoneRows: ["Forward all my calls", "When you receive a call", "When you can't answer a call", "Ring for this many seconds before redirecting"]
        readonly property string failed: "Something went wrong. Try again later."

        /// The Calls page with these of the middle tier's settings read
        /// (null: no load has answered).
        function calls(mt, error) {
            settingsBackend.settingsJson = mt ? JSON.stringify({ props: {}, mt: mt, loaded: true }) : ""
            settingsBackend.settingsError = error || ""
            settingsBackend.mockCalls = []
            const v = createTemporaryObject(view, top)
            verify(v)
            v.pageForTest("calls")
            waitForRendering(v)
            return v
        }
        Component { id: view; Ost.SettingsView { anchors.fill: parent } }

        function all(item, pred, out) {
            if (!item.visible) return out
            if (pred(item)) out.push(item)
            for (const k of item.children) all(k, pred, out)
            return out
        }
        function card(v, title) {
            const c = all(v, i => i.title === title && i.icon !== undefined, [])
            compare(c.length, 1, title)
            return c[0]
        }
        /// The switches, check boxes and lists offered in a card, by name.
        function offered(card) {
            return all(card, i => i.accessibleName && (i.on !== undefined || i.checked !== undefined || i.options !== undefined), [])
        }
        function forwarding(v) {
            return offered(card(v, "Call handling and forwarding")).filter(i => !/ringtone/.test(i.accessibleName))
        }
        function says(card, text) { return all(card, i => i.text === text, []).length === 1 }

        function test_forwarding_rows_data() {
            const policy = ev => ({ ev: ev, allowVoicemail: "UserOverride" })
            return [
                { tag: "nothing yet", mt: null, line: "Loading…", rows: [] },
                { tag: "the read failed", mt: null, error: "The service had a problem", line: failed, rows: [] },
                { tag: "no policy", mt: { voice: { callRedirectionSettings: rules } }, line: failed, rows: [] },
                { tag: "Teams Phone unknown", mt: { voice: { callRedirectionSettings: rules }, callingPolicy: { allowVoicemail: "UserOverride" } }, line: failed, rows: [] },
                { tag: "no rules, no Teams Phone", mt: { voice: { ringtoneSettings: null }, callingPolicy: policy(false) }, line: failed, rows: [] },
                { tag: "no rules, Teams Phone", mt: { voice: { ringtoneSettings: null }, callingPolicy: policy(true) }, line: failed, rows: [] },
                { tag: "empty rules", mt: { voice: { callRedirectionSettings: {} }, callingPolicy: policy(true) }, line: failed, rows: [] },
                { tag: "no Teams Phone", mt: { voice: { callRedirectionSettings: rules }, callingPolicy: policy(false) }, rows: plainRows },
                { tag: "Teams Phone", mt: { voice: { callRedirectionSettings: rules }, callingPolicy: policy(true) }, rows: phoneRows },
                { tag: "nothing saved so far", mt: { voice: { callRedirectionSettings: null }, callingPolicy: policy(false) }, rows: plainRows }
            ]
        }
        function test_forwarding_rows(d) {
            const v = calls(d.mt, d.error)
            compare(forwarding(v).map(i => i.accessibleName), d.rows)
            const c = card(v, "Call handling and forwarding")
            compare(says(c, "Loading…"), d.line === "Loading…")
            compare(says(c, failed), d.line === failed)
        }

        // Both kinds of account save as before, by a click.
        function test_a_click_saves() {
            for (const [ev, sent] of [[false, ["mt", "redirection", { forwardAll: true, unansweredToVoicemail: true, delay: 20 }]],
                                      [true, ["mt", "forwarding", { op: "forwardAll", targetType: "Voicemail" }]]]) {
                const v = calls({ voice: { callRedirectionSettings: rules }, callingPolicy: { ev: ev } })
                const toggle = forwarding(v)[0]
                mouseClick(toggle, toggle.width - 20, 10)
                const made = settingsBackend.mockCalls.filter(c => c[0] === "changeSetting")
                compare(made.map(c => [c[1], c[2], JSON.parse(c[3])]), [sent])
                v.destroy()
                wait(0)
            }
        }

        // They come once the load has answered, with the page open.
        function test_the_rows_come_with_the_load() {
            const v = calls(null)
            compare(forwarding(v).length, 0)
            settingsBackend.settingsJson = JSON.stringify({ props: {}, loaded: true, mt: { voice: { callRedirectionSettings: rules }, callingPolicy: { ev: false } } })
            tryVerify(() => forwarding(v).length === 3)
        }
    }
}
