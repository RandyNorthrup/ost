// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

pragma Singleton
import QtQuick
import com.ost.desktop

// A reaction's or emoji's name as every view says it: the one place QML asks
// for one (TASK-1385). Teams' names arrive with the first reaction's picture,
// so a text made before that has only the bare id ("yes"); a text that asks
// here is read again when they are there.
QtObject {
    /// `key`'s name ("Like" for "yes-tone2"), or "" without a key.
    function nameOf(key) {
        const core = Backends.core
        if (!core || !key) return ""
        core.emoticonsVersion
        return core.emoticonName(key)
    }
}
