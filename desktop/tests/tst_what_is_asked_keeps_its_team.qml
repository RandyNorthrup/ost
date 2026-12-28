// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// What Manage team and Manage channel ask (Delete the Team A team, Edit,
// Change team picture ...) is answered for the team and channel it was
// opened for. The page can show another team while it is open (a channel's
// own window: See all members): what is open closes then, and an answer that
// still came would go to the team it names. OneDrive's file pickers keep
// their folder the same way. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:me"; userName: "Me" }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    function made_up(x, name) {
        const ch = (n, name, more) => Object.assign({ id: "19:ost-" + x + n + "@thread.tacv2", name: name, shown: true, owner: true, layout: "PostReply" }, more)
        return { id: "team-" + x, thread_id: "19:ost-" + x + "1@thread.tacv2", name: name, owner: true, description: "", channels: [
            ch(1, "General", { general: true }), ch(2, "Plans " + x), ch(3, "Shared " + x, { channel_type: 2 })] }
    }
    readonly property var a: made_up("a", "Team A")
    readonly property var b: made_up("b", "Team B")
    // (One that exists: Qt's dialog takes no other.)
    readonly property string file: Qt.resolvedUrl("tst_what_is_asked_keeps_its_team.qml").toString()
    readonly property string path: decodeURIComponent(file.replace("file://", ""))

    TestCase {
        name: "WhatIsAskedKeepsItsTeam"
        when: windowShown

        function init() {
            backend.userMri = "8:orgid:me"
            chatBackend.teamsJson = JSON.stringify([top.a, top.b])
            chatBackend.channelActionResult = "{}"
            for (const x of [backend, chatBackend, filesBackend]) x.mockCalls = []
        }
        function made(name, props) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/" + name + ".qml"))
            compare(c.status, Component.Ready, c.errorString())
            const o = createTemporaryObject(c, top, props)
            verify(o)
            return o
        }
        function page(name, props) { return made(name, Object.assign({ width: 1000, height: 760 }, props)) }
        /// The answer Teams' backend gives to an action.
        function result(op, team, data) { chatBackend.channelActionResult = JSON.stringify({ op: op, channel: team.thread_id, ok: true, data: data }) }
        /// The channel actions asked for, but for those that only read.
        function asked() {
            return chatBackend.mockCalls.filter(c => c[0] === "channelAction" && !/load|^team-roster$|^team-apps$|^join-requests$|^tag-members$|^channel-members$|^shared-with$|^email$|-search$/.test(c[1]))
                .map(c => c.slice(1))
        }
        function type(o) { return String(o).split("(")[0].replace(/_QMLTYPE_.*/, "").replace("QQuick", "") }
        /// Every popup under `o`, with where it is: [popup, path], those made
        /// on first use made first. Not those inside another.
        function popups(o, path, seen, out) {
            if (!o || typeof o !== "object" || seen.has(o)) return out
            seen.add(o)
            const here = path + "/" + type(o)
            if (o.closePolicy !== undefined && typeof o.open === "function") { out.push([o, here + (o.title ? " \"" + o.title + "\"" : "") + (o.items && o.items.length ? " [" + o.items.map(i => i && (i.key || i.label)).join(" ") + "]" : "")]); return out }
            if (typeof o.get === "function" && o.component !== undefined) popups(o.get(), here, seen, out)
            for (const l of [o.resources, o.children, o.data]) for (let i = 0; l && i < l.length; i++) popups(l[i], here, seen, out)
            popups(o.contentItem, here, seen, out)
            popups(o.item, here, seen, out)
            return out
        }
        /// Opens each popup of `o` in `from`, then has the page show another
        /// one (`to`): how many opened; none may stay.
        function closing(o, from, to) {
            const stayed = []
            let tried = 0
            from()
            for (const [p, path] of popups(o, "", new Set(), [])) {
                from()
                // (A tooltip follows the pointer.)
                if (path.endsWith("ToolTip")) continue
                try { p.open() } catch (e) { continue }
                wait(0)
                if (!p.visible) continue
                tried++
                to()
                let still = false
                try { still = p.opened } catch (e) { /* gone with the row that held it */ }
                if (still) { stayed.push(path); p.close() }
            }
            compare(stayed.join("\n"), "")
            return tried
        }

        // ---- The page: what is open over it closes with its team ----
        function test_a_teams_popups_close() {
            const p = page("ManageTeam", { teamId: "team-a" })
            p.settingsForTest().openAllForTest()
            const tried = closing(p, () => p.teamId = "team-a", () => p.teamId = "team-b")
            verify(tried >= 25, "only " + tried + " popups could be opened: the test would prove little")
        }
        // A member's role menu goes with its row: Team A's people aren't
        // shown as Team B's.
        function test_a_members_role_menu_goes() {
            const p = page("ManageTeam", { teamId: "team-a" }), view = p.membersForTest()
            p.tab = "members"
            result("team-roster", top.a, { members: [{ mri: "8:orgid:ann", name: "Ann", role: "User" }] })
            // (The list makes its rows once it is laid out.)
            let role = []
            tryVerify(() => { role = popups(view, "", new Set(), []); return role.length === 1 })
            role[0][0].open()
            verify(role[0][0].opened)
            let gone = false
            role[0][0].Component.destruction.connect(() => gone = true)
            p.teamId = "team-b"; p.tab = "members"
            compare(view.members, [])
            tryVerify(() => gone)
            result("team-roster", top.a, { members: [{ mri: "8:orgid:ann", name: "Ann", role: "User" }] })
            compare(view.members, [], "a late answer of A's")
            compare(asked(), [])
        }
        function test_a_channels_popups_close_data() { return [{ tag: "a standard one", n: 1, few: 20 }, { tag: "a shared one", n: 2, few: 20 }] }
        function test_a_channels_popups_close(d) {
            const show = t => { p.teamId = t.id; p.teamName = t.name; p.channelId = t.channels[d.n].id }
            const p = page("ManageChannel", { teamId: "team-a", teamName: "Team A", channelId: top.a.channels[d.n].id })
            const tried = closing(p, () => show(top.a), () => show(top.b))
            verify(tried >= d.few, "only " + tried + " popups could be opened: the test would prove little")
        }
        // The team list read again (a name changed, a channel made) isn't
        // another team: what is asked stays.
        function test_the_same_team_read_again() {
            const p = page("ManageTeam", { teamId: "team-a" })
            const ask = popups(p, "", new Set(), []).map(x => x[0]).find(x => x.kind !== undefined && x.confirmed)
            verify(ask)
            ask.start("delete", "Team A")
            verify(ask.opened)
            chatBackend.teamsJson = JSON.stringify([Object.assign({}, top.a, { description: "New" }), top.b])
            verify(ask.opened)
            ask.confirmed(true)
            compare(asked(), [["team-delete", "team-a", top.a.thread_id, ""]])
        }

        // ---- Each question on its own: answered for the team it names ----
        function test_a_teams_question_data() {
            return [{ tag: "delete", want: ["team-delete", ""] }, { tag: "leave", want: ["team-leave", ""] },
                    { tag: "archive", want: ["team-archive", "{\"readOnly\":true}"] }, { tag: "hide-all", want: ["hide-all", ""] }]
        }
        function test_a_teams_question(d) {
            const menu = made("TeamMenu", { team: top.a })
            let ask = menu.teamActionForTest()
            // (By its row in the menu, as a person opens it.)
            menu.menu.picked(menu.menu.items.findIndex(i => i.key === d.tag))
            if (d.tag === "hide-all") ask = popups(menu, "", new Set(), []).map(x => x[0]).find(x => /^Hide all channels/.test(x.title || ""))
            verify(ask.opened)
            menu.team = top.b
            verify((ask.spec ? ask.spec.title : ask.title).indexOf("Team A") >= 0, "it still names Team A")
            d.tag === "hide-all" ? ask.confirm() : ask.confirmed(true)
            compare(asked(), [[d.want[0], "team-a", top.a.thread_id, d.want[1]]])
        }
        // Then one for the team shown now.
        function test_the_next_question_is_the_next_teams() {
            const menu = made("TeamMenu", { team: top.a }), ask = menu.teamActionForTest()
            ask.start("leave", "Team A"); menu.team = top.b; ask.close()
            tryVerify(() => !ask.visible)
            ask.start("leave", "Team B")
            ask.confirmed(false)
            compare(asked(), [["team-leave", "team-b", top.b.thread_id, ""]])
        }

        function test_team_details() {
            const dlg = made("EditTeamDialog", { teamId: "team-a", teamThread: top.a.thread_id })
            dlg.start(top.a)
            dlg.setDescriptionForTest("For A")
            dlg.teamId = "team-b"; dlg.teamThread = top.b.thread_id
            dlg.done()
            compare(asked(), [["team-edit", "team-a", top.a.thread_id, "{\"description\":\"For A\"}"]])
            result("team-edit", top.b, {})
            verify(dlg.saving, "B's answer isn't its own")
            result("team-edit", top.a, {})
            verify(!dlg.saving)
            tryVerify(() => !dlg.visible)
        }
        function test_a_teams_picture() {
            const dlg = made("TeamPictureDialog", { teamId: "team-a", teamThread: top.a.thread_id, teamName: "Team A" })
            dlg.start()
            dlg.pending = "remove"
            dlg.teamId = "team-b"; dlg.teamThread = top.b.thread_id; dlg.teamName = "Team B"
            const shown = findChild2(dlg.contentItem, o => o.initialsText !== undefined && o.photoId !== undefined)
            compare(shown.name, "Team A", "the picture shown")
            dlg.save()
            compare(asked(), [["team-picture", "team-a", top.a.thread_id, "{\"path\":\"\"}"]])
            result("team-picture", top.b, {})
            verify(dlg.saving, "B's answer isn't its own")
            result("team-picture", top.a, {})
            verify(!dlg.saving)
        }
        function findChild2(o, is) {
            if (is(o)) return o
            for (let i = 0; o.children && i < o.children.length; i++) { const c = findChild2(o.children[i], is); if (c) return c }
            return null
        }
        function test_a_tag_data() { return ["create", "edit", "add", "delete"].map(t => ({ tag: t })) }
        function test_a_tag(d) {
            const dlg = made("TagDialog", { teamId: "team-a", teamThread: top.a.thread_id })
            const tag = { id: "tag-1", name: "Leads", description: "", version: "1", member_ids: [] }
            const ann = { mri: "8:orgid:ann", name: "Ann" }
            const args = { create: ["tag-create", { name: "New", description: "", members: [ann.mri] }], edit: ["tag-update", { id: "tag-1", version: "1", name: "New", description: "" }],
                           add: ["tag-add-members", { id: "tag-1", name: "Leads", members: [ann.mri] }], "delete": ["tag-delete", "tag-1"] }[d.tag]
            if (d.tag === "create") dlg.startCreate([]); else if (d.tag === "edit") dlg.startEdit(tag); else if (d.tag === "add") dlg.startAdd(tag, []); else dlg.startDelete(tag)
            if (d.tag === "create" || d.tag === "edit") dlg.fillForTest("New", "")
            dlg.picked = [ann]
            dlg.teamId = "team-b"; dlg.teamThread = top.b.thread_id
            dlg.submit()
            const got = asked()
            compare(got.length, 1)
            compare(got[0].slice(0, 3), [args[0], "team-a", top.a.thread_id])
            compare(typeof args[1] === "string" ? got[0][3] : JSON.parse(got[0][3]), args[1])
        }
        function test_an_app_removed_data() { return [{ tag: "a team's" }, { tag: "a chat's", chat: true }] }
        function test_an_app_removed(d) {
            const view = page("TeamAppsView", d.chat ? { chatId: "19:ost-one@thread.v2", owner: true } : { teamId: "team-a", teamThread: top.a.thread_id, owner: true })
            const menu = view.rowMenuForTest()
            menu.app = { id: "app-1", name: "Polls" }
            menu.open()
            if (d.chat) view.chatId = "19:ost-other@thread.v2"
            else { view.teamId = "team-b"; view.teamThread = top.b.thread_id }
            menu.picked(menu.items.findIndex(i => i.key === "remove"))
            compare(asked().filter(c => !/^chat-apps$/.test(c[0])), [d.chat ? ["chat-app-remove", "", "19:ost-one@thread.v2", "app-1"] : ["team-app-remove", "team-a", top.a.thread_id, "app-1"]])
        }
        function test_a_webhook() {
            const view = page("TeamAppsView", { teamId: "team-a", teamThread: top.a.thread_id, owner: true })
            const dlg = view.webhookForTest()
            dlg.start()
            verify(dlg.opened)
            view.teamId = "team-b"; view.teamThread = top.b.thread_id
            const create = findChild2(dlg.contentItem, o => o.text === "Create" && o.clicked !== undefined)
            verify(create)
            create.clicked()
            compare(asked().map(c => c.slice(0, 3)), [["team-webhook", "team-a", top.a.thread_id]])
        }
        // Deny all: those who asked to join the team it names, less those
        // answered meanwhile.
        function test_deny_all() {
            const view = page("PendingRequestsView", { teamId: "team-a", teamThread: top.a.thread_id, teamName: "Team A" })
            result("join-requests", top.a, { requests: [{ mri: "8:orgid:ann", name: "Ann" }, { mri: "8:orgid:bob", name: "Bob" }] })
            const ask = popups(view, "", new Set(), []).map(x => x[0]).find(x => x.kind !== undefined)
            ask.start("denyAll", view.teamName)
            result("join-answer", top.a, { mris: ["8:orgid:bob"], accept: true })
            ask.confirmed(false)
            compare(asked(), [["join-answer", "team-a", top.a.thread_id, "{\"mris\":[\"8:orgid:ann\"],\"accept\":false}"]])
            chatBackend.mockCalls = []
            ask.close()
            tryVerify(() => !ask.visible)
            ask.start("denyAll", view.teamName)
            view.teamId = "team-b"; view.teamThread = top.b.thread_id; view.teamName = "Team B"
            result("join-requests", top.b, { requests: [{ mri: "8:orgid:cat", name: "Cat" }] })
            ask.confirmed(false)
            compare(asked().map(c => c.slice(0, 3)), [["join-answer", "team-a", top.a.thread_id]])
            verify(asked()[0][3].indexOf("cat") < 0, "Team B's Cat isn't denied")
        }

        // ---- A channel's: with the channel, its team ----
        function test_a_channels_question_data() {
            return [{ tag: "leave", want: ["leave-channel", ""] }, { tag: "archive", want: ["archive", "{\"readOnly\":false}"] }, { tag: "delete", want: ["delete-channel", ""] },
                    { tag: "edit", want: ["edit", "{\"description\":\"For A\"}"] }, { tag: "email", want: ["email-remove", ""] }, { tag: "notify", want: ["customize", null] }]
        }
        function test_a_channels_question(d) {
            const ch = top.a.channels[d.tag === "leave" ? 2 : 1]
            const menu = made("ChannelMenu", { channel: ch, teamId: "team-a", teamName: "Team A" })
            let ask = null
            if (d.tag === "leave") { ask = menu.leaveDialogForTest(); ask.start(ch) }
            else if (d.tag === "archive") menu.archiveForTest()
            else if (d.tag === "delete") menu.deleteForTest()
            else if (d.tag === "edit") menu.editForTest()
            else if (d.tag === "email") menu.emailForTest()
            else menu.customizeForTest()
            ask = ask || (d.tag === "edit" ? menu.editDialog : d.tag === "email" ? menu.emailDialog : d.tag === "notify" ? menu.notifyDialog
                : popups(menu, "", new Set(), []).map(x => x[0]).find(x => x.titleText !== undefined && x.opened))
            tryVerify(() => ask.opened)
            menu.teamId = "team-b"; menu.teamName = "Team B"; menu.channel = top.b.channels[1]
            if (d.tag === "delete") compare(ask.titleText, "Delete the Plans a channel from the Team A team")
            if (d.tag === "edit") { ask.description = "For A"; ask.save() }
            else if (d.tag === "email") { ask.busy = false; findChild2(ask.contentItem, o => o.label === "Remove email address").clicked() }
            else if (d.tag === "notify") ask.save()
            else ask.accepted()
            const got = asked()
            compare(got.length, 1)
            compare(got[0].slice(0, 3), [d.want[0], "team-a", ch.id])
            if (d.want[1] !== null) compare(got[0][3], d.want[1])
            // Closed, it takes the team shown now.
            if (["edit", "email", "notify"].indexOf(d.tag) < 0) return
            ask.close()
            tryVerify(() => !ask.visible)
            compare(ask.teamId, "team-b")
        }

        // Manage moderators: what was changed in the list shown, not the
        // difference to another channel's.
        function test_a_channels_moderators() {
            const one = top.a.channels[1], two = top.b.channels[1]
            const view = page("ChannelModeration", { teamId: "team-a", channelId: one.id })
            const list = (ch, who) => chatBackend.channelActionResult = JSON.stringify({ op: "channel-settings-load", channel: ch.id, ok: true, data: { settings: { post: 1 }, owners: [], moderators: who } })
            list(one, [{ mri: "8:orgid:ann", name: "Ann" }])
            const dlg = view.dialogForTest()
            dlg.start()
            dlg.pick({ mri: "8:orgid:bob", name: "Bob" })
            view.teamId = "team-b"; view.channelId = two.id
            list(two, [{ mri: "8:orgid:cat", name: "Cat" }])
            dlg.done()
            compare(asked().filter(c => c[0] === "moderators"), [["moderators", "team-a", one.id, "{\"add\":[\"8:orgid:bob\"],\"remove\":[]}"]])
        }

        // ---- OneDrive ----
        // The system's dialog can still be open when another folder shows.
        function dialog(o, title, seen) {
            if (!o || typeof o !== "object" || seen.has(o)) return null
            seen.add(o)
            if (/FileDialog|FolderDialog/.test(String(o)) && o.title === title) return o
            for (const l of [o.resources, o.children, o.data]) for (let i = 0; l && i < l.length; i++) { const d = dialog(l[i], title, seen); if (d) return d }
            return null
        }
        function test_onedrives_files_data() {
            return [{ tag: "the same folder" }, { tag: "another folder", go: v => v.openFolder("Two", "drive-1", "folder-2") }, { tag: "My files", go: v => v.open("myfiles") },
                    { tag: "Home", go: v => v.open("recent") }, { tag: "someone else signed in", go: () => backend.userMri = "8:orgid:another", other: true }]
        }
        function test_onedrives_files(d) {
            const v = page("OneDriveView", {}), sent = []
            v.upload.connect((drive, folder, paths) => sent.push([drive, folder, paths]))
            v.open("myfiles")
            v.openFolder("One", "drive-1", "folder-1")
            const pick = dialog(v, "Upload files", new Set())
            verify(pick)
            pick.selectedFile = top.file
            // (From the Create or upload menu.)
            const create = findCreate(v)
            verify(create)
            create.uploadFiles()
            verify(pick.visible)
            if (d.go) d.go(v)
            pick.accept()
            compare(sent, d.other ? [] : [["drive-1", "folder-1", top.path]])
            compare(backend.mockCalls.filter(c => c[0] === "showToast").length, d.other ? 1 : 0, "said when it isn't sent")
        }
        function findCreate(v) {
            for (let i = 0; i < v.data.length; i++) if (v.data[i] && v.data[i].uploadFiles !== undefined && v.data[i].uploadFolder !== undefined) return v.data[i]
            return null
        }
        function test_onedrives_folder() {
            const v = page("OneDriveView", {}), sent = []
            v.upload.connect((drive, folder, paths) => sent.push([drive, folder, paths]))
            v.open("myfiles")
            v.openFolder("One", "drive-1", "folder-1")
            const pick = dialog(v, "Upload folder", new Set())
            verify(pick)
            findCreate(v).uploadFolder()
            verify(pick.visible)
            v.openFolder("Two", "drive-1", "folder-2")
            pick.accepted()
            compare(sent.length, 1)
            compare(sent[0].slice(0, 2), ["drive-1", "folder-1"])
        }
    }
}
