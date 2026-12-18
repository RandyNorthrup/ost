// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --channel-meeting-page-test
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --channel-meeting-page-test with --open-chat=<channel id>
    // --shots=<dir> (TASK-0381): the channel's Meetings pane; the first
    // meeting's ··· Copy link (the clipboard's text logged); its page as
    // Edit opens it (cmp-page.png: an organizer's editable page, else the
    // read-only one with Forward); on a read-only page, Forward meeting
    // (cmp-forward.png), a search ("ost test", cmp-forward-search.png) and
    // --forward-to=<mail> picked (cmp-forward-chip.png), sent with
    // --forward-send; on your own, --edit-title=<title> sent as an update.
    // Logged as CMPAGE; then quit.
    Timer {
        running: Qt.application.arguments.indexOf("--channel-meeting-page-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const args = Qt.application.arguments
            const arg = k => ((args.find(a => a.startsWith("--" + k + "=")) || "").split("=").slice(1).join("="))
            const id = arg("open-chat")
            const dir = (arg("shots") || ".") + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const log = (tag, v) => console.warn("CMPAGE", tag, JSON.stringify(v === undefined ? "" : v))
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels), []).find(c => c.id === id)
                if (ch) { rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) }
                return
            }
            const form = needCalendar().pageFormForTest()
            const m = channelMeetings.meetings[0]
            if (step === 0) { if (!conversation.teamName) return; conversation.openMeetings() }
            else if (step === 3) {
                if (!m) { log("no meetings"); Qt.quit(); return }
                log("pane", channelMeetings.meetings.map(x => [x.subject, x.organizer_mri, channelMeetings.isMine(x)]))
                shot("cmp-pane")
                channelMeetings.copyLink(m)
            }
            else if (step === 4) { clipProbe.text = ""; clipProbe.paste(); log("copied", clipProbe.text); log("join url", m.join_url) }
            else if (step === 5) window.openChannelMeeting(channelMeetings.withOrganizer(m), conversation.teamId)
            else if (step === 9) { log("page", needCalendar().openPageForTest()); log("state", form.pageStateForTest()); shot("cmp-page") }
            // (TASK-0396) --move-meeting-tab=<tab name>:<L|R…> (up to six)
            // on the organizer's page: the added tab of that name opened, its
            // menus logged (chevron, row right-click, "+N"), then each
            // Move left (L) / Move right (R) picked from its chevron, the
            // row and "+N" logged after each (cmp-move-<n>.png);
            // --move-open=<tab key> then opens another tab (Details) and
            // logs the moved tab's right-click menu; finally the post's
            // tabs read again (the stored order, cmp-move-reloaded.png).
            else if (step >= 10 && step < 22 && arg("move-meeting-tab") && !form.readOnly) {
                const spec = arg("move-meeting-tab"), name = spec.slice(0, spec.lastIndexOf(":")), moves = spec.slice(spec.lastIndexOf(":") + 1)
                const t = form.addedTabs.find(x => x.name === name)
                const items = l => l.map(m => m.separator ? "-" : m.label + (m.enabled ? "" : " (off)"))
                const row = () => { var s = form.pageStateForTest(); return { tabs: s.tabs, more: s.moreTabs, open: s.tab } }
                const k = step - 12
                if (step === 10) { log("added", form.addedTabs.map(x => [x.id, x.name, x.order])); if (!t) { log("no tab", name); step = 21; return } form.openTabForTest(t.id) }
                else if (step === 11) { log("row", row()); log("menus", { chevron: items(form.addedTabChevronItems(t)), rightClick: items(form.addedTabMenuItems(t)), overflow: items(form.addedTabOverflowItems(t)) }); shot("cmp-move-0") }
                else if (k >= 0 && k < moves.length) {
                    form.addedTabActionForTest(moves[k] === "L" ? "moveLeft" : "moveRight", t)
                    log("moved " + (k + 1) + " " + (moves[k] === "L" ? "left" : "right"), { row: row(), chevron: items(form.addedTabChevronItems(t)) }); shot("cmp-move-" + (k + 1))
                }
                else if (k === moves.length && arg("move-open")) { form.openTabForTest(arg("move-open")); log("opened", row()); log("right-click", items(form.addedTabMenuItems(t))); shot("cmp-move-rightclick") }
                else if (k === moves.length + 1) { meetingTabWait = 0; form.loadAddedTabs() }
                else if (k === moves.length + 3) { log("reloaded", { row: row(), added: form.addedTabs.map(x => [x.id, x.name, x.order]) }); shot("cmp-move-reloaded"); step = 21 }
            }
            // (TASK-0395) --add-meeting-app=<app id> on the organizer's
            // page: "+" (the picker's apps logged with their ids,
            // cmp-app-picker.png), that app picked; its configuration page
            // waits (up to 5 min) for a choice made in the page over its
            // debugger, then Save; the tab added and opened (its menus
            // logged, its page cmp-app-tab.png / cmp-app-tab-page.png).
            // --rename-meeting-tab=<name>: Teams' Rename dialog renames it
            // (cmp-app-rename.png, cmp-app-renamed.png).
            // --meeting-tab-settings: its Settings (cmp-app-settings.png),
            // which again waits for a choice and saves (cmp-app-settings-saved.png).
            // --remove-meeting-tab: removed at the end (cmp-app-removed.png).
            else if (step >= 10 && step < 60 && arg("add-meeting-app") && !form.readOnly) {
                const wait = n => { meetingTabWait++; return meetingTabWait < (n || 40) }
                const app = arg("add-meeting-app")
                const mine = () => form.addedTabs.find(t => appTab.id ? t.id === appTab.id : (t.app_id === app && appTab.before.indexOf(t.id) < 0))
                const menu = t => ({ chevron: (t.menu || []).map(m => m.key === "divider" ? "-" : m.label + (m.enabled ? "" : " (off)")),
                                     context: (t.context_menu || []).map(m => m.key === "divider" ? "-" : m.label + (m.enabled ? "" : " (off)")),
                                     row: form.addedTabMenuItems(t).map(m => m.separator ? "-" : m.label + (m.enabled ? "" : " (off)")),
                                     overflow: form.addedTabOverflowItems(t).map(m => m.separator ? "-" : m.label + (m.enabled ? "" : " (off)")),
                                     openChevron: form.addedTabChevronItems(t).map(m => m.separator ? "-" : m.label + (m.enabled ? "" : " (off)")) })
                const tabLog = t => t ? { id: t.id, name: t.name, kind: t.kind, app: t.app_id, entity: t.entity_id, content: t.content_template, website: t.website_url, config: t.config_url } : null
                if (step === 10) { meetingTabWait = 0; appTab.id = ""; appTab.before = form.addedTabs.map(t => t.id)
                    log("home", form.tabHome); log("added before", form.addedTabs.map(t => [t.id, t.name])); form.addTabRequested(form.tabHome) }
                else if (step === 11) { if (!tabPicker.installed.length && wait()) return; meetingTabWait = 0
                    log("picker", { kind: tabPicker.kind, apps: tabPicker.installed.map(a => a.name + " " + a.id) }); shot("cmp-app-picker") }
                else if (step === 12) { const a = tabPicker.installed.find(x => x.id === app); log("app", a ? a.name : "none"); if (!a) { step = 58; return } tabPicker.pickTabApp(a) }
                else if (step === 13) { log("config", tabConfig.stateForTest()); shot("cmp-app-config"); log("waiting", "pick in the app's configuration page") }
                else if (step === 14) { if (!tabConfig.appValid && wait(100)) return; meetingTabWait = 0; log("config picked", tabConfig.stateForTest()); shot("cmp-app-config-picked"); tabConfig.save() }
                else if (step === 15) { if ((tabConfig.opened || !mine()) && wait()) return; meetingTabWait = 0
                    const t = mine(); if (!t) { log("not added", tabConfig.stateForTest()); step = 58; return }
                    appTab.id = t.id; log("added", tabLog(t)); log("menus", menu(t)) }
                else if (step === 16) { log("state", form.pageStateForTest()); log("hosted", tabLog(form.hostedAddedTab)); shot("cmp-app-tab") }
                else if (step === 20) shot("cmp-app-tab-page")
                else if (step === 21 && arg("rename-meeting-tab")) { form.addedTabActionForTest("renameTab", mine()); shot("cmp-app-rename") }
                else if (step === 22 && arg("rename-meeting-tab")) { const d = form.meetingTabDialogForTest(); d.setNameForTest(arg("rename-meeting-tab")); log("rename", { title: d.titleForTest, error: d.error }); d.commit() }
                else if (step === 23 && arg("rename-meeting-tab")) { if (form.meetingTabDialogForTest().opened && wait()) return; meetingTabWait = 0 }
                else if (step === 24 && arg("rename-meeting-tab")) { log("renamed", { tab: tabLog(mine()), added: form.addedTabs.map(t => [t.id, t.name]), state: form.pageStateForTest() }); shot("cmp-app-renamed") }
                else if (step === 25 && args.indexOf("--meeting-tab-settings") >= 0) { form.addedTabActionForTest("updateTab", mine()) }
                else if (step === 26 && args.indexOf("--meeting-tab-settings") >= 0) { log("settings", { opened: tabConfig.opened, update: tabConfig.update, app: tabConfig.app, state: tabConfig.stateForTest() }); shot("cmp-app-settings"); log("waiting", "pick in the app's settings page") }
                else if (step === 27 && args.indexOf("--meeting-tab-settings") >= 0) { if (!tabConfig.appValid && wait(100)) return; meetingTabWait = 0; log("settings picked", tabConfig.stateForTest()); shot("cmp-app-settings-picked"); tabConfig.save() }
                else if (step === 28 && args.indexOf("--meeting-tab-settings") >= 0) { if (tabConfig.opened && wait()) return; meetingTabWait = 0; log("settings closed", tabConfig.stateForTest()) }
                else if (step === 30 && args.indexOf("--meeting-tab-settings") >= 0) { log("after settings", { tab: tabLog(mine()), hosted: tabLog(form.hostedAddedTab), state: form.pageStateForTest() }); shot("cmp-app-settings-saved") }
                else if (step === 34 && args.indexOf("--meeting-tab-settings") >= 0) shot("cmp-app-settings-page")
                else if (step === 40 && args.indexOf("--remove-meeting-tab") >= 0) { const t = mine(); if (t) { form.addedTabActionForTest("removeTab", t); shot("cmp-app-remove") } }
                else if (step === 41 && args.indexOf("--remove-meeting-tab") >= 0) form.meetingTabDialogForTest().commit()
                else if (step === 42 && args.indexOf("--remove-meeting-tab") >= 0) { if (form.meetingTabDialogForTest().opened && wait()) return; meetingTabWait = 0 }
                else if (step === 44) { log("final", { added: form.addedTabs.map(t => [t.id, t.name]), state: form.pageStateForTest() }); shot("cmp-app-removed") }
                else if (step === 58) { log("status", backend.statusText); shot("cmp-after") }
                else if (step === 59) Qt.quit()
            }
            // (TASK-0392) --add-meeting-tab=<https url> on the organizer's
            // page: "+" (Teams' Add a tab picker: its apps logged,
            // cmp-addtab-picker.png), Website set up as Teams' meeting form
            // saves it (on the meeting's channel post), the page's tabs
            // logged (cmp-addtab.png); with --remove-meeting-tab it is
            // removed again (cmp-addtab-removed.png), or alone the last
            // added tab is.
            else if (step >= 10 && step < 22 && (arg("add-meeting-tab") || args.indexOf("--remove-meeting-tab") >= 0) && !form.readOnly) {
                const wait = () => { meetingTabWait++; return meetingTabWait < 40 }
                // (--remove-meeting-tab alone: the last added tab removed)
                if (step === 10 && !arg("add-meeting-tab")) { log("added before", form.addedTabs.map(t => [t.id, t.name])); step = 15 }
                else if (step === 10) { meetingTabWait = 0; log("home", form.tabHome); log("added before", form.addedTabs.map(t => [t.id, t.name])); form.addTabRequested(form.tabHome) }
                else if (step === 11) { if (!tabPicker.installed.length && wait()) return; meetingTabWait = 0
                    log("picker", { kind: tabPicker.kind, conversation: tabPicker.conversationId, team: tabPicker.teamThread, apps: tabPicker.installed.map(a => a.name) }); shot("cmp-addtab-picker") }
                else if (step === 12) { const w = tabPicker.installed.find(a => a.id === "com.microsoft.teamspace.tab.web"); log("website app", w ? w.name : "none"); if (!w) { step = 21; return } tabPicker.pickTabApp(w) }
                else if (step === 13) { tabConfig.fillForTest(tabConfig.nameField.text, arg("add-meeting-tab")); log("config", tabConfig.stateForTest()); shot("cmp-addtab-config") }
                else if (step === 14) tabConfig.save()
                else if (step === 15 && arg("add-meeting-tab")) { if ((tabConfig.opened || !form.addedTabs.length) && wait()) return; meetingTabWait = 0
                    log("saved", { failure: tabConfig.failure, added: form.addedTabs.map(t => [t.id, t.name, t.kind, t.website_url, (t.context_menu || []).map(m => m.key)]) }); log("state", form.pageStateForTest()); shot("cmp-addtab") }
                else if (step === 16 && args.indexOf("--remove-meeting-tab") >= 0) { const t = form.addedTabs[form.addedTabs.length - 1]; if (t) { form.addedTabActionForTest("removeTab", t); shot("cmp-addtab-remove") } }
                else if (step === 17 && args.indexOf("--remove-meeting-tab") >= 0) form.meetingTabDialogForTest().commit()
                else if (step === 18 && args.indexOf("--remove-meeting-tab") >= 0) { if (form.meetingTabDialogForTest().opened && wait()) return; meetingTabWait = 0; log("removed", form.addedTabs.map(t => [t.id, t.name])); log("state", form.pageStateForTest()); shot("cmp-addtab-removed") }
                else if (step === 19) step = 21
            }
            else if (step === 10) {
                // (TASK-0384) --rsvp-open: an answered invitation's answer
                // menu (cmp-rsvp.png; since TASK-0392 the pane opens the
                // team calendar's page, as Teams: reach your invitation
                // with --cal-page=<subject>#channel instead); --page-tab=<tab>: that tab (cmp-tab.png);
                // --remove-place=<name>: that location chip removed and the
                // update sent.
                if (args.indexOf("--rsvp-open") >= 0 && form.readOnly) { form.openRsvpForTest(); return step++ }
                if (arg("page-tab")) { form.openTabForTest(arg("page-tab")); return step++ }
                if (!form.readOnly && arg("remove-place")) { log("removed", form.removePlaceForTest(arg("remove-place"))); log("state", form.pageStateForTest()); shot("cmp-removed"); form.submitForTest(); log("update sent", arg("remove-place")); return step++ }
                if (form.readOnly && form.forwardable) form.openForwardForTest()
                else if (!form.readOnly && arg("edit-title")) { form.typeTitleForTest(arg("edit-title")); form.submitForTest(); log("update sent", arg("edit-title")) }
            }
            else if (step === 11 && (args.indexOf("--rsvp-open") >= 0 || arg("page-tab"))) { log("rsvp open", [form.rsvpOpenForTest, form.rsvpItemsForTest]); shot(arg("page-tab") ? "cmp-tab" : "cmp-rsvp") }
            else if (step === 12 && (args.indexOf("--rsvp-open") >= 0 || arg("page-tab"))) { step = 21 }
            else if (step === 11 && form.readOnly && !arg("remove-place")) { log("forward", form.forwardForTest); shot("cmp-forward"); form.typeForwardForTest("ost test") }
            else if (step === 13 && form.readOnly) { log("forward search", form.forwardForTest); shot("cmp-forward-search") }
            else if (step === 14 && form.readOnly && arg("forward-to")) form.addForwardForTest(arg("forward-to"), arg("forward-name") || arg("forward-to"))
            else if (step === 15 && form.readOnly) { log("forward picked", form.forwardForTest); shot("cmp-forward-chip") }
            else if (step === 16 && form.readOnly && args.indexOf("--forward-send") >= 0) { form.sendForwardForTest(arg("forward-note")); log("forward sent", arg("forward-to")) }
            else if (step === 22) { log("status", backend.statusText); shot("cmp-after") }
            else if (step === 23) Qt.quit()
            step++
        }
    }
    ]
}
