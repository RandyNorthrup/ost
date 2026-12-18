// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --tfl-profile-test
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

    // --tfl-profile-test (a personal account, TASK-0386): People ▸ Your
    // profile's More options (Edit name, Change profile picture), the
    // contacts list (off-network rows), a Teams free person's card
    // (--tfl-card=<mri>, else the first contact: More options and Report
    // a concern, opened and cancelled, never sent), a work user's card
    // (--tfl-work-card=<mri>: Status unknown, External), then Settings ▸
    // People ▸ Synced contacts and its mobile QR code. With
    // --tfl-picture=<png or jpg>: uploads it as your picture, then
    // removes it (back to your initials); with --tfl-sync-live: Synced
    // contacts' Remove on the first synced account, then Sync again. Logs
    // TFLPROFILE lines, pictures tflprofile-*.png in --shots=<dir>.
    Timer {
        running: Qt.application.arguments.indexOf("--tfl-profile-test") >= 0 && backend.signedIn && backend.personalAccount
        interval: 2000; repeat: true
        property int step: 0
        property int wait: 0
        onTriggered: {
            const arg = k => { var a = Qt.application.arguments.find(x => x.startsWith(k + "=")); return a ? a.slice(k.length + 1) : "" }
            const shots = arg("--shots") || "/tmp"
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(shots + "/tflprofile-" + tag + ".png"))
            const log = (tag, v) => console.warn("TFLPROFILE", tag, JSON.stringify(v))
            const v = personalPeople.item
            const ready = () => v && !v.busy && !!v.data_.personal
            const pic = () => v.pictureDialogForTest()
            const picture = arg("--tfl-picture")
            const card = () => JSON.parse(backend.profileCardJson || "{}")
            const syncs = () => JSON.parse(needSettings().syncedContactsForTest())
            switch (step) {
            case 0: rail.openApp("people"); break
            case 1: if (!ready() && ++wait < 60) return; wait = 0; v.view = "all"; log("list", v.stateForTest()); log("menu", v.profileMenuForTest()); cap("list"); break
            case 2: v.openEditNameForTest(); break
            case 3: cap("edit-name"); break
            case 4: v.closeEditNameForTest(); v.openPictureForTest(); break
            case 5: cap("picture"); log("picture", pic().stateForTest()); if (!picture) { pic().close(); step = 20; return } pic().choose("file://" + picture); break
            case 6: if (!pic().chosen && !pic().error && ++wait < 10) return; wait = 0; log("chosen", pic().stateForTest()); cap("picture-chosen"); pic().save(); break
            case 7: if (pic().opened && !pic().error && ++wait < 15) return; wait = 0; log("saved", pic().stateForTest()); if (pic().error) { pic().close(); step = 20; return } break
            case 8: if (++wait < 4) return; wait = 0; cap("after-picture"); log("photo", backend.photoFor(backend.userMri, backend.userName)); v.openPictureForTest(); break
            case 9: cap("picture-again"); pic().removing = true; break
            case 10: cap("picture-removed"); pic().save(); break
            case 11: if (pic().opened && !pic().error && ++wait < 15) return; wait = 0; log("removed", pic().stateForTest()); if (pic().error) pic().close(); break
            case 12: if (++wait < 4) return; wait = 0; cap("after-remove"); step = 20; return
            // A Teams free person's card: More options, Report a concern.
            case 21: { const c = arg("--tfl-card") || ((v.shown.find(x => !x.offNetwork && x.mri.indexOf("8:live:") === 0) || {}).mri || ""); log("card", c); if (!c) { step = 30; return } needProfileCard().show(c); break }
            case 22: if (card().loading && ++wait < 20) return; wait = 0; log("card-json", card()); log("card-more", needProfileCard().moreItemsForTest()); cap("card"); needProfileCard().reportDialogForTest().show(needProfileCard().mri); break
            case 23: log("report", needProfileCard().reportDialogForTest().stateForTest()); cap("report"); needProfileCard().reportDialogForTest().pickForTest(6); break
            case 24: log("report-picked", needProfileCard().reportDialogForTest().stateForTest()); cap("report-picked"); needProfileCard().reportDialogForTest().close(); break
            case 25: log("report-cancelled", needProfileCard().reportDialogForTest().stateForTest()); needProfileCard().close(); step = 30; return
            // A work user's card.
            case 31: { const w = arg("--tfl-work-card"); if (!w) { step = 40; return } needProfileCard().show(w); break }
            case 32: if (card().loading && ++wait < 20) return; wait = 0; log("work-card", card()); log("work-card-view", { availability: needProfileCard().availability, workUser: needProfileCard().workUser, unknown: needProfileCard().presenceUnknown, more: needProfileCard().moreItemsForTest() }); cap("work-card"); break
            case 33: needProfileCard().close(); step = 40; return
            // Settings ▸ People ▸ Synced contacts.
            case 41: rail.current = "settings"; needSettings().pageForTest("people"); break
            case 42: cap("people-settings"); needSettings().subPage = "tflSync"; break
            case 43: log("syncs", syncs()); cap("synced"); break
            case 44: { const a = syncs().find(x => x.synced); if (!Qt.application.arguments.includes("--tfl-sync-live") || !a) { step = 50; return } log("remove", a); needSettings().contactSync(a, false); harness.tflSync = a; break }
            case 45: if (++wait < 3) return; wait = 0; settingsBackend.loadSettings(); break
            case 46: if (++wait < 3) return; wait = 0; log("after-remove", syncs()); cap("sync-removed"); needSettings().contactSync(harness.tflSync, true); break
            case 47: if (++wait < 3) return; wait = 0; settingsBackend.loadSettings(); break
            case 48: if (++wait < 3) return; wait = 0; log("after-sync", syncs()); cap("sync-restored"); step = 50; return
            case 51: needSettings().openContactSyncQrForTest(); break
            case 52: if (!needSettings().contactSyncQrForTest().link && !needSettings().contactSyncQrForTest().error && ++wait < 10) return; wait = 0; log("qr", needSettings().contactSyncQrForTest()); cap("qr"); break
            case 53: needSettings().closeContactSyncQrForTest(); log("done", {}); running = false; return
            default: break
            }
            step++
        }
    }
    ]
}
