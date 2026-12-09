// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma Singleton
import QtQuick

// SVG source text by URL, so each icon file is read once.
QtObject {
    property var entries: Object.create(null)
    function get(url) { return entries[url] }
    function put(url, text) { entries[url] = text }
}
