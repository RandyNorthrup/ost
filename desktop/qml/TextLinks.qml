// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import "key_press.mjs" as KeyPress

// The links inside a Text by keyboard (TASK-1359). Put it into the Text: each
// <a href="…"> becomes a Tab stop in the order of the words, with Fluent's
// outline on them, on every line a wrapped link is on. Enter or Space does what
// a click does (the Text's linkActivated). The mouse goes through to the Text.
// For a Text aligned to its top whose links go to different places: a link is
// found by where it goes.
Item {
    id: links
    /// The Text it lies in.
    readonly property Text text: parent as Text
    required property Theme th
    anchors.fill: parent

    /// The first link takes the focus.
    function focusFirst(reason) { const first = stops.itemAt(0); if (first) first.forceActiveFocus(reason) }

    /// Its links in order: [{href, name}].
    readonly property var found: {
        const re = /<a\s[^>]*href="([^"]*)"[^>]*>([^]*?)<\/a>/g, out = []
        for (let m; (m = re.exec(links.text.text)) !== null;) out.push({ href: m[1], name: links.plain(m[2]) })
        return out
    }
    /// Styled text as a screen reader reads it.
    function plain(styled) {
        return styled.replace(/<[^>]*>/g, "").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, "\"").replace(/&#39;/g, "'").replace(/&amp;/g, "&")
    }
    readonly property real lineHeight: links.text.lineCount > 0 ? links.text.contentHeight / links.text.lineCount : 0
    /// Where each link's words are, line by line: {href: [{x, y, width}]}.
    /// Text tells only what link is at a point, so each line is walked, while
    /// it is shown, and again when its links change (`found`).
    readonly property var places: {
        const out = {}, line = links.lineHeight
        if (!links.visible || !links.found.length || !(line > 0) || !(links.text.contentWidth > 0)) return out
        for (let y = 0; y < links.text.contentHeight - 1; y += line)
            for (let x = 0, on = ""; x <= links.width; x++) {
                const at = links.text.linkAt(x, y + line / 2)
                if (at && at !== on) (out[at] = out[at] || []).push({ x: x, y: y, width: 1 })
                else if (at) out[at][out[at].length - 1].width++
                on = at
            }
        return out
    }

    Repeater {
        id: stops
        model: links.found
        Item {
            id: stop
            required property var modelData
            readonly property var parts: links.places[stop.modelData.href] || []
            // (The box round all its parts is its place for a screen reader, as
            // a browser gives a wrapped link's.)
            x: Math.min(...stop.parts.map(p => p.x), links.width)
            y: stop.parts.length ? stop.parts[0].y : 0
            width: Math.max(0, ...stop.parts.map(p => p.x + p.width - stop.x))
            height: stop.parts.length ? stop.parts[stop.parts.length - 1].y + links.lineHeight - stop.y : 0
            function press() { links.text.linkActivated(stop.modelData.href) }
            activeFocusOnTab: true
            Keys.onReturnPressed: e => { if (KeyPress.acts(e)) stop.press() }
            Keys.onEnterPressed: e => { if (KeyPress.acts(e)) stop.press() }
            Keys.onSpacePressed: e => { if (KeyPress.acts(e)) stop.press() }
            Accessible.role: Accessible.Link
            Accessible.name: stop.modelData.name
            Accessible.onPressAction: stop.press()
            Repeater {
                model: stop.parts
                Rectangle {
                    required property var modelData
                    x: modelData.x - stop.x - 2; y: modelData.y - stop.y - 1
                    width: modelData.width + 4; height: links.lineHeight + 2; radius: 2
                    visible: stop.activeFocus
                    color: "transparent"
                    border.width: 2; border.color: links.th.focusRing(null)
                }
            }
        }
    }
}
