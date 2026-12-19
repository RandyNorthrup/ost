// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --translation-test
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

    // --translation-test: Settings ▸ General's Translation card, then the
    // chat with OST Test 2 (German OST TEST 139): Ask me shows "Translate |
    // Never translate German"; Never translate German hides it and adds the
    // chip; Auto-translate translates it by itself and See original brings
    // the suggestion back. Your settings are put back. Logs TRANSLATION lines.
    Timer {
        running: Qt.application.arguments.indexOf("--translation-test") >= 0 && backend.signedIn && chatList.chats.some(c => c.name === "OST Test 2")
        interval: 2500; repeat: true
        property int step: 0
        property var before: null
        onTriggered: {
            const log = (...a) => console.warn("TRANSLATION", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const msg = () => (chatBackend.messagesJson ? JSON.parse(chatBackend.messagesJson) : []).find(m => (m.text || "").indexOf("OST TEST 139") >= 0 || m.id === "1794701380280")
            const show = m => m ? { text: (m.text || "").slice(0, 60), suggest: m.suggest_translation, name: m.suggest_translation_name, translated: m.translated, from: m.translated_from } : null
            switch (step) {
            case 0: before = ["translationTarget", "translationMode", "translationKnown"].map(k => settingsBackend.setting(k)); ["translationTarget", "translationMode", "translationKnown"].forEach(k => settingsBackend.setSetting(k, "")); rail.current = "settings"; needSettings().pageForTest("general"); break
            case 2: needSettings().scrollToTranslationForTest(); log("settings", settingsBackend.translationSettingsJson(), "languages", JSON.parse(settingsBackend.translationLanguagesJson()).length); break
            case 3: cap("settings"); needSettings().openTranslationTargetForTest(true); break
            case 4: cap("languages"); break
            case 5: { needSettings().openTranslationTargetForTest(false); rail.current = "chat"; const c = chatList.chats.find(c => c.name === "OST Test 2"); chatBackend.selectChat(c.id, c.name); break }
            case 6: log("ask", show(msg())); cap("ask"); break
            case 7: conversation.neverTranslate(msg().suggest_translation); break
            case 8: log("never", settingsBackend.translationSettingsJson(), show(msg())); cap("never"); break
            case 9: rail.current = "settings"; needSettings().pageForTest("general"); break
            case 10: needSettings().scrollToTranslationForTest(); break
            case 11: log("languages", JSON.parse(settingsBackend.translationLanguagesJson()).slice(0, 3)); cap("chips"); settingsBackend.setSetting("translationKnown", ""); settingsBackend.setSetting("translationMode", "ALWAYS_TRANSLATE"); break
            case 12: rail.current = "chat"; break
            case 15: log("auto", show(msg())); cap("auto"); break
            case 16: chatBackend.translateMessage(msg().id, false); break
            case 17: log("original", show(msg())); cap("original"); break
            case 18: ["translationTarget", "translationMode", "translationKnown"].forEach((k, i) => settingsBackend.setSetting(k, before[i])); log("restored", settingsBackend.translationSettingsJson()); break
            case 19: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
