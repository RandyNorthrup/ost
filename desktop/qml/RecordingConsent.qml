// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Effects
import com.ost.desktop

// Teams' recording notice and its explicit recording consent prompts
// (TASK-0513; measured in Teams desktop on testpc1/testpc2, Windows 11,
// 2026-12-03):
// - When a recording or transcript starts, or we join while one runs, the
//   notice says who started it and, when the meeting requires participant
//   agreement, asks for it or says we gave it, with the privacy policy
//   link (callBackend.callRecordingNotice). Teams' card: 318 wide, radius 8;
//   the record glyph (20) at 12,13 and the title (14/20, #242424) at
//   40,13 on one row, Dismiss at the end of that row; the text (14/20,
//   secondary) from 11,41, 285 wide, its link underlined; 9 below.
// - While our agreement is needed, unmuting, the camera or sharing asks
//   "Do you agree to the use of your audio and video?" (600 wide: padding
//   32, the 20/28 semibold title at 27, the text at 60, No / Yes 96 x 33,
//   8 apart, 20 below the text, 32 above the bottom;
//   RecordingConsentDialog.qml, which the pre-join has too). Yes sends our
//   agreement and then does what we asked; No sends our refusal and
//   leaves us view-only (callBackend.recordingConsent).
// - Whoever starts a recording or transcript is told first "First we'll
//   need everyone to agree" (Cancel / Continue), then the start dialog.
// The parent places it at the top of the stage, as its other alerts.
Item {
    id: root
    /// The window's theme, typed (one context lookup for the whole file).
    readonly property Theme th: theme
    width: card.width
    height: card.visible ? card.height : 0

    readonly property var info: {
        const j = Backends.call.callRecordingNotice
        if (!j) return null
        try { return JSON.parse(j) } catch (e) { return null }
    }
    /// The start the notice was closed for: a new start shows it again,
    /// and so does the next recording once this one stops.
    property string closedKey: ""
    onInfoChanged: if (!info) closedKey = ""
    /// Sending our answer failed: Teams' error alert in the notice's place.
    property var failure: null
    /// What waits on our answer ("mic", "camera", "share").
    property string pendingAction: ""
    /// What runs once the starter continues.
    property var afterContinue: null
    /// The call (its thread) the question was asked in.
    property string askedThread: ""

    /// The questions belong to the call that asked them: when it ends, or
    /// another call takes its place, they close and what waited on the
    /// answer is dropped (nothing is sent: closing isn't an answer), so a
    /// question from the last call is never still open in the next one.
    function dropQuestions() {
        dialog.close()
        starterDialog.close()
        root.pendingAction = ""
        root.afterContinue = null
        root.askedThread = ""
    }

    /// Ask the starter first when the meeting needs everyone's agreement
    /// (Teams' initiator mode of its consent dialog), then `start()`.
    function beforeStart(start) {
        if (!Backends.call.callRecordingConsentEnabled) { start(); return }
        root.afterContinue = start
        root.askedThread = Backends.call.callThreadId
        starterDialog.open()
    }

    /// The notice's height while it shows, else 0 (alerts go under it).
    readonly property real noticeHeight: card.visible ? card.height : 0
    Item {
        id: card
        visible: !!root.failure || (!!root.info && root.info.key !== root.closedKey)
        width: 318.7
        height: body.y + body.height + 9.33
        RectangularShadow { anchors.fill: surface; radius: 8; offset.y: 0.6; blur: 1.8; color: root.th.shadowAmbient }
        RectangularShadow { anchors.fill: surface; radius: 8; offset.y: 3.2; blur: 7.2; color: root.th.shadowKey }
        Rectangle { id: surface; anchors.fill: parent; radius: 8; color: root.th.surface }
        FluentIcon {
            x: 12; y: 13; size: 20
            name: root.failure ? "warning-20-filled" : (root.info && root.info.key === "t" ? "call-transcript-20" : "record-20")
            color: root.th.textStrong
        }
        Text {
            id: heading
            x: 40; y: 13; width: card.width - x - 44
            elide: Text.ElideRight
            lineHeight: 20; lineHeightMode: Text.FixedHeight
            textFormat: Text.PlainText
            text: root.failure ? root.failure.title : root.info ? root.info.title : ""
            font.family: root.th.font; font.pixelSize: 14
            color: root.th.text
        }
        Text {
            id: body
            x: 11; y: 41; width: 285
            wrapMode: Text.Wrap
            lineHeight: 20; lineHeightMode: Text.FixedHeight
            textFormat: root.failure ? Text.PlainText : Text.RichText
            // The notice's HTML comes from Rust (recording_consent::notice),
            // which escapes the names and the link.
            text: root.failure ? root.failure.text : root.th.linkCss(root.th.brandLink) + (root.info ? root.info.text : "")
            onLinkActivated: link => Backends.core.openExternal(link)
            HoverHandler { cursorShape: body.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
            font.family: root.th.font; font.pixelSize: 14
            color: root.th.textSecondary
        }
        Item {
            id: dismiss
            x: card.width - 35.2; y: 9; width: 28; height: 28
            FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: dismissHover.hovered ? root.th.brand : root.th.textSecondary }
            HoverHandler { id: dismissHover; cursorShape: Qt.PointingHandCursor }
            TapHandler {
                onTapped: {
                    if (root.failure) root.failure = null
                    else if (root.info) root.closedKey = root.info.key
                }
            }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Dismiss")
        }
        Accessible.role: Accessible.AlertMessage
        Accessible.name: heading.text + " " + (root.failure ? root.failure.text : root.info ? root.th.plain(root.info.text) : "")
    }

    // The question itself, and what whoever starts is asked first.
    RecordingConsentDialog {
        id: dialog
        th: root.th
        onConfirmed: Backends.call.recordingConsent(true, root.pendingAction)
        onCancelled: Backends.call.recordingConsent(false, "")
    }

    RecordingConsentDialog {
        id: starterDialog
        th: root.th
        title: qsTr("First we'll need everyone to agree")
        text: qsTr("We'll turn off others' mic, camera, and content sharing until they agree to the use of their audio and video.")
        confirmText: qsTr("Continue")
        cancelText: qsTr("Cancel")
        cancelName: cancelText
        onConfirmed: { const f = root.afterContinue; root.afterContinue = null; if (f) f() }
        onCancelled: root.afterContinue = null
    }

    Connections {
        target: Backends.call
        function onRecordingConsentAsked(action) {
            root.pendingAction = action
            root.askedThread = Backends.call.callThreadId
            root.failure = null
            if (!dialog.opened) dialog.open()
        }
        // The call ended (or none is left). Its other states (connecting,
        // connected) are the same call: they keep the question.
        function onCallStateChanged() {
            const s = Backends.call.callState
            if (s === "" || s === "ended") root.dropQuestions()
        }
        // Another call took this one's place (a held or waiting call).
        function onCallThreadIdChanged() {
            if (root.askedThread !== "" && Backends.call.callThreadId !== root.askedThread) root.dropQuestions()
        }
        function onRecordingConsentFailed(agree, reason) {
            root.failure = reason === "no-link"
                ? { title: qsTr("Recording consent unavailable"), text: qsTr("This call can't take your answer, so your mic, camera and sharing stay off.") }
                : { title: qsTr("Something went wrong"), text: qsTr("We couldn't process your request. Try again.") }
        }
    }

    function stateForTest() {
        return { notice: card.visible, title: heading.text, text: root.info ? root.info.text : "", dialog: dialog.opened,
                 starter: starterDialog.opened, pending: root.pendingAction, required: Backends.call.callRecordingConsentRequired,
                 w: card.width, h: card.height, dialogH: dialog.height }
    }
    // As a press: nothing to answer once the question is closed.
    function answerForTest(agree) { if (dialog.opened) dialog.answer(agree) }
    function continueForTest(go) { starterDialog.answer(go) }
}
