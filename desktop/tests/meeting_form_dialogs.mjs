// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The meeting form's popups (MeetingForm.qml), each in one list
// (TASK-0857.03): its dialogs, which tst_meeting_form_dialogs.qml opens one
// by one, and those that aren't dialogs, each with its reason.
// meeting_form_dialogs.test.mjs counts MeetingForm.qml's popups against
// these lists, so a new popup in no list (or a list naming one that's gone)
// is red.

/// The dialogs the table test opens: Tab and Shift+Tab reach each visible,
/// enabled button and stay inside; Enter and Space press it once.
export const dialogs = [
    "recDialog", "cancelDialog", "forwardDialog", "outlookCancel", "audienceDialog",
    "editSeriesDialog", "rsvpDialog", "rsvpPop", "discardDialog",
    // (Files of their own.)
    "meetingTabDialog", "meetingTabAbout", "newCategoryDialog",
    "emailReminderDialog", "uploadTo"
];

/// Dialogs with a test file of their own, which goes round their stops and
/// presses each: the table test doesn't open them.
export const ownFile = {
    acceptPop: "tst_outlook_acceptable_times_keys.qml",
    editorSettings: "tst_outlook_editor_settings_keys.qml"
};

/// A dialog's stops that have no clicked() to press: where their keys are
/// tested instead. {dialog, name: a pattern for the accessible name, test}.
/// A stop of a dialog with neither is red (tst_meeting_form_dialogs).
export const pressedElsewhere = [
    { dialog: "recDialog", name: "^Repeat unit$", test: "tst_dialog_field_keys.qml test_repeat_unit_by_keyboard" },
    { dialog: "recDialog", name: "^(Sun|Mon|Tues|Wednes|Thurs|Fri|Satur)day$", test: "tst_dialog_field_keys.qml test_weekday_dots_by_keyboard" },
    { dialog: "recDialog", name: "^End date", test: "tst_dialog_field_keys.qml test_end_date_by_keyboard" },
    { dialog: "rsvpDialog", name: "^Response$", test: "tst_dialog_field_keys.qml test_rsvp_note_by_keyboard" },
    { dialog: "rsvpPop", name: "^Notify organizer$", test: "tst_rsvp_keys.qml test_space_switches_notify_and_the_box_goes_with_it" },
    { dialog: "newCategoryDialog", name: "^Favoriting", test: "tst_meeting_form_dialogs.qml test_new_category_star_and_colours_by_keyboard" },
    { dialog: "emailReminderDialog", name: "^Select a time$", test: "tst_outlook_email_reminder_keys.qml test_custom_time" },
    { dialog: "uploadTo", name: "^OST-TEST folder", test: "tst_outlook_dialogs_keys.qml test_folders_by_keyboard" }
];

/// Groups that are one Tab stop with arrows inside (a radio group, a
/// RovingRow or RovingGrid, a list): at least one of each is reached. Each is
/// named here; the test takes the radios (RadioButton) that share a parent as
/// one group, and what a roving group or a list holds as another.
export const groups = [
    { dialog: "recDialog", name: "the weekdays (RovingRow)", roving: true },
    { dialog: "recDialog", name: "the day choices of a month or year (RepeatChoiceList)" },
    { dialog: "newCategoryDialog", name: "the colours (OutlookNewCategory's swatches)" },
    { dialog: "emailReminderDialog", name: "the reminders (cell_rows.mjs)", roving: true },
    { dialog: "uploadTo", name: "the folders (ListView)", roving: true }
];

/// The danger buttons, by dialog: never the first focus unless Teams
/// gives it to them (Discard event's OK, measured, isn't one). English
/// names (the tests run in English); each must be found in its dialog,
/// else the check would be off without a word.
export const danger = [
    { dialog: "cancelDialog", name: "Cancel meeting" },
    { dialog: "outlookCancel", name: "Discard" },
    { dialog: "meetingTabDialog", name: "Remove" }
];

/// Dialogs of the form in files of their own, still without their stops,
/// and the task each comes with.
export const nextPr = {
    meetingOptions: "TASK-0857.04", oneDrivePicker: "TASK-0857.05"
};

/// Popups that aren't dialogs, with the reason.
export const notDialogs = {
    // Menus: their own keyboard (MenuPopup.qml: arrows, Enter, Esc).
    tabMoreMenu: "menu", addedTabMenu: "menu", addedTabChevronMenu: "menu", obAnswerMenu: "menu",
    obRespMoreMenu: "menu", pageCancelMenu2: "menu", obShareMenu: "menu", obShowAsMenu: "menu",
    obReminderMenu: "menu", obCatsMenu: "menu", obPrivateMenu: "menu", obMoreMenu: "menu",
    pageCancelMenu: "menu", showAsMenu: "menu", pageCategoryMenu: "menu", newReminderMenu: "menu",
    categoryMenu: "menu", newPrivateMenu: "menu", seriesMenu: "menu", calPickMenu: "menu",
    repeatMenu: "menu", styleMenu: "menu", achipMenu: "menu", attachMenu: "menu",
    trackMoreMenu: "menu", unitMenu: "menu", respMenu: "menu", everyMenu: "menu",
    unitMenu2: "menu", pdMenu: "menu",
    // Lists under a field: the keys stay in the field (TASK-0857.01).
    suggest: "list under a field", channelPicker: "list under a field", timeList: "list under a field",
    // The charm grid: Outlook's page, its cells by keyboard with that page (TASK-0857.02).
    charmPop: "Outlook page's charm grid",
    reschedWhy: "tooltip, no buttons",
    // The system's file dialogs (QtQuick.Dialogs).
    pictureDialog: "system file dialog", attachDialog: "system file dialog", uploadFileDialog: "system file dialog"
};

/// The popup declarations in a QML source: their ids, in order. A popup is
/// a Popup, a FileDialog, or a type of a file of desktop/qml whose root is
/// a popup (meeting_form_dialogs.test.mjs finds those in the files, so a
/// new one used in the form is red until it's here).
export const popupTypes = ["Popup", "FileDialog", "MenuPopup", "CloudPicker", "DiscardEventDialog", "MeetingOptionsDialog",
                           "MeetingTabDialog", "OutlookAcceptableTimes", "OutlookEditorSettings", "OutlookEmailReminder",
                           "OutlookNewCategory", "OutlookUploadTo", "TabAboutDialog"];
export function popupIds(source) {
    const lines = source.split("\n");
    const ids = [];
    const start = new RegExp("^\\s*(?:" + popupTypes.join("|") + ")\\s*\\{");
    for (let i = 0; i < lines.length; i++) {
        if (!start.test(lines[i].replace(/\/\/.*$/, ""))) continue;
        // (Its id: on the same line, or among the next few.)
        let id = null;
        for (let j = i; j < Math.min(i + 6, lines.length) && !id; j++) {
            const m = lines[j].match(/\bid:\s*(\w+)/);
            if (m) id = m[1];
        }
        ids.push(id || "(no id, line " + (i + 1) + ")");
    }
    return ids;
}

/// What doesn't add up between a source's popups and the lists: popups in
/// no list, and listed names that aren't there.
export function mismatches(source) {
    const ids = popupIds(source);
    const listed = dialogs.concat(Object.keys(ownFile), Object.keys(nextPr), Object.keys(notDialogs));
    return {
        unlisted: ids.filter(id => listed.indexOf(id) < 0),
        gone: listed.filter(id => ids.indexOf(id) < 0)
    };
}
