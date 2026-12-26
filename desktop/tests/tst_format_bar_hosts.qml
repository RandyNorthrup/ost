// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The format bar by keyboard in its other hosts (TASK-0857): the share
// dialog's message, an event's description and an event email's body.
// Each box is a Tab stop; a word selected in it, Shift+Tab goes to the bar's
// Bold, Enter bolds the word (the box kept its selection while the bar had
// the focus, so Bold goes to the word's 0-5 and not to an empty caret) and
// the focus is back in the box; Tab leaves the box and puts no tab character
// in. Real key events on the real components, offscreen with the backends'
// stand-ins (tools/ci/qml-tests.sh): the stand-in RichText records the
// apply() the bar's Bold makes.
Item {
    id: top
    width: 1400
    height: 1000

    Ost.Theme { id: theme }
    Backend { id: backend }
    FilesBackend { id: filesBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: { Backends.core = backend; Backends.files = filesBackend; Backends.settings = settingsBackend }

    Component { id: shareComponent; Ost.ShareFileDialog {} }
    Component { id: eventsComponent; Ost.EventsView { width: 1400; height: 1000 } }

    TestCase {
        name: "FormatBarHosts"
        when: windowShown

        function focused() { return top.Window.activeFocusItem }
        // Every item under `it`, depth first (a popup's under the overlay).
        function find(it, ok) {
            if (!it) return null
            if (ok(it)) return it
            const kids = it.children || []
            for (let i = 0; i < kids.length; i++) { const r = find(kids[i], ok); if (r) return r }
            return null
        }
        function box(name) {
            const b = find(top.Window.contentItem, it => it.visible && it.persistentSelection !== undefined && String(it.Accessible.name) === name)
            verify(b, "the box " + name)
            return b
        }
        function richOf(b) {
            const r = b.data.find(c => typeof c.exportHtml === "function")
            verify(r, "the box's RichText")
            return r
        }
        function inBar(it, barName) {
            for (let p = it; p; p = p.parent) if (String(p.Accessible.name) === barName) return true
            return false
        }

        // The walk each host gets: `b` the box, `barName` its bar's name.
        function walk(b, barName) {
            const r = richOf(b)
            b.text = "hello world"
            b.forceActiveFocus()
            tryVerify(() => b.activeFocus, 1000, "the box has the focus")
            b.select(0, 5)
            compare(b.selectedText, "hello")
            keyClick(Qt.Key_Backtab)
            tryVerify(() => focused() && focused().objectName === "formatButton_bold", 1000, "Shift+Tab from the box: the bar's Bold")
            verify(inBar(focused(), barName), "Bold of " + barName)
            compare(b.selectedText, "hello", "the box kept its selection")
            r.mockCalls = []
            keyClick(Qt.Key_Return)
            tryVerify(() => focused() === b, 1000, "Enter on Bold: the focus back in the box")
            const bold = r.mockCalls.filter(c => c[0] === "apply")
            compare(JSON.stringify(bold), JSON.stringify([["apply", 0, 5, "bold", ""]]), "Bold went to the selected word")
            keyClick(Qt.Key_Tab)
            verify(focused() !== b, "Tab leaves the box")
            verify(b.getText(0, b.length).indexOf("\t") < 0, "no tab character went in")
        }

        function test_share_dialogs_message() {
            const d = createTemporaryObject(shareComponent, top)
            d.openFor({ site: "s", list: "l", item: "i" }, "Plan.docx", "docx", "https://contoso.sharepoint.com/Plan.docx")
            tryCompare(d, "opened", true)
            d.formatting = true
            const b = box("Add a message (optional)")
            walk(b, "Message formatting")
            d.close()
        }

        function test_event_description() {
            const v = createTemporaryObject(eventsComponent, top)
            v.page = "form"
            walk(box("Description"), "Formatting")
        }

        function test_event_email_body() {
            const v = createTemporaryObject(eventsComponent, top)
            v.current = { id: "e1" }
            v.eventsPolicy = { emailEditing: true }
            v.emailTemplateList = [{ templateId: "t1", templateType: "EventInvite" }]
            verify(v.emailEditorForTest(0, false))
            v.emailTemplateForTest({ subject: "s", senderName: "n", body: "" })
            walk(box("Email body"), "Email body formatting")
        }
    }
}
