// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Store (StoreView.qml) with its component behaviour bound and its
// backends read through the Backends registry (TASK-0782): the home feed's
// sections and their app cards (with a certified app's mark), and the
// Featured menu's entries, each draw their own model data, with no name
// that doesn't resolve and no required property left unset.
Item {
    id: top
    width: 1300
    height: 900

    // What the Store reads from Main.qml's context: the theme and the
    // backends (the registry's members are this test's stand-ins).
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ appPicture: "", picture: "" }) }
    SettingsBackend { id: settingsBackend; mockReturns: ({ setting: "" }) }
    AppHostBackend { id: appHostBackend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.settings = settingsBackend
        Backends.appHost = appHostBackend
        Backends.chat = chatBackend
    }

    // Main.qml's chat list, which the Store's dialogs read.
    QtObject { id: chatStore; property var list: [] }

    Component { id: viewC; Ost.StoreView { width: 1300; height: 900 } }

    TestCase {
        name: "StoreViewRows"
        when: windowShown
        readonly property var bad: /ReferenceError|is not defined|Required property|Cannot assign/

        // The visible text under `item`, popups' content included.
        function texts(item, out, seen) {
            if (!item || seen.has(item) || item.visible === false) return out
            seen.add(item)
            if (typeof item.text === "string" && item.text !== "") out.push(item.text)
            for (const c of (item.data || [])) texts(c, out, seen)
            if (item.contentItem) texts(item.contentItem, out, seen)
            return out
        }
        function shown(v) { return texts(v, [], new Set()) }
        function marks(item, out, seen) {
            if (!item || seen.has(item)) return out
            seen.add(item)
            if (item.name === "shield-checkmark-20") out.push(item)
            for (const c of (item.data || [])) marks(c, out, seen)
            if (item.contentItem) marks(item.contentItem, out, seen)
            return out
        }

        function test_feed_and_menu_draw_their_rows() {
            failOnWarning(bad)
            const v = createTemporaryObject(viewC, top)
            verify(v)
            v.reply = {
                feed: [
                    { title: "Popular apps", description: "", apps: [
                        { id: "p1", name: "Polls", short: "Quick polls", icon: "", features: ["Certified"], count: 0 },
                        { id: "w1", name: "Whiteboard", short: "Draw together", icon: "", features: [], count: 0 }] },
                    { title: "Made for meetings", description: "", apps: [{ id: "m1", name: "Agenda", short: "Plan it", icon: "", features: [], count: 0 }] }
                ],
                featured: [[{ id: "top", title: "Top picks", icon: "" }], [{ id: "new", title: "New this week", icon: "" }]],
                categories: [{ id: "prod", title: "Productivity", icon: "" }]
            }
            tryVerify(() => shown(v).indexOf("Whiteboard") >= 0, 2000, "a section draws its app cards")
            const t = shown(v)
            verify(t.indexOf("Popular apps") >= 0, "a section draws its title")
            verify(t.indexOf("Made for meetings") >= 0, "the second section draws its title")
            verify(t.indexOf("Polls") >= 0 && t.indexOf("Agenda") >= 0, "every app card draws its name")
            compare(marks(v, [], new Set()).length, 1, "the certified app's card draws its mark")
            v.menuForTest("featured")
            tryVerify(() => shown(v).indexOf("New this week") >= 0, 2000, "the Featured menu lists its entries")
            verify(shown(v).indexOf("Top picks") >= 0)
            v.closeDeviceDialogsForTest()
        }

        // The "Manage your apps" gear button: the one with the update dot.
        function manageButton(v) {
            const dot = badgeDot(v), it = dot ? dot.parent : null
            return it && it.Accessible.role === Accessible.Button ? it : null
        }

        function badgeDot(v) {
            const stack = [v]
            while (stack.length) {
                const it = stack.pop()
                if (!it) continue
                if (it.objectName === "manageAppsUpdateBadge") return it
                const ch = it.children || []
                for (let i = 0; i < ch.length; i++) stack.push(ch[i])
            }
            return null
        }

        function lastCall(kind) {
            for (let i = appHostBackend.mockCalls.length - 1; i >= 0; i--) {
                const c = appHostBackend.mockCalls[i]
                if (c[0] === "storeRequest" && c[1] === kind) return c
            }
            return null
        }

        function countCalls(kind) {
            return appHostBackend.mockCalls.filter(c => c[0] === "storeRequest" && c[1] === kind).length
        }

        function init() {
            appHostBackend.mockCalls = []
            settingsBackend.mockCalls = []
            backend.signedIn = false
            backend.userMri = ""
            theme.dark = false
            theme.highContrast = false
        }

        function test_update_badge_singular_plural_tooltip_screen_reader_and_themes() {
            failOnWarning(bad)
            backend.signedIn = true
            backend.userMri = "8:orgid:alice"
            const v = createTemporaryObject(viewC, top)
            verify(v)
            const gear = manageButton(v)
            verify(gear, "Manage your apps gear button exists")
            const req1 = lastCall("appUpdates")
            verify(req1, "opening Store requests appUpdates")

            // 1 update -> singular Teams text ("App update available"), danger badge, description kept.
            appHostBackend.storeReply(req1[2], JSON.stringify({
                account: "8:orgid:alice",
                count: 1,
                updates: [{ id: "app-a", version: "2.0" }],
                seen: []
            }))
            const dot = badgeDot(v)
            verify(dot, "update badge dot exists")
            verify(dot.visible, "badge visible for 1 unseen update")
            compare(dot.width, 6)
            compare(dot.height, 6)
            verify(dot.Accessible.ignored, "decorative dot ignored so screen reader speaks button once")
            compare(gear.ToolTip.text, "App update available")
            compare(gear.Accessible.name, "App update available")
            compare(gear.Accessible.description, "Manage your apps")
            // Light, Dark, and High contrast colors (colorPaletteRedBackground3).
            compare(Qt.color(dot.color), Qt.color("#d13438"))
            theme.dark = true
            compare(Qt.color(dot.color), Qt.color("#d13438"))
            theme.highContrast = true
            compare(Qt.color(dot.color), Qt.color("#ffffff"))

            // Several updates -> plural Teams text ("%1 app updates available").
            v.visible = false
            v.visible = true
            const req2 = lastCall("appUpdates")
            verify(req2 && req2[2] !== req1[2], "re-showing Store sends a fresh appUpdates request")
            appHostBackend.storeReply(req2[2], JSON.stringify({
                account: "8:orgid:alice",
                count: 3,
                updates: [
                    { id: "app-a", version: "2.0" },
                    { id: "app-b", version: "3.0" },
                    { id: "app-c", version: "1.4" }
                ],
                seen: []
            }))
            verify(dot.visible)
            compare(gear.ToolTip.text, "3 app updates available")
            compare(gear.Accessible.name, "3 app updates available")
            compare(gear.Accessible.description, "Manage your apps")
        }

        function test_open_manage_hides_badge_and_later_update_returns_for_it_only() {
            failOnWarning(bad)
            backend.signedIn = true
            backend.userMri = "8:orgid:alice"
            const v = createTemporaryObject(viewC, top)
            verify(v)
            const gear = manageButton(v)
            const dot = badgeDot(v)
            verify(gear && dot)

            const req1 = lastCall("appUpdates")
            appHostBackend.storeReply(req1[2], JSON.stringify({
                account: "8:orgid:alice",
                count: 1,
                updates: [{ id: "app-a", version: "2.0" }],
                seen: []
            }))
            verify(dot.visible)

            // Opening Manage your apps (including via screen reader pressAction) hides the badge and persists seen.
            gear.Accessible.pressAction()
            verify(!dot.visible, "badge hides once Manage your apps is opened")
            compare(gear.ToolTip.text, "Manage your apps")
            compare(gear.Accessible.name, "Manage your apps")
            compare(gear.Accessible.description, "")
            const seenCall = lastCall("appUpdatesSeen")
            verify(seenCall, "opening Manage your apps records seen updates for this account")
            const seenBody = JSON.parse(seenCall[3])
            compare(seenBody.account, "8:orgid:alice")
            compare(seenBody.updates, [{ id: "app-a", version: "2.0" }])

            // Close Manage your apps and return to Store; a new update B arrives while A is still pending.
            v.manageForTest().back()
            v.visible = false
            v.visible = true
            const req2 = lastCall("appUpdates")
            appHostBackend.storeReply(req2[2], JSON.stringify({
                account: "8:orgid:alice",
                count: 2,
                updates: [{ id: "app-a", version: "2.0" }, { id: "app-b", version: "3.0" }],
                seen: [{ id: "app-a", version: "2.0" }]
            }))
            verify(dot.visible, "badge comes back for the newly arrived update")
            compare(gear.ToolTip.text, "App update available", "count reflects only the 1 new update, not the previously seen one")
            compare(gear.Accessible.name, "App update available")

            // A third update C arrives too -> 2 unseen updates (B and C).
            v.visible = false
            v.visible = true
            const req3 = lastCall("appUpdates")
            appHostBackend.storeReply(req3[2], JSON.stringify({
                account: "8:orgid:alice",
                count: 3,
                updates: [
                    { id: "app-a", version: "2.0" },
                    { id: "app-b", version: "3.0" },
                    { id: "app-c", version: "1.5" }
                ],
                seen: [{ id: "app-a", version: "2.0" }]
            }))
            compare(gear.ToolTip.text, "2 app updates available")
        }

        function test_removed_updated_and_failed_reads() {
            failOnWarning(bad)
            backend.signedIn = true
            backend.userMri = "8:orgid:alice"
            const v = createTemporaryObject(viewC, top)
            verify(v)
            const gear = manageButton(v)
            const dot = badgeDot(v)
            verify(gear && dot)

            // 2 unseen updates -> 1 removed/updated meanwhile -> drops to 1 ("App update available").
            const req1 = lastCall("appUpdates")
            appHostBackend.storeReply(req1[2], JSON.stringify({
                account: "8:orgid:alice",
                count: 2,
                updates: [{ id: "app-a", version: "2.0" }, { id: "app-b", version: "3.0" }],
                seen: []
            }))
            compare(gear.ToolTip.text, "2 app updates available")

            v.visible = false
            v.visible = true
            const req2 = lastCall("appUpdates")
            appHostBackend.storeReply(req2[2], JSON.stringify({
                account: "8:orgid:alice",
                count: 1,
                updates: [{ id: "app-b", version: "3.0" }],
                seen: []
            }))
            compare(gear.ToolTip.text, "App update available")

            // Failed read hides any badge and never writes or wipes seen marks.
            const seenBefore = countCalls("appUpdatesSeen")
            v.visible = false
            v.visible = true
            const req3 = lastCall("appUpdates")
            appHostBackend.storeReply(req3[2], JSON.stringify({ error: "Service unavailable" }))
            verify(!dot.visible, "failed read shows no badge")
            compare(gear.ToolTip.text, "Manage your apps")
            compare(countCalls("appUpdatesSeen"), seenBefore, "failed read never writes seen")

            // Malformed JSON also shows no badge.
            v.visible = false
            v.visible = true
            const req4 = lastCall("appUpdates")
            appHostBackend.storeReply(req4[2], "{not valid json")
            verify(!dot.visible)

            // Mark B@3.0 seen, then a failed read happens, then B@3.0 comes back -> still hidden!
            v.visible = false
            v.visible = true
            const req5 = lastCall("appUpdates")
            appHostBackend.storeReply(req5[2], JSON.stringify({
                account: "8:orgid:alice",
                count: 1,
                updates: [{ id: "app-b", version: "3.0" }],
                seen: []
            }))
            verify(dot.visible)
            v.openManage()
            verify(!dot.visible)
            v.manageForTest().back()
            v.visible = false
            v.visible = true
            const req6 = lastCall("appUpdates")
            appHostBackend.storeReply(req6[2], JSON.stringify({ error: "timeout" }))
            verify(!dot.visible)
            // Manage your apps opened while no update is known: the marks kept
            // on disk stay (an empty list would remove them).
            const marked = countCalls("appUpdatesSeen")
            v.openManage()
            compare(countCalls("appUpdatesSeen"), marked, "nothing known, nothing marked")
            v.manageForTest().back()
            v.visible = false
            v.visible = true
            const req7 = lastCall("appUpdates")
            appHostBackend.storeReply(req7[2], JSON.stringify({
                account: "8:orgid:alice",
                count: 1,
                updates: [{ id: "app-b", version: "3.0" }],
                seen: [{ id: "app-b", version: "3.0" }]
            }))
            verify(!dot.visible, "transient failed read never resurrects already-seen update")

            // B removed/updated meanwhile and C arrives (same total count 1) -> badge returns for C.
            v.visible = false
            v.visible = true
            const req8 = lastCall("appUpdates")
            appHostBackend.storeReply(req8[2], JSON.stringify({
                account: "8:orgid:alice",
                count: 1,
                updates: [{ id: "app-c", version: "4.0" }],
                seen: []
            }))
            verify(dot.visible)
            compare(gear.ToolTip.text, "App update available")

            // Manage your apps loaded while open (e.g. after uninstall) updates seen without re-showing badge.
            v.openManage()
            const manageCall = lastCall("manageApps")
            verify(manageCall)
            appHostBackend.storeReply(manageCall[2], JSON.stringify({
                sort: "recent",
                account: "8:orgid:alice",
                apps: [{ id: "app-c", name: "App C", developer: "Dev", icon: "", personal: true, teams: [], link: "", shared: false, source: "you", update: true, update_version: "4.0" }]
            }))
            verify(!dot.visible)
        }

        function test_account_switch_and_sign_out_never_share_marks() {
            failOnWarning(bad)
            backend.signedIn = true
            backend.userMri = "8:orgid:alice"
            const v = createTemporaryObject(viewC, top)
            verify(v)
            const gear = manageButton(v)
            const dot = badgeDot(v)
            verify(gear && dot)

            // Alice sees app-a@2.0 and opens Manage your apps.
            const aliceReq1 = lastCall("appUpdates")
            appHostBackend.storeReply(aliceReq1[2], JSON.stringify({
                account: "8:orgid:alice",
                count: 1,
                updates: [{ id: "app-a", version: "2.0" }],
                seen: []
            }))
            verify(dot.visible)
            v.openManage()
            verify(!dot.visible)
            v.manageForTest().back()

            // Switch to Bob while Alice had seen app-a@2.0: Alice's in-memory mark clears immediately.
            backend.userMri = "8:orgid:bob"
            compare(v.seenUpdates.length, 0, "switching account clears previous account's seen marks")
            const bobReq = lastCall("appUpdates")
            verify(bobReq && bobReq[2] !== aliceReq1[2], "switching account requests fresh appUpdates")
            // A late reply tagged for Alice is ignored.
            appHostBackend.storeReply(bobReq[2], JSON.stringify({
                account: "8:orgid:alice",
                count: 5,
                updates: [{ id: "app-x", version: "9.0" }],
                seen: []
            }))
            verify(!dot.visible, "reply for previous account is ignored")

            // Re-request for Bob and deliver Bob's own updates.
            v.visible = false
            v.visible = true
            const bobReq2 = lastCall("appUpdates")
            appHostBackend.storeReply(bobReq2[2], JSON.stringify({
                account: "8:orgid:bob",
                count: 1,
                updates: [{ id: "app-a", version: "2.0" }],
                seen: []
            }))
            verify(dot.visible, "Bob sees the badge even though Alice already opened Manage your apps")
            compare(gear.ToolTip.text, "App update available")

            // Switching from Bob (with a visible badge) to Carol immediately hides Bob's badge before Carol's reply.
            backend.userMri = "8:orgid:carol"
            verify(!dot.visible, "switching account hides previous account's badge immediately")
            compare(gear.ToolTip.text, "Manage your apps")
            const carolReq = lastCall("appUpdates")
            appHostBackend.storeReply(carolReq[2], JSON.stringify({
                account: "8:orgid:carol",
                count: 1,
                updates: [{ id: "app-c", version: "1.2" }],
                seen: []
            }))
            verify(dot.visible)

            // Signing out immediately clears state (so signing in again does not flash old updates) and ignores late replies.
            v.visible = false
            v.visible = true
            const lateReq = lastCall("appUpdates")
            backend.signedIn = false
            verify(!dot.visible, "signing out hides the badge immediately")
            compare(gear.ToolTip.text, "Manage your apps")
            compare(gear.Accessible.name, "Manage your apps")
            appHostBackend.storeReply(lateReq[2], JSON.stringify({
                account: "8:orgid:carol",
                count: 2,
                updates: [{ id: "app-a", version: "2.0" }, { id: "app-b", version: "3.0" }],
                seen: []
            }))
            verify(!dot.visible, "late reply after sign-out shows no badge")
            backend.signedIn = true
            verify(!dot.visible, "signing back in does not flash the previous session's badge before a fresh read")
        }
    }
}
