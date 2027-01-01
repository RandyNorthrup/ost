// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// Which pills of a row show when they don't all fit, as Fluent's overflow
// list picks them for the recap's pills in Teams (TASK-1368): as many as fit
// beside the "+N" button that lists the others. The picked pill comes first
// (its priority is 2, the others' 1), then the others in their order, and one
// always shows. The button is there only when something is left for it.
// `node --test desktop/tests/`.

/// The indexes that show, in order. `widths`: every pill's; `picked`: the
/// picked one's index, or -1; `room`: what the pills and the button have
/// together; `gap`: between two of them; `more`: the button's width.
export function shown(widths, picked, room, gap, more) {
    const all = widths.map((w, i) => i);
    const long = list => list.reduce((sum, i) => sum + widths[i], 0) + gap * Math.max(0, list.length - 1);
    if (long(all) <= room) return all;
    const order = all.includes(picked) ? [picked, ...all.filter(i => i !== picked)] : all;
    let n = Math.max(1, order.length - 1);
    while (n > 1 && long(order.slice(0, n)) + gap + more > room) n--;
    return order.slice(0, n).sort((a, b) => a - b);
}
