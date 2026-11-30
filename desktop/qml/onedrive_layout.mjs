// OneDrive's responsive layout in Teams (its file browser frame, measured on
// winpc by resizing Teams' OneDrive window, 2026-11-30, TASK-0402). Shared by
// OneDriveView.qml and desktop/tests/onedrive_layout.test.mjs.

/// The left pane (OneDrive, Create or upload, the views) shows only while
/// the app is at least this wide; narrower, OneDrive leaves it out and the
/// files start at the left edge.
export const NAV_MIN_WIDTH = 1024;
/// The pane's width.
export const NAV_WIDTH = 280;
/// The files area's margins: the list card is 16 in from its left and 40
/// in from the app's right edge (OneDrive's 14 px scroll bar plus 26).
export const CARD_LEFT = 16;
export const CARD_RIGHT = 40;
/// Home's Recent row: the type pills keep their names while the row has
/// this much room to spare before the filter box, their icons alone while
/// it has ICONS_ROOM, and fold into one "All ▾" menu below that.
export const LABELS_ROOM = 20;
export const ICONS_ROOM = 29;
/// Pills are 8 apart (Teams: 83 to 645 for six pills 521.74 wide).
export const PILL_SPACING = 8;

/// OneDrive fits the pills with Segoe UI's widths (14 px semibold, read
/// from Teams' frame). OST draws with Selawik where Segoe UI isn't
/// installed, about 1% wider, which would move the fold by a few pixels
/// (Teams' 946 wide window has 0.26 to spare): the fit takes Segoe UI's
/// widths for the names it knows and the drawn width for any other (a
/// translation).
export const SEGOE_TEXT_WIDTHS = { All: 16.71, Word: 35.02, Excel: 31.77, PowerPoint: 72.17, PDF: 25.26, More: 33.8, Folders: 46.23 };
export function fitTextWidth(name, drawnWidth) {
    return Object.prototype.hasOwnProperty.call(SEGOE_TEXT_WIDTHS, name) ? SEGOE_TEXT_WIDTHS[name] : drawnWidth;
}

export function navShown(width) {
    return width >= NAV_MIN_WIDTH;
}

/// Where the files area starts in an app `width` wide.
export function contentX(width) {
    return navShown(width) ? NAV_WIDTH : 0;
}

/// A row of pills `widths` wide, PILL_SPACING apart.
export function rowWidth(widths) {
    if (!widths.length) return 0;
    return widths.reduce((a, w) => a + w, 0) + PILL_SPACING * (widths.length - 1);
}

/// How the Recent pills show when `room` is the space from the first pill
/// to the filter box: "labels" (icon and name), "icons", or "menu" (one
/// "All ▾" pill whose menu lists every type).
export function pillMode(room, labeledWidth, iconWidth) {
    if (labeledWidth + LABELS_ROOM <= room) return "labels";
    if (iconWidth + ICONS_ROOM <= room) return "icons";
    return "menu";
}

/// A pill's width in each mode, from its text's width (OneDrive's pill
/// paddings): All 20.67 either side of its text; a type 12.67 + its 20 px
/// icon + 7 + the name + 12.67, or 45.33 alone; More 14.67 + the icon + 9
/// + "More" + 12.67, or 49.33 alone; the menu's "All ▾" 20.67 + the text
/// + 7 + a 16 px chevron + 20.67.
export function allPillWidth(textWidth) {
    return textWidth + 41.33;
}
export function typePillWidth(textWidth, labeled) {
    return labeled ? 39.67 + textWidth + 12.67 : 45.33;
}
export function morePillWidth(textWidth, labeled) {
    return labeled ? 43.67 + textWidth + 12.67 : 49.33;
}
export function menuPillWidth(textWidth) {
    return 20.67 + textWidth + 7 + 16 + 20.67;
}
