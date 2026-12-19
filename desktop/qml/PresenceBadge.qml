// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick

// Presence, as Fluent draws it in Teams: the presence icon (available
// check, away clock, busy, do not disturb, out of office, offline,
// unknown) at the badge size, on a white disc that shows through the
// icon's glyph, in Fluent's colours.
Item {
    id: badge
    property string presence: ""
    /// Out of office (Fluent's PresenceBadge `outOfOffice`): available is
    /// the open green check, busy an open red circle, do not disturb the
    /// open red bar, away and offline the purple out-of-office arrow.
    property bool outOfOffice: false
    /// Badge size: Fluent's 6, 10, 12, 16, 20 or 28 px.
    property int total: 10
    readonly property string p: presence.toLowerCase()
    // (Presence.qml's table; "blocked": someone you blocked, Teams free's
    // red blocked badge.)
    readonly property string baseKind: Presence.kinds[p] || "unknown"
    readonly property string kind: outOfOffice && (baseKind === "away" || baseKind === "offline") ? "oof" : baseKind
    readonly property color ink: kind === "available" ? theme.hc("#13A10E", "#FFFFFF") : kind === "away" ? theme.hc("#EAA300", "#FFFFFF")
        : (kind === "busy" || kind === "dnd" || kind === "blocked") ? theme.hc("#D13438", "#FFFFFF") : kind === "oof" ? theme.hc("#C239B3", "#FFFFFF") : theme.textSecondary
    readonly property int px: total <= 10 ? 10 : total <= 12 ? 12 : total <= 16 ? 16 : 20
    // Fluent's getIcon: out of office draws the regular (open) glyphs.
    readonly property string glyph: !outOfOffice ? "presence-" + kind + "-" + px
        : kind === "available" ? "presence-available-" + px + "-regular"
        : kind === "busy" ? "presence-unknown-" + px
        : kind === "dnd" ? "presence-dnd-" + px + "-regular"
        : "presence-" + kind + "-" + px
    visible: presence.length > 0
    width: total; height: total
    Rectangle {
        anchors.centerIn: parent
        width: badge.total; height: width; radius: width / 2
        color: theme.surface
    }
    FluentIcon {
        anchors.fill: parent
        size: badge.total
        name: badge.glyph
        color: badge.ink
    }
    Accessible.name: presence
}
