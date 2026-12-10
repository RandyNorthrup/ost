import QtQuick
import QtQuick.Controls
import QtMultimedia

// theme and the other context objects Main.qml and Rust register are
// invisible to qmllint.
// qmllint disable unqualified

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
    parent: Overlay.overlay
    modal: true; focus: true
    padding: 0
    width: 480
    height: content.implicitHeight + 49.33
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 8; color: theme.surface }
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, 0.4) }
    /// {loading, error, dataUrl, kind} from callBackend.prejoinCaptchaJson.
    readonly property var captcha: callBackend.prejoinCaptchaJson ? JSON.parse(callBackend.prejoinCaptchaJson) : ({})
    readonly property bool audio: captcha.kind === "Audio"
    readonly property bool ready: !captcha.loading && !captcha.error && !!captcha.dataUrl
    property bool submitted: false
    signal submit(string solution)
    signal cancelled()
    onClosed: if (!submitted) cancelled()
    function show(kind) { submitted = false; field.text = ""; callBackend.fetchPrejoinCaptcha(kind || "Visual"); open(); field.forceActiveFocus() }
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
                font.family: theme.font; font.pixelSize: 20; font.weight: Font.DemiBold
                color: theme.text
                Accessible.role: Accessible.Heading
                Accessible.name: text
            }
            Rectangle {
                id: hcFill1
                anchors.right: parent.right; width: 32; height: 31.33; radius: 4
                color: closeHover.hovered ? theme.menuHover : "transparent"
                FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: theme.onFill(hcFill1, theme.textStrong) }
                HoverHandler { id: closeHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: root.close() }
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Close")
            }
        }
        Text {
            width: parent.width
            wrapMode: Text.Wrap
            text: root.audio ? qsTr("Click the play button to hear a short audio clip. Then enter the words you hear into the box below, in any order. Use of capitals and spaces is optional.")
                             : qsTr("Type the characters you see")
            font.family: theme.font; font.pixelSize: 14
            color: theme.text
        }
        // The challenge: the picture, or the recording's play button.
        Rectangle {
            id: hcFill2
            width: parent.width; height: root.audio ? 56 : 120; radius: 4
            color: theme.inputFilled
            BusyIndicator { anchors.centerIn: parent; running: !!root.captcha.loading; visible: running; width: 28; height: 28 }
            Text {
                visible: !!root.captcha.error
                anchors.centerIn: parent; width: parent.width - 24
                horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap
                text: qsTr("Something went wrong. Please try again later.")
                font.family: theme.font; font.pixelSize: 14
                color: theme.danger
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
            Rectangle {
                id: hcFill3
                visible: root.ready && root.audio
                anchors.centerIn: parent; width: 40; height: 40; radius: 20
                color: playHover.hovered ? theme.brandHover : theme.brandFill
                FluentIcon { anchors.centerIn: parent; name: player.playbackState === MediaPlayer.PlayingState ? "pause-20" : "play-20"; size: 20; color: theme.onFill(hcFill3, theme.textOnBrand) }
                HoverHandler { id: playHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: player.playbackState === MediaPlayer.PlayingState ? player.pause() : player.play() }
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Play captcha audio")
            }
        }
        Rectangle {
            id: hcFill4
            width: parent.width; height: 32; radius: 4
            color: theme.surface
            border.color: theme.stroke; border.width: 0.67
            Rectangle {
                anchors.bottom: parent.bottom; anchors.horizontalCenter: parent.horizontalCenter
                width: parent.width - 2; height: field.activeFocus ? 2 : 0.67
                color: field.activeFocus ? theme.brand : theme.textSecondary
            }
            TextInput {
                id: field
                x: 12; width: parent.width - 24; height: 32
                verticalAlignment: TextInput.AlignVCenter
                enabled: root.ready
                font.family: theme.font; font.pixelSize: 14; color: theme.onFill(hcFill4, theme.text)
                selectByMouse: true; clip: true
                onAccepted: root.send()
                Accessible.role: Accessible.EditableText
                Accessible.name: placeholder.text
                Text {
                    id: placeholder
                    visible: !field.text.length
                    anchors.verticalCenter: parent.verticalCenter
                    text: root.audio ? qsTr("Type what you hear") : qsTr("Type the characters you see")
                    font: field.font; color: theme.onFill(hcFill4, theme.textSecondary)
                }
            }
        }
        // Teams' switch to the other kind (its HIP-Captcha-Switch-Type link).
        Text {
            visible: root.audioAllowed
            text: root.audio ? qsTr("Verify with an image instead") : qsTr("Verify with audio instead")
            font.family: theme.font; font.pixelSize: 14; font.underline: switchHover.hovered
            color: theme.brandForeground1
            HoverHandler { id: switchHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: { field.text = ""; callBackend.fetchPrejoinCaptcha(root.audio ? "Visual" : "Audio") } }
            Accessible.role: Accessible.Link
            Accessible.name: text
        }
        Row {
            width: parent.width; spacing: 8
            Rectangle {
                id: hcFill5
                width: (parent.width - 8) / 2; height: 32; radius: 4
                readonly property bool on: root.ready && field.text.trim().length > 0
                color: !on ? theme.bgDisabled : submitHover.hovered ? theme.brandHover : theme.brandFill
                Row {
                    anchors.centerIn: parent; spacing: 6
                    FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "checkmark-20"; size: 20; color: theme.onFill(hcFill5, hcFill5.on ? theme.textOnBrand : theme.disabled) }
                    Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Submit"); font.family: theme.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: theme.onFill(hcFill5, hcFill5.on ? theme.textOnBrand : theme.disabled) }
                }
                HoverHandler { id: submitHover; cursorShape: hcFill5.on ? Qt.PointingHandCursor : Qt.ArrowCursor }
                TapHandler { enabled: hcFill5.on; onTapped: root.send() }
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Submit the Captcha challenge")
            }
            Rectangle {
                id: hcFill6
                width: (parent.width - 8) / 2; height: 32; radius: 4
                color: refreshHover.hovered ? theme.menuHover : theme.surface
                border.color: theme.stroke; border.width: 0.67
                Row {
                    anchors.centerIn: parent; spacing: 6
                    FluentIcon { anchors.verticalCenter: parent.verticalCenter; name: "arrow-clockwise-20"; size: 20; color: theme.onFill(hcFill6, theme.textStrong) }
                    Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Refresh"); font.family: theme.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: theme.onFill(hcFill6, theme.text) }
                }
                HoverHandler { id: refreshHover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: { field.text = ""; callBackend.fetchPrejoinCaptcha(root.audio ? "Audio" : "Visual") } }
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Refresh the Captcha challenge")
            }
        }
    }
    /// ECS enableMeetingJoinCaptchaAudio (the audio challenge offered).
    property bool audioAllowed: true
}
