// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Settings > Calls (TASK-1383) before the calling settings were read, or when
// a part of them can't be: nothing is offered there until its part was read,
// what it'd show wouldn't be yours; a line says why. And each choice sends
// only what it changes: the rest is the service's, which may have changed on
// another device since (backend_settings_calling.rs puts them together).
Item {
    id: top
    width: 1100
    height: 900

    // What SettingsView reads from Main.qml's context.
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ ecsSetting: (ns, key) => key === "enablePersonalAttendant" ? "true" : "", numericDate: "", picture: "", appPicture: "" }) }
    SettingsBackend { id: settingsBackend; mockReturns: ({ settingsSearch: "[]" }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ audioDevices: "{\"inputs\":[],\"outputs\":[]}", betterTogetherDevices: "[]" }) }
    AppHostBackend { id: appHostBackend }
    FilesBackend { id: filesBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.settings = settingsBackend
        Backends.chat = chatBackend
        Backends.call = callBackend
        Backends.appHost = appHostBackend
        Backends.files = filesBackend
    }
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
        /// The switches, lists, check boxes and buttons offered in a card.
        function offered(card) {
            return all(card, i => name(i) && (i.on !== undefined || i.checked !== undefined || i.options !== undefined || i.buttonText !== undefined), [])
        }
        function name(i) { return i.accessibleName || i.buttonText || (i.checked !== undefined ? i.label : "") || "" }
        // (The incoming call's window, two pictures, is this computer's.)
        function forwarding(v) {
            return offered(card(v, "Call handling and forwarding")).filter(i => i.accessibleName && !/ringtone/.test(i.accessibleName))
        }
        function tones(v) { return offered(card(v, "Call handling and forwarding")).filter(i => /^Choose a ringtone/.test(name(i))) }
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

        /// What the page has sent since the last look, [name, value] each.
        function sent() {
            const made = settingsBackend.mockCalls.filter(c => c[0] === "changeSetting" && c[1] === "mt")
            settingsBackend.mockCalls = []
            return made.map(c => [c[2], JSON.parse(c[3])])
        }

        function test_a_choice_sends_only_itself() {
            for (const ev of [false, true]) {
                const v = calls({ voice: { callRedirectionSettings: rules }, callingPolicy: { ev: ev, allowVoicemail: "UserOverride" } })
                const toggle = forwarding(v)[0]
                mouseClick(toggle, toggle.width - 20, 10)
                compare(sent(), [["forwarding", { op: "forwardAll", targetType: "Voicemail" }]])
                toggle.toggled(false)
                compare(sent(), [["forwarding", { op: "forwardAllOff" }]])
                v.destroy()
                wait(0)
            }
            const v = calls({ voice: { callRedirectionSettings: rules }, callingPolicy: { ev: false } })
            const [, unanswered, delay] = forwarding(v)
            unanswered.picked(0)
            unanswered.picked(1)
            delay.picked(delay.options.findIndex(o => o.label.startsWith("30 ")))
            compare(sent(), [["forwarding", { op: "unanswered", targetType: "DoNothing" }],
                             ["forwarding", { op: "unanswered", targetType: "Voicemail" }],
                             ["forwarding", { op: "unansweredDelay", seconds: 30 }]])
        }

        // Ringing someone else too isn't forwarding every call.
        function test_also_ringing_isnt_forwarding() {
            const also = Object.assign({}, rules, { callForwardingSettings: { isEnabled: true, forwardingType: "Simultaneous", targetType: "SingleTarget", target: "8:orgid:b", delaySeconds: 0 } })
            const v = calls({ voice: { callRedirectionSettings: also }, callingPolicy: { ev: false } })
            compare(forwarding(v).map(i => i.accessibleName), plainRows)
            compare(forwarding(v)[0].on, false)
        }

        // What comes from the voice admin settings: the ringtones and both
        // voicemail cards. (Recording a greeting is a call: always there.)
        function test_voicemail_and_ringtones_data() {
            const voicemail = ["Choose a language for your default greeting", "Choose what happens when the call is redirected to voicemail", "Write a custom greeting"]
            const away = ["All the time", "When Outlook automatic replies are on", "Write a custom greeting"]
            const voice = { callRedirectionSettings: rules, ringtoneSettings: null }
            return [
                { tag: "nothing yet", mt: null, line: "Loading…", tones: 0, voicemail: [], away: [] },
                { tag: "not read", mt: { voice: { callRedirectionSettings: rules } }, line: failed, tones: 0, voicemail: [], away: [] },
                { tag: "read", mt: { voice: voice, vm: {}, callingPolicy: { ev: false } }, tones: 1, voicemail: voicemail, away: away },
                { tag: "read, Teams Phone", mt: { voice: voice, vm: { vmUseOof: true }, callingPolicy: { ev: true } }, tones: 3, voicemail: voicemail, away: away }
            ]
        }
        function test_voicemail_and_ringtones(d) {
            const v = calls(d.mt)
            compare(tones(v).length, d.tones)
            const [vm, away] = ["Voicemail", "Out-of-office voicemail"].map(t => card(v, t))
            compare(offered(vm).map(name), ["Record a greeting"].concat(d.voicemail))
            compare(offered(away).map(name), d.away)
            for (const c of [vm, away]) {
                compare(says(c, "Loading…"), d.line === "Loading…")
                compare(says(c, failed), d.line === failed)
            }
        }

        // Where the calling policy has voicemail off, Teams shows neither
        // card, with their headings: nor is anything said to be missing.
        function test_no_voicemail() {
            const cards = v => ["Voicemail", "Out-of-office voicemail"].map(t => all(v, i => i.title === t || i.text === t, []).length)
            const mt = allowed => ({ voice: { callRedirectionSettings: rules, ringtoneSettings: null }, vm: {}, callingPolicy: { ev: false, allowVoicemail: allowed } })
            const v = calls(mt("UserOverride"))
            verify(cards(v).every(n => n > 1), cards(v))
            verify(v.searchContext().flags.includes("voicemail"))
            const off = calls(mt("AlwaysDisabled"))
            compare(cards(off), [0, 0])
            compare(all(off, i => i.text === failed || i.text === "Loading…", []).length, 0)
            verify(!off.searchContext().flags.includes("voicemail"))
        }

        // Teams' three lists offer the call group only with someone in it, so
        // nobody can send their calls to an empty one.
        function test_an_empty_call_group_is_not_offered_data() {
            return [
                { tag: "every call", list: "Choose how all your calls will be forwarded", forwarding: { isEnabled: true, forwardingType: "Immediate", targetType: "Voicemail" }, choice: "Forward to call group" },
                { tag: "also ring", list: "When you receive a call", forwarding: rules.callForwardingSettings, choice: "Also ring a call group" },
                { tag: "unanswered", list: "When you can't answer a call", forwarding: rules.callForwardingSettings, choice: "Redirect to a call group" }
            ]
        }
        function test_an_empty_call_group_is_not_offered(data) {
            const offered = group => {
                const redirection = Object.assign({}, rules, { callForwardingSettings: data.forwarding, callGroupDetails: group })
                const v = calls({ voice: { callRedirectionSettings: redirection }, callingPolicy: { ev: true, allowCallGroups: true } })
                const lists = all(v, i => i.accessibleName === data.list && i.options !== undefined, []).filter(i => i.visible)
                compare(lists.length, 1)
                return lists[0].options.some(o => o.label === data.choice)
            }
            verify(offered({ callOrder: "simultaneous", delaySeconds: 0, targets: ["8:orgid:a"] }))
            verify(!offered({ callOrder: "simultaneous", delaySeconds: 0, targets: [] }))
            verify(!offered(undefined))
        }

        // The call group is part of the forwarding settings.
        function test_call_group() {
            const policy = { ev: true, allowCallGroups: true }
            const group = v => all(v, i => i.title === "Call group" && i.icon !== undefined, []).length
            compare(group(calls({ voice: { ringtoneSettings: null }, callingPolicy: policy })), 0)
            const v = calls({ voice: { callRedirectionSettings: rules }, callingPolicy: policy })
            compare(group(v), 1)
            verify(v.searchContext().flags.includes("callGroup"))
            // Its page is open when a later load can't read it.
            v.subPage = "callGroup"
            const picker = () => all(v, i => i.phoneSuggestions !== undefined, []).length
            tryVerify(() => picker() === 1)
            settingsBackend.settingsJson = JSON.stringify({ props: {}, loaded: true, mt: { callingPolicy: policy } })
            tryVerify(() => picker() === 0)
            verify(!v.searchContext().flags.includes("callGroup"))
        }

        // Intelligent call delegation: allowed, its settings not read (null:
        // read, and none saved yet), here and in the Calls app.
        function test_call_delegation_data() {
            const mt = { attendantPolicy: { personalAttendant: "EnabledUserOverride" }, copilot: true, callingPolicy: { ev: true, forwarding: true } }
            return [
                { tag: "not read", mt: mt, offered: 0 },
                { tag: "none saved", mt: Object.assign({ attendant: null }, mt), offered: 1 },
                { tag: "off", mt: Object.assign({ attendant: { isEnabled: false } }, mt), offered: 1 }
            ]
        }
        function test_call_delegation(d) {
            const v = calls(d.mt)
            const cards = () => all(v, i => i.title === "Intelligent call delegation" && i.icon !== undefined, []).length
            compare(cards(), d.offered)
            v.subPage = "attendant"
            waitForRendering(v)
            compare(all(v, i => i.accessibleName === "Intelligent call delegation" && i.on !== undefined, []).length, d.offered)
            const app = createTemporaryObject(callsApp, top)
            verify(app)
            compare(app.paEligible, d.offered === 1)
        }
        Component { id: callsApp; Ost.CallsView { width: 900; height: 700 } }

        // The Calls app's own forwarding menu.
        function test_forwarding_in_the_calls_app() {
            const pane = createTemporaryObject(dialPane, top)
            verify(pane)
            for (const [saved, shown] of [[undefined, false], [{}, false], [rules, true]]) {
                pane.mt = { voice: { callRedirectionSettings: saved }, callingPolicy: { forwarding: true } }
                compare(pane.forwardShown, shown)
            }
        }
        Component { id: dialPane; Ost.CallsDialPane { width: 320; height: 700 } }

        // The follow-ups' booking page is read when its page opens.
        function test_follow_ups() {
            const mt = {
                voice: { callRedirectionSettings: rules },
                callingPolicy: { ev: true },
                attendantPolicy: { personalAttendant: "Enabled", calendarBookings: "EnabledUserOverride" },
                attendant: { isEnabled: true, enableBookingCalendar: true }
            }
            const v = calls(mt)
            v.subPage = "attendantHours"
            const c = card(v, "Follow-ups")
            compare(offered(c).map(name), ["Enable scheduling follow-ups"])
            verify(says(c, "Loading…"))
            settingsBackend.settingsError = "bookings"
            tryVerify(() => says(c, failed))
            settingsBackend.settingsError = ""
            settingsBackend.settingsJson = JSON.stringify({ props: {}, loaded: true, mt: Object.assign({ bookings: { defaultDuration: "PT30M", minimumLeadTime: "PT1H", maximumAdvanceTime: "P60D" } }, mt) })
            tryVerify(() => offered(c).length === 5)
            verify(!says(c, "Loading…") && !says(c, failed))
            sent()
            // Custom hours: the week as shown, for a page that has none.
            const hours = offered(c)[4]
            hours.picked(1)
            const [name0, week] = sent()[0]
            compare([name0, week.hasCustomServiceWindows, week.day, week.hours.length], ["bookings", true, undefined, 7])
            compare(week.hours[0], { day: "Monday", timeSlots: [{ start: 540, end: 1020 }] })
            compare(week.hours[6], { day: "Sunday", timeSlots: [] })
        }
        // One day's switch names that day.
        function test_a_days_hours() {
            const mt = {
                attendantPolicy: { personalAttendant: "Enabled" }, attendant: { isEnabled: true, enableBookingCalendar: true },
                bookings: { defaultDuration: "PT30M", minimumLeadTime: "PT1H", maximumAdvanceTime: "P60D", hasCustomServiceWindows: true,
                    bookingServiceWindows: [{ bookableHours: [{ day: "Monday", timeSlots: [{ start: 600, end: 660 }] }] }] }
            }
            const v = calls(mt)
            v.subPage = "attendantHours"
            const c = card(v, "Follow-ups")
            tryVerify(() => all(c, i => i.accessibleName === "Tuesday availability", []).length === 1)
            sent()
            all(c, i => i.accessibleName === "Tuesday availability", [])[0].toggled(true)
            const [name0, change] = sent()[0]
            compare([name0, change.day], ["bookings", "Tuesday"])
            compare(change.hours.find(h => h.day === "Tuesday"), { day: "Tuesday", timeSlots: [{ start: 540, end: 1020 }] })
        }
        // The attendant's greeting, without its instructions.
        function test_the_attendants_greeting() {
            const v = calls({ attendantPolicy: { personalAttendant: "Enabled" }, attendant: { isEnabled: true, calleeName: Qt.btoa(JSON.stringify({ customInstructions: "Be brief" })) } })
            sent()
            v.paForTest("setGreeting:Hello")
            compare(sent(), [["attendant", { custom: { customGreeting: "Hello" } }]])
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
