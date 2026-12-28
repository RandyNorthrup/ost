// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic as C

// --rtl-text-test (test harness, TASK-1401): where texts stand in a
// right-to-left window (src/i18n.cpp's RtlLayout), offscreen, without a
// language's catalogue: a field's hint, what is typed into it in Arabic and
// in Latin letters, boxes with several lines, fields made later and texts
// that are empty at first. CI runs it on an English and on an Arabic system,
// where Qt calls an empty text right-aligned whatever the QML asks for.
// RTLTEXT ok / FAIL lines; exits 0 when every check passes.
Window {
    id: win
    width: 900; height: 700; visible: true
    readonly property string arabic: "بحث عن شخص"
    property bool late: false
    property int failures: 0
    function check(name, ok, detail) {
        console.log("RTLTEXT " + (ok ? "ok " : "FAIL ") + name + (ok ? "" : ": " + detail))
        if (!ok) failures++
    }
    // The end where a field's text starts, in the field's own coordinates
    // (they aren't mirrored).
    function start(field) { return field.width - field.rightPadding }
    function hintAt(name, field, hint) {
        const right = hint.mapToItem(field, hint.width, 0).x, letters = right - (hint.horizontalAlignment === Text.AlignRight ? 0 : hint.width - hint.contentWidth)
        check(name, Math.abs(letters - start(field)) < 1, "the hint ends at " + letters + " of " + start(field))
    }
    // A line's letters end (Latin) or begin (Arabic) at the right.
    function lineAt(name, field, position) {
        const x = field.positionToRectangle(position).x
        check(name, Math.abs(x - start(field)) < 1.5, "the line is at " + x + " of " + start(field))
    }

    component Hint: Text { visible: parent.length === 0; font.pixelSize: 14 }
    Column {
        x: 20; y: 10; width: 400; spacing: 6
        Item {
            width: 400; height: 30
            Rectangle { id: icon; x: 8; y: 7; width: 16; height: 16; color: "red" }
            TextInput { id: byIcon; x: 32; width: 360; font.pixelSize: 14; Hint { id: byIconHint; text: win.arabic } }
        }
        TextInput { id: latinHinted; width: 400; clip: true; font.pixelSize: 14; Hint { id: latinHint; text: "Find a contact" } }
        TextInput { id: padded; width: 400; leftPadding: 12; rightPadding: 12; font.pixelSize: 14; Hint { id: paddedHint; x: 12; text: win.arabic } }
        TextInput { id: wide; width: 400; font.pixelSize: 14; Hint { id: wideHint; width: parent.width; elide: Text.ElideRight; text: "Find a contact" } }
        TextInput { id: lateHinted; width: 400; font.pixelSize: 14; Hint { id: lateHint; width: parent.width } }
        TextInput { id: centred; width: 400; horizontalAlignment: TextInput.AlignHCenter; font.pixelSize: 14; Hint { id: centredHint; width: parent.width; horizontalAlignment: Text.AlignHCenter; text: win.arabic } }
        TextInput { id: replaced; width: 400; font.pixelSize: 14; text: win.arabic }
        // Words drawn over the letters typed, as the search box's are.
        TextInput { id: styled; width: 400; font.pixelSize: 14; Text { id: styledWords; visible: parent.length > 0; x: { styled.text; styled.cursorPosition; return styled.positionToRectangle(0).x } text: styled.text; font: styled.font } }
        C.TextField { id: control; width: 400; placeholderText: win.arabic }
        C.TextArea { id: area; width: 400; placeholderText: win.arabic }
        Text { id: filledLatin; width: 400; font.pixelSize: 14 }
        Text { id: filledArabic; width: 400; font.pixelSize: 14 }
        Text { id: asksForRight; width: 400; horizontalAlignment: Text.AlignRight; text: "12"; font.pixelSize: 14 }
    }
    Column {
        x: 460; y: 10; width: 400; spacing: 6
        TextEdit { id: box; width: 400; font.pixelSize: 14; Hint { id: boxHint; text: win.arabic } }
        TextEdit { id: latinFirst; width: 400; font.pixelSize: 14 }
        TextEdit { id: arabicFirst; width: 400; font.pixelSize: 14 }
        TextEdit { id: rich; width: 400; font.pixelSize: 14; textFormat: TextEdit.RichText }
        TextEdit { id: opened; width: 400; readOnly: true; font.pixelSize: 14 }
        TextEdit { id: shown; width: 400; readOnly: true; text: "Hello there"; font.pixelSize: 14 }
        TextEdit { id: follows; width: 400; readonly property bool ostAutoDirection: true; text: "Hello there"; font.pixelSize: 14 }
        Loader { id: loaded; active: win.late; sourceComponent: TextInput { width: 400; font.pixelSize: 14; Hint { text: win.arabic } } }
        ListView {
            id: list
            width: 400; height: 40; model: win.late ? 1 : 0
            delegate: Item { width: 400; height: 40; TextEdit { width: 400; font.pixelSize: 14; Hint { text: win.arabic } } }
        }
    }

    function hints() {
        hintAt("a hint beside an icon", byIcon, byIconHint)
        const hint = byIconHint.mapToItem(null, 0, 0).x, end = byIconHint.mapToItem(null, byIconHint.width, 0).x, mark = icon.mapToItem(null, 0, 0).x, markEnd = icon.mapToItem(null, icon.width, 0).x
        check("the icon stands right of it, 8 away", Math.abs(Math.min(mark, markEnd) - Math.max(hint, end) - 8) < 1, "hint " + hint + " to " + end + ", icon " + mark + " to " + markEnd)
        hintAt("a hint in Latin letters", latinHinted, latinHint)
        hintAt("a hint as far in as the text", padded, paddedHint)
        hintAt("a hint as wide as its field", wide, wideHint)
        check("a centred hint stays", centredHint.horizontalAlignment === Text.AlignHCenter && Math.abs(centredHint.mapToItem(centred, 0, 0).x) < 1, centredHint.horizontalAlignment)
        hintAt("a hint in a box with several lines", box, boxHint)
        for (const c of [control, area]) {
            const own = Array.from(c.children).find(i => i.text === win.arabic)
            check("Controls' own hint, " + c, !!own && own.horizontalAlignment === Text.AlignRight, own ? own.horizontalAlignment : "not found")
        }
        check("the cursor of an empty field", Math.abs(byIcon.cursorRectangle.x - byIcon.width) < 1.5, byIcon.cursorRectangle.x)
        lineAt("the cursor of an empty box", box, 0)
        check("a text that asks for the right goes left", asksForRight.horizontalAlignment === Text.AlignLeft, asksForRight.horizontalAlignment)
    }
    function type() {
        byIcon.text = replaced.text = styled.text = filledLatin.text = control.text = opened.text = "Hello there"
        opened.readOnly = false
        filledArabic.text = win.arabic
        lateHint.text = "Find a contact"
        latinFirst.text = area.text = "Hello there\n" + win.arabic
        arabicFirst.text = win.arabic + "\nHello there"
        rich.text = "<p>Hello <b>there</b></p><p>" + win.arabic + "</p>"
        win.late = true
    }
    function typed() {
        lineAt("Latin letters typed", byIcon, 11)
        lineAt("Latin letters in place of Arabic ones", replaced, 11)
        // (positionToRectangle leaves a single line's left padding out.)
        const inControl = control.positionToRectangle(11).x + control.leftPadding
        check("Latin letters in a TextField", Math.abs(inControl - start(control)) < 1.5, inControl)
        check("words over the letters stay there", Math.abs(styledWords.mapToItem(styled, 0, 0).x - styled.positionToRectangle(0).x) < 1 && styledWords.x > 200, styledWords.x)
        for (const [name, field] of [["a box", latinFirst], ["a TextArea", area], ["a box with formatting", rich]]) {
            lineAt("a Latin line in " + name, field, 11)
            lineAt("an Arabic line after it in " + name, field, 12)
        }
        lineAt("an Arabic line", arabicFirst, 0)
        lineAt("a Latin line after it", arabicFirst, arabicFirst.length)
        lineAt("a box that is opened later", opened, 11)
        check("a text only shown follows its content", shown.positionToRectangle(0).x < 1, shown.positionToRectangle(0).x)
        check("and one that says so", follows.positionToRectangle(0).x < 1, follows.positionToRectangle(0).x)
        check("a text filled later, Latin", filledLatin.horizontalAlignment === Text.AlignRight, filledLatin.horizontalAlignment)
        check("a text filled later, Arabic", filledArabic.horizontalAlignment === Text.AlignRight, filledArabic.horizontalAlignment)
        hintAt("a hint filled later", lateHinted, lateHint)
        const inList = list.itemAtIndex(0)
        hintAt("a hint a Loader makes later", loaded.item, loaded.item.children[0])
        hintAt("a hint in a list's later row", inList.children[0], inList.children[0].children[0])
        latinFirst.text = ""
        lineAt("a box that is emptied again", latinFirst, 0)
    }

    property int step: 0
    Timer {
        // (The layout looks for new items every 150 ms.)
        interval: 500; repeat: true; running: true
        onTriggered: {
            switch (win.step++) {
            case 0:
                console.log("RTLTEXT input direction: " + (Qt.inputMethod.inputDirection === Qt.RightToLeft ? "right to left" : "left to right"))
                win.hints(); win.type()
                break
            case 1:
                win.typed()
                console.log("RTLTEXT done, failures: " + win.failures)
                Qt.exit(win.failures ? 1 : 0)
                break
            }
        }
    }
}
