import QtQuick
import QtQuick.Controls.Basic

// The work plan's set-up, opened by a day's work plan button while none of
// your work days has a location yet (Teams on the web, OST Test 3,
// 2026-12-10). 330 wide, white, radius 8, a beak on its left by the button
// (11.3 right of it, 2 under its top):
// - "Which days do you usually go to the office?" (14/600 #616161, centred
//   in 300 at 15) over your work days' chips: 40 x 38 ellipses every 52
//   from 41, a 1 px brand border and the day's letter (14 brand), filled
//   brand with a white letter once picked;
// - "I work fully remotely": a 16 px box (1 px #616161, radius 2; #4F52B2
//   with a white check when ticked) at 43, its label (14, #616161, #242424
//   ticked) at 67, 32 tall. Ticking it clears the days; picking a day
//   clears it.
// Nothing picked: the question at 53.5, the chips at 88.5, the box at
// 138.5, 200 tall. Fully remote: the question at 39, the chips at 74, the
// box at 124 and Set plan under it (186, its right edge at 315), 233 tall.
// A day picked: "Where are you usually in on office days?" (14/600 #616161,
// centred in 260 at 35) at 128 and the building box (300 x 32 at 17, 157:
// a #B3B3B3 underline, "Search for a building", a chevron at 287) over the
// box at 201, 248 tall; with a place picked, Set plan and Add more
// locations (32 tall at 263, 12 apart, right edge 315), 310 tall.
// The building list (300 wide, 2 under the box, radius 4): "No buildings
// found" (14 #242424, 32 tall at 4), a line, "Other Locations" (12/600
// #616161) at 49 and Office (a 28 px #EBF3FC circle with a #0078D4
// building at 32, the name 14 #242424 at 66, a check at 10 once picked)
// at 81, 42 tall; 127 tall.
// Add more locations turns it into a 350 x 502 review: Outlook's empty
// calendar picture (120 x 110 at 115, 15), "Where are you in on office
// days?" (16/600, centred in 320 at 15, 129), "Add locations and review
// your plan" (12, centred in 280 at 35, 155), then each work day in a
// 290 x 219 box at 30, 191 (1 px #D1D1D1, radius 8), 42 apart from 198: its
// letter (14 #616161) at 43, the place's glyph (18 brand) 8 after it and
// its place box (215 x 32, a #D1D1D1 underline, the name 14 #242424 at 12,
// a chevron at 190) 25 after that; Confirm (32 tall) at 455, right edge
// 320. A place box lists its place (checked) over "Other Locations" and
// the other one (Remote: a #CDEDF4 circle with a #005669 house), 215 x 135.
// Set plan saves the picked days as Office and the rest as Remote (fully
// remote: every day Remote); Confirm saves the review's places. No request
// goes out before either.
Popup {
    id: root
    /// Your recurring work days (the `recurringPlan` action's days).
    property var days: []
    /// The day the week starts on (0 Sunday), to order the chips.
    property int weekStart: 0
    /// Set plan or Confirm: {Monday: "Office", Tuesday: "Remote", …}.
    signal setPlan(var kinds)

    // (Picked weekday names, the fully remote box, whether a place was
    // picked, the review page and its places.)
    property var picked: ({})
    property bool remote: false
    property bool placeChosen: false
    property bool review: false
    property var kinds: ({})

    readonly property var dayNames: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"]
    /// The work days in week order: [{name, index}].
    readonly property var weekDays: (days || []).map(d => ({ name: d.day, index: dayNames.indexOf(d.day) }))
        .filter(d => d.index >= 0)
        .sort((a, b) => (a.index - weekStart + 7) % 7 - (b.index - weekStart + 7) % 7)
    readonly property bool anyPicked: Object.keys(picked).some(k => picked[k])
    readonly property bool blank: !anyPicked && !remote

    function letter(name) { return Qt.locale().standaloneDayName(dayNames.indexOf(name), Locale.NarrowFormat) }
    function openFor(item) {
        picked = ({}); remote = false; placeChosen = false; review = false; kinds = ({})
        const p = item.mapToItem(parent, 0, 0)
        x = Math.max(8, Math.min(parent.width - width - 8, p.x + item.width + 11.3))
        y = Math.max(8, Math.min(parent.height - 310 - 8, p.y + 2))
        open()
    }
    function toggleDay(name) {
        const p = Object.assign({}, picked)
        p[name] = !p[name]
        picked = p; remote = false
        if (!anyPicked) placeChosen = false
    }
    function toggleRemote() {
        remote = !remote
        if (remote) { picked = ({}); placeChosen = false }
    }
    /// The plan as the page 1 choices make it.
    function plannedKinds() {
        const k = {}
        for (const d of weekDays) k[d.name] = !remote && picked[d.name] ? "Office" : "Remote"
        return k
    }
    function save(k) { close(); setPlan(k) }
    // (Test hooks: the building list, and Office picked from it.)
    function openBuildingsForTest() { buildings.open() }
    function chooseOfficeForTest() { placeChosen = true; buildings.close() }
    function showReview() { kinds = plannedKinds(); review = true }

    width: review ? 350 : 330
    height: review ? 502 : blank ? 200 : remote ? 233 : !placeChosen ? 248 : 310
    padding: 0
    modal: false
    focus: true
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    background: Item {
        // (The beak: a 16 px square turned 45°, centred on the left edge.)
        Rectangle { x: -8; y: 8; width: 16; height: 16; rotation: 45; color: theme.menu; border.width: theme.highContrast ? 1 : 0; border.color: theme.text }
        FluentSurface { anchors.fill: parent; depth: 16; radius: 8; color: theme.menu }
    }

    // A text centred in a band.
    component Heading: Text {
        horizontalAlignment: Text.AlignHCenter
        textFormat: Text.PlainText; wrapMode: Text.WordWrap
        font.family: theme.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: theme.textSecondary
    }
    // Set plan, Confirm (filled) and Add more locations (outlined).
    component PlanButton: Rectangle {
        id: pb
        property string label
        property bool primary: true
        signal clicked()
        width: pbText.implicitWidth + 42; height: 32; radius: 2
        color: primary ? (pbTap.pressed ? theme.pick("#444791", "#444791", "#1AEBFF") : pbH.hovered ? theme.brandHover : theme.brandFill)
                       : (pbH.hovered ? theme.pick("#F5F5F5", "#3D3D3D", "#1AEBFF") : theme.menu)
        border.width: 1; border.color: primary ? color : theme.pick("#D1D1D1", "#666666", "#FFFFFF")
        Text {
            id: pbText
            anchors.centerIn: parent
            textFormat: Text.PlainText; text: pb.label
            font.family: theme.font; font.pixelSize: 14; font.weight: Font.DemiBold
            color: pb.primary ? theme.textOnBrand : theme.textSecondary
        }
        HoverHandler { id: pbH; cursorShape: Qt.PointingHandCursor }
        TapHandler { id: pbTap; onTapped: pb.clicked() }
        activeFocusOnTab: true
        Keys.onReturnPressed: clicked()
        Keys.onSpacePressed: clicked()
        Rectangle { visible: pb.activeFocus; anchors.fill: parent; anchors.margins: -3; radius: 4; color: "transparent"; border.width: 2; border.color: theme.text }
        Accessible.role: Accessible.Button
        Accessible.name: label
        Accessible.onPressAction: clicked()
    }
    // A place's round glyph (28 px) in the place lists.
    component PlaceGlyph: Rectangle {
        property string kind: "Office"
        width: 28; height: 28; radius: 14
        color: kind === "Office" ? theme.pick("#EBF3FC", "#082338", "#000000") : theme.pick("#CDEDF4", "#00333F", "#000000")
        FluentIcon {
            anchors.centerIn: parent; size: 16
            name: parent.kind === "Office" ? "building-16-filled" : "home-16-filled"
            color: parent.kind === "Office" ? theme.pick("#0078D4", "#479EF5", "#1AEBFF") : theme.pick("#005669", "#4CB4D0", "#1AEBFF")
        }
    }
    // A row of a place list: the check (once picked) at 10, the glyph at
    // 32 and the name at 66, 42 tall.
    component PlaceRow: Rectangle {
        id: pr
        property string kind: "Office"
        property bool checked: false
        property real glyphY: 6
        signal picked()
        height: 42; radius: 4
        color: prH.hovered || activeFocus ? theme.pick("#F5F5F5", "#3D3D3D", "#1AEBFF") : "transparent"
        FluentIcon { visible: pr.checked; x: 6; anchors.verticalCenter: parent.verticalCenter; name: "checkmark-16"; size: 16; color: theme.text }
        PlaceGlyph { x: 28; y: pr.glyphY; kind: pr.kind }
        Text {
            x: 62; anchors.verticalCenter: parent.verticalCenter
            textFormat: Text.PlainText; text: pr.kind === "Office" ? qsTr("Office") : qsTr("Remote")
            font.family: theme.font; font.pixelSize: 14; color: theme.text
        }
        HoverHandler { id: prH; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: pr.picked() }
        activeFocusOnTab: true
        Keys.onReturnPressed: picked()
        Keys.onSpacePressed: picked()
        Accessible.role: Accessible.ListItem
        Accessible.name: pr.kind === "Office" ? qsTr("Office") : qsTr("Remote")
        Accessible.selected: checked
        Accessible.onPressAction: picked()
    }
    // The building / place box: an underlined field with a chevron.
    component PlaceBox: Rectangle {
        id: box
        property string text
        property string placeholder
        signal activated()
        height: 32
        color: theme.menu
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: box.activeFocus ? theme.brand : theme.pick("#B3B3B3", "#8A8A8A", "#FFFFFF") }
        Text {
            x: 12; anchors.verticalCenter: parent.verticalCenter; width: parent.width - 48; elide: Text.ElideRight
            textFormat: Text.PlainText; text: box.text || box.placeholder
            font.family: theme.font; font.pixelSize: 14; color: box.text ? theme.text : theme.pick("#707070", "#ADADAD", "#FFFFFF")
        }
        FluentIcon { x: parent.width - 30; anchors.verticalCenter: parent.verticalCenter; name: "chevron-down-20"; size: 20; color: theme.textSecondary }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: box.activated() }
        activeFocusOnTab: true
        Keys.onReturnPressed: activated()
        Keys.onSpacePressed: activated()
        Keys.onDownPressed: activated()
        Accessible.role: Accessible.ComboBox
        Accessible.name: qsTr("List of buildings")
        Accessible.description: text
        Accessible.onPressAction: activated()
    }

    contentItem: Item {
        // ── page 1: which days ──────────────────────────────────────────
        Item {
            anchors.fill: parent
            visible: !root.review
            Heading {
                x: 15; y: root.blank ? 53.5 : 39; width: 300
                text: qsTr("Which days do you usually go to the office?")
            }
            Repeater {
                model: root.weekDays
                delegate: Rectangle {
                    id: chip
                    required property var modelData
                    required property int index
                    readonly property bool on: !!root.picked[modelData.name]
                    x: 41 + index * 52; y: root.blank ? 88.5 : 74
                    width: 40; height: 38; radius: 20
                    color: on ? theme.brand : chipH.hovered ? theme.brandTint : theme.menu
                    border.width: 1; border.color: theme.brand
                    Text {
                        anchors.centerIn: parent
                        textFormat: Text.PlainText; text: root.letter(chip.modelData.name)
                        font.family: theme.font; font.pixelSize: 14; color: chip.on ? theme.textOnBrand : theme.brand
                    }
                    HoverHandler { id: chipH; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: root.toggleDay(chip.modelData.name) }
                    activeFocusOnTab: true
                    Keys.onReturnPressed: root.toggleDay(modelData.name)
                    Keys.onSpacePressed: root.toggleDay(modelData.name)
                    Rectangle { visible: chip.activeFocus; anchors.fill: parent; anchors.margins: -3; radius: width / 2; color: "transparent"; border.width: 2; border.color: theme.text }
                    Accessible.role: Accessible.CheckBox
                    Accessible.name: Qt.locale().standaloneDayName(chip.modelData.index, Locale.LongFormat)
                    Accessible.checkable: true
                    Accessible.checked: on
                    Accessible.onToggleAction: root.toggleDay(modelData.name)
                    Accessible.onPressAction: root.toggleDay(modelData.name)
                }
            }
            Heading {
                visible: root.anyPicked
                x: 35; y: 128; width: 260
                text: qsTr("Where are you usually in on office days?")
            }
            PlaceBox {
                id: buildingBox
                visible: root.anyPicked
                x: 17; y: 157; width: 300
                text: root.placeChosen ? qsTr("Office") : ""
                placeholder: qsTr("Search for a building")
                onActivated: buildings.open()
                Popup {
                    id: buildings
                    y: buildingBox.height + 2; width: 300; height: 127
                    padding: 0
                    background: FluentSurface { depth: 16; radius: 4; color: theme.menu }
                    contentItem: Item {
                        Text {
                            x: 12; y: 4; height: 32; verticalAlignment: Text.AlignVCenter
                            textFormat: Text.PlainText; text: qsTr("No buildings found")
                            font.family: theme.font; font.pixelSize: 14; color: theme.text
                        }
                        Rectangle { x: 4; y: 42; width: 292; height: 1; color: theme.divider }
                        Text {
                            x: 12; y: 49; height: 32; verticalAlignment: Text.AlignVCenter
                            textFormat: Text.PlainText; text: qsTr("Other Locations")
                            font.family: theme.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: theme.textSecondary
                        }
                        PlaceRow {
                            x: 4; y: 81; width: 292
                            kind: "Office"; checked: root.placeChosen; glyphY: 8
                            onPicked: { root.placeChosen = true; buildings.close() }
                        }
                    }
                }
            }
            // I work fully remotely.
            Item {
                id: remoteRow
                x: 35; y: root.blank ? 138.5 : root.remote ? 124 : 201
                width: 170; height: 32
                Rectangle {
                    x: 8; y: 8; width: 16; height: 16; radius: 2
                    color: root.remote ? theme.pick("#4F52B2", "#7F85F5", "#1AEBFF") : "transparent"
                    border.width: 1; border.color: root.remote ? color : theme.textSecondary
                    FluentIcon { visible: root.remote; anchors.centerIn: parent; name: "checkmark-12"; size: 12; color: theme.textOnBrand }
                }
                Text {
                    x: 32; anchors.verticalCenter: parent.verticalCenter
                    textFormat: Text.PlainText; text: qsTr("I work fully remotely")
                    font.family: theme.font; font.pixelSize: 14; color: root.remote ? theme.text : theme.textSecondary
                }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.toggleRemote() }
                activeFocusOnTab: true
                Keys.onSpacePressed: root.toggleRemote()
                Rectangle { visible: remoteRow.activeFocus; x: 6; y: 6; width: 20; height: 20; radius: 3; color: "transparent"; border.width: 2; border.color: theme.text }
                Accessible.role: Accessible.CheckBox
                Accessible.name: qsTr("I work fully remotely")
                Accessible.checkable: true
                Accessible.checked: root.remote
                Accessible.onToggleAction: root.toggleRemote()
                Accessible.onPressAction: root.toggleRemote()
            }
            Row {
                visible: root.remote || root.placeChosen
                anchors.right: parent.right; anchors.rightMargin: 15
                y: root.remote ? 186 : 263
                spacing: 12
                PlanButton { label: qsTr("Set plan"); onClicked: root.save(root.plannedKinds()) }
                PlanButton { visible: !root.remote; primary: false; label: qsTr("Add more locations"); onClicked: root.showReview() }
            }
        }

        // ── page 2: review the plan ─────────────────────────────────────
        Item {
            anchors.fill: parent
            visible: root.review
            Image {
                x: 115; y: 15; width: 120; height: 110
                source: root.review ? "../assets/illustrations/empty-calendar-" + (theme.dark || theme.highContrast ? "d" : "l") + ".svg" : ""
                sourceSize: Qt.size(220, 220)
                fillMode: Image.PreserveAspectFit
                Accessible.ignored: true
            }
            Heading {
                x: 15; y: 129; width: 320
                font.pixelSize: 16
                text: qsTr("Where are you in on office days?")
            }
            Text {
                x: 35; y: 155; width: 280
                horizontalAlignment: Text.AlignHCenter
                textFormat: Text.PlainText; wrapMode: Text.WordWrap
                text: qsTr("Add locations and review your plan")
                font.family: theme.font; font.pixelSize: 12; color: theme.textSecondary
            }
            Rectangle {
                x: 30; y: 191; width: 290; height: 219; radius: 8
                color: "transparent"; border.width: 1; border.color: theme.pick("#D1D1D1", "#666666", "#FFFFFF")
                Flickable {
                    anchors.fill: parent; anchors.margins: 1
                    clip: true
                    contentHeight: reviewRows.height + 14
                    boundsBehavior: Flickable.StopAtBounds
                    Column {
                        id: reviewRows
                        y: 6
                        spacing: 10
                        Repeater {
                            model: root.review ? root.weekDays : []
                            delegate: Item {
                                id: rr
                                required property var modelData
                                readonly property string kind: root.kinds[modelData.name] || "Remote"
                                width: 288; height: 32
                                Text {
                                    id: rrLetter
                                    x: 12; y: 5
                                    textFormat: Text.PlainText; text: root.letter(rr.modelData.name)
                                    font.family: theme.font; font.pixelSize: 14; color: theme.textSecondary
                                }
                                FluentIcon {
                                    id: rrGlyph
                                    x: rrLetter.x + rrLetter.implicitWidth + 8; y: 5.5
                                    name: rr.kind === "Office" ? "building-20" : "home-20"; size: 18; color: theme.brand
                                }
                                PlaceBox {
                                    id: rrBox
                                    x: rrGlyph.x + 25; width: 215
                                    text: rr.kind === "Office" ? qsTr("Office") : qsTr("Remote")
                                    color: theme.menu
                                    onActivated: rrList.open()
                                    Accessible.name: qsTr("%1: list of buildings").arg(Qt.locale().standaloneDayName(rr.modelData.index, Locale.LongFormat))
                                    Popup {
                                        id: rrList
                                        y: rrBox.height + 2; width: 215; height: 135
                                        padding: 0
                                        background: FluentSurface { depth: 16; radius: 4; color: theme.menu }
                                        contentItem: Item {
                                            function pick(k) {
                                                const m = Object.assign({}, root.kinds)
                                                m[rr.modelData.name] = k
                                                root.kinds = m
                                                rrList.close()
                                            }
                                            PlaceRow { x: 4; y: 4; width: 207; kind: rr.kind; checked: true; onPicked: parent.pick(kind) }
                                            Rectangle { x: 4; y: 50; width: 207; height: 1; color: theme.divider }
                                            Text {
                                                x: 12; y: 57; height: 32; verticalAlignment: Text.AlignVCenter
                                                textFormat: Text.PlainText; text: qsTr("Other Locations")
                                                font.family: theme.font; font.pixelSize: 12; font.weight: Font.DemiBold; color: theme.textSecondary
                                            }
                                            PlaceRow { x: 4; y: 89; width: 207; glyphY: 8; kind: rr.kind === "Office" ? "Remote" : "Office"; onPicked: parent.pick(kind) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            PlanButton {
                anchors.right: parent.right; anchors.rightMargin: 30
                y: 455
                label: qsTr("Confirm")
                onClicked: root.save(root.kinds)
            }
        }
    }
}
