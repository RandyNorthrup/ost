// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --post-edit-test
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

    // --post-edit-test=<phase> (TASK-0265). In OST Test Team > OST test
    // channel on the post whose subject starts "OST TEST 265 plain post":
    // "edit" (the post composer: tools, + menu, Change permissions, Post in
    // other channels, Choose channels; then You and moderators, OST test
    // channel 2 and " (edited)" saved), "restore" (Everyone, no other
    // channel, the subject back), "history" (its view's More and View
    // Copilot history), "followed" (Quick views > Followed threads, the
    // post picked: header, More, Copilot open and the list beside it,
    // Copilot's context). In your own chat on "OST TEST 263 edit tools":
    // "existing" (its clip and Loop component in the edit box, then both
    // taken out and Done). POSTEDIT lines; -post-edit-*.png.
    Timer {
        readonly property string phase: (Qt.application.arguments.find(a => a.startsWith("--post-edit-test=")) || "").slice(17)
        // (--post-edit-subject=<the post's subject start>, ~ for spaces.)
        readonly property string subjectArg: ((Qt.application.arguments.find(a => a.startsWith("--post-edit-subject=")) || "").slice(20) || "OST TEST 265 plain post").replace(/~/g, " ")
        running: phase.length > 0 && backend.signedIn && chatList.chats.length > 0 && !!chatBackend.teamsJson
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        property var target: null
        // (var: the composer is found at run time, whichever of its types it is)
        property var box: null
        onTriggered: {
            const log = (...a) => console.warn("POSTEDIT", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const geo = (it, r) => { if (!it) return null; var p = it.mapToItem(r || window.contentItem, 0, 0); return { x: Math.round(p.x * 10) / 10, y: Math.round(p.y * 10) / 10, w: Math.round(it.width * 10) / 10, h: Math.round(it.height * 10) / 10, visible: it.visible } }
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-post-edit-" + n + ".png")))
            const find = (it, pred) => { for (var c of it.children) { if (pred(c)) return c; var f = find(c, pred); if (f) return f } return null }
            const named = (it, out) => { for (var c of it.children) { if (c.visible && c.Accessible && c.Accessible.name && c.width > 0 && c.width < 200 && c.height > 15 && c.height < 45) out.push([c.Accessible.name, geo(c)]); named(c, out) } return out }
            const show = m => m ? ({ id: m.id, subject: m.subject, text: m.text, reply_permission: m.reply_permission, cross_post_id: m.cross_post_id, edited: !!m.edited, cards: (m.cards || []).map(c => c.content_type), videos: (m.videos || []).map(v => v.id) }) : null
            const teams = JSON.parse(chatBackend.teamsJson || "[]")
            const team = teams.find(t => t.name === "OST Test Team")
            const channel = team ? team.channels.find(c => c.name === "OST test channel") : null
            const channel2 = team ? team.channels.find(c => c.name === "OST test channel 2") : null
            const pick = () => (conversation.messages || []).filter(m => m.mine && !m.deleted && String(m.subject || "").indexOf(subjectArg) === 0).pop() || null
            if (phase === "new") {
                // A new post with You and moderators (Teams' post composer).
                if (step === 0) { rail.current = "chat"; chatBackend.selectChat(channel.id, channel.name) }
                else if (step === 2) {
                    conversation.posting = true
                    const c = conversation.composeForTest()
                    c.subject = subjectArg
                    c.setPlain("New post for the post composer test.")
                    c.replyPermission = "AuthorAndOwners"
                    log("new post fields", JSON.parse(c.postFields()))
                    shot("new")
                    c.trySubmit()
                } else if (step === 6) {
                    log("after", show(pick()))
                    Qt.quit(); return
                }
            } else if (phase === "edit" || phase === "restore") {
                if (step === 0) { rail.current = "chat"; chatBackend.selectChat(channel.id, channel.name) }
                else if (step === 2) {
                    target = pick()
                    if (!target && waited++ < 10) return
                    waited = 0
                    if (!target) { log("no post"); Qt.quit(); return }
                    log("post", show(target))
                    conversation.jumpToMessage(target.id)
                    conversation.startEdit(target)
                } else if (step === 3) {
                    box = find(conversation, c => c.post === true && c.editing === true && c.editExtras !== undefined)
                    if (!box && waited++ < 5) return
                    waited = 0
                    if (!box) { log("no post composer"); Qt.quit(); return }
                    log("composer", geo(box), "subject", box.subject, "permission", box.replyPermission, "crossPostId", box.crossPostId, "crossPost", box.crossPost,
                        "tools", box.postTools.map(t => [t.id, geo(box.toolForTest(t.id))]), "named", named(box, []).filter(n => n[1].y < geo(box).y + 120 || n[0] === "Post"))
                    shot(phase + "-open")
                    const f = box.plusFlyoutForTest(); f.anchorItem = box.toolForTest("message-extension-flyout-command"); f.open()
                } else if (step === 4) {
                    const f = box.plusFlyoutForTest()
                    log("plus", { x: f.x, y: f.y, w: f.width, h: f.height, items: f.items.map(i => i.label) }, "anchor", geo(f.anchorItem))
                    shot(phase + "-plus")
                    f.close()
                    box.openPostMenu(box.permissionMenuForTest(), box.toolForTest("message-extension-flyout-command"))
                } else if (step === 5) {
                    const m = box.permissionMenuForTest()
                    log("permissions", { geo: geo(m.contentItem), items: m.items })
                    shot(phase + "-permissions")
                    m.close()
                    box.openPostMenu(box.postInMenuForTest(), box.toolForTest("message-extension-flyout-command"))
                } else if (step === 6) {
                    const m = box.postInMenuForTest()
                    log("post in", { geo: geo(m.contentItem), items: m.items })
                    m.close()
                    if (phase === "edit") {
                        box.crossPost = true
                        box.openChooseChannels()
                    }
                } else if (step === 7) {
                    if (phase === "edit") {
                        const d = box.crossPostDialogForTest()
                        log("choose", { opened: d.opened, x: d.x, y: d.y, w: d.width, h: d.height, rows: d.rows.map(r => r.channel ? "  " + r.channel.name : r.team.name) })
                        d.selected = [channel2.id]
                        shot("choose")
                        d.updated(d.selected.slice()); d.close()
                        box.replyPermission = "AuthorAndOwners"
                        box.subject = subjectArg + " (edited)"
                    } else {
                        box.replyPermission = box.replyPermissionAtStart ? "Everyone" : ""
                        box.crossPost = false; box.crossChannels = []
                        box.subject = subjectArg
                    }
                } else if (step === 8) {
                    log("row", { crossRowH: box.crossRowH, chips: box.crossChips }, "named", named(box, []).filter(n => n[1].y < geo(box).y + 120))
                    shot(phase + "-ready")
                    log("extras", JSON.parse(box.editExtras()))
                    box.trySubmit()
                } else if (step === 9 || step === 10 || step === 11) {
                    return void (step++)
                } else if (step === 12) {
                    log("after", show((conversation.messages || []).find(m => m.id === target.id)))
                    Qt.quit(); return
                }
            } else if (phase === "history") {
                if (step === 0) { rail.current = "chat"; chatBackend.selectChat(channel.id, channel.name) }
                else if (step === 2) {
                    target = pick()
                    if (!target && waited++ < 10) return
                    if (!target) { log("no post"); Qt.quit(); return }
                    conversation.openPostView(target.id)
                } else if (step === 4) {
                    const v = conversation.postViewForTest()
                    log("view", geo(v), "findInline", v.findInline, "header", named(v, []).filter(n => n[1].y < 61 + geo(v).y))
                    v.moreMenuForTest()
                } else if (step === 5) {
                    const v = conversation.postViewForTest()
                    shot("more")
                    log("more", v.moreItemsForTest())
                    v.historyOpen = true
                } else if (step === 6) {
                    const v = conversation.postViewForTest()
                    const h = v.historyForTest()
                    log("history", geo(h), "named", named(h, []), "copilotOpen", v.copilotOpen)
                    shot("history")
                    v.historyOpen = false
                    Qt.quit(); return
                }
            } else if (phase === "followed") {
                if (step === 0) { rail.current = "chat"; chatList.quickOpen = "followed" }
                else if (step === 2) {
                    const items = quickView.items || []
                    log("followed items", items.filter(i => i.channel).map(i => [i.thread_id.slice(3, 9), i.reply_chain, String(i.parent_preview || "").slice(0, 30), i.replies]))
                    const it = items.find(i => i.thread_id === channel.id && /Plain post for the edit test|New post for the post composer test/.test(String(i.parent_preview || "")))
                        || items.find(i => i.thread_id === channel.id && i.replies > 0) || items.find(i => i.thread_id === channel.id)
                    if (!it && waited++ < 10) return
                    waited = 0
                    if (!it) { log("no followed item"); Qt.quit(); return }
                    quickView.selectedKey = quickView.key(it)
                    quickView.openItem(it)
                    log("picked", it.reply_chain, it.parent_preview)
                } else if (step === 4) {
                    log("thread", needFollowedPost().thread.map(m => [m.id, m.kind, m.root_id]).slice(0, 4), "post", !!needFollowedPost().post, needFollowedPost().post ? [needFollowedPost().post.following, needFollowedPost().post.follow_explicit, needFollowedPost().post.subject] : null)
                    log("view", geo(needFollowedPost()), "list", geo(quickView), "card", geo(needFollowedPost().postItemForTest()), "header", named(needFollowedPost(), []).filter(n => n[1].y < 61 + geo(needFollowedPost()).y))
                    shot("followed")
                    needFollowedPost().moreMenuForTest()
                } else if (step === 5) {
                    shot("followed-more")
                    log("more", needFollowedPost().moreItemsForTest())
                    needFollowedPost().toggleCopilot()
                } else if (step === 6) {
                    const pane = needFollowedPost().copilotForTest()
                    const app = pane.appForTest()
                    const ev = app ? app.hostEvents : []
                    if ((!app || ev.indexOf("ChatReady") < 0) && waited++ < 30) return
                    waited = 0
                    log("open", { list: geo(quickView), compact: quickView.compact, view: geo(needFollowedPost()), viewW: needFollowedPost().viewW, pane: geo(pane) }, "header", named(needFollowedPost(), []).filter(n => n[1].y < 61 + geo(needFollowedPost()).y))
                    const ctx = app ? app.contextForTest() : {}
                    const hide = ["loginHint", "userPrincipalName", "upn", "userObjectId", "tid", "sessionId", "appSessionId", "appLaunchId", "userClickTime"]
                    log("context keys", Object.keys(ctx))
                    const shown = {}; for (const k of Object.keys(ctx)) if (hide.indexOf(k) < 0 && k !== "subEntityId") shown[k] = ctx[k]
                    log("context", shown)
                    shot("followed-copilot")
                    needFollowedPost().moreMenuForTest()
                } else if (step === 7) {
                    log("more open", needFollowedPost().moreItemsForTest())
                    quickView.backRequested()
                } else if (step === 8) {
                    log("back", { list: geo(quickView), compact: quickView.compact, view: geo(needFollowedPost()), copilot: needFollowedPost().copilotOpen })
                    Qt.quit(); return
                }
            } else if (phase === "existing") {
                if (step === 0) {
                    const c = chatList.chats.find(c => c.name === "OST Test 1 (You)") || chatList.chats.find(c => c.name.indexOf("(You)") >= 0)
                    rail.current = "chat"; chatBackend.selectChat(c.id, c.name)
                } else if (step === 2) {
                    target = (conversation.messages || []).filter(m => m.mine && !m.deleted && String(m.text || "").indexOf("OST TEST 263 edit tools") >= 0).pop() || null
                    if (!target && waited++ < 10) return
                    waited = 0
                    if (!target) { log("no message"); Qt.quit(); return }
                    log("message", show(target))
                    conversation.jumpToMessage(target.id)
                    conversation.startEdit(target)
                } else if (step === 3) {
                    box = conversation.editBoxForTest()
                    if (!box) { log("no edit box"); Qt.quit(); return }
                    log("edit box", geo(box), "clip", box.editClip ? box.editClip.id : null, "loop", box.editLoop)
                } else if (step === 6) {
                    const card = find(box, c => c.mode === "edit" && c.componentUrl !== undefined)
                    const clipCard = find(box, c => c.removable === true && c.videoClip !== undefined)
                    log("loop", box.editLoop, "card", geo(card), "clip card", geo(clipCard), "named", named(box, []))
                    shot("existing")
                    if (clipCard) clipCard.removeRequested()
                } else if (step === 7) {
                    box.discardingEditLoop = true
                    box.loopDiscardDialogForTest().open()
                } else if (step === 8) {
                    const d = box.loopDiscardDialogForTest()
                    log("discard dialog", { opened: d.opened, title: d.title, body: d.body })
                    shot("existing-discard")
                    d.confirmed(); d.close()
                } else if (step === 9) {
                    log("extras", JSON.parse(box.editExtras()))
                    box.trySubmit()
                } else if (step === 12) {
                    log("after", show((conversation.messages || []).find(m => m.id === target.id)))
                    Qt.quit(); return
                }
            }
            step++
        }
    }
    ]
}
