// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtCore
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Where the views' Settings files are (TASK-1090): in a harness run's own
// folder, which Backends.qmlSettingsLocation names, else in Qt's place for
// them (~/.config/OST). What they read and write there:
// harness_config_tests.rs. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1200
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    CalendarBackend { id: calendarBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CallBackend { id: callBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.calendar = calendarBackend
        Backends.settings = settingsBackend
        Backends.files = filesBackend
        Backends.appHost = appHostBackend
        Backends.call = callBackend
    }

    TestCase {
        name: "QmlSettingsLocation"
        when: windowShown

        function cleanup() { Backends.mockReturns = ({}) }

        function location(file) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/" + file))
            compare(c.status, Component.Ready, c.errorString())
            const view = createTemporaryObject(c, top, { width: 1000, height: 600 })
            verify(view, file)
            const settings = Array.from(view.data).filter(o => o && o.category !== undefined && o.location !== undefined)
            compare(settings.length, 1, file)
            return String(settings[0].location)
        }

        function test_location_data() {
            const device = String(StandardPaths.writableLocation(StandardPaths.AppConfigLocation))
            // (Not there, so nothing is written.)
            const run = "file:///nonexistent/harness-config-1"
            return [
                { tag: "a harness run", of: name => run + "/" + name, folder: run },
                { tag: "a normal start", of: "", folder: device }
            ]
        }
        function test_location(row) {
            Backends.mockReturns = ({ qmlSettingsLocation: row.of })
            compare(location("CalendarView.qml"), row.folder + "/calendar.ini")
            compare(location("ChannelCalendarTab.qml"), row.folder + "/calendar.ini")
            compare(location("MeetingRecapsView.qml"), row.folder + "/podcast.ini")
        }
    }
}
