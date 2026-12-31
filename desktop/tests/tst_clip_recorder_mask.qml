// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The clip recorder's person mask with Blur or a backdrop chosen: made only
// while the camera is open, so each camera and each opening starts its own,
// and until the first one is in, the camera's picture is told that nobody
// is masked (clip_camera.frag: all of it is the room). The Rust side, that a
// mask of an earlier time on is never taken, is clip_mask.rs's own tests.
Item {
    id: root
    width: 900; height: 700
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend; Backends.settings = settingsBackend }

    QtObject {
        id: backend
        signal clipRendered(string json)
        property int emoticonsVersion: 0
        function recorderFile(name) { return "/rec/" + name }
        function removeRecorderFile(path) {}
        function picture(url) { return "" }
    }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend; mockReturns: ({ videoDevices: "{}", audioDevices: "{}" }) }
    SettingsBackend { id: settingsBackend }
    Loader { id: loader; active: true; sourceComponent: Ost.VideoClipRecorder {} }
    Ost.Theme { id: theme }

    TestCase {
        name: "ClipRecorderMask"
        when: windowShown
        readonly property var rec: loader.item
        property var fx
        property var feed
        property var mask

        /// The first object under `o` that `is` says yes to.
        function find(o, is) {
            if (!o) return null
            if (is(o)) return o
            for (const list of [o.resources, o.children]) {
                for (let i = 0; list && i < list.length; i++) {
                    const hit = find(list[i], is)
                    if (hit) return hit
                }
            }
            return null
        }
        /// The effect the camera's picture is drawn with (null: as it is).
        function drawn() { return find(rec.contentItem, o => o.blurLod !== undefined && o.mask !== undefined) }
        function refreshes() { return mask.mockCalls.filter(c => c[0] === "refresh").length }

        function initTestCase() {
            fx = find(rec.contentItem, o => o.resetAll !== undefined && o.backdrop !== undefined)
            feed = find(rec.contentItem, o => o.showIn !== undefined && o.saveFrame !== undefined)
            mask = find(rec.contentItem, o => o.hasMask !== undefined && o.attach !== undefined)
            verify(fx && feed && mask)
            feed.mockReturns = { open: true }
        }
        function init() {
            rec.openFor("19:chat@thread.v2")
            tryCompare(rec, "opened", true)
            verify(!mask.active)
        }
        function cleanup() {
            feed.running = false
            mask.hasMask = false
            rec.close()
            tryCompare(rec, "opened", false)
        }

        function test_only_an_open_camera_has_a_mask_data() {
            return [
                { tag: "blur", backdrop: { kind: "blur", url: "", name: "Blur" } },
                { tag: "image", backdrop: { kind: "image", url: "file:///a.jpg", name: "" } },
            ]
        }
        function test_only_an_open_camera_has_a_mask(d) {
            fx.backdrop = d.backdrop
            verify(!mask.active, "the camera isn't open yet")
            feed.running = true
            verify(mask.active)
            // Another camera, or this one off and on: closed in between, the
            // mask is told, and starts over.
            const before = refreshes()
            feed.running = false
            verify(!mask.active)
            compare(refreshes(), before + 1)
            feed.running = true
            verify(mask.active)
            // The backdrop off, and the recorder closed with it on.
            fx.backdrop = { kind: "none", url: "", name: "" }
            verify(!mask.active)
            fx.backdrop = d.backdrop
            verify(mask.active)
            rec.close()
            verify(!mask.active)
        }

        function test_until_a_mask_is_in_all_of_the_picture_is_the_room() {
            feed.running = true
            compare(drawn(), null)
            fx.backdrop = { kind: "blur", url: "", name: "Blur" }
            verify(drawn())
            compare(drawn().mode, 2)
            compare(drawn().masked, 0)
            mask.hasMask = true
            compare(drawn().masked, 1)
            mask.hasMask = false
            compare(drawn().masked, 0)
        }
    }
}
