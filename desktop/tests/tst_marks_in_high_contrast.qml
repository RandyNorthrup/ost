// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// In High contrast a mark that is drawn (a radio's dot, the bar of what is
// picked, a tick box, a slider's filled part, a progress bar) shows on what
// lies under it: the brand's light blue is also what a picked row and one
// under the pointer are filled with (TASK-1334). Each is compared, in the
// picture, with what is beside it: 3 to 1 (WCAG 1.4.11).
Item {
    id: top
    width: 1200
    height: 900

    Ost.Theme { id: theme; dark: true; highContrast: true }
    // (Theme reads the regional formats from it.)
    Backend {
        id: backend
        mockReturns: ({ regionalFormatsJson: "{}", appPicture: "", picture: "", emoticonCategoryIcon: "", emoticonCatalogJson: JSON.stringify([
            { id: "smilies", title: "Smilies", emoticons: [] }, { id: "people", title: "People", emoticons: [] }]) })
    }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    CallBackend { id: callBackend; mockReturns: ({ cameraControlsJson: JSON.stringify([{ id: 1, name: "Brightness", kind: "int", min: 0, max: 100, step: 1, value: 50, default: 50, inactive: false }]) }) }
    QtObject { id: chatStore; property var list: [] }
    QtObject { id: window; function showToast(t) {} }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend; Backends.call = callBackend }
    Rectangle { anchors.fill: parent; color: theme.surface }

    InkTestCase {
        name: "MarksInHighContrast"
        stage: top
        when: windowShown

        function init() { mouseMove(top, top.width - 1, top.height - 1) }
        /// The color in the picture `img` at x, y of `it`.
        function at(img, it, x, y) { const p = it.mapToItem(null, x, y); return img.pixel(Math.round(p.x), Math.round(p.y)) }
        /// `mark`'s middle against what is `dx`, `dy` px outside it.
        function against(mark, dx, dy) {
            waitForRendering(top, 200)
            let win = top
            while (win.parent) win = win.parent
            const img = grabImage(win), w = mark.width, h = mark.height
            return contrast(at(img, mark, w / 2, h / 2), at(img, mark, dx < 0 ? dx : dx > 0 ? w + dx : w / 2, dy < 0 ? dy : dy > 0 ? h + dy : h / 2))
        }
        /// The first Rectangle in `root` that is `w` by `h`.
        function rect(root, w, h) {
            const it = find(root, i => i.radius !== undefined && i.width === w && i.height === h)
            verify(it, w + " x " + h)
            return it
        }
        /// With the pointer on `row`, which lights it.
        function lit(row) {
            waitForRendering(top, 200)
            mouseMove(row, 2, 2)
            mouseMove(row, row.width / 2, 3)
            tryVerify(() => drawnFills(row).indexOf("#1aebff") >= 0, 1000, "the row is lit")
            waitForRendering(top, 200)
        }

        function test_a_radios_dot() {
            const d = make("ContextlessDialog.qml", {})
            appHostBackend.appDetailsJson = JSON.stringify({ app: "a1", details: { places: { chat: true, personal: true } } })
            chatStore.list = [{ id: "19:a@thread.v2", name: "Plans", title: "Plans", kind: "group", isGroup: true, time: "2026-12-20T10:00:00Z" }]
            d.show({ id: "a1", name: "Polls" })
            tryCompare(d, "opened", true)
            waitForRendering(top, 200)
            const row = find(d.contentItem, i => i.place !== undefined && i.off !== undefined)
            verify(row, "a place to open the app in")
            d.picked = row.place
            tryCompare(row, "on", true)
            lit(row)
            const dot = rect(row, 10, 10)
            verify(against(dot, -2, 0) >= 3, "the dot against the row: " + against(dot, -2, 0).toFixed(1))
            verify(contrast(dot.parent.border.color, theme.hcHighlight) >= 3, "its ring")
            d.close()
        }
        function test_the_bar_of_the_picked_list() {
            const d = make("PlaylistPicker.qml", { actions: { tag: "" } })
            d.openFor({})
            tryCompare(d, "opened", true)
            const bar = rect(d.contentItem, 3, 20)
            verify(against(bar, 2, 0) >= 3, against(bar, 2, 0).toFixed(1))
            d.close()
        }
        function test_the_bar_under_an_emoji_tab() {
            const d = make("GroupPictureDialog.qml", { th: theme, app: backend, chats: chatBackend })
            d.start("19:a@thread.v2", "Plans")
            d.open()
            d.emojiPage = true
            tryCompare(d, "opened", true)
            let tab = null
            tryVerify(() => { tab = find(d.contentItem, i => i.selected === true && i.width > 57); return !!tab }, 1000, "the picked tab")
            lit(tab)
            const bar = rect(tab, tab.width - 24, 3)
            verify(against(bar, 0, -2) >= 3, against(bar, 0, -2).toFixed(1))
            compare(String(find(tab, i => i.categoryId !== undefined).color), "#000000", "its icon")
            d.close()
        }
        function test_the_picked_category_of_the_emoji_panel() {
            const p = make("EmojiPanel.qml", { width: 317, height: 372, active: true })
            let tab = null
            tryVerify(() => { tab = find(p, i => i.selected === true && i.Accessible.role === Accessible.PageTab); return !!tab }, 1000, "the picked category")
            waitForRendering(top, 200)
            const fill = drawnFills(tab)[0], icon = find(tab, i => i.categoryId !== undefined)
            compare(fill, "#1aebff")
            const c = contrast(icon.color, Qt.color(fill))
            verify(c >= 3, icon.color + " on " + fill + ": " + c.toFixed(1))
        }
        function test_a_ticked_box() {
            const v = make("PeopleView.qml", { width: 1100, height: 700 })
            v.openForTest("columns")
            let box = null
            tryVerify(() => { box = find(v.Window.contentItem, i => i.Accessible && i.Accessible.role === Accessible.CheckBox && i.Accessible.checked && i.Accessible.name === "Company"); return !!box })
            lit(box)
            const b = rect(box, 16, 16)
            compare(b.border.width > 0, true)
            verify(contrast(b.border.color, theme.hcHighlight) >= 3, "its edge: " + b.border.color)
            v.openForTest("close")
        }
        // As Teams 26334's theme has it: the rail in white
        // (colorNeutralStrokeAccessible), what is filled and the thumb in
        // light blue (colorCompoundBrandBackground), the thumb on black.
        function test_a_slider() {
            const d = make("CameraSettingsDialog.qml", {})
            d.show("/dev/video0", "Camera")
            tryCompare(d, "opened", true)
            const thumb = rect(d.contentItem, 12, 12)
            verify(against(thumb, -2, 0) >= 3, against(thumb, -2, 0).toFixed(1))
            const s = find(d.contentItem, i => i.visualPosition !== undefined), rails = s.background.children.map(r => String(r.color))
            compare(rails.join(" "), "#ffffff #1aebff")
            d.close()
        }
        function test_a_progress_bar() {
            const v = make("RoomAutoExit.qml", { width: 1000, height: 600 })
            v.shown = true
            v.progress = 7500
            const track = find(v, i => i.objectName === "progress-bar")
            verify(track)
            waitForRendering(top, 200)
            const img = grabImage(top)
            verify(contrast(at(img, track, track.width * 0.25, 2), at(img, track, track.width * 0.9, 2)) >= 3)
            v.shown = false
        }
    }
}
