// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// One monitor's work area, in Qt's logical pixels (TASK-1251): what its
// panels leave free. A Qt screen's desktopAvailableWidth and
// desktopAvailableHeight are the whole desktop's, over all monitors.
// Tested by desktop/tests/work_area.test.mjs and
// desktop/tests/tst_call_monitor_work_area.qml.

/// What Qt says is free of the whole desktop. No monitor's own, but it changes
/// with the panels, and a binding hears of that only through what it reads.
function free(screen) {
    return screen ? [screen.desktopAvailableWidth, screen.desktopAvailableHeight] : [];
}

/// The work area {x, y, width, height} of `screen` (a Qt screen), as `tool`
/// (a WindowTool) says; the whole monitor where it doesn't know.
export function monitorWorkArea(tool, screen) {
    // (All of the monitor's own is read first, so that a binding follows its
    // place, its size and the panels too.)
    free(screen);
    const own = {
        x: screen && screen.virtualX || 0,
        y: screen && screen.virtualY || 0,
        width: screen && screen.width || 0,
        height: screen && screen.height || 0,
    };
    const area = tool ? tool.workArea(screen && screen.name || "") : null;
    if (area && area.width > 0 && area.height > 0)
        return { x: area.x, y: area.y, width: area.width, height: area.height };
    return own.width > 0 && own.height > 0 ? own : { x: 0, y: 0, width: 1920, height: 1080 };
}

/// A window's gap to an edge of the work area that has `room` px beside it:
/// never so wide that the window would be past the other edge.
export function gapInside(gap, room) {
    return Math.max(0, Math.min(Math.max(0, room), gap));
}

/// Whether the point (`x`, `y`) of the desktop is on `screen` (a Qt screen).
export function isOn(screen, x, y) {
    return !!screen && x >= screen.virtualX && x < screen.virtualX + screen.width
        && y >= screen.virtualY && y < screen.virtualY + screen.height;
}
