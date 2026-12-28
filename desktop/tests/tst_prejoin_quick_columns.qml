// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The pre-join's quick picker (PreJoin.qml) takes VideoEffectsState's
// prejoinImages: Teams' row of 6 columns from a 500 px picker, else 4
// (Teams 26334, prejoin visual refresh off live; TASK-1048 #1), None, the
// blur tile and Decorate first, the images after them; the Filters row the
// same columns. 12-27 side by side as Test 1: Teams showed None, blur,
// Decorate and one image where OST had three. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400
    height: 300

    Backend { id: backend; signedIn: true }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.call = callBackend
        Backends.settings = settingsBackend
    }
    Ost.VideoEffectsState { id: fx }

    TestCase {
        name: "PreJoinQuickColumns"
        when: windowShown

        function init() {
            callBackend.mockReturns = ({
                videoBackgrounds: JSON.stringify([{ id: "m1", name: "Microsoft 1" }, { id: "m2", name: "Microsoft 2" }, { id: "m3", name: "Microsoft 3" }]),
                videoUploads: "[]",
                videoBackgroundPolicy: JSON.stringify(Object.assign({}, fx.policy, { policy: "AllFilters", styleMyRoom: true })),
                videoTenantBackgrounds: JSON.stringify({ loaded: true, images: [
                    { id: "tenant:slate", name: "ost-test-bg-slate.png" }, { id: "tenant:teal", name: "ost-test-bg-teal.png" }] }),
                videoFilters: "{}"
            })
            fx.load()
            fx.policy = Object.assign({}, fx.policy, { policy: "AllFilters", styleMyRoom: true })
        }
        function names(width, atLeast720) {
            return fx.prejoinImages(width, atLeast720).map(i => i.name)
        }

        function test_a_narrow_picker_has_room_for_one_image_after_decorate() {
            verify(fx.showNone && fx.showOps && fx.showStyleMyRoom, "None, blur and Decorate shown")
            compare(fx.quickLead, 3)
            compare(fx.prejoinColumns(480, true), 4)
            compare(names(480, true), ["ost-test-bg-slate.png"])
            compare(names(320, false), ["ost-test-bg-slate.png"])
        }

        function test_a_wide_picker_has_room_for_three() {
            compare(fx.prejoinColumns(500, true), 6)
            compare(names(560, true), ["ost-test-bg-slate.png", "ost-test-bg-teal.png", "Microsoft 1"])
        }

        function test_without_decorate_one_more() {
            fx.policy = Object.assign({}, fx.policy, { styleMyRoom: false })
            verify(!fx.showStyleMyRoom)
            compare(fx.quickLead, 2)
            compare(names(480, true), ["ost-test-bg-slate.png", "ost-test-bg-teal.png"])
            compare(names(560, true), ["ost-test-bg-slate.png", "ost-test-bg-teal.png", "Microsoft 1", "Microsoft 2"])
        }
    }
}
