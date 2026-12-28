// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --call-toast-test
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --call-toast-test=<forward|delegator|transfer|onbehalf|queue|private|group|plain>[,compact]:
    // an incoming call's toast with Teams' context (TASK-0606), shown until
    // OST quits; CALLTOAST gives its size.
    Timer {
        readonly property string arg: (Qt.application.arguments.find(a => a.indexOf("--call-toast-test=") === 0) || "").slice(18)
        running: arg !== ""
        interval: 3000
        onTriggered: {
            var [kind, size] = arg.split(",")
            if (size === "compact") settingsBackend.setSetting("notificationSize", "COMPACT")
            var t2 = "8:orgid:9edcc62f-2f4b-4f55-bbf9-02c7cbaadbb5"
            var ctx = ({
                forward: { headerTitle: qsTr("Forwarded by"), headerName: "OST Test 3", headerMri: "8:orgid:01c4860d-5776-4b16-8736-6a739fcc8b34", subtitle: qsTr("is calling you"), title: "OST Test 2" },
                delegator: { headerTitle: qsTr("Call for", "calling:k5lz85z6g"), headerName: "OST Test 3", headerMri: "8:orgid:01c4860d-5776-4b16-8736-6a739fcc8b34", subtitle: qsTr("is calling you"), title: "OST Test 2" },
                transfer: { headerTitle: qsTr("Transferred by"), headerName: "OST Test 3", headerMri: "8:orgid:01c4860d-5776-4b16-8736-6a739fcc8b34", subtitle: qsTr("is calling you"), title: "OST Test 2" },
                onbehalf: { headerTitle: qsTr("On behalf of"), headerName: "OST Test 3", headerMri: "8:orgid:01c4860d-5776-4b16-8736-6a739fcc8b34", subtitle: qsTr("is calling you"), title: "OST Test 2" },
                queue: { headerTitle: qsTr("Call for", "calling:k1jc8sxpz"), headerName: "OST support queue", headerMri: "28:orgid:00000000-0000-0000-0000-000000000000", subtitle: qsTr("is calling you"), title: "+1 425-555-0100", videoAllowed: false },
                private: { subtitle: qsTr("Incoming call to your private line"), title: "OST Test 2" },
                group: { subtitle: qsTr("is calling you from a group"), title: "OST Test 2" },
                plain: { subtitle: qsTr("is calling you"), title: "OST Test 2" }
            })[kind] || {}
            banners.add(window.callToast({ id: "call", kind: "call", title: "OST Test 2", senderMri: t2, silent: true }, ctx))
            Qt.callLater(() => {
                var card = banners.callCardItem()
                console.warn("CALLTOAST", kind, size || "comfy", card ? Math.round(card.width) + "x" + Math.round(card.height) : "none")
            })
        }
    }
    ]
}
