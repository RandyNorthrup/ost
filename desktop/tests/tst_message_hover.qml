// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtTest
import "../qml" as Ost
import "../qml/hover_bar.js" as HoverPlace

// The message hover bar's region and safe zone (TASK-0852), wired as
// Conversation.qml's message delegate wires them: the bubble's BubbleHover,
// the list's SafeZone and the tracker on the list, the bar end-aligned on
// the bubble's top edge over the message above (raised while it shows),
// shown while wanted (hovered, or held by the zone) or hovered itself, and
// held back while the zone holds another message's bar. Real mouse moves,
// offscreen (tools/ci/qml-tests.sh); each check is made right after the
// move, before any frame.
Item {
    id: root
    width: 900
    height: 300

    Ost.SafeZone { id: safeZone }
    /// The list's zone checks so far.
    property int checks: 0

    Item {
        id: list
        anchors.fill: parent
        // As Conversation's list: on only while the zone holds a bar
        // (counting its checks, for the test).
        HoverHandler {
            id: tracker
            enabled: safeZone.holding !== ""
            onPointChanged: { root.checks++; safeZone.track(point.scenePosition) }
        }
        Column {
            id: column
            y: 40
            width: parent.width
            Repeater {
                id: rows
                // Top to bottom: someone else's message, the next in their
                // group, then yours.
                model: [{ id: "a", mine: false }, { id: "b", mine: false }, { id: "c", mine: true }]
                Item {
                    id: row
                    required property var modelData
                    readonly property alias bar: bar
                    readonly property alias bubble: bubble
                    width: column.width
                    height: 60
                    z: bar.visible ? 2 : 1
                    Rectangle {
                        id: bubble
                        y: 12; width: 400; height: 40
                        x: row.modelData.mine ? row.width - 40 - width : 60
                        color: "#eeeeee"
                        Ost.BubbleHover {
                            id: msgHover
                            messageId: row.modelData.id
                            zone: safeZone
                            bar: bar
                        }
                    }
                    Rectangle {
                        id: bar
                        readonly property bool can: safeZone.holding === "" || safeZone.holding === row.modelData.id
                        readonly property bool wanted: can && (msgHover.hovered || safeZone.holding === row.modelData.id)
                        visible: can && (wanted || barHover.hovered)
                        width: 246; height: 32
                        y: bubble.y - height
                        x: HoverPlace.barX(bubble.x, bubble.width, width, row.width)
                        color: "white"
                        HoverHandler { id: barHover; blocking: true }
                    }
                }
            }
        }
    }

    TestCase {
        name: "MessageHover"
        when: windowShown

        function row(i) { return rows.itemAt(i) }
        function shown() { return [0, 1, 2].filter(i => row(i).bar.visible).map(i => row(i).modelData.id).join(",") }
        function park() { mouseMove(root, 5, 5); safeZone.end() }
        function init() { park() }
        // A point on the way from the bubble's top left (10, 3) to just
        // inside its bar's top left corner, 90 % along: over the message above.
        function towardsBar(r) {
            const p = r.bubble.mapToItem(root, 10, 3), q = r.bar.mapToItem(root, 4, 4)
            return Qt.point(p.x + 0.9 * (q.x - p.x), p.y + 0.9 * (q.y - p.y))
        }

        function test_bubble_shows_its_bar() {
            const b = row(1).bubble
            mouseMove(b, b.width / 2, b.height / 2)
            compare(shown(), "b")
        }

        function test_rest_of_row_shows_no_bar() {
            const r = row(1), b = r.bubble
            // Right of someone else's bubble, and left of yours.
            mouseMove(r, b.x + b.width + 100, b.y + b.height / 2)
            compare(shown(), "")
            const m = row(2)
            mouseMove(m, m.bubble.x - 100, m.bubble.y + m.bubble.height / 2)
            compare(shown(), "")
            // Between two bubbles.
            mouseMove(r, b.x + 20, b.y + b.height + 4)
            compare(shown(), "")
        }

        function test_moving_between_bubbles_switches_at_once() {
            const b = row(1).bubble, a = row(0).bubble
            mouseMove(b, b.width / 2, b.height / 2)
            compare(shown(), "b")
            // Up, straight from one bubble to the next: no wait.
            mouseMove(a, 30, a.height / 2)
            compare(shown(), "a")
            // And down again.
            mouseMove(b, 30, b.height / 2)
            compare(shown(), "b")
            const c = row(2).bubble
            mouseMove(c, c.width / 2, c.height / 2)
            compare(shown(), "c")
        }

        function test_no_zone_check_while_no_bar_is_held() {
            // Over bubbles and from one straight to another, away from their
            // bars, with no bar held by the zone: the list's check is off
            // and never runs (the bubbles only act as the pointer comes in
            // and goes out).
            const a = row(0).bubble, b = row(1).bubble, c = row(2).bubble
            root.checks = 0
            for (const [it, x, y] of [[b, 100, 20], [b, 200, 25], [b, 380, 30], [c, 50, 20], [c, 120, 25], [a, 300, 10], [a, 320, 12]]) {
                mouseMove(it, x, y)
                compare(safeZone.holding, "")
                compare(tracker.enabled, false)
            }
            compare(root.checks, 0)
            // While it holds one, the moves are checked.
            mouseMove(b, 10, 3)
            const t = towardsBar(row(1))
            mouseMove(root, t.x, t.y)
            compare(safeZone.holding, "b")
            mouseMove(root, t.x + 2, t.y)
            verify(root.checks > 0)
        }

        function test_safe_zone_holds_the_bar_on_the_way_to_it() {
            const r = row(1), b = r.bubble, bar = r.bar
            // In at the bubble's top left, far from its bar (end-aligned).
            mouseMove(b, 10, 3)
            compare(shown(), "b")
            // Up and over towards the bar, across the message above: 90 %
            // of the way to just inside the bar's top left corner.
            const t = towardsBar(r)
            compare(row(0).bubble.contains(row(0).bubble.mapFromItem(root, t.x, t.y)), true, "over the message above")
            mouseMove(root, t.x, t.y)
            compare(shown(), "b")
            // Onto the bar: it stays, past the zone's 1.5 s.
            mouseMove(bar, bar.width / 2, bar.height / 2)
            compare(shown(), "b")
            wait(1600)
            compare(shown(), "b")
        }

        function test_leaving_the_zone_gives_the_message_above_its_bar() {
            const b = row(1).bubble, a = row(0).bubble
            mouseMove(b, 10, 3)
            compare(shown(), "b")
            // Straight up into the message above: not towards the bar.
            mouseMove(a, 10, a.height / 2)
            compare(shown(), "a")
            compare(safeZone.holding, "")
        }

        function test_the_zone_lets_go_after_its_timeout() {
            const r = row(1), b = r.bubble
            mouseMove(b, 10, 3)
            const t = towardsBar(r)
            mouseMove(root, t.x, t.y)
            compare(shown(), "b")
            // Still in the zone, but not moving on: Fluent's 1500 ms, and
            // the message under the pointer has its bar.
            tryCompare(safeZone, "holding", "", 2500)
            compare(shown(), "a")
        }
    }
}
