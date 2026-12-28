// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Settings ▸ App permissions (SettingsView.qml, TASK-0678): the teams whose
// apps are asked for, each app a panel of its own that the mouse and the
// keyboard open and close, its name saying which, and what an open one shows.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1100
    height: 800
    /// The permissions changed on this device: { app id: { kind: bool } }.
    readonly property var saved: ({ own: {} })
    /// The apps' pictures the backend has fetched: { url: file }.
    readonly property var pictures: ({
        "https://res.cdn.office.net/kept.png": Qt.resolvedUrl("../assets/icons/open-20.svg").toString(),
        "https://res.cdn.office.net/broken.png": Qt.resolvedUrl("no-such-picture.png").toString()
    })

    // What SettingsView reads from Main.qml's context: the theme, the
    // backends (the registry's members are this test's stand-ins) and the
    // main window's own objects.
    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ ecsSetting: "", numericDate: "", picture: "", appPicture: url => top.pictures[url] || "" }) }
    SettingsBackend {
        id: settingsBackend
        mockReturns: ({ setting: name => name === "appDevicePermissions" ? JSON.stringify(top.saved.own) : "" })
    }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    AppHostBackend {
        id: appHostBackend
        // (Off by default but for the preapproved app's; app_permission's rule is tested in Rust.)
        mockReturns: ({ appPermission: (app, kind) => { const o = top.saved.own[app] || {}; return o[kind] === undefined ? app === "pre" : o[kind] } })
    }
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
        property bool darkCallSetting: false
        property bool appBarNames: true
        property bool appBarAutoCollapse: false
        property bool splitView: false
        property bool singlePointReordering: false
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
        function setBrightness(v) {}
        function setDenoising(v) {}
        function setGreenScreen(v) {}
        function setGreenScreenColor(v) {}
        function setMirror(v) {}
        function setSoftFocus(v) {}
    }
    QtObject { id: callWindow; property var meeting: null; function showMutedNotice() {} }
    QtObject { id: titleBar; property string presence: "Available" }

    TestCase {
        name: "SettingsAppPermissions"
        when: windowShown

        readonly property var media: ({ kind: "media", title: "Media (Camera, microphone, speakers)", subtitle: "Only when app is open and in view" })
        readonly property var links: ({ kind: "openExternal", title: "External links", subtitle: "" })

        function all(item, test, out) {
            if (test(item)) out.push(item)
            for (const k of item.children) all(k, test, out)
            return out
        }
        function page() {
            top.saved.own = {}
            settingsBackend.settingsJson = JSON.stringify({ props: {}, mt: {}, loaded: true })
            chatBackend.teamsJson = JSON.stringify([
                { id: "g1", name: "Shown", thread_id: "19:shown@thread.tacv2", favorite: true, channels: [] },
                { id: "g2", name: "Hidden", thread_id: "19:hidden@thread.tacv2", favorite: false, channels: [] }
            ])
            appHostBackend.permissionAppsJson = JSON.stringify({ loading: false, apps: [
                { id: "one", name: "Loop", icon: "", preapproved: false, permissions: [media, links] },
                { id: "pre", name: "Word", icon: "", preapproved: true, permissions: [media, links] }
            ] })
            appHostBackend.mockCalls = []
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/SettingsView.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const v = createTemporaryObject(c, top, { width: 1100, height: 800 })
            verify(v)
            v.page = "apppermissions"
            verify(waitForRendering(v))
            return v
        }
        function click(item) { mouseClick(item); verify(waitForRendering(item)) }
        /// An app's header, by what it says to a screen reader.
        function header(v, app) {
            const r = all(v, i => i.visible && i.Accessible.role === Accessible.Button && i.Accessible.name.indexOf(app + " app device permissions panel") === 0, [])
            compare(r.length, 1, app)
            return r[0]
        }
        function said(v, app) { return header(v, app).Accessible.name }
        function texts(v, test) { return all(v, i => i.visible && typeof i.text === "string" && test(i.text), []) }
        function switches(v) { return all(v, i => i.visible && i.accessibleName !== undefined && i.stateLabel !== undefined, []) }

        function test_only_the_teams_your_list_shows_are_asked_for() {
            page()
            const asked = appHostBackend.mockCalls.filter(c => c[0] === "loadPermissionApps")
            compare(asked.length, 1)
            compare(asked[0][1], JSON.stringify(["19:shown@thread.tacv2"]))
        }

        function test_each_app_is_a_panel_of_its_own() {
            const v = page()
            compare(said(v, "Loop"), "Loop app device permissions panel, collapsed")
            compare(switches(v).length, 0)
            click(header(v, "Loop"))
            compare(said(v, "Loop"), "Loop app device permissions panel, expanded")
            compare(said(v, "Word"), "Word app device permissions panel, collapsed")
            compare(switches(v).length, 2)
            // A second one doesn't close the first.
            click(header(v, "Word"))
            compare(said(v, "Loop"), "Loop app device permissions panel, expanded")
            compare(said(v, "Word"), "Word app device permissions panel, expanded")
            compare(switches(v).length, 4)
            click(header(v, "Loop"))
            compare(said(v, "Loop"), "Loop app device permissions panel, collapsed")
            compare(switches(v).length, 2)
            // Another page and back: all closed, as Teams' page starts anew.
            v.page = "privacy"
            v.page = "apppermissions"
            compare(said(v, "Word"), "Word app device permissions panel, collapsed")
        }

        function test_the_keyboard_opens_and_closes_one_data() {
            return [{ tag: "Enter", key: Qt.Key_Return }, { tag: "the number pad's Enter", key: Qt.Key_Enter }, { tag: "Space", key: Qt.Key_Space }]
        }
        function test_the_keyboard_opens_and_closes_one(d) {
            const v = page(), h = header(v, "Loop")
            verify(h.activeFocusOnTab)
            h.forceActiveFocus(Qt.TabFocusReason)
            keyClick(d.key)
            compare(said(v, "Loop"), "Loop app device permissions panel, expanded")
            verify(h.activeFocus)
            // From the header Tab goes to its switches, then to the next app.
            for (const on of ["Media (Camera, microphone, speakers), Only when app is open and in view", "External links"]) {
                keyClick(Qt.Key_Tab)
                const s = switches(v).filter(x => x.activeFocus)
                compare(s.length, 1, on)
                compare(s[0].accessibleName, on)
            }
            keyClick(Qt.Key_Tab)
            verify(header(v, "Word").activeFocus)
            h.forceActiveFocus(Qt.TabFocusReason)
            keyClick(d.key)
            compare(said(v, "Loop"), "Loop app device permissions panel, collapsed")
        }

        function test_the_switches_stand_in_the_row_without_on_or_off() {
            const v = page()
            click(header(v, "Loop"))
            for (const s of switches(v)) {
                compare(s.width, 40)
                verify(s.x + s.width <= s.parent.width, s.accessibleName)
            }
            compare(texts(v, t => t === "On" || t === "Off").length, 0)
        }

        // (Diagnostic data viewer's switch lost the same line at the same time:
        // its Off lay on the words beside it.)
        function test_the_data_viewers_switch_has_no_on_or_off() {
            const v = page()
            v.page = "privacy"; v.subPage = "ddv"
            verify(waitForRendering(v))
            const s = switches(v).filter(x => x.accessibleName === "Enable data viewing")
            compare(s.length, 1)
            compare(s[0].width, 40)
        }

        function test_a_preapproved_app_says_so_until_each_is_your_own() {
            const v = page(), note = t => t.indexOf("This app has permissions enabled by default") >= 0
            click(header(v, "Loop"))
            compare(texts(v, note).length, 0)
            click(header(v, "Word"))
            compare(texts(v, note).length, 1)
            const of = kind => switches(v).filter(s => s.accessibleName.indexOf(kind) === 0)[1]
            // The note is over the switches, with room between them.
            const n = texts(v, note)[0]
            verify(n.mapToItem(v, 0, n.height).y + 40 < of("Media").mapToItem(v, 0, 0).y)
            const flip = (kind, name) => { const o = Object.assign({}, top.saved.own); o.pre = Object.assign({}, o.pre, { [kind]: false }); top.saved.own = o; of(name).toggled(false) }
            flip("media", "Media")
            compare(texts(v, note).length, 1)
            flip("openExternal", "External")
            compare(texts(v, note).length, 0)
            compare(appHostBackend.mockCalls.filter(c => c[0] === "setAppPermission").map(c => c.slice(1)), [["pre", "media", false], ["pre", "openExternal", false]])
        }

        function test_an_app_without_a_picture_has_teams_apps_icon_data() {
            return [
                { tag: "no picture", icon: "", apps: true },
                // (Being fetched, or its download failed: the backend has no file for it.)
                { tag: "not fetched", icon: "https://res.cdn.office.net/gone.png", apps: true },
                { tag: "not a picture", icon: "https://res.cdn.office.net/broken.png", apps: true },
                { tag: "its own", icon: "https://res.cdn.office.net/kept.png", apps: false }
            ]
        }
        function test_an_app_without_a_picture_has_teams_apps_icon(d) {
            const v = page()
            appHostBackend.permissionAppsJson = JSON.stringify({ loading: false, apps: [
                { id: "one", name: "Loop", icon: d.icon, preapproved: false, permissions: [media] }
            ] })
            tryVerify(() => (all(header(v, "Loop"), i => i.visible && i.name === "apps-20", []).length === 1) === d.apps)
            if (d.apps) return
            const pics = all(header(v, "Loop"), i => i.visible && String(i.source || "").endsWith("/open-20.svg"), [])
            compare(pics.length, 1)
            tryCompare(pics[0], "status", Image.Ready)
            compare(all(header(v, "Loop"), i => i.visible && i.name === "apps-20", []).length, 0)
        }
    }
}
