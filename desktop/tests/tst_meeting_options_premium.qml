// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Meeting options' Teams Premium rows (TASK-0855): the Advanced protection
// section after Meeting access with the reply's rows in its order, the
// watermark rows only while their watermark is on, the meeting theme's row
// only while the theme is on (the reply's predicate), the rows end-to-end
// encryption locks and the values it sets, and a section the meeting has no
// option of left out (a Meet now carries only Restrict copying). The options
// below follow the shape of Teams 26334's options reply (names, types,
// categories and values as test2's meeting carried them, s44 2026-12-20).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 900
    height: 700

    Backend { id: backend }
    Ost.Theme { id: theme }

    function opt(name, type, category, value, extra) {
        return Object.assign({ name: name, type: type, category: category, currentValue: value, isDisabled: false }, extra || {})
    }
    readonly property var scheduled: [
        opt("AutoAdmittedUsers", "List", "MEETING_ACCESS", "EveryoneInCompany", { values: ["Everyone", "EveryoneInCompany", "OrganizerOnly"] }),
        opt("AllowPstnUsersToBypassLobby", "Boolean", "MEETING_ACCESS", false),
        opt("ProducerOption", "List", "PRODUCTION_TOOLS", "OrganizersAndPresentersOnly", { values: ["OrganizerAndCoOrganizersOnly", "OrganizersAndPresentersOnly"] }),
        opt("AutoRecordAndTranscribeMode", "List", "RECORDING_AND_TRANSCRIPTION", "AutoRecordingAndTranscription", { values: ["AutoRecordingAndTranscription", "AutoTranscriptionOnly", "Off"] }),
        opt("IsCopyRestrictionEnforced", "Boolean", "ADVANCED_PROTECTION", false),
        opt("RecorderOption", "List", "RECORDING_AND_TRANSCRIPTION", "OrganizersAndPresentersOnly", { values: ["OrganizerAndCoOrganizersOnly", "OrganizersAndPresentersOnly", "None"] }),
        opt("MeetingEndToEndEncryption", "Boolean", "ADVANCED_PROTECTION", false, { isPremium: true }),
        opt("WatermarkVbssEnabled", "Boolean", "ADVANCED_PROTECTION", false, { isPremium: true }),
        opt("WatermarkForScreenSharingPattern", "RadioGroup", "ADVANCED_PROTECTION", "tiled", { values: ["tiled", "single"] }),
        opt("WatermarkForScreenSharingOpacity", "Range", "ADVANCED_PROTECTION", 30, { minAllowedValue: 1, maxAllowedValue: 100 }),
        opt("WatermarkVideoEnabled", "Boolean", "ADVANCED_PROTECTION", false, { isPremium: true }),
        opt("WatermarkForCameraVideoPattern", "RadioGroup", "ADVANCED_PROTECTION", "tiled", { values: ["tiled", "single"] }),
        opt("WatermarkForCameraVideoOpacity", "Range", "ADVANCED_PROTECTION", 30, { minAllowedValue: 1, maxAllowedValue: 100 }),
        opt("PreventScreenCapture", "Boolean", "ADVANCED_PROTECTION", false, { isPremium: true }),
        opt("EnableMeetingBranding", "Boolean", "PRODUCTION_TOOLS", true, { isPremium: true }),
        opt("AppliedMeetingTheme", "List", "PRODUCTION_TOOLS", "theme-1", { values: ["theme-1"], valuesMap: { "theme-1": "Test theme" },
            predicate: { operator: "eq", propertyName: "EnableMeetingBranding", value: "true" }, isPremium: true }),
        opt("DetectSensitiveContentDuringScreenSharing", "Boolean", "ADVANCED_PROTECTION", true)
    ]
    readonly property var strings: ({
        meetingsOptions_Categories_ADVANCED_PROTECTION: "Advanced protection (reply)",
        meetingsOptions_Categories_MEETING_ACCESS: "Meeting access (reply)",
        meetingsOptions_MeetingEndToEndEncryption_AlertMessage: "Some features won't be available.",
        meetingsOptions_MeetingEndToEndEncryption_LearnMore: "go.microsoft.com/fwlink/?linkid=1",
        meetingsOptions_RecorderOption_LockedBy_MeetingEndToEndEncryption: "Locked because end-to-end encryption is on."
    })
    function byName(list) { const m = {}; list.forEach(o => { m[o.name] = o }); return m }

    Ost.MeetingOptionsDialog { id: dialog }

    TestCase {
        name: "MeetingOptionsPremium"
        when: windowShown

        function init() {
            dialog.options = root.byName(root.scheduled)
            dialog.people = { translations: root.strings }
            dialog.changes = ({})
        }
        function keys() { return dialog.sections.map(s => s.key) }
        function section(key) { return dialog.sections.filter(s => s.key === key)[0] }
        function rows(key) { return section(key).fields.filter(f => dialog.shown(f)).map(f => f.name) }

        function test_advanced_protection_follows_meeting_access_with_the_replys_title() {
            const k = keys()
            compare(k.indexOf("ADVANCED_PROTECTION"), k.indexOf("MEETING_ACCESS") + 1)
            compare(section("ADVANCED_PROTECTION").title, "Advanced protection (reply)")
            compare(section("MEETING_ACCESS").title, "Meeting access (reply)")
            compare(section("ADVANCED_PROTECTION").icon, "lock-closed-20")
        }
        function test_rows_in_the_replys_order_watermark_details_only_while_on() {
            compare(rows("ADVANCED_PROTECTION"), ["IsCopyRestrictionEnforced", "MeetingEndToEndEncryption", "WatermarkVbssEnabled",
                                                     "WatermarkVideoEnabled", "PreventScreenCapture", "DetectSensitiveContentDuringScreenSharing"])
            dialog.change("WatermarkVbssEnabled", true)
            compare(rows("ADVANCED_PROTECTION").slice(2, 5), ["WatermarkVbssEnabled", "WatermarkForScreenSharingPattern", "WatermarkForScreenSharingOpacity"])
            dialog.change("WatermarkVideoEnabled", true)
            verify(rows("ADVANCED_PROTECTION").indexOf("WatermarkForCameraVideoOpacity") > 0)
        }
        function test_the_theme_row_follows_the_replys_predicate() {
            verify(rows("PRODUCTION_TOOLS").indexOf("AppliedMeetingTheme") >= 0)
            compare(dialog.valueName("AppliedMeetingTheme", "theme-1"), "Test theme")
            dialog.change("EnableMeetingBranding", false)
            compare(rows("PRODUCTION_TOOLS").indexOf("AppliedMeetingTheme"), -1)
        }
        function test_end_to_end_encryption_locks_and_sets_what_teams_does() {
            compare(dialog.lockedBy("RecorderOption"), "")
            dialog.change("MeetingEndToEndEncryption", true)
            compare(dialog.value("DetectSensitiveContentDuringScreenSharing"), false)
            compare(dialog.value("AutoRecordAndTranscribeMode"), "Off")
            compare(dialog.lockedBy("RecorderOption"), "MeetingEndToEndEncryption")
            compare(dialog.lockedBy("DetectSensitiveContentDuringScreenSharing"), "MeetingEndToEndEncryption")
            compare(dialog.lockedByTip("RecorderOption"), "Locked because end-to-end encryption is on.")
            compare(dialog.value("RecorderOption"), "OrganizersAndPresentersOnly")
            dialog.change("MeetingEndToEndEncryption", false)
            compare(dialog.lockedBy("RecorderOption"), "")
        }
        function test_a_meet_nows_options_show_only_restrict_copying() {
            dialog.options = root.byName(root.scheduled.filter(o => ["AutoAdmittedUsers", "IsCopyRestrictionEnforced", "EnableMeetingBranding", "AppliedMeetingTheme"].indexOf(o.name) >= 0))
            compare(rows("ADVANCED_PROTECTION"), ["IsCopyRestrictionEnforced"])
        }
        function find(item, name) {
            if (!item) return null
            if (item.objectName === name) return item
            for (let i = 0; i < item.children.length; i++) {
                const hit = find(item.children[i], name)
                if (hit) return hit
            }
            return null
        }
        // Changing a value keeps the rows: turning a watermark on (which
        // shows its Pattern and Transparency rows) leaves its own row and
        // the others in place, so keyboard focus stays on the switch, and a
        // drag on the Transparency slider keeps its grab past its first step.
        function test_a_change_keeps_the_rows_and_a_drag_keeps_moving_the_slider() {
            dialog.open()
            tryCompare(dialog, "opened", true)
            const row = find(dialog.contentItem, "row_WatermarkVbssEnabled")
            const other = find(dialog.contentItem, "row_PreventScreenCapture")
            verify(row && other)
            dialog.change("WatermarkVbssEnabled", true)
            verify(find(dialog.contentItem, "row_WatermarkVbssEnabled") === row, "the switch's row was rebuilt")
            verify(find(dialog.contentItem, "row_PreventScreenCapture") === other, "the section's rows were rebuilt")
            const slider = find(dialog.contentItem, "slider_WatermarkForScreenSharingOpacity")
            verify(slider && slider.visible)
            // The slider into the list's view, once the rows are laid out.
            waitForRendering(dialog.contentItem)
            let list = slider.parent
            while (list && list.contentY === undefined) list = list.parent
            list.contentY = slider.mapToItem(list.contentItem, 0, 0).y - 100
            waitForRendering(dialog.contentItem)
            const y = slider.height / 2
            const at = f => 10 + f * (slider.width - 20)
            mousePress(slider, at(0.2), y)
            const first = dialog.value("WatermarkForScreenSharingOpacity")
            verify(first !== 30)
            mouseMove(slider, at(0.5), y, -1, Qt.LeftButton)
            mouseMove(slider, at(0.8), y, -1, Qt.LeftButton)
            mouseRelease(slider, at(0.8), y)
            verify(find(dialog.contentItem, "slider_WatermarkForScreenSharingOpacity") === slider, "the slider's row was rebuilt")
            verify(dialog.value("WatermarkForScreenSharingOpacity") > first + 40)
            dialog.close()
        }
        function test_no_premium_options_no_advanced_protection_section() {
            dialog.options = root.byName(root.scheduled.filter(o => o.category === "MEETING_ACCESS"))
            compare(keys(), ["MEETING_ACCESS"])
        }
    }
}
