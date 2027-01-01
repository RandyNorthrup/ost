// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Window
import com.ost.desktop

// Profile picture, or initials in Teams' muted per-person colour when
// there is none.
Rectangle {
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    readonly property Theme th: theme
    property string name
    property int size: 32
    /// Whose picture: "me", a user MRI/object id, or "team:<group id>".
    /// Empty shows initials only.
    property string photoId: ""
    /// Teams draw teams as rounded squares, people as circles.
    property bool square: false
    /// A square's corner: 4 in lists, 2 in headers (as measured).
    property real squareRadius: root.th.radius
    /// A group chat without a picture: Teams' grey circle with people.
    property bool group: false
    /// A meeting's chat: Teams' #C5CBFA circle with the 16 px calendar
    /// glyph in brand (measured on winpc at 20 and 32 px).
    property bool meeting: false
    /// The meeting glyph: an event's or meeting's group chat (Teams'
    /// backroom-chat-icon) has the calendar with a lock.
    property string meetingIcon: "meeting-chat-20"
    /// The glyph's size: 16 in lists and cards, 32 (filling it) in the
    /// chat header.
    property int meetingGlyph: 16
    /// A phone number (a 4: person): Teams' picture for one, the Person 20
    /// glyph in white on mediumturquoise (#48D1CC), the glyph 20/32 of the
    /// avatar (its data: SVG has viewBox -6 -6 32 32), the same for every
    /// number and theme (read in Teams 26304's Calls app, 2026-11-29).
    property bool phone: false
    /// Teams take initials from the first two words of a team's name.
    property string initialsText: ""
    // The name the avatar draws from (TASK-0853): the one it's given, else
    // (none yet, or a caller's "?") the person's name as the session knows
    // it, looked up once. Never "?": Teams draws initials as soon as it has
    // the name, and its no-name person glyph until then.
    readonly property bool named: name.length > 0 && name !== "?"
    property string lookedUpName: ""
    readonly property string knownName: named ? name : lookedUpName
    // (What the session knows at once, for the first frame; a lookup only
    // once the bindings have settled and the avatar is still unnamed: a
    // profile card's avatar gets its id a moment before its name.)
    function lookUpName() {
        lookedUpName = !named && photoId.length > 0 && !phone ? Backends.core.knownPersonName(photoId) : ""
        if (!named && photoId.length > 0 && !phone && !lookedUpName) Qt.callLater(root.lookUpLater)
    }
    function lookUpLater() { if (!named && photoId.length > 0 && !phone && !lookedUpName) lookedUpName = Backends.core.personName(photoId) }
    Connections {
        target: Backends.core
        enabled: !root.named && root.photoId.length > 0 && root.lookedUpName.length === 0
        function onPersonNameReady(id, n) { if (id === root.photoId) root.lookedUpName = n }
    }
    // The picture is asked for at once, name or not: a person's cached
    // picture shows by their id alone, and is asked for again by name once
    // it's known (Teams draws the initials picture from it for people
    // without a photo).
    readonly property bool canAsk: !phone && photoId.length > 0
    property string photo: ""
    // (Whose the picture shown is: the same person asked for again by
    // another name, as a profile card's loaded name refines the one it
    // opened with, keeps their picture until the new one comes: no
    // initials between.)
    property string photoOwner: ""
    // The person and the name change one after the other (the chat header's,
    // as another chat opens): between the two, the next person goes by the
    // last one's name. The service draws a person without a photo from the
    // name, so it's asked once both have changed (TASK-1366); a kept picture
    // shows at once.
    // (Whether the picture shown is really this person's: one kept under a
    // name that wasn't theirs goes as soon as their name is there.)
    property bool photoTheirs: false
    property bool made: false
    function ask() {
        if (!made) return
        show(canAsk ? Backends.core.photoKept(photoId, knownName) : "", knownName.length === 0)
        Qt.callLater(root.askService)
    }
    function askService() { show(canAsk ? Backends.core.photoFor(photoId, knownName) : "", true) }
    function show(u, theirs) {
        // (A picture its caller gives without an id, as Group picture's
        // preview does, is theirs: never asked for nor cleared here.)
        if (!canAsk && photoOwner.length === 0) return
        if (!u && canAsk && photoTheirs && photoOwner === photoId && photo.length > 0 && !Backends.core.photoAbsent(photoId, knownName)) return
        photo = u; photoOwner = photoId; photoTheirs = theirs
    }
    Component.onCompleted: { lookUpName(); made = true; askService() }
    onPhotoIdChanged: { lookUpName(); ask() }
    onNameChanged: lookUpName()
    onKnownNameChanged: ask()
    onCanAskChanged: ask()
    // A picture that has come, or changed (a background refresh found a new
    // one; a group chat's members changed; your own picture was changed
    // from OST): its URL carries the file's version, so the new one decodes
    // fresh and replaces the old in the same frame, with no initials between.
    readonly property bool isSelf: photoId.length > 0 && (photoId === Backends.core.userMri || photoId === "me")
    Connections {
        target: Backends.core
        enabled: root.canAsk
        function onPhotoReady(id) { if (id === root.photoId) root.askService() }
    }
    /// Presence availability (Available, Busy, DoNotDisturb, Away,
    /// BeRightBack, Offline…); empty hides the badge.
    property string presence: ""
    /// Out of office (the badge's open / purple drawing).
    property bool outOfOffice: false
    /// What shows behind a picture (an agent's logo sits on Teams'
    /// NeutralBackground2).
    property color photoBackground: "transparent"
    /// Clicking opens the person's profile card (Teams does this for
    /// people's pictures in messages, the people pane and 1:1 headers).
    property bool opensProfile: false
    // Hovering opens the compact card (HoverCard), clicking the full one;
    // the person's name goes with it, so the card names them (and finds
    // their picture) at once.
    HoverHandler {
        enabled: root.opensProfile && root.photoId.indexOf("8:orgid:") === 0; cursorShape: Qt.PointingHandCursor
        onHoveredChanged: if (root.th.hoverCard) { if (hovered) { Backends.core.rememberPersonName(root.photoId, root.knownName); root.th.hoverCard.hoverEnter(root.photoId, root, root.knownName, root.presence) } else root.th.hoverCard.hoverLeave() }
    }
    TapHandler {
        gesturePolicy: TapHandler.ReleaseWithinBounds
        enabled: root.opensProfile && root.photoId.indexOf("8:orgid:") === 0
        onTapped: { if (root.th.hoverCard) root.th.hoverCard.close(); Backends.core.requestProfile(root.photoId, root.knownName, root.presence) }
    }
    width: size
    height: size
    radius: square ? squareRadius : size / 2
    /// Fluent's colourful avatar, as Teams' Fluent pickers draw people
    /// without a picture (Meeting options): the colour hashed from the name
    /// with Fluent's getHashCode over its 30 persona colours (Background2
    /// with Foreground2 initials, swapped in dark), the initials in Fluent's
    /// type ramp, one initial at 16 px. Read from Teams on winpc 2026-11-11.
    property bool colorful: false
    readonly property var fluentPalette: [
        ["#D69CA5", "#420610"], ["#EEACB2", "#6E0811"], ["#F1BBBC", "#751D1F"], ["#EFC4AD", "#712D09"], ["#FFDDB3", "#8F4E00"],
        ["#F9E2AE", "#835B00"], ["#ECDFA5", "#6C5700"], ["#E0CEA2", "#553E06"], ["#DDC3B0", "#50301A"], ["#BDD99B", "#294903"],
        ["#A8F0CD", "#00723B"], ["#9AD29A", "#063B06"], ["#A6E9ED", "#00666D"], ["#9BD9DB", "#02494C"], ["#94C8D4", "#00333F"],
        ["#A9D3F2", "#004377"], ["#9ABFDC", "#002C4E"], ["#C8D1FA", "#2C3C85"], ["#A3B2E8", "#001665"], ["#D2CCF8", "#3F3682"],
        ["#C6B1DE", "#341A51"], ["#D9A7E0", "#4C0D55"], ["#E6BFED", "#63276D"], ["#F7C0E3", "#80215D"], ["#ECA5D1", "#6B0043"],
        ["#D696C0", "#43002B"], ["#D7D4D4", "#444241"], ["#CECCCB", "#343231"], ["#CDD6D8", "#3B4447"], ["#BCC3C7", "#202427"]]
    readonly property var fluentColors: {
        let h = 0
        for (let i = knownName.length - 1; i >= 0; i--) {
            const ch = knownName.charCodeAt(i), shift = i % 8
            h ^= (ch << shift) + (ch >> (8 - shift))
        }
        const pair = fluentPalette[Math.abs(h) % fluentPalette.length]
        return [root.th.pick(pair[0], pair[1]), root.th.pick(pair[1], pair[0])]
    }
    readonly property var swatches: ["#E8C8CA", "#D6E6F7", "#DFF6DD", "#FCE4D6", "#E9E3F7", "#D4EDEB"]
    readonly property var inks: ["#751D1F", "#0F548C", "#0E700E", "#8A3707", "#5C2E91", "#00666D"]
    readonly property int hue: {
        let h = 0
        for (let i = 0; i < knownName.length; i++) h = (h * 31 + knownName.charCodeAt(i)) % 997
        return h % swatches.length
    }
    // High contrast (Teams, measured on winpc 2026-11-15): a person's or
    // group's picture inside a 2 px white ring, initials white on black, a
    // meeting's glyph white on black in a 0.67 px white ring.
    /// High contrast's white ring (Fluent's avatar); Teams' call stage
    /// draws its large pictures without one.
    property bool ring: true
    readonly property bool hc: root.th.highContrast && !square && ring
    readonly property real hcInset: hc && !meeting ? 2 : 0
    // Nothing to draw yet: no name and no picture (Fluent's avatar without a
    // name: its person icon on NeutralBackground6).
    readonly property bool unknown: !initialsText && !group && !meeting && !phone && initials(knownName) === ""
    /// What the avatar shows: "photo", "settling" (a cached picture being
    /// drawn: nothing over it), "initials", "unknown" (no name yet: the
    /// person glyph) or "glyph" (a group, meeting or phone number).
    readonly property string shows: picShown ? "photo" : photoSettling ? "settling" : (group || meeting || phone) ? "glyph" : unknown ? "unknown" : "initials"
    color: hc ? "#000000" : meeting ? "#C5CBFA" : phone ? "#48D1CC" : picShown || photoSettling ? photoBackground : group ? "#949494"
        : unknown ? root.th.pick("#E6E6E6", "#333333") : colorful ? fluentColors[0] : swatches[hue]
    border.color: hc ? "#FFFFFF" : "transparent"
    border.width: hc ? (meeting ? 0.67 : 2) : 0

    function initials(n) {
        // Fluent's getInitials drops anything in brackets first, so your
        // notes chat "{you} (You)" shows your own initials (Teams free:
        // "OST Personal 2 (You)" is O2), not "O(".
        const words = n.replace(/[([{<][^)\]}>]*[)\]}>]/g, " ").trim().split(/\s+/).filter(w => w.length > 0)
        // (No word at all: no initials, the no-name glyph; never "?".)
        if (words.length === 0) return ""
        if (words.length === 1) return words[0].substring(0, 2).toUpperCase()
        return words[0].charAt(0).toUpperCase() + words[words.length - 1].charAt(0).toUpperCase()
    }

    component AvatarPic: Item {
        property string phase: ""
    }

    // (Made only for an avatar with a picture: TASK-0484.)
    // The picture's phase: "shown", "settling" (a cached picture decoding
    // or being painted, a frame at most: neither initials nor their colour
    // show meanwhile) or "" (none, or it failed).
    readonly property string photoPhase: photoLoader.item ? (photoLoader.item as AvatarPic).phase : ""
    readonly property bool picShown: photoPhase === "shown"
    readonly property bool photoSettling: photoPhase === "settling"
    Loader {
        id: photoLoader
        anchors.fill: parent
        active: root.photo.length > 0
        // A person's or group chat's picture from OST's cache comes already
        // round (TASK-0853: ost_round_picture): a plain Image, decoded at
        // once, on the first frame on every renderer. Others (a team's
        // rounded square, a picture from elsewhere) are clipped on a canvas.
        sourceComponent: String(root.photo).indexOf(".round.png") >= 0 && !root.square ? roundPic : canvasPic
    }
    // What the canvas draws: a square avatar of a person (a group call's
    // faces, a call banner's backplate) the cached picture as it is, the
    // original beside its round copy (same key and version), not the round
    // one with its corners cut away.
    readonly property string canvasPhoto: square ? String(photo).replace(/\.round\.png(#|$)/, ".jpg$1") : photo
    Component {
        id: roundPic
        AvatarPic {
            phase: img.status === Image.Ready && img.visible ? "shown" : ""
            Image {
                id: img
                x: root.hcInset; y: root.hcInset
                width: root.width - 2 * root.hcInset; height: root.height - 2 * root.hcInset
                visible: !root.meeting
                source: root.photo
                asynchronous: false
                smooth: true
                mipmap: true
                fillMode: Image.Stretch
                // Decode at the avatar's resolution (sharp, and no full-size copies kept).
                sourceSize.width: Math.ceil(width * Math.max(1, Screen.devicePixelRatio))
                sourceSize.height: Math.ceil(height * Math.max(1, Screen.devicePixelRatio))
            }
        }
    }
    Component {
        id: canvasPic
        AvatarPic {
            id: canvasRoot
            phase: pic.shown ? "shown" : src.status !== Image.Error && src.status !== Image.Null && local ? "settling" : ""
            // The picture: loaded by a hidden Image, then drawn clipped to the
            // avatar's shape on a canvas (no shaders, so it looks the same on
            // every renderer).
            // A picture from OST's cache (every person's, team's and chat's:
            // file URLs) decodes at once, so it's on the first frame (a
            // restart, a profile card opening; TASK-0853); others in the
            // background.
            readonly property bool local: String(root.photo).indexOf("file:") === 0
            Image {
                id: src
                visible: false
                source: root.canvasPhoto
                asynchronous: !canvasRoot.local
                // Decode at the canvas' resolution (sharp, and no full-size copies kept).
                sourceSize.width: Math.ceil(pic.width * Math.max(1, Screen.devicePixelRatio))
                sourceSize.height: Math.ceil(pic.height * Math.max(1, Screen.devicePixelRatio))
                // The pixels reach the canvas a moment after Ready; paint again then.
                onStatusChanged: { pic.requestPaint(); if (status === Image.Ready && asynchronous) repaint.restart() }
            }
            // Until then the initials stay: a picture that has just loaded can't
            // be drawn yet, and Teams shows the initials until the picture is in
            // (a person just picked in Add members showed a blank circle).
            Timer { id: repaint; interval: 50; onTriggered: { pic.requestPaint(); pic.drawn = true } }
            Connections { target: root; function onPhotoChanged() { pic.drawn = false } }
            // Painted at twice the avatar's size and scaled down, so the picture
            // (often Teams' small initials image) stays sharp on scaled screens
            // where a canvas the avatar's size would be stretched and blurred. At a
            // device pixel ratio of 2 or more the canvas is already made at the
            // screen's ratio: no oversampling there (it was 4x the pixels again;
            // TASK-0484).
            Canvas {
                id: pic
                readonly property real oversample: Screen.devicePixelRatio >= 2 ? 1 : 2
                x: root.hcInset; y: root.hcInset
                width: (root.width - 2 * root.hcInset) * oversample; height: (root.height - 2 * root.hcInset) * oversample
                scale: 1 / oversample
                transformOrigin: Item.TopLeft
                smooth: true
                antialiasing: true
                visible: !root.meeting && root.photo.length > 0 && src.status === Image.Ready
                property bool drawn: false
                readonly property bool shown: visible && drawn
                onVisibleChanged: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.reset()
                    if (src.status !== Image.Ready) return
                    ctx.beginPath()
                    if (root.square) {
                        ctx.roundedRect(0, 0, width, height, root.squareRadius * oversample, root.squareRadius * oversample)
                    } else {
                        ctx.arc(width / 2, height / 2, width / 2, 0, 2 * Math.PI)
                    }
                    ctx.closePath()
                    ctx.clip()
                    ctx.drawImage(src, 0, 0, width, height)
                    // (A picture decoded at once is drawn now, in this frame.)
                    if (!src.asynchronous) drawn = true
                }
            }
        }
    }

    // The glyphs and the presence badge are made only when shown: an
    // avatar is made per message, row and person, and these hidden parts
    // were most of each (TASK-0484).
    Loader {
        active: root.meeting
        anchors.centerIn: parent
        sourceComponent: FluentIcon {
            name: root.meetingIcon; size: root.meetingGlyph
            color: root.hc ? "#FFFFFF" : "#5B5FC7"
        }
    }
    Loader {
        active: root.group && !root.meeting && !root.picShown
        anchors.centerIn: parent
        sourceComponent: FluentIcon {
            name: root.size > 24 ? "people-team-20" : "people-team-16"
            size: Math.round(root.size * 0.55)
            color: "white"
        }
    }
    Loader {
        active: root.phone && !root.meeting
        anchors.centerIn: parent
        sourceComponent: FluentIcon {
            name: "person-20"
            size: Math.round(root.size * 20 / 32)
            color: "#FFFFFF"
        }
    }
    // No name yet: Fluent's avatar icon (Person) in NeutralForeground3.
    Loader {
        active: root.unknown && !root.picShown && !root.photoSettling
        anchors.centerIn: parent
        sourceComponent: FluentIcon {
            name: "person-20"
            size: Math.round(root.size * 20 / 32)
            color: root.hc ? "#FFFFFF" : root.th.pick("#616161", "#ADADAD")
        }
    }
    Text {
        visible: !root.picShown && !root.photoSettling && !root.group && !root.meeting && !root.phone && !root.unknown
        anchors.centerIn: parent
        textFormat: Text.PlainText
        text: root.initialsText || (root.colorful && root.size <= 16 ? root.initials(root.knownName).charAt(0) : root.initials(root.knownName))
        color: root.hc ? "#FFFFFF" : root.colorful ? root.fluentColors[1] : root.inks[root.hue]
        font.family: root.th.font
        font.pixelSize: root.colorful ? (root.size <= 24 ? 10 : root.size <= 28 ? 12 : root.size <= 40 ? 14 : Math.round(root.size * 0.38)) : Math.round(root.size * 0.38)
        font.weight: Font.DemiBold
    }

    // Presence badge, flush with the avatar's bottom-right corner.
    Loader {
        id: badgeLoader
        readonly property int total: root.size >= 96 ? 28 : root.size >= 64 ? 20 : root.size >= 56 ? 16
            : root.size >= 40 ? 12 : root.size >= 28 ? 10 : 6
        active: root.presence.length > 0
        x: root.width - total; y: root.height - total
        sourceComponent: PresenceBadge {
            presence: root.presence
            total: badgeLoader.total
        }
        Binding { target: badgeLoader.item; property: "outOfOffice"; value: root.outOfOffice; when: badgeLoader.item !== null }
    }
}
