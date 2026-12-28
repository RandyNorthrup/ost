// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

.pragma library
// Request ids for Discover (feed pages, polls, preference changes) and for
// a tag's people (TagsView.qml), one counter for every view: the main
// window's and another window's both hear each answer, and a window closed
// and opened again must not reuse an id still in flight. A .pragma library is one instance per
// engine, so the count outlives any view.
var last = 0

function next() {
    last += 1
    return last
}
