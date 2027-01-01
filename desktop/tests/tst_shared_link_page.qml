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
    Ost.OneDriveShare { id: other }
    SignalSpy { id: heard; target: dlg; signalName: "announced" }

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
        /// The core's answer: to `op` of the opening that shows, or to an op as it was sent.
        function done(op, value, error) { filesBackend.shareDone(op.startsWith(dlg.tag) ? op : dlg.tag + dlg.opening + ":" + op, value === undefined ? "" : JSON.stringify(value), error || "") }
        /// The last `op` asked for, as it was sent.
        function asked(op) { return filesBackend.mockCalls.filter(c => c[0] === "shareAction" && c[1].endsWith(":" + op)).pop()[1] }
        /// Closed, and opened on the file `name`, whose own people and links are read.
        function openNext(name) {
            dlg.close()
            tryVerify(() => !dlg.visible)
            dlg.openManage({ site: "s", list: "l", item: name }, name + ".pdf", "pdf")
            tryVerify(() => dlg.opened)
        }
        /// What was asked of the service, but for reading the file's sharing.
        function sent() { return filesBackend.mockCalls.filter(c => c[0] === "shareAction" && !c[1].endsWith(":info")).map(c => [c[1].split(":").pop(), JSON.parse(c[3])]) }
        function readings() { return filesBackend.mockCalls.filter(c => c[0] === "shareAction" && c[1].endsWith(":info")).length }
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
            compare(readings(), 1, "the links are read again")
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
            compare(readings(), data.error ? 0 : 1, "the links are read again")
            press(part("link-apply"))
            answer("Change")
            compare(sent()[0][1].share_id, "noload")
            done(change())
            compare(dlg.view, "manage", "its own answer closes it")
        }

        // The late refusal shows (and is heard) once Manage Access does.
        function test_a_late_refusal_is_said_on_the_way_back() {
            gear(0)
            press(part("link-expiration-clear"))
            press(part("link-apply"))
            answer("Change")
            const first = change()
            press(part("link-back"))
            gear(3)
            heard.clear()
            done(first, undefined, "Links must end sooner")
            compare(heard.count, 0)
            press(part("link-back"))
            compare([dlg.view, part("manage-error").text, heard.count], ["manage", "Links must end sooner", 1])
        }

        // What SharePoint refuses in Manage Access is said on the page that is
        // open, over what it is about, and heard; the next action ends it.
        function refused(op, name) {
            compare(sent().length, 1)
            compare(sent()[0][0], op)
            heard.clear()
            done(op, undefined, "The owner doesn't allow this")
            compare(part(name).text, "The owner doesn't allow this")
            compare([part(name).Accessible.role, part(name).Accessible.name], [Accessible.AlertMessage, "The owner doesn't allow this"])
            compare([heard.count, heard.count ? heard.signalArguments[0][0] : ""], [1, "The owner doesn't allow this"])
            verify(!shows(name === "manage-error" ? "access-error" : "manage-error"))
        }
        function test_a_refused_link_removal_is_said() {
            press(named("Remove link")[2])
            answer("Remove")
            const before = named("Remove link")[0].mapToItem(top, 0, 0).y
            refused("unlink", "manage-error")
            const said = part("manage-error")
            waitForRendering(top)
            const under = said.mapToItem(top, 0, said.height).y
            verify(named("Stop sharing")[0].mapToItem(top, 0, 0).y >= under, "nothing lies under it")
            fuzzyCompare(named("Remove link")[0].mapToItem(top, 0, 0).y - before, said.height + 12, 0.5)
            press(named("Remove link")[2])
            answer("Remove")
            verify(!shows("manage-error"), "gone with the next try")
            done("unlink")
            verify(!shows("manage-error"))
        }
        function test_a_refused_stop_sharing_is_said() {
            press(named("Stop sharing")[0])
            answer("Stop sharing")
            refused("stop", "manage-error")
            press(named("Grant Access")[0])
            compare([dlg.view, dlg.error], ["main", ""], "the share form starts without it")
            dlg.view = "manage"
            press(named("Stop sharing")[0])
            answer("Stop sharing")
            done("stop", undefined, "Not now")
            compare(part("manage-error").text, "Not now")
            dlg.close()
            tryVerify(() => !dlg.visible)
            dlg.openManage({ site: "s", list: "l", item: "j" }, "other.pdf", "pdf")
            tryVerify(() => dlg.opened)
            verify(!shows("manage-error"), "another file starts without it")
        }
        function test_sharing_that_cant_be_read_is_said_on_both_pages() {
            dlg.close()
            tryVerify(() => !dlg.visible)
            dlg.openManage({ site: "s", list: "l", item: "j" }, "other.pdf", "pdf")
            tryVerify(() => dlg.opened)
            done("info", undefined, "Not found")
            compare(part("manage-error").text, "Not found")
            press(named("Back")[0])
            compare([dlg.view, dlg.error], ["main", "Not found"])
        }
        function roleRow(name) { return walk(dlg.contentItem, c => c.visible && c.Accessible.role === Accessible.RadioButton && c.Accessible.name === name, [])[0] }
        /// Bob's Access summary, with a role of his own, and "Can edit" chosen.
        function bobCanEdit() {
            const v = info()
            v.links = []
            v.people[1].direct = true
            done("info", v)
            dlg.showForTest("access")
            waitForRendering(top)
            press(named("Direct Access")[0])
            press(roleRow("Can edit"))
            press(named("Apply")[0])
            compare(sent(), [["role", { login: "bob", role: 2 }]])
            compare([dlg.person.role, named("Apply")[0].enabled2, named("Cancel")[0].enabled2], [1, false, false], "not so yet, and on its way once")
        }
        function test_a_refused_role_is_said() {
            bobCanEdit()
            refused("role", "access-error")
            compare([dlg.view, dlg.person.role, dlg.personRole], ["access", 1, 2], "he still can view, with the choice kept")
            press(named("Apply")[0])
            verify(!shows("access-error"), "gone with the next try")
            compare(sent().length, 2)
            done("role")
            compare([dlg.person.role, dlg.person.direct, dlg.roleSent, named("Apply")[0].enabled2], [2, true, null, false])
            verify(!shows("access-error"))
        }
        // Taking a person's access away goes back to the list: it is said there.
        function test_a_refused_removal_of_a_person_is_said_in_the_list() {
            bobCanEdit()
            done("role")
            press(roleRow("No direct access"))
            filesBackend.mockCalls = []
            press(named("Apply")[0])
            answer("Remove")
            compare(dlg.view, "manage")
            refused("role", "manage-error")
        }

        // An answer for the file shown before (TASK-1339).
        function test_a_late_reading_is_not_the_next_files() {
            dlg.load()
            const late = asked("info")
            openNext("b")
            const own = asked("info")
            done(late, info())
            compare(dlg.info, null, "still nothing read of this one")
            done(own, Object.assign(info(), { people: [{ name: "Ann", login: "ann", role: 1, direct: true }], links: [] }))
            compare(dlg.info.people.map(p => p.name), ["Ann"], "its own answer")
            done(late, info())
            compare(dlg.info.people.map(p => p.name), ["Ann"], "a late one afterwards")
        }
        function test_a_late_change_is_not_the_next_files_data() {
            return [{ tag: "role", error: "" }, { tag: "role", error: "No" }, { tag: "unlink", error: "No" }, { tag: "stop", error: "No" }, { tag: "send", error: "No" }, { tag: "send", error: "" }, { tag: "link", error: "" }]
                .map(r => ({ tag: r.tag + (r.error ? " refused" : " done"), op: r.tag, error: r.error }))
        }
        function test_a_late_change_is_not_the_next_files(data) {
            dlg.change(data.op, {})
            const late = asked(data.op)
            openNext("b")
            done("info", info())
            filesBackend.mockCalls = []; backend.mockCalls = []
            heard.clear()
            done(late, data.op === "link" ? { url: "https://files.example.test/late" } : undefined, data.error)
            compare([dlg.view, dlg.error, heard.count, dlg.copied], ["manage", "", 0, ""], "nothing said, nothing opened")
            compare([readings(), backend.mockCalls.filter(c => c[0] === "copyText").length], [0, 0], "nothing read or copied")
        }
        function test_a_late_refusal_of_a_link_is_not_the_next_files() {
            gear(0)
            press(part("link-expiration-clear"))
            press(part("link-apply"))
            answer("Change")
            const late = change()
            openNext("b")
            done("info", info())
            dlg.tab = "links"
            const page = pageOf(0)
            press(part("link-expiration-clear"))
            done(late, undefined, "Links must end sooner")
            compare([dlg.view, dlg.error, page.error, page.expiration], ["link", "", "", ""], "its page stays as it was")
        }
        // Another of these dialogs asks as this one does: its answers aren't for this.
        function test_another_dialogs_answer() {
            openNext("b")
            // (Opened as often as this one: only its name tells them apart.)
            other.opening = dlg.opening
            other.load()
            const its = asked("info")
            verify(!its.startsWith(dlg.tag) && its.endsWith(":" + dlg.opening + ":info"), its)
            filesBackend.shareDone(its, JSON.stringify(info()), "")
            compare(dlg.info, null)
        }
        // On the same file, a change that went through late is read again.
        function test_a_late_change_to_the_same_file_is_read() {
            dlg.change("role", { login: "bob", role: 2 })
            const late = asked("role")
            openNext("i")
            done("info", info())
            filesBackend.mockCalls = []
            done(late)
            compare([readings(), dlg.error, dlg.view], [1, "", "manage"])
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
