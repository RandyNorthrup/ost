// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// OneDrive's Filter by, for people: what is typed in its field and the hint
// have OST's colours, not the desktop's (TASK-1313). On a light desktop with
// OST in dark or High contrast they were dark on dark. Both are measured in
// the picture (InkTestCase.qml), on a light and on a dark desktop.
Item {
    id: top
    width: 1200
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend }
    SettingsBackend { id: settingsBackend; mockReturns: ({ setting: "" }) }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: { Backends.core = backend; Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend }

    InkTestCase {
        name: "OneDriveFilterField"
        stage: top
        when: windowShown

        function test_the_field_is_in_osts_colours_data() {
            const rows = []
            for (const look of ["light", "dark", "High contrast"]) for (const desktop of ["light", "dark"])
                rows.push({ tag: look + " on a " + desktop + " desktop", dark: look !== "light", highContrast: look === "High contrast", ink: desktop === "light" ? "#000000" : "#FFFFFF" })
            return rows
        }
        function test_the_field_is_in_osts_colours(row) {
            theme.dark = row.dark; theme.highContrast = row.highContrast
            const v = make("OneDriveView.qml", { width: 1200, height: 700 })
            v.open("myfiles")
            v.driveData = { view: "myfiles", items: [{ id: "f1", name: "Budget.xlsx", kind: "xlsx", is_folder: false, size: 2048, modified_text: "Dec 20", modified_by: "Ada", drive_id: "d1", web_url: "" }] }
            tryVerify(() => v.columnHeadForTest("modified_by"), 2000)
            verify(v.filterPaneForTest("Editor"))
            const field = find(v, i => i.placeholderText === "Enter a name or email address")
            verify(field, "the field shows")
            // What the desktop hands a field that says nothing of its own.
            field.palette.text = row.ink
            field.palette.placeholderText = row.ink
            waitForRendering(top, 200)
            compare(faint(field.parent, ["Enter a name or email address"]), "", "the hint")
            field.text = "Ada"
            waitForRendering(top, 200)
            const img = grabImage(top)
            verify(drawn(img, top, field) >= 4.5, "what is typed: " + drawn(img, top, field).toFixed(1))
        }
    }
}
