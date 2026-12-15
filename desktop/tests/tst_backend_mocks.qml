// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop

// The Rust backends' stand-ins for QML tests (TASK-0818): tools/ci/qml-tests.sh
// makes a com.ost.desktop module from desktop/src's bridges, with each bridge
// object's properties, signals and methods. A test sets the properties, emits
// the signals, chooses what a method gives back (mockReturns) and sees the
// calls made (mockCalls). Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 400
    height: 300

    Backend { id: backend }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    CalendarBackend { id: calendarBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CameraFeed { id: feed }
    ClipFrames { id: clipFrames }
    ClipMask { id: clipMask }
    KeyTyper { id: keyTyper }
    RichText { id: richText }
    VideoFrame { id: videoFrame }
    WindowTool { id: windowTool }

    SignalSpy { id: replies; target: backend; signalName: "eventsReply" }
    SignalSpy { id: chatChanged; target: chatBackend; signalName: "currentChatIdChanged" }

    TestCase {
        name: "BackendMocks"
        when: windowShown

        function test_every_bridge_object_has_a_stand_in() {
            for (const o of [backend, chatBackend, callBackend, settingsBackend, calendarBackend, filesBackend, appHostBackend,
                             feed, clipFrames, clipMask, keyTyper, richText, videoFrame, windowTool])
                verify(o && Array.isArray(o.mockCalls), String(o))
        }

        function test_properties_signals_and_setters() {
            compare(chatBackend.currentChatId, "")
            chatBackend.setCurrentChatId("19:abc@thread.v2")
            compare(chatBackend.currentChatId, "19:abc@thread.v2")
            compare(chatChanged.count, 1)
            backend.eventsReply("tag1", "{}")
            compare(replies.count, 1)
            compare(replies.signalArguments[0][0], "tag1")
        }

        function test_calls_are_recorded_and_returns_chosen() {
            backend.mockCalls = []
            compare(backend.ecsSetting("calling", "enableSafeTransfer"), "")
            backend.mockReturns = ({ ecsSetting: (area, key) => area + "/" + key })
            compare(backend.ecsSetting("calling", "x"), "calling/x")
            compare(backend.mockCalls, [["ecsSetting", "calling", "enableSafeTransfer"], ["ecsSetting", "calling", "x"]])
            backend.mockReturns = ({ ecsSetting: "true" })
            compare(backend.ecsSetting("a", "b"), "true")
        }
    }
}
