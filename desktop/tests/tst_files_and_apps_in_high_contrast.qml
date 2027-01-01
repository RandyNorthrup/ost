// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import com.ost.desktop
import "../qml" as Ost

// In High contrast what is under the pointer, or checked, is light blue or
// white, and what lies on it has to turn black (Theme.onFill, TASK-1305): the
// rows, cards and buttons of files, people, the Store, Manage apps, a new
// team, tags, a channel's calendar and the other accounts that kept white
// icons and texts there. Each is drawn with the pointer on it and what shows
// is measured in the picture (InkTestCase.qml).
Item {
    id: top
    width: 1300
    height: 800

    readonly property var account: ({ profile: "p1", upn: "ada@one.example", name: "Ada", org: "One", objectId: "", running: true, missed: 1, items: [
        { kind: "chat", id: "19:a@thread.v2", title: "Plans", subtitle: "Bo: hello", time: "2026-12-20T10:00:00Z", unread: true, channel: false }] })

    Ost.Theme { id: theme; dark: true; highContrast: true }
    // (Theme reads the regional formats from it.)
    Backend { id: backend; mockReturns: ({ appPicture: "", picture: "", hubStamp: "1", pinnedOrgsJson: "[]", otherAccountsHubJson: JSON.stringify([top.account]),
                                       regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d" }) }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend; mockReturns: ({ setting: "" }) }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CallBackend { id: callBackend }
    CalendarBackend { id: calendarBackend }
    // Main.qml's chat list and window, which some of the views read by id.
    QtObject { id: chatStore; property var list: [] }
    QtObject { id: window; function showToast(t) {} }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend; Backends.call = callBackend; Backends.calendar = calendarBackend }
    Rectangle { anchors.fill: parent; color: theme.surface }

    InkTestCase {
        name: "FilesAndAppsInHighContrast"
        stage: top
        when: windowShown

        function init() { mouseMove(top, top.width - 1, top.height - 1) }
        /// The nearest item around `it` that passes `test`.
        function around(it, test) {
            while (it && !test(it)) it = it.parent
            verify(it)
            return it
        }
        /// The row or card around the text `words`: what `key` is a property of.
        function row(root, words, key) { return around(text(root, words), i => i[key] !== undefined) }

        function test_onedrives_recycle_bin() {
            const v = make("OneDriveView.qml", { width: 1200, height: 700 })
            v.open("recycle")
            v.driveData = { view: "recycle", deleted: [{ id: "d1", name: "Old plan.docx", deleted: "2026-01-02T10:00:00Z", deleted_by: "Ada", from: "My files" }] }
            readable(row(v, "Old plan.docx", "modelData"), ["Old plan.docx", "Ada", "My files"], 40, 24)
        }
        function test_onedrives_files() {
            const v = make("OneDriveView.qml", { width: 1200, height: 700 })
            v.open("myfiles"); v.openFolder("Work", "d1", "w")
            v.driveData = { view: "folder", drive_id: "d1", item_id: "w", items: [{ id: "f1", name: "Budget.xlsx", kind: "xlsx", is_folder: false, size: 2048, modified_text: "Dec 20", modified_by: "Ada", drive_id: "d1", web_url: "", sp_item: "1", sharing: "Shared" }] }
            const it = row(v, "Budget.xlsx", "compact")
            readable(it, ["Budget.xlsx", "Dec 20", "Ada", "2 KB", "Shared", "icon more-horizontal-16", "icon share-16", "icon star-16"], 700, 6)
            readable(button(v, "More Actions"), ["icon more-horizontal-16"])
        }
        function test_onedrives_shared_files() {
            const v = make("OneDriveView.qml", { width: 1200, height: 700 })
            v.open("shared")
            v.driveData = { view: "shared", items: [{ id: "f1", name: "Budget.xlsx", kind: "xlsx", is_folder: false, size: 2048, modified_text: "Dec 20", modified_by: "Ada", owner: "Ada", shared_by: "Ada", shared_text: "Dec 20", drive_id: "d1", web_url: "" }] }
            readable(row(v, "Budget.xlsx", "hot"), ["Budget.xlsx", "icon more-horizontal-16"], 700, 6)
        }
        function test_onedrives_filter_chip() {
            const v = make("OneDriveView.qml", { width: 1200, height: 700 })
            v.open("myfiles"); v.openFolder("Work", "d1", "w")
            v.driveData = { view: "folder", drive_id: "d1", item_id: "w", items: [{ id: "f1", name: "Budget.xlsx", kind: "xlsx", is_folder: false, size: 2048, modified_text: "Dec 20", modified_by: "Ada", drive_id: "d1", web_url: "" }],
                            filters: [{ field: "Editor", values: ["Ada"], labels: ["Ada"] }] }
            readable(around(text(v, "Ada"), i => i.person !== undefined), ["Ada"], 60, 12)
        }
        function test_a_channels_files() {
            const v = make("ChannelFiles.qml", { width: 900, height: 500, teamId: "t", channelId: "c", channelName: "General" })
            v.reply = { channel: "c", root: { name: "General", drive_id: "d", id: "r", web_url: "" }, items: [{ id: "i1", name: "Plan.docx", is_folder: false, drive_id: "d", web_url: "", modified: "2026-01-02T10:00:00Z", modified_by: "Bo" }] }
            readable(row(v, "Plan.docx", "modelData"), ["Plan.docx", "Bo"], 700, 24)
        }
        function test_a_personal_chats_files() {
            const v = make("PersonalFilesTab.qml", { width: 900, height: 500, chatId: "19:p@unq.gbl.spaces" })
            v.loaded = true
            v.files = [{ message_id: "1", name: "Photo.jpg", share_url: "https://example.com/p", sender: "Bo", time: "2026-01-02T10:00:00Z", size: 2048 }]
            readable(row(v, "Photo.jpg", "modelData"), ["Photo.jpg"], 600, 10)
        }
        function test_people() {
            const v = make("PeopleView.qml", { width: 1200, height: 700 })
            v.showCategories = true
            v.data_ = { contacts: [{ id: "1", name: "Bo Diaz", first: "Bo", last: "Diaz", email: "bo@example.com", phone: "", mobile: "", company: "Contoso", office_location: "B 12", categories: ["Team"], favorite: true, mri: "8:orgid:bo" }], categories: ["Team"] }
            const bo = row(v, "Contoso", "hot"), all = ["Bo Diaz", "bo@example.com", "Team", "Contoso", "B 12", "icon star-16-filled", "icon chat-20", "icon call-20", "icon more-horizontal-20"]
            readable(bo, all, 700, 6)
            // (Brand is that same light blue: a favorite's star, and what a
            // tool opened.)
            readable(bo, all, 32, 26)
            readable(button(v, "More options"), ["icon more-horizontal-20"])
            const more = button(v, "More options")
            mouseClick(more)
            tryCompare(more, "active", true)
            readable(more, ["icon more-horizontal-20"])
        }
        function test_manage_apps() {
            const v = make("ManageAppsView.qml", { width: 1000, height: 700 })
            v.apps = [{ id: "a1", name: "Polls", icon: "", link: "", personal: true, teams: [{ thread: "19:t1@thread.tacv2", name: "Design Team" }] }]
            readable(text(v, "Polls").parent, ["Polls"], 500, 6)
        }
        function test_the_store() {
            const v = make("StoreView.qml", { width: 1300, height: 760 })
            v.page = "prod"
            appHostBackend.storePageJson = JSON.stringify({ id: "prod", title: "Productivity", apps: [{ id: "p1", name: "Polls", short: "Quick polls", icon: "", features: [], count: 0 }] })
            const filter = find(v, i => i.name === "filter-20")
            verify(filter)
            readable(filter.parent, ["icon filter-20"])
        }
        function test_a_new_team() {
            const v = make("CreateTeamPage.qml", { width: 1200, height: 700 })
            v.templates = [{ id: "t1", name: "Manage a project", category: "General", short_description: "Tasks and plans", icon: "" }]
            readable(row(v, "Manage a project", "modelData"), ["Manage a project", "General", "Tasks and plans"], 200, 6)
        }
        function test_tags() {
            const v = make("TagsView.qml", { width: 1000, height: 600, teamId: "team-1", teamThread: "19:sales@thread.tacv2", owner: true })
            chatBackend.channelActionResult = JSON.stringify({ op: "tags-load", channel: "19:sales@thread.tacv2", ok: true, seq: 1, data: { tags: [{ id: "t1", name: "Leads", mine: true, count: 2, member_ids: [], description: "Who decides", source: "" }], deleted: [], only_owners: false } })
            readable(row(v, "Leads", "modelData"), ["Leads", "Who decides", "icon tag-20", "icon more-horizontal-20"], 300, 6)
        }
        function test_a_channel_calendars_bar() {
            const v = make("ChannelCalendarTab.qml", { width: 1000, height: 600, teamId: "t", channelId: "19:c@thread.tacv2" })
            readable(button(v, "Add new event"), ["Add new event", "icon add-20"])
        }
        function test_the_other_accounts() {
            const h = make("MtmaHub.qml", { x: 0, y: 300 })
            h.show()
            tryVerify(() => h.stateForTest().open, 2000)
            const list = h.hubParts().list
            tryCompare(list, "count", 1)
            readable(row(list, "Plans", "entry"), ["Plans", "Bo: hello"], 200, 6)
        }
    }
}
