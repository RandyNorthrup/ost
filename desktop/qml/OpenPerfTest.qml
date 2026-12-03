import QtQuick

// --open-perf=<chat id>,<chat id>,… (TASK-0457): how long a conversation
// takes to open, from the pick to its messages on screen. Each round
// opens every chat in turn (the first round finds none loaded: cold; the
// later ones reopen them: warm), waiting until its messages show and the
// load has settled. --open-perf-rounds=<n> (default 2). Then, in the first
// chat, --open-perf-older=<n> (default 2) older pages are loaded as
// scrolling up does. OPENPERF lines (times and counts, never content);
// with RUST_LOG=ost_perf=debug the stages are logged too. Without ids it
// lists the chats (OPENPERF chat <index> <id> <kind>) and quits.
// Nothing is sent.
Item {
    id: root
    property var win
    readonly property var args: Qt.application.arguments
    function arg(k, d) { const a = args.find(x => x.startsWith("--" + k + "=")); return a ? a.slice(k.length + 3) : d }
    readonly property var ids: arg("open-perf", "").split(",").filter(s => s.length > 0)
    readonly property int rounds: Number(arg("open-perf-rounds", "2"))
    readonly property int olderPages: Number(arg("open-perf-older", "2"))
    property int round: 0
    property int at: 0
    property int phase: 0          // 0 pick, 1 wait for messages, 2 settle, 3 older pages, 4 done
    property double pickedAt: 0
    property double shownAt: 0
    property int shownCount: 0
    property int quiet: 0
    property int lastCount: -1
    property string lastJson: ""
    property int olderDone: 0
    property double olderAt: 0
    property int olderFrom: 0
    property var results: []
    Component.onCompleted: console.warn("OPENPERF loaded", ids.length, "chats", rounds, "rounds")

    // Messages on screen: the conversation's list has rows and a frame has
    // been drawn since.
    Connections {
        target: root.win
        function onFrameSwapped() {
            const c = root.win.kConversation
            if (root.phase === 1 && c.messages.length > 0 && c.chatId === root.ids[root.at]) {
                root.shownAt = Date.now()
                root.shownCount = c.messages.length
                console.warn("OPENPERF shown", "round", root.round, "chat", root.at, "ms", root.shownAt - root.pickedAt, "messages", root.shownCount)
                root.phase = 2
                root.quiet = 0
            } else if (root.phase === 3 && root.olderAt > 0 && c.messages.length > root.olderFrom) {
                console.warn("OPENPERF older", "page", root.olderDone, "ms", Date.now() - root.olderAt, "messages", root.olderFrom, "->", c.messages.length)
                root.olderAt = 0
            }
        }
    }

    Timer {
        running: root.win && root.win.backendReady && root.phase < 4
        interval: 250; repeat: true
        onTriggered: {
            const be = root.win.kBackend, c = root.win.kConversation
            if (root.ids.length === 0) {
                const chats = root.win.kChatList.chats
                for (let i = 0; i < chats.length; i++) console.warn("OPENPERF chat", i, chats[i].id, chats[i].kind || "", chats[i].isGroup ? "group" : "")
                const teams = be.teamsJson ? JSON.parse(be.teamsJson) : []
                for (const t of teams) for (const ch of (t.channels || [])) console.warn("OPENPERF channel", ch.id, ch.layout || "")
                root.phase = 4
                Qt.quit()
                return
            }
            if (root.phase === 0) {
                const id = root.ids[root.at]
                const cc = root.win.kChatList.chats.find(c => c.id === id)
                root.win.kRail.current = "chat"
                root.pickedAt = Date.now()
                root.lastCount = -1; root.lastJson = ""
                // As a click on its row does (the chat list's signal).
                root.win.kChatList.chatSelected(id, cc ? cc.name : "")
                root.phase = 1
            } else if (root.phase === 1) {
                if (Date.now() - root.pickedAt > 60000) { console.warn("OPENPERF timeout", "round", root.round, "chat", root.at); root.phase = 2 }
            } else if (root.phase === 2) {
                // Settled: the messages unchanged for 3 s (the load's
                // follow-ups, such as a refresh after cached ones, are in).
                const json = be.messagesJson
                if (json === root.lastJson) root.quiet++
                else { root.quiet = 0; root.lastJson = json }
                if (root.quiet < 12) return
                console.warn("OPENPERF settled", "round", root.round, "chat", root.at, "ms", Date.now() - root.pickedAt - 3000, "messages", c.messages.length, "older", be.messagesHasOlder)
                root.at++
                if (root.at >= root.ids.length) { root.at = 0; root.round++ }
                if (root.round >= root.rounds) {
                    root.phase = 3
                    root.at = 0
                    root.olderDone = 0
                    root.pickedAt = Date.now()
                    root.lastJson = ""
                    be.selectChat(root.ids[0], "")
                    root.quiet = -12
                    return
                }
                root.phase = 0
            } else if (root.phase === 3) {
                if (root.quiet < 0) { root.quiet++; return }
                if (root.olderAt > 0 && Date.now() - root.olderAt > 30000) { console.warn("OPENPERF older timeout"); root.olderAt = 0 }
                if (root.olderAt > 0 || be.messagesLoadingOlder) return
                if (root.olderDone >= root.olderPages || !be.messagesHasOlder) {
                    console.warn("OPENPERF done")
                    root.phase = 4
                    Qt.quit()
                    return
                }
                root.olderDone++
                root.olderFrom = c.messages.length
                root.olderAt = Date.now()
                be.loadOlderMessages()
                root.quiet = -12
            }
        }
    }
}
