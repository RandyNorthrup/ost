// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls

// Teams' Add (chat-add-participant-popup, measured on winpc): add people
// to a group chat and choose how much of its history they see.
Popup {
    id: root
    // (Closed when a meeting's masking tightens: it lists the meeting's people and suggestions. TASK-0642.)
    property bool keepOnMasking: false
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    onAboutToShow: inside.active = true
    parent: Overlay.overlay
    modal: true; focus: true
    padding: 0
    width: 402
    height: buttonsTop + 31.3 + 16.7
    // Where the buttons are (the dialog's height follows them), and the
    // people picker, once the dialog's inside is made.
    property real buttonsTop: 0
    property var pickerRef: null
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 4; color: root.th.surface }
    Overlay.modal: Rectangle { color: "transparent" }

    /// MRIs already in the chat (not offered).
    property var members: []
    /// Teams' history choice: -1 none, 1 the past `days` days, 0 all.
    property int history: -1
    readonly property var histories: [{ v: -1, t: qsTr("Don't include chat history") }, { v: 1, t: qsTr("Include history from the past number of days:") }, { v: 0, t: qsTr("Include all chat history") }]
    property int days: 1
    /// people, and days as add_chat_members takes them (< 0 none, 0 all).
    signal accepted(var people, int days)

    function start() {
        if (pickerRef) pickerRef.reset()
        history = -1; days = 1
        open()
        pickerRef.focusField()
    }
    // What it shows, made when it first opens (TASK-0492).
    Loader {
        id: inside
        active: false
        width: root.availableWidth; height: root.availableHeight
        sourceComponent: Component {
            Item {
                width: root.availableWidth; height: root.availableHeight
                Component.onCompleted: root.pickerRef = picker
                Binding { target: root; property: "buttonsTop"; value: buttons.y }
                Text {
                    x: 16.7; y: 16.7; height: 20; verticalAlignment: Text.AlignVCenter
                    text: qsTr("Add")
                    font.family: root.th.font; font.pixelSize: 14; color: root.th.pick("#424242", "#D6D6D6", "#FFFFFF")
                }
                // The history choice: 12 px labels at 44.7, 20 apart; the chosen one
                // in the text colour, the others secondary.
                RovingColumn {
                    id: choices
                    x: 16.7; y: picker.y + picker.height + 4
                    // One stop, as radio buttons are: Tab lands on the chosen one, the arrows choose.
                    items: [choicesRep]
                    onCurrentChanged: {
                        const i = root.histories.findIndex((h, n) => choicesRep.itemAt(n) === current)
                        if (i >= 0) root.history = root.histories[i].v
                    }
                    Connections {
                        target: root
                        function onHistoryChanged() { choices.current = choicesRep.itemAt(root.histories.findIndex(h => h.v === root.history)) }
                    }
                    Repeater {
                        id: choicesRep
                        model: root.histories
                        Item {
                            id: historyChoice
                            required property var modelData
                            width: 368.7; height: 20
                            readonly property bool on: root.history === modelData.v
                            Rectangle {
                                x: 0; anchors.verticalCenter: parent.verticalCenter
                                width: 16; height: 16; radius: 8
                                color: "transparent"
                                border.color: parent.on ? root.th.brand : root.th.pick("#616161", "#ADADAD", "#FFFFFF"); border.width: 1
                                Rectangle { visible: historyChoice.on; anchors.centerIn: parent; width: 10; height: 10; radius: 5; color: root.th.brand }
                            }
                            Text {
                                id: label
                                x: 28; anchors.verticalCenter: parent.verticalCenter
                                textFormat: Text.PlainText
                                text: parent.modelData.t
                                font.family: root.th.font; font.pixelSize: 12
                                color: parent.on ? root.th.text : root.th.textSecondary
                            }
                            // The number of days (1 to 999), a small grey box.
                            Rectangle {
                                visible: parent.modelData.v === 1
                                x: label.x + label.implicitWidth + 4; anchors.verticalCenter: parent.verticalCenter
                                width: Math.max(20, daysField.implicitWidth + 8); height: 18.7; radius: 2
                                color: root.th.pick("#F0F0F0", "#2E2E2E", "#000000")
                                FieldLine {
                                    id: daysField
                                    th: root.th; label: qsTr("Include history from the past %n days.", "messaging:k1st1c5ls_mf", root.days)
                                    anchors.centerIn: parent
                                    text: String(root.days)
                                    validator: IntValidator { bottom: 1; top: 999 }
                                    font.pixelSize: 12; clip: false
                                    onTextEdited: { const n = parseInt(text); if (n >= 1 && n <= 999) { root.days = n; root.history = 1 } }
                                }
                            }
                            TapHandler { onTapped: root.history = parent.modelData.v }
                            FocusRing { th: root.th; radius: 4 }
                            Accessible.role: Accessible.RadioButton
                            Accessible.name: modelData.t
                            Accessible.checked: on
                            Accessible.onPressAction: root.history = modelData.v
                        }
                    }
                }
                Row {
                    id: buttons
                    x: 185.3; y: choices.y + choices.height + 16
                    spacing: 8
                    DialogStop { th: root.th; height: 31.3; label: qsTr("Cancel"); onClicked: root.close() }
                    DialogStop { th: root.th; height: 31.3; label: qsTr("Add"); primary: true; enabledState: picker.picked.length > 0; onClicked: root.finish() }
                }
                PeopleTagPicker {
                    id: picker
                    x: 16.7; y: 43.3 - 0.6
                    placeholder: qsTr("Enter a name, email, or tag")
                    exclude: root.members
                }
            }
        }
    }
    function finish() {
        const p = pickerRef.picked
        close()
        accepted(p, history === 1 ? days : history)
    }
    // Test hooks.
    function typeForTest(t) { pickerRef.typeForTest(t) }
    function pickFirstForTest() { pickerRef.pickFirstForTest() }
}
