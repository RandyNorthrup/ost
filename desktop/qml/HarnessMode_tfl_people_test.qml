// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --tfl-people-test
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

    // --people-test [--shots=<dir>] [--people-live]: the People app as
    // Teams' (TASK-0339). Sort (each field), Find a contact, Manage column
    // view, the Add to contacts picker (OST Test 2, then a typed number)
    // and the Add contact form. With --people-live: saves OST Test 2 as a
    // test contact, then speed dial, favorite, a test category and Edit
    // (Company) on it, each undone, and deletes it. Logs PEOPLE lines.
    // --tfl-people-test (a personal account, TASK-0295/0296): the People
    // app (All contacts, Active now, People settings, Blocked users), the
    // first contact's profile card, Invite to Teams, and the chat list's
    // 1:1 presence (--tfl-card=<mri>: that person's card instead of the
    // first contact's); --tfl-people-live=<name> also blocks, unblocks,
    // deletes and re-adds that contact. Logs TFLPEOPLE lines, pictures in
    // --shots=<dir>.
    Timer {
        running: Qt.application.arguments.indexOf("--tfl-people-test") >= 0 && backend.signedIn && backend.personalAccount
        interval: 2500; repeat: true
        property int step: 0
        property int wait: 0
        onTriggered: {
            const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8)
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(shots + "/tflpeople-" + tag + ".png"))
            const liveArg = Qt.application.arguments.find(a => a.startsWith("--tfl-people-live="))
            const target = liveArg ? liveArg.slice(18) : ""
            const v = personalPeople.item
            const st = tag => console.warn("TFLPEOPLE", tag, JSON.stringify(v ? v.stateForTest() : null))
            const ready = () => v && !v.busy && !!v.data_.personal
            const mriOf = () => { var c = v && v.find(target); return c ? c.mri : "" }
            // (Only the target's block: anyone else on the list stays blocked.)
            const isBlocked = () => (v.data_.blocked || []).some(b => String(b.mri).toLowerCase() === harness.tflTarget.toLowerCase())
            const addArg = Qt.application.arguments.find(a => a.startsWith("--tfl-add="))
            if (step === 0) { if (addArg) chatBackend.contactsOp("tflAdd", JSON.stringify({ mri: addArg.slice(10) })); rail.openApp("people") }
            else if (step === 1 && !ready() && ++wait < 60) return
            else if (step === 1) { wait = 0; v.view = "all"; st("all"); cap("all") }
            else if (step === 2) { v.view = "active"; st("active"); cap("active") }
            else if (step === 3) { v.view = "settings"; cap("settings") }
            else if (step === 4) { v.view = "blocked"; st("blocked"); cap("blocked") }
            else if (step === 5) {
                v.view = "all"
                const cardArg = Qt.application.arguments.find(a => a.startsWith("--tfl-card="))
                const c = v.shown[0]
                if (cardArg) needProfileCard().show(cardArg.slice(11)); else if (c) needProfileCard().show(c.mri)
            }
            else if (step === 6 && JSON.parse(backend.profileCardJson || "{}").loading && ++wait < 20) return
            else if (step === 6) { wait = 0; console.warn("TFLPEOPLE card", backend.profileCardJson); cap("card") }
            else if (step === 7) { needProfileCard().tab = "contact"; cap("card-contact") }
            else if (step === 8) { needProfileCard().close(); chatBackend.peopleInviteLink() }
            else if (step === 9) { console.warn("TFLPEOPLE toast", backend.toastJson); cap("invite") }
            else if (step === 10) {
                rail.current = "chat"
                console.warn("TFLPEOPLE chats", JSON.stringify(chatList.chats.filter(c => !c.isGroup && !c.isSelf).map(c => ({ name: c.name, peer: c.peerMri, presence: c.presence || "" }))))
                const c = chatList.chats.find(c => !c.isGroup && !c.isSelf && Mri.isConsumer(c.peerMri || ""))
                if (c) chatBackend.selectChat(c.id, c.name)
            }
            else if (step === 11) { cap("chat"); chatBackend.newChatPeople(Qt.application.arguments.find(a => a.startsWith("--tfl-search=")) ? Qt.application.arguments.find(a => a.startsWith("--tfl-search=")).slice(13) : "ost-test3@scnetsolutions.com") }
            else if (step === 12 && ++wait < 4) return
            else if (step === 12) { wait = 0; console.warn("TFLPEOPLE search", chatBackend.newChatPeopleJson); chatBackend.newChatPeople("OST Test") }
            else if (step === 13 && ++wait < 4) return
            else if (step === 13) { wait = 0; console.warn("TFLPEOPLE search2", chatBackend.newChatPeopleJson); if (!target) { console.warn("TFLPEOPLE done"); running = false } else rail.openApp("people") }
            // ---- live: block, unblock, delete, add back ----
            else if (step === 14 && !ready() && ++wait < 30) return
            else if (step === 14) { wait = 0; const m = mriOf(); console.warn("TFLPEOPLE target", target, m); if (!m) { running = false; return }; harness.tflTarget = m; v.op("tflBlock", { mri: m, on: true }) }
            else if (step === 15 && (!ready() || !isBlocked()) && ++wait < 20) { if (ready()) v.load(); return }
            else if (step === 15) { wait = 0; st("after-block"); v.view = "blocked"; cap("after-block") }
            else if (step === 16) { v.op("tflBlock", { mri: harness.tflTarget, on: false }) }
            else if (step === 17 && (!ready() || isBlocked()) && ++wait < 20) { if (ready()) v.load(); return }
            else if (step === 17) { wait = 0; st("after-unblock"); v.view = "all" }
            else if (step === 18) { v.op("tflDelete", { mri: harness.tflTarget }) }
            else if (step === 19 && (!ready() || v.find(target)) && ++wait < 20) { if (ready()) v.load(); return }
            else if (step === 19) { wait = 0; st("after-delete"); cap("after-delete"); v.op("tflAdd", { mri: harness.tflTarget }) }
            else if (step === 20 && (!ready() || !v.find(target)) && ++wait < 20) { if (ready()) v.load(); return }
            else if (step === 20) { st("after-add"); console.warn("TFLPEOPLE done"); running = false }
            step++
        }
    }
    ]
}
