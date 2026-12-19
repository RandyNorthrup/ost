// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --meeting-post-test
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

    // --meeting-post-test=<phase> (TASK-0265). "create" schedules "OST TEST
    // 265 channel meeting" (tomorrow 10:00 for 30 minutes, you only) in
    // OST Test Team > OST test channel; "show" opens that channel, finds
    // the meeting's post (--meeting-post-subject=<title>, ~ for spaces;
    // that meeting by default) and logs its calendar card there and in its
    // post view (header's second line); "followed" picks the newest
    // followed thread of OST threads test (Teams' chat-style thread under
    // the post header: header, More, the chat and its compose); "reply"
    // replies to the meeting's post and follows it (TASK-0272);
    // "followed-meeting" logs Followed threads' rows (the root line's icon
    // and text) and opens the meeting's thread there (its card in the 512
    // wide view); "cancel" cancels the meeting and deletes its post and
    // your replies.
    // MEETPOST lines; -meeting-post-*.png.
    Timer {
        id: meetPostTest
        readonly property string phase: (Qt.application.arguments.find(a => a.startsWith("--meeting-post-test=")) || "").slice(20)
        readonly property string subjectArg: ((Qt.application.arguments.find(a => a.startsWith("--meeting-post-subject=")) || "").slice(23) || "OST TEST 265 channel meeting").replace(/~/g, " ")
        running: phase.length > 0 && backend.signedIn && chatList.chats.length > 0 && !!chatBackend.teamsJson
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        property var target: null
        property string done: ""
        property Connections doneWatch: Connections {
            target: calendarBackend
            // (As the handler's own test of the phase: only with --meeting-post-test=.)
            enabled: Qt.application.arguments.some(a => a.startsWith("--meeting-post-test="))
            function onCalendarActionDone(op, result, error) {
                if (!meetPostTest.phase || (op !== "schedule" && op !== "cancel")) return
                meetPostTest.done = op + (error ? " ERROR " + error : " ok")
                console.warn("MEETPOST action", op, error ? "ERROR " + error : "ok", (result || "").slice(0, 300))
            }
        }
        onTriggered: {
            const log = (...a) => console.warn("MEETPOST", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const geo = (it, r) => { if (!it) return null; var p = it.mapToItem(r || window.contentItem, 0, 0); return { x: Math.round(p.x * 10) / 10, y: Math.round(p.y * 10) / 10, w: Math.round(it.width * 10) / 10, h: Math.round(it.height * 10) / 10, visible: it.visible } }
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-meeting-post-" + n + ".png")))
            const findAll = (it, pred, out) => { for (var c of it.children) { if (pred(c)) out.push(c); findAll(c, pred, out) } return out }
            const named = (it, out) => { for (var c of it.children) { if (c.visible && c.Accessible && c.Accessible.name && c.width > 0 && c.width < 300 && c.height > 15 && c.height < 75) out.push([c.Accessible.name, geo(c)]); named(c, out) } return out }
            const cards = it => findAll(it, c => c.visible && c.meeting !== undefined && c.organizer !== undefined && c.openDetails !== undefined, [])
            const teams = JSON.parse(chatBackend.teamsJson || "[]")
            const team = teams.find(t => t.name === "OST Test Team")
            const channel = team ? team.channels.find(c => c.name === "OST test channel") : null
            const threadsChannel = team ? team.channels.find(c => c.name === "OST threads test") : null
            const pick = () => (conversation.messages || []).filter(m => !m.deleted && m.scheduled_meeting && m.scheduled_meeting.title === subjectArg).pop() || null
            if (phase === "create") {
                if (step === 0) {
                    const s = new Date(); s.setDate(s.getDate() + 1); s.setHours(10, 0, 0, 0)
                    const e = new Date(s.getTime() + 30 * 60000)
                    const form = { subject: subjectArg, start: needCalendar().isoLocal(s), end: needCalendar().isoLocal(e), allDay: false, attendees: [], location: "",
                                   bodyHtml: "<p>Channel meeting for the OST calendar card test</p>", online: true,
                                   channel: { teamId: team.id, teamName: team.name, channelId: channel.id, channelName: channel.name },
                                   showAs: "Busy", editingId: "", sendPersonalInvites: false, timeZone: needCalendar().mtTimeZone, templateId: "", guests: [],
                                   bodyChanged: true, recurrenceChanged: false, targetAudience: 0, scope: "" }
                    log("schedule", { subject: form.subject, start: form.start, end: form.end, channel: channel.name })
                    calendarBackend.calendarAction("schedule", JSON.stringify({ form: form }))
                } else if (!done && waited++ < 30) return
                else { log("done", done); Qt.quit(); return }
            } else if (phase === "show") {
                if (step === 0) { rail.current = "chat"; chatBackend.selectChat(channel.id, channel.name) }
                else if (step === 2) {
                    target = pick()
                    if (!target && waited++ < 15) return
                    waited = 0
                    if (!target) { log("no meeting post", (conversation.messages || []).filter(m => m.meeting_title).map(m => [m.id, m.kind, m.meeting_title])); Qt.quit(); return }
                    log("post", { id: target.id, kind: target.kind, meeting_title: target.meeting_title, scheduled: target.scheduled_meeting, text: target.text })
                    conversation.jumpToMessage(target.id)
                } else if (step === 4) {
                    const cs = cards(conversation)
                    log("channel cards", cs.map(c => ({ geo: geo(c), title: c.title, when: c.when, cancelled: c.cancelled, named: named(c, []) })))
                    shot("channel")
                } else if (step === 5) {
                    conversation.openPostView(target.id)
                } else if (step === 8) {
                    const v = conversation.postViewForTest()
                    log("view", geo(v), "headerTitle", v.headerTitle, "header", named(v, []).filter(n => n[1].y < 61 + geo(v).y))
                    const cs = cards(v)
                    log("view cards", cs.map(c => ({ geo: geo(c), title: c.title, when: c.when, named: named(c, []) })), "card", geo(v.postItemForTest()))
                    shot("view")
                } else if (step === 9) {
                    Qt.quit(); return
                }
            } else if (phase === "followed") {
                if (step === 0) { rail.current = "chat"; chatList.quickOpen = "followed" }
                else if (step === 2) {
                    const items = (quickView.items || []).filter(i => threadsChannel && i.thread_id === threadsChannel.id && i.reply_chain)
                    const it = items.find(i => /OST TEST 81/.test(String(i.parent_preview || ""))) || items[0]
                    if (!it && waited++ < 10) return
                    waited = 0
                    if (!it) { log("no followed threads item"); Qt.quit(); return }
                    quickView.selectedKey = quickView.key(it)
                    quickView.openItem(it)
                    log("picked", it.reply_chain, it.parent_preview)
                } else if (step === 5) {
                    log("view", geo(needFollowedPost()), "chatThread", needFollowedPost().chatThread, "headerTitle", needFollowedPost().headerTitle, "header", named(needFollowedPost(), []).filter(n => n[1].y < 61 + geo(needFollowedPost()).y))
                    log("chat", geo(followedChat), "compose", geo(followedChat.composeForTest()), "messages", followedChat.messages.map(m => [m.id, (m.text || "").slice(0, 30)]))
                    shot("followed")
                    needFollowedPost().moreMenuForTest()
                } else if (step === 6) {
                    shot("followed-more")
                    log("more", needFollowedPost().moreItemsForTest())
                    needFollowedPost().toggleCopilot()
                } else if (step === 9) {
                    log("copilot", { list: geo(quickView), compact: quickView.compact, view: geo(needFollowedPost()), chat: geo(followedChat), pane: geo(needFollowedPost().copilotForTest()) }, "header", named(needFollowedPost(), []).filter(n => n[1].y < 61 + geo(needFollowedPost()).y))
                    shot("followed-copilot")
                    needFollowedPost().moreMenuForTest()
                } else if (step === 10) {
                    log("more open", needFollowedPost().moreItemsForTest())
                    quickView.backRequested()
                    Qt.quit(); return
                }
            } else if (phase === "reply") {
                if (step === 0) { rail.current = "chat"; chatBackend.selectChat(channel.id, channel.name) }
                else if (step === 2) {
                    target = pick()
                    if (!target && waited++ < 15) return
                    waited = 0
                    if (!target) { log("no meeting post"); Qt.quit(); return }
                    log("reply to", target.id, target.meeting_title)
                    chatBackend.sendThreadReply(channel.id, target.id, "<p>" + subjectArg + " reply</p>", "[]", "", false)
                } else if (step === 5) {
                    chatBackend.setThreadFollowing(target.id, true)
                    log("follow", target.id)
                } else if (step === 8) {
                    const t = (conversation.messages || []).find(m => m.id === target.id)
                    log("following", t ? [t.following, t.follow_explicit] : null, "replies", (conversation.messages || []).filter(m => m.root_id === target.id && !m.deleted).map(m => [m.id, (m.text || "").slice(0, 40)]))
                    Qt.quit(); return
                }
            } else if (phase === "followed-meeting") {
                if (step === 0) { rail.current = "chat"; chatList.quickOpen = "followed" }
                else if (step === 2) {
                    const items = (quickView.items || []).filter(i => channel && i.thread_id === channel.id)
                    const it = items.find(i => i.parent_icon === "meeting" && (i.parent_subject || i.parent_preview) === subjectArg)
                        || items.find(i => i.parent_icon === "meeting")
                    if (!it && waited++ < 10) return
                    waited = 0
                    if (!it) { log("no meeting thread", items.map(i => [i.reply_chain, i.parent_icon, i.parent_subject, i.parent_preview])); Qt.quit(); return }
                    target = it
                    log("item", it)
                    // --meeting-post-show-unread: draw that row as unread
                    // (once read in Teams the record stays read).
                    if (Qt.application.arguments.indexOf("--meeting-post-show-unread") >= 0 && !it.unread) {
                        quickView.items = quickView.items.map(i => i === it ? Object.assign({}, i, { unread: true }) : i)
                        target = quickView.items.find(i => i.reply_chain === it.reply_chain && i.thread_id === it.thread_id)
                        waited = 0; return
                    }
                    const rows = findAll(quickView, c => c.visible && c.objectName === "followedParentLine", [])
                    log("rows", rows.slice(0, 4).map(r => ({ line: geo(r), text: r.lineText.slice(0, 40), icon: r.iconName, iconGeo: geo(r.iconItem), textGeo: geo(r.textItem), bold: r.textItem.font.bold })))
                    log("unread dots", findAll(quickView, c => c.visible && c.objectName === "followedUnreadDot", []).map(d => geo(d)))
                    shot("followed-list")
                    quickView.selectedKey = quickView.key(it)
                    quickView.openItem(it)
                } else if (step === 6) {
                    const v = needFollowedPost()
                    log("view", geo(v), "headerTitle", v.headerTitle, "header", named(v, []).filter(n => n[1].y < 61 + geo(v).y))
                    log("view cards", cards(v).map(c => ({ geo: geo(c), title: c.title, when: c.when, named: named(c, []) })), "card", geo(v.postItemForTest()))
                    shot("followed-meeting")
                } else if (step === 7) {
                    Qt.quit(); return
                }
            } else if (phase === "cancel") {
                if (step === 0) { rail.current = "chat"; chatBackend.selectChat(channel.id, channel.name) }
                else if (step === 2) {
                    target = pick()
                    if (!target && waited++ < 15) return
                    waited = 0
                    if (!target) { log("no meeting post"); Qt.quit(); return }
                    const sm = target.scheduled_meeting
                    const ev = (needCalendar().events || []).find(e => e.join_url === sm.join_url)
                    if (!ev) {
                        if (waited++ > 15) { log("no event"); Qt.quit(); return }
                        rail.current = "calendar"; needCalendar().showMeeting(sm.join_url, "", sm.start)
                        return
                    }
                    waited = 0
                    log("cancel", { subject: ev.subject, start: ev.start_utc })
                    const e = needCalendar().withTeam(ev)
                    calendarBackend.calendarAction("cancel", JSON.stringify({ event: e, teamId: e.team_id || team.id, note: "" }))
                } else if (step === 3) {
                    if (!done && waited++ < 30) return
                    waited = 0
                    log("cancelled", done)
                    rail.current = "chat"; chatBackend.selectChat(channel.id, channel.name)
                } else if (step === 8) {
                    const mine = (conversation.messages || []).filter(m => !m.deleted && m.mine && (m.id === target.id || m.root_id === target.id))
                    log("delete", mine.map(m => [m.id, (m.text || "").slice(0, 40)]))
                    for (const m of mine.reverse()) chatBackend.deleteMessage(m.id)
                } else if (step === 11) {
                    log("left", (conversation.messages || []).filter(m => !m.deleted && (m.id === target.id || m.root_id === target.id)).map(m => m.id))
                    Qt.quit(); return
                }
            } else if (phase === "ended") {
                // TASK-0378: a Meet now's post in the channel ("Meeting in
                // … ended") has no calendar card, as in Teams.
                if (step === 0) { rail.current = "chat"; chatBackend.selectChat(channel.id, channel.name) }
                else if (step === 2) {
                    const calls = (conversation.messages || []).filter(m => !m.deleted && m.kind === "call")
                    target = calls.length ? calls[calls.length - 1] : null
                    if (!target && waited++ < 15) return
                    waited = 0
                    if (!target) { log("no call post"); Qt.quit(); return }
                    log("call posts", calls.map(m => ({ id: m.id, meeting_title: m.meeting_title, scheduled: m.scheduled_meeting || null })))
                    conversation.jumpToMessage(target.id)
                } else if (step === 4) {
                    log("channel cards", cards(conversation).map(c => ({ geo: geo(c), title: c.title, when: c.when })))
                    log("subjects", findAll(conversation, c => c.visible && typeof c.text === "string" && /^Meeting in /.test(c.text), []).map(c => [c.text, geo(c)]))
                    shot("ended")
                } else if (step === 5) {
                    Qt.quit(); return
                }
            }
            step++
        }
    }
    ]
}
