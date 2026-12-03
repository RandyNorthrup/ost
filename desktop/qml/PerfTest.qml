import QtQuick

// --perf-test (TASK-0458): times what loading feels like, from a cold
// start. --perf-t0=<epoch ms> is when the launch began (else when this
// loaded). Logs PERF lines:
//   PERF chatlist <ms since t0> chats <n>       the chat list first shown
//   PERF chat <i> "<name>" open <ms> since_t0 <ms>   a chat's messages shown
//   PERF channel "<team>/<channel>" open <ms> since_t0 <ms>
//   PERF done
// The chats are --perf-chats=<name>|<name>|… (~ for spaces; default the
// first three in the list other than the one open at start), the channel
// --perf-channel=<team>/<channel> (default the first team's first channel).
// Opens are 1.5 s apart, so one's follow-up requests don't slow the next.
// Quits at the end unless --perf-stay. Nothing is sent or changed.
Item {
    id: perf
    property var win
    visible: false

    function arg(name) {
        const a = Qt.application.arguments.find(x => x.startsWith(name + "="))
        return a ? a.slice(name.length + 1).replace(/~/g, " ") : ""
    }
    readonly property real t0: Number(arg("--perf-t0")) || Date.now()
    function since() { return Math.round(Date.now() - t0) }
    function log(...a) { console.warn("PERF", ...a) }

    property int phase: 0      // 0 chat list, 1 chats, 2 channel, 3 done
    property var targets: []
    property int index: 0
    property real openedAt: 0
    property string openId: ""
    property real nextAt: 0
    property int sinceOpen: 0

    function pickChats() {
        const chats = win.kChatList.chats
        const want = arg("--perf-chats").split("|").filter(s => s.length > 0)
        if (want.length > 0)
            return want.map(n => chats.find(c => c.name === n) || chats.find(c => (c.name || "").indexOf(n) >= 0)).filter(c => !!c)
        const open = win.kBackend.currentChatId
        return chats.filter(c => c.id !== open && !c.id.startsWith("48:")).slice(0, 3)
    }

    function pickChannel() {
        let teams = []
        try { teams = JSON.parse(win.kBackend.teamsJson || "[]") } catch (e) {}
        const spec = arg("--perf-channel").split("/")
        const team = spec.length === 2 ? teams.find(t => t.name === spec[0]) : teams.find(t => (t.channels || []).length > 0)
        if (!team) return null
        const ch = spec.length === 2 ? (team.channels || []).find(c => c.name === spec[1]) : team.channels[0]
        return ch ? { id: ch.id, name: team.name + "/" + ch.name } : null
    }

    function open(id, name) {
        openId = id
        openedAt = Date.now()
        win.kBackend.selectChat(id, name)
    }

    // Shown: the open chat's messages arrived (the list is "[]" from
    // selectChat until they do).
    function shown() {
        return win.kBackend.currentChatId === openId && (win.kBackend.messagesJson || "[]").length > 2
    }

    Timer {
        interval: 20; repeat: true
        running: !!perf.win && perf.phase < 3
        onTriggered: {
            const w = perf.win
            if (perf.phase === 0) {
                if (!w.kBackend.signedIn || w.kChatList.chats.length === 0) return
                perf.log("chatlist", perf.since(), "chats", w.kChatList.chats.length)
                perf.targets = perf.pickChats()
                perf.log("chats", JSON.stringify(perf.targets.map(c => c.name)))
                perf.phase = 1
                perf.nextAt = Date.now()
                return
            }
            if (perf.openId === "") {
                if (Date.now() < perf.nextAt) return
                if (perf.phase === 1 && perf.index < perf.targets.length) {
                    const c = perf.targets[perf.index]
                    perf.open(c.id, c.name)
                } else if (perf.phase === 1) {
                    perf.phase = 2
                } else if (perf.phase === 2) {
                    const ch = perf.pickChannel()
                    if (!ch) {
                        if (Date.now() - perf.nextAt > 30000) { perf.log("channel none"); perf.finish() }
                        return
                    }
                    perf.targets = [ch]
                    perf.open(ch.id, ch.name)
                }
                return
            }
            const took = Math.round(Date.now() - perf.openedAt)
            if (perf.shown() || took > 60000) {
                const what = perf.phase === 1 ? ["chat", perf.index, JSON.stringify(perf.targets[perf.index].name)]
                                              : ["channel", JSON.stringify(perf.targets[0].name)]
                perf.log(...what, perf.shown() ? "open" : "timeout", took, "since_t0", perf.since())
                perf.openId = ""
                perf.nextAt = Date.now() + 1500
                if (perf.phase === 1) perf.index++
                else perf.finish()
            }
        }
    }

    function finish() {
        phase = 3
        log("done")
        if (Qt.application.arguments.indexOf("--perf-stay") < 0) Qt.quit()
    }
}
