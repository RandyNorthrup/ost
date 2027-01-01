// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop

// A category's single-colour icon: the top half of Teams' 20 x 40 sprite,
// recoloured.
// (A file of its own: the emoji panel is `Bound`, and Qt makes no inline
// component of such a file in another one, as the group picture's Emoji page:
// it had no categories.)
Item {
    id: ci
    property string categoryId
    property color color
    width: 20; height: 20; clip: true
    property string svg: ""
    readonly property string file: { Backends.core.emoticonsVersion; return Backends.core.emoticonCategoryIcon(categoryId) }
    // The icon's request, until it answers. A tab can go first: closing
    // the picker drops its tabs (it makes nothing while closed), and so
    // does the catalog coming in. Its request goes with it, so a late
    // answer finds no tab to colour (a TypeError at every early close).
    property var request: null
    function dropRequest() {
        const r = ci.request
        ci.request = null
        if (r) { r.onreadystatechange = null; r.abort() }
    }
    Component.onDestruction: ci.dropRequest()
    onFileChanged: {
        ci.dropRequest()
        if (!ci.file) return
        const xhr = new XMLHttpRequest()
        xhr.onreadystatechange = function() {
            if (xhr.readyState !== XMLHttpRequest.DONE || !ci || ci.request !== xhr) return
            ci.request = null
            ci.svg = xhr.responseText
        }
        ci.request = xhr
        xhr.open("GET", ci.file); xhr.send()
    }
    Image {
        width: 20; height: 40
        sourceSize: Qt.size(40, 80)
        source: ci.svg ? "data:image/svg+xml;utf8," + encodeURIComponent(ci.svg.replace(/"black"/g, "\"" + ci.color.toString() + "\"")) : ""
    }
}
