// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The app's own popups, opened one after the other over something that takes
// every press and drag: each button that shows in one is pressed, and nothing
// arrives beneath (TASK-1288). tst_popup_press.qml has every kind of press and
// popup. These are the files that can be made without an account and say little
// as they are; that no popup is without its shield, these or others, is
// tools/lint/qml_keyboard.py's to see.
Item {
    id: stage
    width: 1200
    height: 900
    readonly property var names: (
            "AboutBotDialog AddMembersDialog AddPeopleDialog AdmitSuspectedDialog AgentStore AiInterpreterDialog AiInterpreterModeDialog AiPopover " +
            "AnalyticsView AppPermissionsDialog AppRail AssignRoomsDialog AttachMenu AttendanceView AudioFlyout AutoLocationDialog BannerImageDialog " +
            "BreakoutCsvDialog BreakoutSettingsDialog BreakoutTextDialog CameraSettingsDialog CaptionStylesPane CaptionsSettingsMenu " +
            "ChannelAudiencePopover ChannelCard ChannelEditDialog ChannelEmailDialog ChannelMeetingsPane ChannelModeration ChannelNotifyDialog " +
            "ChannelPageTab CommunitiesView ComposeAppPanel ConfirmDialog ContactSyncQrDialog ContentCameraDialog ContextlessDialog CopilotPopover " +
            "CreateChannelDialog CreateTeamDialog CreateTeamPage CrossPostDialog CustomEmojiAdd CustomReminderDialog CustomizeReactions DatePickerField " +
            "DeviceCartDialog DeviceDetailsDialog DiscoverView DownloadsFlyout EditTeamDialog EditorCard EffectTile EmojiPanel EmojiPicker " +
            "ExistingPageDialog FaceCaptureDialog FileCardMenu FormatBar ForwardDialog FunPicker GreetingDialog HoverCard ImmersiveReader InviteDialog " +
            "JoinTeamPage KeyboardShortcuts LeaveChatDialog LeaveSelectionDialog LiveMeetingsDialog LockMeetingDialog LoopAccessPopover LoopChromeBar " +
            "LoopCommandingSurface MeetView MeetingChatOptions MeetingChatPicker MeetingFileShareDialog MeetingOptionsDialog " +
            "MeetingPeoplePicker MeetingReportDialog MeetingTabDialog MenuPopup MobileAppDialog ModeratorsDialog NetworkPopover OofPage OutlineDropdown " +
            "OutlookAcceptableTimes OutlookEditorSettings OutlookEmailReminder OutlookNewCategory OutlookUploadTo PauseNotificationsDialog " +
            "PendingRequestsView PeoplePane PersonalCloudPicker PersonalRefusedDialog PlaylistPicker PreMeetingConsentDialog PremiumDialog " +
            "ProfilePictureDialog QuickListView RadioMenu ReactionPicker RecapCard RecapShareDialog RecapTab RecapTemplateEditor " +
            "RecapTemplateNameDialog RecordStartDialog RecordingConsent ReportDialog ReportUserDialog RoleChangeDialog RoomRemotePane " +
            "ScheduledMeetingCard SearchCombobox SectionDialog ShareChannelDialog ShareContactDialog ShareForm ShareMeetingInviteDialog ShareTray " +
            "SmartReplyFeedback TabAboutDialog TabConfigDialog TagDialog TagsView TaskModuleDialog TeamActionDialog TeamAppsView TeamPictureDialog " +
            "TeamsAnalyticsTable UnparkDialog VoiceCaptureDialog WhoReacted"
        ).split(" ")

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    CalendarBackend { id: calendarBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHost }
    QtObject { id: webAppsProfile }
    QtObject { id: window; property bool active: true; property string shortcutProfile: ""; function setShortcutProfile() {} }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend; Backends.calendar = calendarBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHost
    }

    Item { id: page; anchors.fill: parent }
    // Over the page and under every popup; one in each window.
    property var hits: []
    Component {
        id: catcher
        Item {
            anchors.fill: parent
            z: 1000
            TapHandler { onPressedChanged: if (pressed) stage.hits.push("pressed") }
            Ost.AppDrag { target: null; onActiveChanged: if (active) stage.hits.push("dragged") }
        }
    }

    TestCase {
        id: test
        name: "PopupPressApp"
        when: windowShown

        property var caught: []
        function initTestCase() { caught = [stage]; catcher.createObject(stage) }

        function isPopup(o) { return typeof o.open === "function" && "closePolicy" in o && "contentItem" in o }
        // Every popup in what `o` is made of.
        function popups(o, seen, out) {
            if (!o || typeof o !== "object" || seen.has(o)) return out
            seen.add(o)
            if (isPopup(o)) out.push(o)
            for (const k of ["data", "contentData", "resources", "children"]) { const l = o[k]; if (l && l.length) for (let i = 0; i < l.length; i++) popups(l[i], seen, out) }
            for (const k of ["contentItem", "background", "item", "popup"]) popups(o[k], seen, out)
            return out
        }
        readonly property var roles: [Accessible.Button, Accessible.ButtonMenu, Accessible.MenuItem, Accessible.Link, Accessible.ListItem, Accessible.CheckBox, Accessible.RadioButton,
            Accessible.PageTab, Accessible.ComboBox, Accessible.EditableText, Accessible.Slider, Accessible.TreeItem, Accessible.Cell]
        function buttons(it, out) {
            if (!it.visible || !it.enabled || it.opacity === 0) return out
            if (it.activeFocusOnTab || roles.includes(it.Accessible.role)) out.push(it)
            for (const c of it.children) buttons(c, out)
            return out
        }
        // Whether a press at `at` in `it` is one on it: in the popup, and in all that clips it.
        function shows(it, at, popup) {
            for (let i = it; i; i = i.parent) {
                const p = i.mapFromItem(it, at.x, at.y)
                if ((i === popup || i.clip) && !i.contains(p)) return false
                if (i === popup) break
            }
            const w = it.mapToItem(null, at.x, at.y)
            return w.x > 0 && w.y > 0 && w.x < it.Window.width && w.y < it.Window.height
        }
        // Moved well away before it is let go: nothing here is to do its work.
        function press(it, at) {
            stage.hits = []
            mousePress(it, at.x, at.y)
            const way = it.mapToItem(null, at.x, at.y).x > it.Window.width / 2 ? -9 : 9
            for (let i = 1; i < 6; i++) mouseMove(it, at.x + i * way, at.y + i * 5, 0, Qt.LeftButton)
            mouseRelease(it, at.x + 6 * way, at.y + 30)
        }

        // (That what lies beneath takes a press at all.)
        function test_a_press_beside_a_popup_arrives() {
            press(stage, Qt.point(300, 300))
            compare(stage.hits.join(" "), "pressed dragged")
        }

        function test_nothing_arrives_beneath_data() { return stage.names.map(n => ({ tag: n })) }
        function test_nothing_arrives_beneath(row) {
            const file = Qt.createComponent("../qml/" + row.tag + ".qml")
            compare(file.status, Component.Ready, file.errorString())
            const made = file.createObject(page)
            verify(made)
            wait(0)
            let pressed = 0
            const through = []
            for (const p of popups(made, new Set(), [])) {
                p.open()
                wait(0)
                if (!p.visible) continue
                const popup = p.contentItem.parent, scene = popup.Window.contentItem
                if (!scene) continue
                if (!caught.includes(scene)) { caught.push(scene); if (scene !== stage.Window.contentItem) catcher.createObject(scene) }
                for (const it of [popup].concat(buttons(popup, []))) {
                    // (A press may close it, or take the button away.)
                    if (!p.visible) break
                    if (!it.width || !it.visible) continue
                    const at = Qt.point(Math.min(it.width / 2, 12), Math.min(it.height / 2, 12))
                    if (!shows(it, at, popup)) continue
                    pressed++
                    press(it, at)
                    if (stage.hits.length) through.push((it === popup ? "bare" : it.Accessible.name || String(it)) + ": " + stage.hits.join(" "))
                }
                p.close()
            }
            compare(through.join(", "), "")
            verify(pressed > 0, "a popup opened")
            made.destroy()
            wait(0)
        }
    }
}
