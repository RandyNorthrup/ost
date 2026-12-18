// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --bot-commands-test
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

    // --bot-commands-test --shots=<dir> (TASK-0426, TASK-0427). In OST Test
    // Team's "OST test channel" compose: the @ picker's rows for "@a" to
    // "@z" (MENTION lines, as Teams lists them), the team's bots (BOTS),
    // then a picked bot's command menu (CMD lines with the menu's width;
    // pictures cmd-*) as Forms is picked and "He", "Your", " " and "q" are
    // typed, a command picked (PICKED: the editor's HTML) and SurveyMonkey
    // (not installed) picked; then the test group chat's "@w", "@c", "@a" and
    // Workflows picked. Sends nothing.
    Timer {
        running: Qt.application.arguments.indexOf("--bot-commands-test") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 2500; repeat: true
        property int step: 0
        property var plan: null
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const c = () => conversation.composeForTest()
            const rows = () => JSON.stringify(c().mentionRowsForTest())
            const html = () => c().formattedText().replace(/\n/g, " ").replace(/^.*<body[^>]*>/, "").replace(/<\/body>.*$/, "").slice(-900)
            const at = q => () => { c().clearForTest(); c().focusEditor(); c().mentionForTest(q) }
            const type = t => () => c().mentionForTest(t)
            const log = (tag, name) => () => { console.warn(tag, name, "width", c().mentionPickerForTest().width, rows()); shot(tag.toLowerCase() + "-" + name) }
            const pickRow = starts => () => {
                var i = c().mentionRowsForTest().findIndex(r => r.indexOf(starts) === 0)
                console.warn("PICK", starts, i)
                if (i >= 0) c().pickMentionForTest(i)
            }
            const picked = name => () => { console.warn("PICKED", name, html()); shot("picked-" + name) }
            if (!plan) {
                const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
                const ch = team ? team.channels.find(c => c.name === "OST test channel") : null
                if (!ch) { console.warn("CMD no channel"); Qt.quit(); return }
                const p = [
                    () => { rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) },
                    () => { conversation.posting = true }
                ]
                for (const l of "abcdefghijklmnopqrstuvwxyz") {
                    p.push(at("@" + l), () => {}, () => console.warn("MENTION", "@" + l, rows()))
                    if (l === "a") p.push(() => console.warn("BOTS", JSON.stringify((c().teamBots.bots || []).map(b => [b.name, b.botId, b.state, (b.commands || []).length, !!b.configuration])),
                                                             "ecs", backend.ecsSetting("calling", "enableMultiModalAiHideBot"), backend.ecsSetting("calling", "multiModalAiBotId"),
                                                             backend.ecsSetting("messaging", "chatAgentCopilotBotIds"), backend.ecsSetting("extensibility", "enablePreconsentedBotAtMention")))
                }
                p.push(
                    at("@forms"), () => {}, pickRow("bot: Forms"), log("CMD", "forms"),
                    type("He"), log("CMD", "forms-He"), () => c().pickMentionForTest(0), picked("forms-He-Help"),
                    at("@forms"), () => {}, pickRow("bot: Forms"), () => c().pickMentionForTest(0), picked("forms-first"),
                    at("@forms"), () => {}, pickRow("bot: Forms"), type("Your"), log("CMD", "forms-Your"),
                    type("&nbsp;"), log("CMD", "forms-Your_"),
                    at("@forms"), () => {}, pickRow("bot: Forms"), type("Your"), type("q"), log("CMD", "forms-Yourq"),
                    at("@forms"), () => {}, pickRow("bot: Forms"), type("&nbsp;"), log("CMD", "forms-space"),
                    at("@surv"), () => {}, pickRow("bot: SurveyMonkey"), log("CMD", "surveymonkey"), picked("surveymonkey"),
                    // TASK-0436: no bot in the test tenant has a
                    // configuration, so a synthetic one (never asked: its
                    // configuration has no fetchTask and no page) is added
                    // to the team's bots; its menu ends with Teams'
                    // Settings, kept whatever is typed, and picking it puts
                    // nothing in the box (BOTCONFIG open ... none).
                    () => { var tb = c().teamBots; c().teamBots = { thread: tb.thread, at: Date.now(), bots: (tb.bots || []).concat([{ appId: "ost-task-0436", botId: "ost-task-0436-bot",
                            name: "OST Settings test bot", description: "A synthetic bot with a configuration", icon: "", state: "Installed",
                            commands: [{ title: "help", description: "Tips" }], configuration: { fetchTask: false } }]) } },
                    at("@ost settings"), () => {}, pickRow("bot: OST Settings test bot"), log("CMD", "configurable"),
                    type("zz"), log("CMD", "configurable-zz"), pickRow("command: Settings"), picked("configurable-settings"),
                    () => { c().clearForTest(); conversation.posting = false; harness.selectTestGroupChat() },
                    () => {}, () => {}, () => {}
                )
                for (const q of ["w", "c", "a"]) p.push(at("@" + q), () => {}, () => console.warn("MENTION chat", "@" + q, rows()))
                p.push(
                    at("@work"), () => {}, pickRow("bot: Workflows"), log("CMD", "workflows"), picked("workflows"),
                    () => { c().clearForTest(); console.warn("CMD done"); Qt.quit() }
                )
                plan = p
            }
            if (step < plan.length) plan[step++]()
        }
    }
    ]
}
