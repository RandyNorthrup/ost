// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic

// Teams' meeting timer strip (More ▸ Timer; lazy-meeting-timer bundle,
// legacy layout as winpc draws it, measured 2026-11-09; spec: scratchpad
// timer/spec.md): under the bar, white with a 1 px #D1D1D1 line, 2 px
// above and below a 35 px row, 12 px in:
// - the countdown (24/32 semibold, brand; red once over time), the
//   "Timer controls" popover's trigger (padding 0 5, radius 8; hover
//   #F5F5F5, open #E0E0E0);
// - ▶/‖ (Start new timer / Pause timer / Resume timer; over time "Cancel
//   timer for everyone") and ↻ Reset timer (off while cancelled), 21.33 px,
//   10 apart;
// - the track (24 tall, radius 8, #EBEBEB): the time left as a lavender
//   (#C5CBFA) fill anchored right, turning red (#F1BBBC) near the end;
//   whole when the timer is off; "Paused" over 40 % black; over time red,
//   blinking three times, with "Time's up!" (#960B18).
// View-only (attendees) see the countdown and the track only.
// With a Facilitator agenda running, the agenda timer (AgendaTimerRow)
// shares the strip: Teams' "Switch view for me" (ChevronUpDown, 21.33 px,
// 10 in, 3 before the panels) picks Ad-hoc timer or Agenda timer, and the
// panels slide 35 px up or down (300 ms).
Rectangle {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    /// The meeting timer (callBackend.callTimerJson): {adhoc, lastEditMs,
    /// totalMs, skewMs, sequence, live}.
    property var info: null
    property bool viewOnly: false
    /// The agenda can be edited here (organizer or presenter with Copilot).
    property bool agendaEditable: false
    /// "adhoc" or "agenda": the panel showing.
    property string view: "adhoc"
    readonly property var agendaTimer: info && info.agenda ? info.agenda : null
    readonly property bool agendaActive: !!agendaTimer && agendaTimer.state !== "Cancelled"
        && (agendaTimer.sections || []).length > 0 && info.facilitator !== false
    readonly property bool showSwitcher: agendaActive
    readonly property string shownView: agendaActive ? view : "adhoc"
    signal cancelAgendaAsked()
    /// Ask for a change: start, pause, resume, reset, cancel,
    /// cancelOverTime, startWith (ms), add (minutes).
    signal action(string name, int arg)
    signal announce(string text)
    signal timeUp()
    readonly property var popupForTest: popover
    /// (close_popups.mjs)
    readonly property var morePopups: [switcherMenu, agendaRow]
    function openControls() { if (!viewOnly) popover.open() }
    function closeControls() { popover.close() }

    height: 40
    color: root.th.surface
    Rectangle { anchors.bottom: root.bottom; width: root.width; height: 1; color: root.th.pick("#D1D1D1", "#666666", "#000000") }

    readonly property var t: info && info.adhoc ? info.adhoc : ({ state: "Cancelled", remainingDuration: 300000 })
    readonly property string timerState: t.state || "Cancelled"
    readonly property real total: info ? Math.max(1, info.totalMs || 300000) : 300000
    readonly property real lastEdit: info && info.lastEditMs ? info.lastEditMs : 0
    readonly property real skew: info ? (info.skewMs || 0) : 0
    property real now: Date.now()
    Timer { interval: 100; repeat: true; running: root.visible && root.timerState === "InProgress"; onTriggered: root.now = Date.now() }
    readonly property real elapsed: (total - (t.remainingDuration || 0))
        + (timerState === "InProgress" && lastEdit > 0 ? Math.max(0, now - lastEdit - skew) : 0)
    readonly property real remaining: total - elapsed
    readonly property bool overTime: (timerState === "InProgress" || timerState === "Paused") && elapsed >= total
    readonly property bool cancelled: timerState === "Cancelled"

    // Teams' countdown text (zs): seconds rounded up while counting down,
    // toward zero over time; at most 99:59.
    function clock(r) {
        const neg = r <= -1000
        let m = Math.floor(Math.abs(r) / 60000)
        let s = Math.abs(Math.ceil((r % 60000) / 1000))
        if (s === 60) { m += 1; s = 0 }
        if (neg && (m > 99 || (m === 99 && s > 59))) { m = 99; s = 59 }
        return (neg ? "-" : "") + (m < 10 ? "0" : "") + m + ":" + (s < 10 ? "0" : "") + s
    }
    function spoken(ms) {
        if (ms <= 0) return qsTr("%1 sec").arg(0)
        const ts = Math.ceil(ms / 1000), m = Math.floor(ts / 60), s = ts % 60
        return m === 0 ? qsTr("%1 sec").arg(s) : s === 0 ? qsTr("%1 min").arg(m) : qsTr("%1 min, %2 sec").arg(m).arg(s)
    }
    readonly property string display: cancelled ? clock(total) : clock(remaining)

    // Screen-reader thresholds while it runs (10, 5, 1 min, 10 s left).
    property var spokenMarks: Object.create(null)
    onRemainingChanged: {
        if (timerState !== "InProgress") return
        if (remaining > 610000) { spokenMarks = ({}); return }
        const marks = [[600000, qsTr("10 minutes remaining.")], [300000, qsTr("5 minutes remaining.")],
                       [60000, qsTr("1 minute remaining.")], [10000, qsTr("10 seconds remaining.")]]
        for (const [at, text] of marks)
            if (remaining <= at && remaining > at - 1000 && !spokenMarks[at]) { spokenMarks[at] = true; announce(text) }
    }
    onTimerStateChanged: if (timerState !== "InProgress") spokenMarks = ({})
    // Out of time: Teams plays its chime and says so, once.
    onOverTimeChanged: if (overTime) { announce(qsTr("Timer has run out of time.")); timeUp(); timeUpPulse.restart() }

    component ActionButton: Rectangle {
        id: ab
        property string icon
        property string tip
        property bool on: true
        signal clicked()
        width: 21.33; height: 21.33; radius: 4
        color: "transparent"
        FluentIcon {
            anchors.centerIn: parent; size: 20
            name: ab.icon + (abh.hovered && ab.on ? "-filled" : "")
            color: !ab.on ? root.th.disabled : abh.hovered ? root.th.brand : root.th.textStrong
        }
        HoverHandler { id: abh; cursorShape: ab.on ? Qt.PointingHandCursor : Qt.ArrowCursor }
        TapHandler { enabled: ab.on; onTapped: ab.clicked() }
        ToolTip.visible: abh.hovered && ab.on
        ToolTip.delay: 250
        ToolTip.text: ab.tip
        Accessible.role: Accessible.Button
        Accessible.name: ab.tip
    }

    // Switch view for me.
    Rectangle {
        id: switcher
        visible: root.showSwitcher
        x: 10; y: 2 + (35 - height) / 2
        width: 21.33; height: 21.33; radius: 4
        color: switcherMenu.opened ? root.th.pick("#E0E0E0", "#1F1F1F", "#1AEBFF") : "transparent"
        FluentIcon {
            anchors.centerIn: parent; size: 20
            name: "chevron-up-down-20" + (swh.hovered ? "-filled" : "")
            color: root.th.onFill(switcher, swh.hovered ? root.th.brand : root.th.textStrong)
        }
        HoverHandler { id: swh; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: switcherMenu.opened ? switcherMenu.close() : switcherMenu.open() }
        ToolTip.visible: swh.hovered && !switcherMenu.opened
        ToolTip.delay: 500
        ToolTip.text: qsTr("Switch view for me")
        Accessible.role: Accessible.ButtonMenu
        Accessible.name: qsTr("Switch view for me")
        MenuPopup {
            id: switcherMenu
            y: switcher.height + 4
            items: [
                { label: qsTr("Ad-hoc timer"), icon: "timer-20", endCheck: root.shownView === "adhoc" },
                { label: qsTr("Agenda timer"), icon: "calendar-agenda-20", endCheck: root.shownView === "agenda" }
            ]
            onPicked: i => root.view = i === 0 ? "adhoc" : "agenda"
        }
    }

    Item {
        id: slide
        x: root.showSwitcher ? switcher.x + switcher.width + 3 : 10
        y: 2; width: root.width - x - 10; height: 35
        clip: true
    Item {
        id: panels
        width: slide.width; height: 70
        y: root.shownView === "agenda" ? -35 : 0
        Behavior on y { NumberAnimation { duration: 300; easing.type: Easing.InOutQuad } }
    AgendaTimerRow {
        id: agendaRow
        x: 2; y: 35; width: panels.width - 4
        visible: root.agendaActive
        agenda: root.agendaTimer
        lastEdit: root.info && root.info.agendaLastEditMs ? root.info.agendaLastEditMs : 0
        skew: root.skew
        viewOnly: !root.agendaEditable
        addAvailable: root.info ? (root.info.addAvailable || 0) : 0
        onAnnounce: text => root.announce(text)
        onCancelAsked: root.cancelAgendaAsked()
    }
    Row {
        id: controls
        x: 2; y: 0; height: 35
        spacing: 10
        // The countdown: the popover's trigger for controllers.
        Rectangle {
            id: trigger
            anchors.verticalCenter: parent.verticalCenter
            width: clockText.implicitWidth + 10; height: 32; radius: 8
            color: root.viewOnly ? "transparent" : popover.opened ? root.th.pick("#E0E0E0", "#1F1F1F", "#1AEBFF")
                 : th.hovered ? root.th.pick("#F5F5F5", "#333333", "#1AEBFF") : "transparent"
            Text {
                id: clockText
                x: 5; anchors.verticalCenter: parent.verticalCenter
                textFormat: Text.PlainText
                text: root.display
                font.family: root.th.font; font.pixelSize: 24; font.weight: Font.DemiBold
                font.features: { "tnum": 1 }
                color: root.th.onFill(trigger, root.overTime ? root.th.pick("#B10E1C", "#DC626D", "#FFFFFF") : root.th.pick("#5B5FC7", "#7F85F5", "#FFFFFF"))
            }
            HoverHandler { id: th; enabled: !root.viewOnly; cursorShape: Qt.PointingHandCursor }
            TapHandler { enabled: !root.viewOnly; onTapped: popover.opened ? popover.close() : popover.open() }
            ToolTip.visible: th.hovered && !popover.opened
            ToolTip.delay: 250
            ToolTip.text: qsTr("Timer controls")
            Accessible.role: root.viewOnly ? Accessible.StaticText : Accessible.Button
            // Teams writes ", … remaining" in English after its translated
            // label (lazy-meeting-timer: `${label}, ${time} remaining`).
            Accessible.name: root.viewOnly ? root.display
                : root.cancelled ? qsTr("Timer controls") : qsTr("Timer controls") + ", " + root.spoken(root.remaining) + " remaining"
        }
        Item {
            visible: !root.viewOnly
            width: 52.67; height: parent.height
            ActionButton {
                y: 6.83
                icon: root.overTime ? "dismiss-square-20" : root.timerState === "InProgress" ? "pause-20" : "play-20"
                tip: root.overTime ? qsTr("Cancel timer for everyone") : root.timerState === "InProgress" ? qsTr("Pause timer")
                    : root.timerState === "Paused" ? qsTr("Resume timer") : qsTr("Start new timer")
                onClicked: {
                    if (root.overTime) root.action("cancelOverTime", 0)
                    else if (root.timerState === "InProgress") root.action("pause", 0)
                    else if (root.timerState === "Paused") root.action("resume", 0)
                    else root.action("start", 0)
                }
            }
            ActionButton {
                x: 31.34; y: 6.83
                icon: "arrow-clockwise-20"; tip: qsTr("Reset timer")
                on: !root.cancelled
                onClicked: root.action("reset", 0)
            }
        }
    }

    // The track: what's left of the timer.
    Rectangle {
        id: track
        x: controls.x + controls.width + 10; y: 5.5
        width: panels.width - x - 2; height: 24; radius: 8
        color: root.th.pick("#EBEBEB", "#0A0A0A", "#000000")
        clip: true
        readonly property color progress: root.th.pick("#C5CBFA", "#7579EB")
        readonly property color red: root.th.pick("#F1BBBC", "#D13438")
        readonly property real f: root.cancelled ? 0 : Math.max(0, Math.min(1, root.elapsed / root.total))
        // Running or paused: the part left, from the right edge, its colour
        // sliding to red over the last stretch (Teams' 200 % gradient).
        Item {
            visible: !root.overTime
            x: track.width * track.f; width: track.width - x; height: parent.height
            clip: true
            Rectangle {
                x: -track.width * track.f; width: track.width * 2; height: parent.height
                gradient: Gradient {
                    orientation: Gradient.Horizontal
                    GradientStop { position: 0.8; color: track.progress }
                    GradientStop { position: 1.0; color: root.cancelled ? track.progress : track.red }
                }
            }
        }
        // Over time: red, growing back to full width, then blinking.
        Rectangle {
            id: overFill
            visible: root.overTime
            anchors.right: parent.right
            width: track.width; height: parent.height
            color: track.red
        }
        SequentialAnimation {
            id: timeUpPulse
            NumberAnimation { target: overFill; property: "width"; from: 0; to: track.width; duration: 400 }
            SequentialAnimation {
                loops: 3
                NumberAnimation { target: overFill; property: "opacity"; from: 1; to: 0.2; duration: 500 }
                NumberAnimation { target: overFill; property: "opacity"; from: 0.2; to: 1; duration: 500 }
            }
        }
        // Paused (not over time): 40 % black and "Paused".
        Rectangle {
            id: hcFill1
            visible: root.timerState === "Paused" && !root.overTime
            anchors.fill: parent; radius: 8
            color: root.th.pick(Qt.rgba(0, 0, 0, 0.4), Qt.rgba(0, 0, 0, 0.5))
            Text {
                anchors.centerIn: parent
                text: qsTr("Paused")
                font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                color: root.th.onFill(hcFill1, "white")
            }
        }
        Text {
            visible: root.overTime
            anchors.centerIn: parent
            text: qsTr("Time's up!")
            font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
            color: root.th.onFill(hcFill1, root.th.pick("#960B18", root.th.text))
        }
        HoverHandler { id: trackHover }
        ToolTip.visible: trackHover.hovered
        ToolTip.delay: 500
        ToolTip.text: {
            const m = Math.round(root.total / 60000)
            return qsTr("%1 min").arg(root.total < 60000 ? "<1" : Math.min(999, m))
        }
    }

    }
    }

    // "Timer controls": 180 wide inside Fluent's popover padding, a grid
    // 10 apart: the time (read-only "mm : ss", or minutes and seconds to
    // edit), "+1 min", "+5 min", "+10 min", then the secondary button
    // (Cancel timer / Undo) and the primary (Edit / Start).
    Popup {
        id: popover
        // (No meeting's people: a timer; what is typed in it stays when a
        // meeting's masking tightens. TASK-0642.)
        property bool keepOnMasking: true
        parent: trigger
        x: 0; y: trigger.height
        padding: 16.67
        width: 213.33
        background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }
        property bool editing: false
        property int minutes: 5
        property int seconds: 0
        function fill(ms) {
            const ts = Math.ceil(Math.max(0, ms) / 1000)
            minutes = Math.min(99, Math.floor(ts / 60)); seconds = ts % 60
        }
        function enterEdit() {
            fill(root.overTime ? root.total : root.remaining)
            editing = true
            root.announce(qsTr("You are now in edit mode. You can modify the timer settings."))
        }
        // Cancelled: set a new one (last length, else 5:00); running or
        // paused: show the time left.
        onAboutToShow: {
            if (root.cancelled) { fill(root.total); editing = true }
            else editing = false
        }
        Connections {
            target: root
            function onTimerStateChanged() {
                if (root.cancelled) { popover.fill(root.total); popover.editing = true }
                else { popover.editing = false; popover.close() }
            }
        }
        readonly property int inputMs: (minutes * 60 + seconds) * 1000
        function addMinutes(n) {
            if (editing) {
                const ms = Math.min(5999000, inputMs + n * 60000)
                fill(ms)
                root.announce(qsTr("Timer set to %1").arg(root.spoken(ms)))
                return
            }
            root.action("add", n)
            root.announce(n === 1 ? qsTr("Added 1 minute to the timer.") : qsTr("Added %1 minutes to the timer.").arg(n))
            close()
        }
        function canAdd(n) {
            if (editing) return inputMs + n * 60000 <= 5999000
            if (root.overTime) return true
            return (root.cancelled ? root.total : root.remaining) + n * 60000 <= 5999000
        }

        contentItem: Column {
            spacing: 10
            width: 180
            // The time.
            Item {
                width: 180; height: 45
                Rectangle {
                    visible: !popover.editing
                    x: 2; width: 176; height: 45; radius: 8
                    color: "transparent"
                    Text {
                        anchors.centerIn: parent
                        textFormat: Text.PlainText
                        text: { const c = root.display.replace(":", " : "); return c }
                        font.family: root.th.font; font.pixelSize: 32; font.weight: Font.DemiBold
                        font.features: { "tnum": 1, "case": 1 }
                        color: root.overTime ? root.th.pick("#B10E1C", "#DC626D", "#FFFFFF") : root.th.pick("#5B5FC7", "#7F85F5", "#FFFFFF")
                    }
                    Accessible.role: Accessible.StaticText
                    Accessible.name: root.spoken(root.remaining)
                }
                Row {
                    visible: popover.editing
                    x: 14.13; y: 1.16
                    TimerSpin { id: minutesSpin; value: popover.minutes; max: 99; label: qsTr("Minutes"); tip: qsTr("Adjust minutes for new timer")
                                onEdited: v => { popover.minutes = v; root.announce(qsTr("Timer set to %1").arg(root.spoken(popover.inputMs))) } }
                    Text {
                        width: 11.72; height: 42.67; verticalAlignment: Text.AlignVCenter; horizontalAlignment: Text.AlignHCenter
                        text: ":"; font.family: root.th.font; font.pixelSize: 32; font.weight: Font.DemiBold; color: root.th.text
                    }
                    TimerSpin { value: popover.seconds; max: 59; label: qsTr("Seconds"); tip: qsTr("Adjust seconds for new timer")
                                onEdited: v => { popover.seconds = v; root.announce(qsTr("Timer set to %1").arg(root.spoken(popover.inputMs))) } }
                }
            }
            // Add time.
            Item {
                width: 180; height: 23.33
                Repeater {
                    model: [1, 5, 10]
                    Rectangle {
                        id: addBtn
                        required property int modelData
                        required property int index
                        readonly property bool on: popover.canAdd(modelData)
                        width: addText.implicitWidth + 8; height: 23.33; radius: 4
                        x: index === 0 ? -0.23 : index === 1 ? (180 - width) / 2 - 0.77 : 180 - width + 0.23
                        color: addHover.hovered && on ? root.th.menuHover : "transparent"
                        Text {
                            id: addText
                            anchors.centerIn: parent
                            textFormat: Text.PlainText
                            text: qsTr("+%1 min").arg(addBtn.modelData)
                            font.family: root.th.font; font.pixelSize: 12
                            color: root.th.onFill(addBtn, addBtn.on ? root.th.textStrong : root.th.disabled)
                        }
                        HoverHandler { id: addHover; cursorShape: addBtn.on ? Qt.PointingHandCursor : Qt.ArrowCursor }
                        TapHandler { enabled: addBtn.on; onTapped: popover.addMinutes(addBtn.modelData) }
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("+%1 min").arg(addBtn.modelData)
                    }
                }
            }
            // Footer.
            Item {
                width: 180; height: 31.33
                component FooterButton: Rectangle {
                    id: fb
                    property string label
                    property bool primary: false
                    property bool on: true
                    signal clicked()
                    width: fbText.implicitWidth + 15; height: 31.33; radius: 4
                    color: !on ? root.th.hc(root.th.bgDisabled, root.th.hcHighlight) : primary ? (fbh.hovered ? root.th.brandHover : root.th.brandFill)
                         : (fbh.hovered ? root.th.menuHover : root.th.surface)
                    border.color: primary || !on ? "transparent" : root.th.stroke; border.width: 0.67
                    Text {
                        id: fbText
                        anchors.centerIn: parent
                        textFormat: Text.PlainText
                        text: fb.label
                        font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
                        color: root.th.onFill(fb, !fb.on ? root.th.disabled : fb.primary ? root.th.textOnBrand : root.th.text)
                    }
                    HoverHandler { id: fbh; cursorShape: fb.on ? Qt.PointingHandCursor : Qt.ArrowCursor }
                    TapHandler { enabled: fb.on; onTapped: fb.clicked() }
                    Accessible.role: Accessible.Button
                    Accessible.name: fb.label
                }
                FooterButton {
                    label: root.cancelled || !popover.editing ? qsTr("Cancel timer") : qsTr("Undo")
                    on: !root.cancelled
                    onClicked: {
                        if (popover.editing) {
                            popover.editing = false
                            root.announce(qsTr("You have exited edit mode."))
                        } else {
                            root.action("cancel", 0)
                            root.announce(qsTr("Timer has been ended."))
                            popover.close()
                        }
                    }
                }
                FooterButton {
                    anchors.right: parent.right
                    primary: true
                    label: popover.editing || root.cancelled ? qsTr("Start") : qsTr("Edit")
                    on: !(popover.editing && popover.inputMs === 0)
                    onClicked: {
                        if (popover.editing || root.cancelled) {
                            root.action("startWith", popover.inputMs)
                            popover.editing = false
                            root.announce(qsTr("You have exited edit mode."))

                        } else popover.enterEdit()
                    }
                }
            }
        }
    }
    function startForTest(ms) { root.action("startWith", ms) }
    function agendaRowForTest() { return agendaRow }
}
