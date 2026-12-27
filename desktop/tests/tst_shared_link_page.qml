// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A sharing link's gear in OneDrive's share dialog (SharedLinkPage.qml in
// OneDriveShare.qml, TASK-1298): it opens that link's own settings, not the
// dialog's default link, and Apply changes that link alone. Real presses and
// keys, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    FilesBackend { id: filesBackend }
    Component.onCompleted: { Backends.core = backend; Backends.files = filesBackend }

    Ost.OneDriveShare { id: dlg }

    TestCase {
        name: "SharedLinkPage"
        when: windowShown

        readonly property string ends: new Date(2031, 0, 20, 23, 59, 59).toISOString()
        readonly property string badEnd: new Date(2031, 0, 5, 23, 59, 59).toISOString()
        function link(id, more) {
            return Object.assign({ share_id: id, url: "https://files.example.test/" + id, kind: 4, scope: 0, edit: false, role: 1, expiration: "",
                requires_password: false, password_by: "", sign_in: false, description: "", members: [{ login: "bob" }] }, more || {})
        }
        // The dialog's own link: the organisation, can view, no date.
        function info() {
            return { tenant: "Contoso", default_scope: 1, default_edit: false, default_existing: false, direct_url: "https://files.example.test/x",
                people: [{ name: "Me", login: "me", role: 3 }, { name: "Bob", login: "bob", role: 1, direct: false }],
                links: [link("secret", { kind: 6, edit: true, role: 2, expiration: ends, requires_password: true, password_by: "OST Test 1" }),
                    link("people", { kind: 6, scope: 2 }), link("company", { kind: 2, scope: 1 }), link("noload", { kind: 6, role: 7, expiration: ends })] }
        }
        function done(op, value, error) { filesBackend.shareDone(op, value === undefined ? "" : JSON.stringify(value), error || "") }
        /// What was asked of the service, but for reading the file's sharing.
        function sent() { return filesBackend.mockCalls.filter(c => c[0] === "shareAction" && c[1] !== "info").map(c => [c[1].split(":").pop(), JSON.parse(c[3])]) }
        /// The last change sent, by the name its answer comes back with.
        function change() { return filesBackend.mockCalls.filter(c => c[0] === "shareAction" && /relink$/.test(c[1])).pop()[1] }

        function walk(item, pred, out) {
            for (const c of item.children || []) { if (pred(c)) out.push(c); walk(c, pred, out) }
            return out
        }
        /// The one item that shows with this name.
        function part(name) {
            const all = walk(dlg.contentItem.parent, c => c.visible && c.objectName === name, [])
            compare(all.length, 1, name)
            return all[0]
        }
        function shows(name) { return walk(dlg.contentItem.parent, c => c.visible && c.objectName === name, []).length === 1 }
        function named(name) { return walk(dlg.contentItem.parent, c => c.visible && c.width > 0 && c.Accessible.name === name && c.Accessible.role === Accessible.Button, []) }
        function press(item) { waitForRendering(top); mouseClick(item) }
        /// A button of the question's over the dialog.
        function answer(name) { verify(dlg.ask); const b = named(name); press(b[b.length - 1]) }
        /// The gear of the link at `row` in Manage Access' Links.
        function gear(row) {
            waitForRendering(top)
            const gears = named("More link options")
            compare(gears.length, 4)
            press(gears[row])
            compare(dlg.view, "link")
        }
        function pageOf(row) { gear(row); return part("link-page") }

        function init() {
            failOnWarning(/ReferenceError|TypeError|is not defined|Cannot (assign|read)|Binding loop/)
            dlg.openManage({ site: "s", list: "l", item: "i" }, "report.pdf", "pdf")
            tryVerify(() => dlg.opened)
            done("info", info())
            dlg.tab = "links"
            filesBackend.mockCalls = []; backend.mockCalls = []
        }
        function cleanup() { dlg.close(); tryVerify(() => !dlg.visible); theme.dark = false; theme.highContrast = false }

        function test_the_gear_opens_that_links_settings() {
            const page = pageOf(0)
            compare(part("link-sentence").text, "Anyone with the link and password can edit")
            compare(part("link-role").Accessible.name, "Select a role, Can edit")
            compare(part("link-expiration").Accessible.description, theme.fmtDate(new Date(ends), "MM/dd/yyyy"))
            compare(part("link-password-by").text, "Password set by: OST Test 1")
            compare(part("link-password").text, "")
            compare([page.role, page.expiration, page.password], [2, ends, ""])
            // The link the dialog itself makes stays what it was.
            compare([dlg.linkScope, dlg.linkEdit, dlg.expiration], [1, false, ""])
            compare(sent(), [])
        }

        function test_each_link_shows_only_what_can_change_data() {
            return [
                { tag: "anyone", row: 0, role: false, date: true, password: true, words: "Anyone with the link and password can edit" },
                { tag: "people", row: 1, role: true, date: false, password: false, words: "Only the people you specified can view" },
                { tag: "organisation", row: 2, role: false, date: false, password: false, words: "People in Contoso with the link can view" },
                { tag: "no download", row: 3, role: false, date: true, password: false, words: "Anyone with the link can view" }
            ]
        }
        function test_each_link_shows_only_what_can_change(data) {
            compare(pageOf(data.row).roleOpen, data.role)
            compare(shows("link-role-fixed"), !data.role)
            compare(shows("link-expiration"), data.date)
            compare(shows("link-password"), data.password)
            compare(part("link-sentence").text, data.words)
            part("link-role").Accessible.pressAction()
            tryCompare(popupOf("link-role-menu"), "opened", data.role)
        }
        /// A popup of the page's, open or not.
        function popupOf(name) {
            for (const item of walk(dlg.contentItem, () => true, [])) for (const d of item.data || []) if (d && d.objectName === name) return d
            fail("no popup " + name)
        }

        function test_apply_changes_that_link() {
            gear(0)
            verify(!part("link-apply").on && !part("link-cancel").on, "nothing to apply yet")
            press(part("link-apply"))
            compare(dlg.ask, null)
            press(part("link-expiration-clear"))
            press(part("link-apply"))
            compare(dlg.ask.title, "Change the link setting?")
            compare(sent(), [], "it asks first")
            answer("Change")
            compare(sent(), [["relink", { share_id: "secret", kind: 6, scope: 0, role: 2, expiration: "", requires_password: true, sign_in: false, description: "", password: "" }]])
            verify(!part("link-apply").on && !part("link-cancel").on, "off while it is on its way")
            press(part("link-apply"))
            compare(dlg.ask, null, "no second question")
            compare(sent().length, 1, "once, while it is on its way")
            const op = change()
            filesBackend.mockCalls = []
            done(op)
            compare(dlg.view, "manage")
            compare(filesBackend.mockCalls.filter(c => c[1] === "info").length, 1, "the links are read again")
        }

        function test_a_link_that_cant_be_downloaded_stays_so() {
            gear(3)
            compare(part("link-role").Accessible.name, "Select a role, Can view but can't download")
            press(part("link-expiration-clear"))
            press(part("link-apply"))
            answer("Change")
            compare([sent()[0][1].share_id, sent()[0][1].role], ["noload", 7])
        }

        function test_the_people_of_a_link_get_another_role() {
            gear(1)
            press(part("link-role"))
            const menu = popupOf("link-role-menu")
            tryCompare(menu, "opened", true)
            compare(menu.items.map(i => [i.label, i.endCheck]), [["Can edit", false], ["Can view", true]])
            menu.picked(0)
            menu.close()
            compare(part("link-role").Accessible.name, "Select a role, Can edit")
            press(part("link-apply"))
            answer("Change")
            compare([sent()[0][1].share_id, sent()[0][1].scope, sent()[0][1].role], ["people", 2, 2])
        }

        function test_a_new_password_only_when_one_is_typed() {
            gear(0)
            press(part("link-password"))
            for (const c of "abcd") keyClick(c)
            compare(part("link-password").displayText.indexOf("a"), -1, "not to be read")
            press(part("link-apply"))
            answer("Change")
            compare(sent()[0][1].password, "abcd")
            compare(sent()[0][1].expiration, ends)
        }

        function test_what_the_service_refuses_is_said() {
            gear(0)
            press(part("link-expiration-clear"))
            press(part("link-apply"))
            answer("Change")
            done(change(), undefined, "Links must end within 30 days.")
            compare(dlg.view, "link")
            compare(part("link-error").text, "Links must end within 30 days.")
            press(part("link-apply"))
            answer("Change")
            compare(sent().length, 2, "it can be tried again")
            verify(!shows("link-error"))
        }

        // Back and another link's gear while a change is on its way: its answer isn't that page's.
        function test_a_late_answer_leaves_another_links_page_data() { return [{ tag: "done", error: "" }, { tag: "refused", error: "Links must end within 30 days." }] }
        function test_a_late_answer_leaves_another_links_page(data) {
            gear(0)
            press(part("link-expiration-clear"))
            press(part("link-apply"))
            answer("Change")
            const first = change()
            press(part("link-back"))
            compare([dlg.view, dlg.ask], ["manage", null])
            const page = pageOf(3)
            press(part("link-expiration-clear"))
            filesBackend.mockCalls = []
            done(first, undefined, data.error)
            compare([dlg.view, page.link.share_id, page.expiration, page.busy], ["link", "noload", "", false], "still open, with what was chosen")
            verify(!shows("link-error"), "nothing was said against this one")
            compare(filesBackend.mockCalls.filter(c => c[1] === "info").length, data.error ? 0 : 1, "the links are read again")
            press(part("link-apply"))
            answer("Change")
            compare(sent()[0][1].share_id, "noload")
            done(change())
            compare(dlg.view, "manage", "its own answer closes it")
        }

        function test_the_same_link_again_while_its_change_is_on_its_way() {
            gear(0)
            press(part("link-expiration-clear"))
            press(part("link-apply"))
            answer("Change")
            press(part("link-back"))
            const page = pageOf(0)
            compare([page.busy, page.expiration], [true, ""], "as it was left, not the link from before the change")
            verify(!part("link-apply").on)
            done(change())
            compare(dlg.view, "manage")
        }

        function test_back_asks_before_a_change_is_lost() {
            gear(0)
            press(part("link-back"))
            compare([dlg.view, dlg.ask], ["manage", null], "nothing changed: no question")
            gear(0)
            press(part("link-expiration-clear"))
            press(part("link-back"))
            compare(dlg.ask.title, "Do you want to save the changes you made before leaving?")
            answer("Cancel")
            compare([dlg.view, dlg.ask], ["link", null])
            press(part("link-back"))
            answer("Discard")
            compare(dlg.view, "manage")
            compare(sent(), [])
            compare(pageOf(0).expiration, ends, "the link's own again")
            press(part("link-expiration-clear"))
            press(part("link-back"))
            answer("Save")
            compare(sent().map(s => s[0]), ["relink"])
        }

        function test_cancel_and_remove() {
            gear(0)
            press(part("link-expiration-clear"))
            press(part("link-cancel"))
            compare(dlg.view, "manage")
            gear(2)
            press(part("link-copy"))
            compare(backend.mockCalls.filter(c => c[0] === "copyText").map(c => c[1]), ["https://files.example.test/company"])
            press(part("link-remove"))
            compare(dlg.ask.title, "Delete link?")
            answer("Remove")
            compare(sent(), [["unlink", { kind: 2, share_id: "company" }]])
            compare(dlg.view, "manage")
        }

        function test_from_a_persons_access_and_back() {
            dlg.showForTest("access")
            waitForRendering(top)
            const ways = walk(dlg.contentItem, c => c.visible && String(c.Accessible.name).indexOf("Specific people with this link") === 0, [])
            compare(ways.length, 1)
            press(ways[0])
            press(named("More link options")[0])
            compare([dlg.view, dlg.link.share_id], ["link", "people"])
            press(part("link-back"))
            compare(dlg.view, "access")
        }

        // Manage Access over Copy link's sheet: a link's settings are part of
        // it, so Back still goes to the sheet.
        function test_the_sheet_stays_the_way_back() {
            dlg.close()
            tryVerify(() => !dlg.visible)
            dlg.openSheetManage({ site: "s", list: "l", item: "i" }, "report.pdf", "pdf", false)
            tryVerify(() => dlg.opened)
            done("info", info())
            dlg.tab = "links"
            gear(1)
            press(part("link-back"))
            compare([dlg.view, dlg.sheetMode], ["manage", true])
        }

        // Every part by Tab, and back round.
        function test_by_keyboard() {
            gear(0)
            part("link-back").forceActiveFocus(Qt.TabFocusReason)
            const stops = []
            for (let i = 0; i < 9; i++) { stops.push(top.Window.activeFocusItem.objectName); keyClick(Qt.Key_Tab) }
            compare(stops, ["link-back", "link-close", "link-copy", "link-remove", "link-role", "link-expiration", "link-expiration-clear", "link-password", "link-back"])
            part("link-expiration-clear").forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Space)
            compare(dlg.link.expiration, ends)
            compare(part("link-page").expiration, "")
            part("link-password").forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Tab)
            compare(top.Window.activeFocusItem.objectName, "link-apply")
            keyClick(Qt.Key_Return)
            compare(dlg.ask.title, "Change the link setting?")
        }

        function test_what_cant_change_looks_so_data() { return [{ tag: "light" }, { tag: "dark" }, { tag: "contrast" }] }
        function test_what_cant_change_looks_so(data) {
            theme.dark = data.tag !== "light"; theme.highContrast = data.tag === "contrast"
            gear(2)
            verify(Qt.colorEqual(part("link-role").line, theme.disabled))
            press(part("link-back"))
            gear(1)
            verify(!Qt.colorEqual(part("link-role").line, theme.disabled))
        }
    }
}
