// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Video effects pane's tiles (VideoEffectsPane.qml, TASK-0782), which
// read the window's video effects through the pane's typed property: your
// organization's backgrounds, the ones Style my room made, your uploads
// (Show all only), Teams' catalog and the filters each draw from their own
// delegate and set what was picked. In a call the cameras are listed under
// Settings.
Item {
    id: top
    width: 720
    height: 900

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy" }) }) }
    CallBackend {
        id: callBackend
        mockReturns: ({
            setCameraPreview: () => true,
            videoDevices: JSON.stringify({ devices: [{ path: "/dev/video0", name: "Front" }, { path: "/dev/video1", name: "Desk" }], current: "/dev/video0" }),
            videoBackgrounds: JSON.stringify([{ id: "ms1", name: "Beach", thumb: "", animated: false }, { id: "ms2", name: "Office", thumb: "", animated: false }]),
            videoUploads: JSON.stringify([{ id: "up1", thumb: "" }, { id: "0123456789", thumb: "", mood: "fancy" }]),
            videoBackgroundPolicy: JSON.stringify({ policy: "AllFilters", tenantOn: true, mandatoryTenant: true, requiredOn: true, bannerOn: true, mandatoryBlur: false,
                policySet: true, videoBackground: true, userUpload: true, greenScreenPref: true, extensibility: true, tenantCount: 1, styleMyRoom: false }),
            videoTenantBackgrounds: JSON.stringify({ images: [{ id: "tenant:o1", name: "Lobby", isRequired: false, thumb: "" }], loaded: true }),
            videoFilters: JSON.stringify({ url: "https://example.invalid/f", filters: [{ id: "f1", name: "Sweet", category: "Frames", thumb: "" }, { id: "f2", name: "Waves", category: "Styles", thumb: "" }] })
        })
    }
    SettingsBackend { id: settingsBackend }
    AppHostBackend { id: appHostBackend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: {
        Backends.core = backend; Backends.call = callBackend; Backends.settings = settingsBackend
        Backends.appHost = appHostBackend; Backends.chat = chatBackend
        made.active = true
    }
    // (Main.qml's, which the pane reads by id; made once the registry has
    // its backends, as in the app.)
    Loader {
        id: made
        active: false
        sourceComponent: Item {
            readonly property Ost.VideoEffectsState effects: Ost.VideoEffectsState { id: videoEffects }
            readonly property Ost.VideoEffectsPane pane: effectsPane
            Ost.AvatarHost { id: avatarHost; app: ({ url: "" }) }
            Ost.VideoEffectsPane { id: effectsPane; visible: false; width: 360; height: 880; inCall: true; cameraOn: false }
        }
    }

    TestCase {
        name: "VideoEffectsPaneTiles"
        when: windowShown

        readonly property var bad: /ReferenceError|TypeError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]/

        function init() {
            failOnWarning(bad)
            const m = made.item
            m.pane.tab = "effects"
            m.pane.showAll = false
            m.pane.visible = true
            waitForRendering(m.pane)
        }
        function cleanup() { made.item.pane.visible = false }
        function tiles(item, out) {
            if (!item.visible) return out
            if (typeof item.blurPicked === "function" && item.accessibleName !== undefined) out.push(item)
            for (let i = 0; i < item.children.length; i++) tiles(item.children[i], out)
            return out
        }
        function tile(item, label) { return tiles(item, []).find(t => t.label === label) || null }

        function test_each_kind_of_background_is_drawn_and_set_data() {
            return [
                { tag: "the organization's", label: "Lobby", read: "Lobby background effect", id: "tenant:o1", all: false },
                { tag: "made by Style my room", label: "Fancy-01234567", read: "Fancy-01234567 background effect", id: "0123456789", all: false },
                { tag: "your upload", label: "up1", read: "up1 background effect", id: "up1", all: true },
                { tag: "Teams' catalog", label: "Office", read: "Office background effect", id: "ms2", all: false }
            ]
        }
        function test_each_kind_of_background_is_drawn_and_set(d) {
            const m = made.item
            m.effects.setBackground("none")
            if (d.all) verify(!tile(m.pane, d.label), "only in Show all")
            m.pane.showAll = d.all
            const t = tile(m.pane, d.label)
            verify(t, d.label)
            compare(t.accessibleName, d.read)
            verify(!t.selected)
            t.picked()
            compare(m.effects.background, d.id)
            verify(t.selected, "shown as the one that applies")
        }

        function test_the_filters_of_the_category_shown() {
            const m = made.item
            verify(!tile(m.pane, "Waves"), "another category's")
            const t = tile(m.pane, "Sweet")
            verify(t, "the filter's tile")
            verify(!t.selected)
            t.picked()
            compare(m.effects.filter, "f1")
            verify(t.selected)
        }

        function test_the_cameras_under_settings() {
            const m = made.item
            m.pane.tab = "settings"
            const rows = []
            const walk = i => {
                if (!i.visible) return
                if (i.chosen !== undefined && i.modelData !== undefined && i.modelData.path) rows.push(i)
                for (const c of i.children) walk(c)
            }
            walk(m.pane)
            compare(rows.map(r => [r.modelData.name, r.chosen]), [["Front", true], ["Desk", false]])
        }
    }
}
