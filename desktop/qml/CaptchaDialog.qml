// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtMultimedia


// Teams' join CAPTCHA (calling-app "HIP-Captcha" dialog, TASK-0625):
// "Verify you're a real person", the challenge (a picture, or a recording
// with its play button), the box for the answer, "Verify with audio
// instead" / "Verify with an image instead" (ECS
// enableMeetingJoinCaptchaAudio), then Submit and Refresh. Close (or
// Escape) cancels the join. The challenge comes from
// callBackend.fetchPrejoinCaptcha. Its size follows OST's Fluent dialogs;
// not measured against Teams (the test tenant's meetings don't ask).
Popup {
    id: root
    /// The window's theme and call backend (its creator passes them in).
    property Theme th
    property var calls: null
    parent: Overlay.overlay
    modal: true; focus: true
    padding: 0
    width: Math.min(480, parent ? parent.width - 32 : 480)
    height: content.implicitHeight + 49.33
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
    Overlay.modal: Rectangle { color: root.th.dialogScrim }
    /// {loading, error, dataUrl, kind} from callBackend.prejoinCaptchaJson.
    readonly property var captcha: root.calls.prejoinCaptchaJson ? JSON.parse(root.calls.prejoinCaptchaJson) : ({})
    readonly property bool audio: captcha.kind === "Audio"
    readonly property bool ready: !captcha.loading && !captcha.error && !!captcha.dataUrl
    property bool submitted: false
    // (No meeting's people, and closing it cancels the join: it stays when
    // a meeting's masking tightens; TASK-0642.)
    property bool keepOnMasking: true
    signal submit(string solution)
    signal cancelled()
    onClosed: if (!submitted) cancelled()
    function show(kind) { submitted = false; field.text = ""; root.calls.fetchPrejoinCaptcha(kind || "Visual"); open(); field.forceActiveFocus() }
    function send() { if (!field.text.trim() || !ready) return; submitted = true; close(); submit(field.text.trim()) }

    Column {
        id: content
        x: 24.67; y: 24.67; width: root.width - 49.33
        spacing: 12
        Item {
            width: parent.width; height: 31.33
            Text {
                width: parent.width - 40; height: parent.height
                verticalAlignment: Text.AlignVCenter
                text: qsTr("Verify you're a real person")
                font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold
                color: root.th.text
                Accessible.role: Accessible.Heading
                Accessible.name: text
            }
            KeyStop {
                id: closeStop
                th: root.th; label: qsTr("Close")
                anchors.right: parent.right; width: 32; height: 31.33; radius: 4
                color: hovered ? root.th.menuHover : "transparent"
                onClicked: root.close()
                FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: root.th.onFill(closeStop, root.th.textStrong) }
            }
        }
        Text {
            width: parent.width
            wrapMode: Text.Wrap
            text: root.audio ? qsTr("Click the play button to hear a short audio clip. Then enter the words you hear into the box below, in any order. Use of capitals and spaces is optional.")
                             : qsTr("Type the characters you see")
            font.family: root.th.font; font.pixelSize: 14
            color: root.th.text
        }
        // The challenge: the picture, or the recording's play button.
        Rectangle {
            id: hcFill2
            width: parent.width; height: root.audio ? 56 : 120; radius: 4
            color: root.th.inputFilled
            BusyIndicator { anchors.centerIn: parent; running: !!root.captcha.loading; visible: running; width: 28; height: 28 }
            Text {
                visible: !!root.captcha.error
                anchors.centerIn: parent; width: parent.width - 24
                horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
                text: qsTr("Something went wrong. Please try again later.")
                font.family: root.th.font; font.pixelSize: 14
                color: root.th.danger
            }
            Image {
                visible: root.ready && !root.audio
                anchors.centerIn: parent
                width: Math.min(parent.width - 16, sourceSize.width); height: Math.min(parent.height - 16, sourceSize.height)
                fillMode: Image.PreserveAspectFit
                source: visible ? root.captcha.dataUrl : ""
                Accessible.role: Accessible.Graphic
                Accessible.name: qsTr("CAPTCHA Image")
            }
            MediaPlayer {
                id: player
                source: root.ready && root.audio ? root.captcha.dataUrl : ""
                audioOutput: AudioOutput {}
            }
            KeyStop {
                id: playStop
                th: root.th; label: qsTr("Play captcha audio")
                visible: root.ready && root.audio
                anchors.centerIn: parent; width: 40; height: 40; radius: 20
                color: hovered ? root.th.brandHover : root.th.brandFill
                onClicked: player.playbackState === MediaPlayer.PlayingState ? player.pause() : player.play()
                FluentIcon { anchors.centerIn: parent; name: player.playbackState === MediaPlayer.PlayingState ? "pause-20" : "play-20"; size: 20; color: root.th.onFill(playStop, root.th.textOnBrand) }
            }
        }
        Rectangle {
            id: hcFill4
            width: parent.width; height: 32; radius: 4
            color: root.th.surface
            border.color: root.th.stroke; border.width: 0.67
            Rectangle {
                anchors.bottom: parent.bottom; anchors.horizontalCenter: parent.horizontalCenter
                width: parent.width - 2; height: field.activeFocus ? 2 : root.th.tableBorder
                color: field.activeFocus ? root.th.brand : root.th.textSecondary
            }
            FieldLine {
                id: field
                th: root.th
                x: 12; width: parent.width - 24; height: 32
                enabled: root.ready
                label: hint
                hint: root.audio ? qsTr("Type what you hear") : qsTr("Type the characters you see")
                hintColor: root.th.onFill(hcFill4, root.th.textSecondary)
                color: root.th.onFill(hcFill4, root.th.text)
                onAccepted: root.send()
            }
        }
        // Teams' switch to the other kind (its HIP-Captcha-Switch-Type link).
        Text {
            visible: root.audioAllowed
            text: root.audio ? qsTr("Verify with an image instead") : qsTr("Verify with audio instead")
            font.family: root.th.font; font.pixelSize: 14; font.underline: switchStop.hovered
            color: root.th.brandForeground1
            KeyStop {
                id: switchStop
                anchors.fill: parent; radius: 2
                th: root.th; label: parent.text
                onClicked: { field.text = ""; root.calls.fetchPrejoinCaptcha(root.audio ? "Visual" : "Audio") }
                Accessible.role: Accessible.Link
            }
        }
        Row {
            width: parent.width; spacing: 8
            KeyStop {
                id: hcFill5
                th: root.th; label: qsTr("Submit the Captcha challenge")
                enabledState: on
                onClicked: root.send()
                width: (parent.width - 8) / 2; height: 32; radius: 4
                readonly property bool on: root.ready && field.text.trim().length > 0
                color: !on ? root.th.bgDisabled : hovered ? root.th.brandHover : root.th.brandFill
                Row {
                    anchors.centerIn: parent; spacing: 6
                    FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "checkmark-20"; size: 20; color: root.th.onFill(hcFill5, hcFill5.on ? root.th.textOnBrand : root.th.disabled) }
                    Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Submit"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(hcFill5, hcFill5.on ? root.th.textOnBrand : root.th.disabled) }
                }
            }
            KeyStop {
                id: hcFill6
                th: root.th; label: qsTr("Refresh the Captcha challenge")
                onClicked: { field.text = ""; root.calls.fetchPrejoinCaptcha(root.audio ? "Audio" : "Visual") }
                width: (parent.width - 8) / 2; height: 32; radius: 4
                color: hovered ? root.th.menuHover : root.th.surface
                border.color: root.th.stroke; border.width: 0.67
                Row {
                    anchors.centerIn: parent; spacing: 6
                    FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "arrow-clockwise-20"; size: 20; color: root.th.onFill(hcFill6, root.th.textStrong) }
                    Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Refresh"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(hcFill6, root.th.text) }
                }
            }
        }
    }
    /// ECS enableMeetingJoinCaptchaAudio (the audio challenge offered).
    property bool audioAllowed: true
}
