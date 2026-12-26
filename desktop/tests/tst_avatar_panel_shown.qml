// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Avatars panel (AvatarPanel.qml) frames the app's page for the avatar
// and background chosen when the page is made: shown later (as the video
// effects pane does) or shown from the start, with the app's address
// already known. Made shown, it used to open the page with no address
// (TASK-1063).
Item {
    id: top
    width: 400
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; signedIn: true }
    CallBackend { id: callBackend }
    ChatBackend { id: chatBackend }
    AppHostBackend { id: appHostBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.call = callBackend
        Backends.chat = chatBackend
        Backends.appHost = appHostBackend
        Backends.settings = settingsBackend
    }
    // (Main.qml's, which the panel reads by id.)
    Ost.VideoEffectsState { id: videoEffects }
    QtObject {
        id: avatarHost
        property var app: ({ name: "Avatars", appId: "a1", url: "https://example.invalid/avatars" })
        property string thread: ""
        function select(avatar, background) {}
    }

    TestCase {
        name: "AvatarPanelShown"
        when: windowShown

        readonly property string framed: "https://example.invalid/avatars?uiOnly=true&avatarId=&backgroundId=bg1"

        function panel(shown) {
            videoEffects.avatarBackground = "bg1"
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/AvatarPanel.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const p = createTemporaryObject(c, top, { width: 400, height: 700, visible: shown })
            verify(p)
            return p
        }

        function test_made_shown_it_frames_the_choice() {
            const p = panel(true)
            tryVerify(() => !!p.pageForTest(), 3000, "the app's page is made")
            compare(p.pageForTest().homeTemplate, framed)
        }

        function test_shown_later_it_frames_the_choice() {
            const p = panel(false)
            verify(!p.pageForTest())
            p.visible = true
            tryVerify(() => !!p.pageForTest(), 3000, "the app's page is made")
            compare(p.pageForTest().homeTemplate, framed)
        }
    }
}
