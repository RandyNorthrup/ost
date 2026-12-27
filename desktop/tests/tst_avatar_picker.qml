// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The avatar picker (AvatarPicker.qml, TASK-0782), which reads the window's
// video effects and Avatars host through its typed properties: the app's
// avatars (at most three) and backgrounds draw from their delegates, and
// picking one of each reaches the effects, the host and the setting.
Item {
    id: top
    width: 560
    height: 260

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy" }) }) }
    CallBackend { id: callBackend; mockReturns: ({ videoUploads: "[]" }) }
    SettingsBackend { id: settingsBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.appHost = appHostBackend
        made.active = true
    }
    // (Main.qml's, which the picker reads by id; made once the registry has
    // its backends, as in the app.)
    Loader {
        id: made
        active: false
        sourceComponent: Item {
            readonly property Ost.VideoEffectsState effects: Ost.VideoEffectsState { id: videoEffects }
            readonly property Ost.AvatarHost host: avatarHost
            readonly property Ost.AvatarPicker picker: avatarPicker
            Ost.AvatarHost {
                id: avatarHost
                app: ({ name: "Avatars", appId: "a1", url: "" })
                items: [{ id: "av1", type: "avatar", name: "Ada", thumbnail: "" }, { id: "av2", type: "avatar", name: "Bo", thumbnail: "" },
                        { id: "microsoft_none", type: "background", name: "None", thumbnail: "" }, { id: "bg1", type: "background", name: "Beach", thumbnail: "" }]
                listed: true
            }
            Ost.AvatarPicker { id: avatarPicker; width: 520 }
        }
    }

    TestCase {
        name: "AvatarPickerTyped"
        when: windowShown

        readonly property var bad: /ReferenceError|TypeError|is not defined|Required property|Cannot assign|Unable to assign \[undefined\]/

        function init() { failOnWarning(bad) }
        /// The tiles drawn, by the name read out.
        function tiles(item, out) {
            if (!item.visible) return out
            if (typeof item.blurPicked === "function" && item.accessibleName !== undefined) out.push(item)
            for (let i = 0; i < item.children.length; i++) tiles(item.children[i], out)
            return out
        }
        function tile(name) { return tiles(made.item.picker, []).find(t => t.accessibleName === name) || null }

        function test_avatars_and_backgrounds_are_drawn_and_picked() {
            const m = made.item
            compare(tiles(m.picker, []).map(t => t.accessibleName),
                    ["No avatar selected", "Ada", "Bo", "No background selected", "Beach background"])
            compare(tile("Ada").label, "Ada")
            verify(!tile("Ada").selected)
            // No background before an avatar is chosen.
            mouseClick(tile("Beach background"))
            compare(m.effects.avatarBackground, "")

            mouseClick(tile("Ada"))
            compare(m.effects.avatarId, "av1")
            compare(m.host.avatarId, "av1")
            verify(tile("Ada").selected)
            verify(!tile("Bo").selected)
            verify(!!tile("No avatar"), "None is no longer the one selected")

            mouseClick(tile("Beach background"))
            compare(m.effects.avatarBackground, "bg1")
            compare(m.host.backgroundId, "bg1")
            verify(tile("Beach background").selected)
            const kept = settingsBackend.mockCalls.filter(c => c[0] === "setSetting" && c[1] === "avatarLastUsed")
            compare(JSON.parse(kept[kept.length - 1][2]), { appId: "a1", filterId: "av1", imageId: "bg1" })
        }
    }
}
