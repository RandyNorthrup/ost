// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// AppDetailsDialog.qml and AppScreenshots.qml (TASK-0673): Teams 26304's
// 900 x 720 size (95 % cap at 800 x 600), hero agent badge, five stat tiles
// including "Includes an agent and uses AI", circular screenshots carousel
// with Previous / Next / "Carousel navigation button N", checked remote
// picture loading with calm loading and failed states that never move the
// layout, and full keyboard reachability in the smallest window OST allows.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 800

    Ost.Theme { id: theme }
    Backend {
        id: backend
        property var picMap: ({})
        property var failMap: ({})
        mockReturns: ({
            appPicture: "",
            picture: u => backend.picMap[u] || "",
            pictureFailed: u => !!backend.failMap[u],
            linkHref: u => u,
            regionalFormatsJson: JSON.stringify({
                shortTime: "h:mm AP", longTime: "h:mm:ss AP",
                shortDate: "M/d/yyyy", shortDateNoYear: "M/d",
                longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d"
            }),
            rtlFlipIconsJson: "[]"
        })
    }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.appHost = appHostBackend
    }

    Ost.AppDetailsDialog {
        id: dialog
        offerOpen: true
    }

    readonly property string goodPic: Qt.resolvedUrl("../assets/logo.png").toString()

    function sampleDetails(opts) {
        opts = opts || ({})
        const rated = opts.rated !== false
        const agent = opts.agent !== false
        const shots = opts.shots !== undefined ? opts.shots : [
            "https://res.cdn.office.net/teamsappdata/jira/0.png",
            "https://res.cdn.office.net/teamsappdata/jira/1.png",
            "https://res.cdn.office.net/teamsappdata/jira/2.png"
        ]
        return {
            id: opts.id || "jira-1",
            name: opts.name || "Jira",
            developer: "Atlassian",
            developer_url: "https://www.atlassian.com",
            icon: "",
            short_description: "Track issues and collaborate on projects.",
            description: opts.description || "<p>Bring your team's Jira issues into Teams.</p>",
            version: "2.4.0",
            privacy_url: opts.privacy !== undefined ? opts.privacy : "https://www.atlassian.com/legal/privacy-policy",
            terms_url: opts.terms !== undefined ? opts.terms : "https://www.atlassian.com/legal/terms",
            works_in: "Teams, Copilot",
            pricing_label: "Free",
            pricing_sublabel: "Free to add and use",
            pricing_details: "Free to add and use",
            installed: false,
            blocked: false,
            agent: agent,
            screenshots: shots,
            capabilities: opts.short ? [] : [
                { icon: "sparkle-20", title: "Agent", description: "Chat to get answers." },
                { icon: "tab-desktop-20", title: "Tab", description: "Collaborate in a channel." }
            ],
            permissions: opts.short ? [] : [
                { title: "Permission to read and access", groups: [{ icon: "person", title: "Information related to you", items: ["Read your profile"] }] },
                { title: "Permission to perform these actions", groups: [{ icon: "settings", title: "Content and settings", items: ["Update tab settings"] }] }
            ],
            languages: opts.short ? [] : ["English (United States)", "Deutsch", "Français"],
            language_first: "English (United States)",
            rating: rated ? { average: "4.3", count: 120, count_text: "120", stars: [70, 20, 15, 10, 5] }
                          : { average: "", count: 0, count_text: "0", stars: [0, 0, 0, 0, 0] },
            installs: 12000,
            installs_text: "12K+",
            reviews_count: rated ? 18 : 0,
            reviews_count_text: rated ? "18" : "0",
            share_link: "https://teams.microsoft.com/l/app/jira-1?source=app-header-share-entrypoint",
            accent_color: "#0052CC",
            config_url: "",
            places: { personal: true, team: true, chat: true, meeting: false }
        }
    }

    TestCase {
        name: "AppDetailsDialog"
        when: windowShown

        function walk(item, pred, out, seen) {
            if (!item || seen.has(item)) return out
            seen.add(item)
            if (pred(item)) out.push(item)
            const list = item.children || []
            for (let i = 0; i < list.length; i++) walk(list[i], pred, out, seen)
            return out
        }
        function all(pred) { return walk(dialog.contentItem, pred, [], new Set()) }
        function byName(name) { return all(it => it.objectName === name)[0] || null }
        function byA11y(name) { return all(it => it.visible && it.Accessible && it.Accessible.name === name) }
        function isVisibleInTree(item) {
            for (let p = item; p && p !== dialog.contentItem.parent; p = p.parent) {
                if (p.visible === false) return false
            }
            return true
        }
        function openWith(opts) {
            opts = opts || ({})
            const d = top.sampleDetails(opts)
            appHostBackend.appDetailsJson = JSON.stringify({ app: d.id, details: d })
            appHostBackend.appReviewsJson = JSON.stringify({
                app: d.id, sort: "highest", count: d.reviews_count, more: false,
                reviews: d.reviews_count > 0 ? [
                    { id: "r1", title: "Great workflow", rating: 5, author: "Pat", when: "2 days ago", content: "Works well in channels.", developer_reply: "" }
                ] : []
            })
            appHostBackend.appSimilarJson = JSON.stringify({
                app: d.id,
                apps: opts.short ? [] : [
                    { id: "sim-1", name: "Trello", short: "Visual boards", icon: "" },
                    { id: "sim-2", name: "Confluence", short: "Team docs", icon: "" }
                ]
            })
            dialog.show(d.id)
            tryCompare(dialog, "opened", true)
            return d
        }

        function init() {
            failOnWarning(/ReferenceError|is not defined|Required property|Cannot assign|TypeError/)
            top.width = 1000
            top.height = 800
            theme.dark = false
            theme.highContrast = false
            backend.picMap = ({})
            backend.failMap = ({})
            backend.mockCalls = []
            backend.emoticonsVersion = 0
        }
        function cleanup() {
            if (dialog.opened) dialog.close()
            tryCompare(dialog, "opened", false)
            appHostBackend.appDetailsJson = ""
            appHostBackend.appReviewsJson = ""
            appHostBackend.appSimilarJson = ""
            dialog.offerOpen = true
            top.width = 1000
            top.height = 800
        }

        // AC #1: 900 x 720 on a full window, 95 % cap at 800 x 600 (Main.qml's
        // minimum size) with every control and section inside the dialog width.
        function test_dialog_size_and_small_window_fit() {
            openWith()
            compare(dialog.width, 900, "Teams 26304 width")
            compare(dialog.height, 720, "Teams 26304 height")

            // Shrink to Main.qml's smallest allowed window (800 x 600).
            top.width = 800
            top.height = 600
            tryCompare(dialog, "width", 760)
            compare(dialog.height, 570)

            const flick = byName("app-details-flick")
            verify(flick, "main Flickable exists")
            const closeBtn = byName("hero-close")
            verify(closeBtn, "hero Close button exists")
            const closePos = closeBtn.mapToItem(dialog.contentItem, 0, 0)
            verify(closePos.x >= 0 && closePos.x + closeBtn.width <= dialog.width,
                "Close button fits at 800x600: " + closePos.x + " + " + closeBtn.width + " <= " + dialog.width)

            const prev = byName("screenshots-prev")
            const next = byName("screenshots-next")
            verify(prev && next, "carousel prev/next exist")
            const pp = prev.mapToItem(dialog.contentItem, 0, 0)
            const np = next.mapToItem(dialog.contentItem, 0, 0)
            verify(pp.x >= 0, "Previous button not clipped on left: " + pp.x)
            verify(np.x + next.width <= dialog.width, "Next button not clipped on right: " + (np.x + next.width) + " <= " + dialog.width)

            // Every stat tile fits within the dialog width.
            const tiles = all(it => it.objectName === "stat-tile")
            compare(tiles.length, 5)
            for (let i = 0; i < tiles.length; i++) {
                const p = tiles[i].mapToItem(dialog.contentItem, 0, 0)
                verify(p.x >= 0 && p.x + tiles[i].width <= dialog.width + 0.5,
                    "stat tile " + i + " fits: " + p.x + ".." + (p.x + tiles[i].width) + " <= " + dialog.width)
            }

            // Sticky header Close and Add buttons fit once scrolled.
            dialog.scrollForTest(300)
            const stickyClose = byName("sticky-close")
            verify(stickyClose && isVisibleInTree(stickyClose), "sticky Close shown")
            const scp = stickyClose.mapToItem(dialog.contentItem, 0, 0)
            verify(scp.x + stickyClose.width <= dialog.width, "sticky Close fits at 800x600")

            // Sub-views' headers fit too.
            for (const v of ["reviews", "permissions", "write", "report"]) {
                dialog.viewForTest(v)
                const vhCloses = all(it => it.objectName === "view-header-close" && isVisibleInTree(it))
                verify(vhCloses.length === 1, "sub-view " + v + " has one visible Close")
                const vcp = vhCloses[0].mapToItem(dialog.contentItem, 0, 0)
                verify(vcp.x + vhCloses[0].width <= dialog.width, "sub-view " + v + " Close fits: " + (vcp.x + vhCloses[0].width))
            }
        }

        // AC #1: agent sparkle badge in header and five stat tiles in order
        // (including "Includes an agent and uses AI"), scrolling to sections.
        function test_agent_badge_and_five_stat_tiles() {
            openWith({ agent: true, rated: true })
            const badge = byName("hero-agent-badge")
            verify(badge && badge.visible, "agent sparkle badge shown")
            compare(badge.Accessible.ignored, true, "badge is decorative (not read out)")

            const tiles = all(it => it.objectName === "stat-tile")
            compare(tiles.length, 5, "five stat tiles for rated agent app")
            compare(tiles[0].Accessible.role, Accessible.Button)
            verify(tiles[0].Accessible.name.indexOf("4.3") === 0, tiles[0].Accessible.name)
            compare(tiles[2].Accessible.role, Accessible.Button)
            compare(tiles[2].Accessible.name, "Includes an agent and uses AI")
            compare(tiles[3].Accessible.name, "Works in Teams, Copilot")
            compare(tiles[4].Accessible.name, "Free Free to add and use")

            // Activating the pricing tile scrolls down to Details.
            const flick = byName("app-details-flick")
            compare(flick.contentY, 0)
            tiles[4].forceActiveFocus()
            keyClick(Qt.Key_Return)
            verify(flick.contentY > 0, "Return on pricing tile scrolls to Details")

            // Non-agent app: no badge, four stat tiles.
            cleanup()
            openWith({ id: "plain-1", name: "Plain", agent: false, rated: true })
            const badge2 = byName("hero-agent-badge")
            verify(!badge2 || !badge2.visible, "no agent badge for non-agent app")
            compare(all(it => it.objectName === "stat-tile").length, 4)
        }

        // AC #1 & #2: screenshots carousel circular Previous/Next/dots,
        // keyboard navigation and Teams' exact screen-reader names.
        function test_screenshots_carousel_controls_names_and_keys() {
            openWith()
            const carousel = byName("app-screenshots")
            verify(carousel && carousel.visible, "screenshots carousel visible")
            compare(carousel.at, 0)

            const prev = byName("screenshots-prev")
            const next = byName("screenshots-next")
            verify(prev && prev.visible && next && next.visible)
            compare(prev.Accessible.role, Accessible.Button)
            compare(prev.Accessible.name, "Previous")
            compare(next.Accessible.role, Accessible.Button)
            compare(next.Accessible.name, "Next")

            // Slides have Teams' graphic role and "Jira screenshot, item N of M".
            const slides = all(it => it.objectName && it.objectName.indexOf("screenshot-slide-") === 0)
            compare(slides.length, 3)
            for (let i = 0; i < 3; i++) {
                compare(slides[i].Accessible.role, Accessible.Graphic)
                compare(slides[i].Accessible.name, "Jira screenshot, item " + (i + 1) + " of 3")
            }

            // Dots: "Carousel navigation button N", PageTab, RovingRow PageTabList.
            const dotsRow = byName("screenshots-dots")
            verify(dotsRow && dotsRow.visible)
            compare(dotsRow.Accessible.role, Accessible.PageTabList)
            const dots = [0, 1, 2].map(i => byName("screenshots-dot-" + i))
            for (let i = 0; i < 3; i++) {
                verify(dots[i])
                compare(dots[i].Accessible.role, Accessible.PageTab)
                compare(dots[i].Accessible.name, "Carousel navigation button " + (i + 1))
                compare(dots[i].Accessible.selected, i === 0)
            }

            // Circular Previous from 0 wraps to last (2); Next wraps back to 0.
            prev.forceActiveFocus()
            keyClick(Qt.Key_Space)
            compare(carousel.at, 2, "Previous from 0 wraps to 2")
            compare(dots[2].Accessible.selected, true)
            next.forceActiveFocus()
            keyClick(Qt.Key_Return)
            compare(carousel.at, 0, "Next from 2 wraps to 0")

            // Accessible pressAction works on Previous, Next and dots.
            next.Accessible.pressAction()
            compare(carousel.at, 1)
            dots[2].Accessible.pressAction()
            compare(carousel.at, 2)

            // RovingRow dots: Right moves focus (wraps to 0), Space selects it.
            dots[2].forceActiveFocus()
            keyClick(Qt.Key_Right)
            verify(dots[0].activeFocus, "Right wraps from dot 3 to dot 1")
            keyClick(Qt.Key_Space)
            compare(carousel.at, 0)
            keyClick(Qt.Key_End)
            verify(dots[2].activeFocus, "End jumps to last dot")
            keyClick(Qt.Key_Return)
            compare(carousel.at, 2)

            // Switching to another app resets carousel to index 0.
            const other = top.sampleDetails({ id: "other-2", name: "Other" })
            appHostBackend.appDetailsJson = JSON.stringify({ app: other.id, details: other })
            dialog.load(other.id)
            compare(carousel.at, 0, "new app starts at first screenshot")

            // Single screenshot hides Previous, Next and dots.
            cleanup()
            openWith({ id: "one-1", shots: ["https://res.cdn.office.net/teamsappdata/one/0.png"] })
            verify(byName("app-screenshots").visible)
            verify(!byName("screenshots-prev").visible)
            verify(!byName("screenshots-next").visible)
            verify(!byName("screenshots-dots").visible)

            // No screenshots: carousel collapses cleanly and doesn't overlap shortDesc.
            cleanup()
            openWith({ id: "none-1", agent: true, shots: [] })
            const noneCarousel = byName("app-screenshots")
            compare(noneCarousel.visible, false)
            compare(noneCarousel.height, 0)
            const stats = byName("app-stats")
            const shortDesc = byName("app-short-desc")
            verify(shortDesc.y >= stats.y + stats.height + 20,
                "shortDesc stays below stats without overlap: " + shortDesc.y + " >= " + (stats.y + stats.height + 20))
        }

        // Remote picture loading through Backends.core.picture, calm loading
        // and failed states, and zero layout shift on state transitions.
        function test_screenshots_remote_load_calm_states_and_stable_layout() {
            const u0 = "https://res.cdn.office.net/teamsappdata/jira/0.png"
            const u1 = "https://res.cdn.office.net/teamsappdata/jira/1.png"
            const u2 = "https://res.cdn.office.net/teamsappdata/jira/2.png"
            backend.picMap = ({ [u0]: top.goodPic })
            backend.failMap = ({ [u2]: true })

            openWith({ shots: [u0, u1, u2] })
            // Verify screenshots go through Backends.core.picture (not appPicture).
            const picCalls = backend.mockCalls.filter(c => c[0] === "picture").map(c => c[1])
            verify(picCalls.indexOf(u0) >= 0 && picCalls.indexOf(u1) >= 0 && picCalls.indexOf(u2) >= 0,
                "screenshots load through Backends.core.picture: " + JSON.stringify(picCalls))
            const appPicCalls = backend.mockCalls.filter(c => c[0] === "appPicture").map(c => c[1])
            compare(appPicCalls.indexOf(u0), -1, "screenshots do not bypass raster kind check via appPicture")

            const s0 = byName("screenshot-slide-0")
            const s1 = byName("screenshot-slide-1")
            const s2 = byName("screenshot-slide-2")
            const carousel = byName("app-screenshots")
            const shortDesc = byName("app-short-desc")
            const longDesc = byName("app-long-desc")
            const caps = byName("app-caps")

            // Slide 0 becomes ready; Slide 1 stays calm loading; Slide 2 shows calm failed.
            const img0 = walk(s0, it => it.objectName === "shot-image", [], new Set())[0]
            tryCompare(img0, "status", Image.Ready)
            compare(walk(s0, it => it.objectName === "shot-loading", [], new Set())[0].visible, false)
            compare(walk(s0, it => it.objectName === "shot-failed", [], new Set())[0].visible, false)

            compare(walk(s1, it => it.objectName === "shot-loading", [], new Set())[0].visible, true, "Slide 1 loading")
            compare(walk(s1, it => it.objectName === "shot-failed", [], new Set())[0].visible, false)

            compare(walk(s2, it => it.objectName === "shot-loading", [], new Set())[0].visible, false)
            compare(walk(s2, it => it.objectName === "shot-failed", [], new Set())[0].visible, true, "Slide 2 failed")
            compare(walk(s2, it => !!it.text, [], new Set()).length, 0, "a picture that didn't come says nothing")

            // Snapshot layout geometry before state changes.
            const snap = [dialog.width, dialog.height, carousel.height, s0.height, s1.height, s2.height, shortDesc.y, longDesc.y, caps.y]

            // Slide 1 finishes downloading -> transitions from loading to ready without moving anything.
            backend.picMap = ({ [u0]: top.goodPic, [u1]: top.goodPic })
            backend.emoticonsVersion = backend.emoticonsVersion + 1
            const img1 = walk(s1, it => it.objectName === "shot-image", [], new Set())[0]
            tryCompare(img1, "status", Image.Ready)
            compare(walk(s1, it => it.objectName === "shot-loading", [], new Set())[0].visible, false)
            compare([dialog.width, dialog.height, carousel.height, s0.height, s1.height, s2.height, shortDesc.y, longDesc.y, caps.y], snap,
                "layout does not move when screenshot finishes loading")

            // Slide 1 fails later (e.g. corrupt/missing file -> Image.Error) -> calm failed state, still no layout movement.
            backend.picMap = ({ [u0]: top.goodPic, [u1]: "file:///nonexistent/n0673-missing.png" })
            backend.emoticonsVersion = backend.emoticonsVersion + 1
            tryCompare(img1, "status", Image.Error)
            compare(walk(s1, it => it.objectName === "shot-failed", [], new Set())[0].visible, true)
            compare([dialog.width, dialog.height, carousel.height, s0.height, s1.height, s2.height, shortDesc.y, longDesc.y, caps.y], snap,
                "layout does not move when screenshot fails")
        }

        // Everything reachable by keyboard in the smallest allowed window (800 x 600).
        function test_keyboard_reaches_every_control_in_small_window() {
            top.width = 800
            top.height = 600
            openWith()
            tryCompare(dialog, "width", 760)
            compare(dialog.height, 570)

            // Press Tab immediately after opening (no prior mouse click).
            const seen = new Set()
            const flick = byName("app-details-flick")
            for (let step = 0; step < 40; step++) {
                keyClick(Qt.Key_Tab)
                const f = dialog.contentItem.Window.activeFocusItem
                if (f) {
                    if (f.objectName) seen.add(f.objectName)
                    if (f.Accessible && f.Accessible.name) seen.add("a11y:" + f.Accessible.name)
                }
            }
            for (const want of [
                "hero-add",
                "a11y:Share",
                "hero-close",
                "a11y:Includes an agent and uses AI",
                "screenshots-prev",
                "screenshots-next",
                "screenshots-dot-0",
                "a11y:Write a review",
                "a11y:See all reviews",
                "a11y:View detailed permissions",
                "a11y:Permission to read and access",
                "a11y:Atlassian",
                "a11y:2 more",
                "a11y:Trello, Visual boards",
                "a11y:privacy policy",
                "a11y:terms of use",
                "a11y:permissions"
            ]) {
                verify(seen.has(want), "Tab reached " + want + " (saw: " + Array.from(seen).join(", ") + ")")
            }
            verify(flick.contentY > 0, "Tabbing down scrolled mainFlick into view")

            // Sub-view (Write a review) at 800 x 600: Tab escapes TextArea and reaches Submit.
            dialog.viewForTest("write")
            const star1 = byA11y("1 star")[0]
            verify(star1, "star rating radio exists")
            star1.forceActiveFocus()
            keyClick(Qt.Key_Space)
            compare(dialog.rating, 1, "Space picks star rating")
            const writeSeen = new Set()
            for (let step = 0; step < 10; step++) {
                keyClick(Qt.Key_Tab)
                const f = dialog.contentItem.Window.activeFocusItem
                if (f && f.Accessible && f.Accessible.name) writeSeen.add(f.Accessible.name)
            }
            verify(writeSeen.has("Submit"), "Tab escaped TextArea and reached Submit (saw: " + Array.from(writeSeen).join(", ") + ")")

            keyClick(Qt.Key_Escape)
            tryCompare(dialog, "opened", false)
        }

        // ---- The footer's links ----
        function footer(name) { return byName(name || "agreement") }
        function stops(text) { return walk(text, it => it.objectName === "agreement-link", [], new Set()) }
        function focused() { return dialog.contentItem.Window.activeFocusItem }
        function opened() { return backend.mockCalls.filter(c => c[0] === "openExternal").map(c => c[1]) }
        // Every point of a link is in one of its boxes, and no box holds a
        // point of another text.
        function coversItsWords(text) {
            const step = text.contentHeight / text.lineCount
            for (let line = 0; line < text.lineCount; line++) {
                for (let x = 0; x < text.width; x += 3) {
                    const y = (line + 0.5) * step, href = text.linkAt(x, y)
                    const at = stops(text).filter(st => st.modelData.boxes.some(b => x >= b.x && x < b.x + b.width && y >= b.y && y < b.y + b.height))
                    if (at.length !== (href ? 1 : 0) || href && at[0].modelData.href !== href) return "at " + x + ", line " + line + ": " + href + ", " + at.length + " stops"
                }
            }
            return ""
        }
        function test_each_link_of_the_footer_is_a_tab_stop() {
            openWith()
            const text = footer()
            tryVerify(() => stops(text).length === 3)
            compare(stops(text).map(it => it.Accessible.name), ["privacy policy", "terms of use", "permissions"])
            compare(coversItsWords(text), "")
            stops(text)[0].forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Return)
            compare(opened(), ["https://www.atlassian.com/legal/privacy-policy"])
            keyClick(Qt.Key_Tab)
            verify(focused() === stops(text)[1])
            keyClick(Qt.Key_Space)
            compare(opened().length, 2)
            compare(opened()[1], "https://www.atlassian.com/legal/terms")
            keyClick(Qt.Key_Tab)
            verify(focused() === stops(text)[2])
            compare(byName("app-details-flick").contentY, 0)
            keyClick(Qt.Key_Enter)
            verify(byName("app-details-flick").contentY > 100, "to the permissions")
            compare(opened().length, 2)
            // A click still does what it did.
            const privacy = stops(text)[0]
            mouseClick(privacy, privacy.width / 2, privacy.height / 2)
            compare(opened().length, 3)
        }

        // Every link takes a click, though the page under it scrolls.
        function test_a_link_takes_a_click_data() {
            return ["Microsoft AppSource", "View Terms", "Atlassian", "View detailed permissions", "more"].map(t => ({ tag: t }))
        }
        function test_a_link_takes_a_click(row) {
            openWith()
            const link = all(it => it.visible && it.activated !== undefined && it.trigger !== undefined
                                   && (it.text === row.tag || row.tag === "more" && / more$/.test(it.text)))[0]
            verify(link, row.tag)
            let took = 0
            const count = () => took++
            link.activated.connect(count)
            // (What still loads above it moves it on.)
            const flick = byName("app-details-flick")
            tryVerify(() => {
                dialog.revealFocused(link)
                waitForRendering(top)
                const y = link.mapToItem(flick, 0, 0).y
                return y >= 80 && y + link.height <= flick.height
            })
            mouseClick(link)
            compare(took, 1)
            if (row.tag === "View detailed permissions") compare(dialog.view, "permissions")
            else if (row.tag !== "more") compare(opened().length, 1)
        }

        // ---- Jumps to a section ----
        // A fact's tile and the footer's "permissions" bring their section
        // right under the 80 px header, as Teams does: its first line is
        // never behind the header, nor out of view.
        function test_a_section_jumped_to_stands_below_the_header_data() {
            const jumps = [
                { from: "4.3", to: "Reviews" },
                { from: "12K+", to: "Reviews" },
                { from: "Includes an agent", to: "Capabilities in Teams" },
                { from: "Works in", to: "Capabilities in Teams" },
                { from: "Free", to: "Details" },
                { from: "permissions", to: "Permissions overview" }
            ]
            const rows = []
            for (const j of jumps) {
                rows.push({ tag: j.from + ", full size", jump: j })
                rows.push({ tag: j.from + ", smallest window", jump: j, small: true })
                rows.push({ tag: j.from + ", High contrast", jump: j, hc: true })
            }
            return rows
        }
        function jump(from) {
            const links = stops(footer()).filter(it => it.Accessible.name === from)
            const stop = links.concat(all(it => it.objectName === "stat-tile" && it.Accessible.name.indexOf(from) === 0))[0]
            verify(stop, "a stop to press: " + from)
            byName("app-details-flick").contentY = 0
            stop.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Return)
        }
        // Where the section's first line stands in the page's view, and how
        // much of that view the header covers.
        function lineAndHeader(title) {
            const flick = byName("app-details-flick"), header = byName("sticky-close").parent
            const line = walk(flick, it => it.text === title && it.font && it.font.pixelSize === 16 && isVisibleInTree(it), [], new Set())
            compare(line.length, 1, "one heading " + title)
            const y = line[0].mapToItem(flick, 0, 0).y
            return { top: y, bottom: y + line[0].height, view: flick.height, at: flick.contentY, end: flick.contentHeight - flick.height,
                     covered: header.visible ? header.mapToItem(flick, 0, header.height).y : 0 }
        }
        function test_a_section_jumped_to_stands_below_the_header(data) {
            theme.highContrast = !!data.hc
            if (data.small) { top.width = 800; top.height = 600 }
            openWith({ description: "<p>" + "A long story about what this app does for you. ".repeat(60) + "</p>" })
            tryVerify(() => stops(footer()).length === 3)
            jump(data.jump.from)
            const l = lineAndHeader(data.jump.to), said = JSON.stringify(l)
            verify(l.at > 100 && l.covered > 0, "the header is there: " + said)
            verify(l.top >= l.covered, "nothing of the line is behind the header: " + said)
            verify(l.bottom <= l.view, "the line is in view: " + said)
            if (l.at < l.end) compare(l.top, 80, "right under the header: " + said)
        }
        // The header comes once the page is scrolled further than it is high.
        function test_when_the_header_comes() {
            openWith()
            const header = byName("sticky-close").parent
            dialog.scrollForTest(80)
            compare(header.visible, false)
            dialog.scrollForTest(81)
            compare(header.visible, true)
        }
        // So little to scroll that the header doesn't come: the line is in
        // view all the same.
        function test_a_jump_on_a_short_page() {
            openWith({ short: true, rated: false, agent: false, shots: [] })
            tryVerify(() => stops(footer()).length === 3)
            jump("Free")
            const l = lineAndHeader("Details"), said = JSON.stringify(l)
            verify(l.at > 0 && l.at === l.end, "as far as the page goes: " + said)
            compare(l.covered, 0, "no header: " + said)
            verify(l.top >= 0 && l.bottom <= l.view, "the line is in view: " + said)
        }

        // A link that wraps is one stop over both of its parts; two links to
        // one page stay two.
        function test_footer_links_that_wrap_data() {
            return [
                { tag: "two pages", terms: "https://www.atlassian.com/legal/terms" },
                { tag: "one page for both", terms: "https://www.atlassian.com/legal/privacy-policy" }
            ]
        }
        function test_footer_links_that_wrap(data) {
            openWith({ terms: data.terms, name: "An app with a name that is long enough" })
            const text = footer()
            let wrapped = 0
            for (let w = 700; w >= 240; w -= 7) {
                text.width = w
                wait(0)
                tryVerify(() => stops(text).length === 3, 2000, "at " + w)
                compare(stops(text).map(it => it.Accessible.name), ["privacy policy", "terms of use", "permissions"], "at " + w)
                compare(stops(text)[1].modelData.href, data.terms)
                if (data.tag === "two pages") compare(coversItsWords(text), "", "at " + w)
                if (stops(text).some(it => it.modelData.boxes.length === 2)) wrapped++
            }
            verify(wrapped > 0, "a link wrapped at one of the widths")
        }
        function test_the_permissions_page_names_no_link_to_itself() {
            openWith()
            dialog.viewForTest("permissions")
            const text = footer("agreement-permissions")
            tryVerify(() => stops(text).length === 2)
            compare(stops(text).map(it => it.Accessible.name), ["privacy policy", "terms of use"])
        }
        function test_an_app_without_addresses_has_no_empty_stop() {
            openWith({ privacy: "", terms: "" })
            tryVerify(() => stops(footer()).length === 1)
            compare(stops(footer())[0].Accessible.name, "permissions")
        }

        // ---- Write a review and Report review ----
        function test_submit_looks_off_until_there_is_a_rating_data() {
            return [{ tag: "light" }, { tag: "dark", dark: true }, { tag: "High contrast", hc: true }]
        }
        function test_submit_looks_off_until_there_is_a_rating(data) {
            theme.dark = !!data.dark
            theme.highContrast = !!data.hc
            openWith()
            dialog.viewForTest("write")
            const submit = byName("review-submit"), text = walk(submit, it => it.text === "Submit", [], new Set())[0]
            compare(String(submit.color), String(theme.bgDisabled))
            compare(String(text.color), String(theme.disabled))
            compare(submit.border.width, data.hc ? 1 : 0)
            dialog.rating = 3
            compare(String(submit.color), String(theme.checkedFill))
            compare(submit.border.width, 0)
        }
        // Turned off with the keyboard in it, it is no Tab stop once left.
        function test_submit_turned_off_with_the_keyboard_lets_go() {
            openWith()
            dialog.viewForTest("write")
            const submit = byName("review-submit")
            compare(submit.activeFocusOnTab, false)
            dialog.rating = 3
            submit.forceActiveFocus(Qt.TabFocusReason)
            tryCompare(submit, "activeFocus", true)
            dialog.rating = 0
            submit.nextItemInFocusChain(false).forceActiveFocus(Qt.BacktabFocusReason)
            compare(submit.activeFocus, false)
            compare(submit.activeFocusOnTab, false)
        }
        function test_a_long_name_does_not_cover_submit() {
            backend.userMail = "a.very.long.name.of.a.person@".repeat(12)
            openWith()
            dialog.viewForTest("write")
            const submit = byName("review-submit"), box = all(it => it.checked !== undefined && it.indicator !== undefined)[0]
            tryVerify(() => box.height > 72, 2000, "the name wraps")
            verify(submit.y >= box.y + box.height, submit.y + " under " + (box.y + box.height))
            verify(submit.parent.height >= submit.y + submit.height)
            backend.userMail = ""
        }
        function test_the_report_reasons_are_one_tab_stop() {
            openWith()
            dialog.showReport({ id: "r1" })
            const reason = i => byName("report-reason-" + i)
            tryVerify(() => reason(3) !== null)
            reason(0).forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            verify(focused() === reason(2))
            compare(dialog.reportReason, "InvalidReview")
            keyClick(Qt.Key_Tab)
            verify(focused() !== reason(3), "the comment, not the next reason")
            keyClick(Qt.Key_X)
            keyClick(Qt.Key_Tab)
            compare(focused().Accessible.name, "Submit")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Backtab)
            verify(focused() === reason(2), "back on the chosen one")
            compare(dialog.reportReason, "InvalidReview")
            keyClick(Qt.Key_Backtab)
            verify(focused() !== reason(2) && focused() !== reason(1), "out of the reasons")
            // Round: from the first to the last.
            reason(2).forceActiveFocus(Qt.TabFocusReason)
            for (let i = 0; i < 3; i++) keyClick(Qt.Key_Up)
            compare(dialog.reportReason, "Other")
            // Another review starts with the first again.
            keyClick(Qt.Key_Backtab)
            dialog.showReport({ id: "r2" })
            compare(dialog.reportReason, "OffensiveContent")
            keyClick(Qt.Key_Tab)
            verify(focused() === reason(0), "Tab lands on the chosen one")
            compare(dialog.reportReason, "OffensiveContent", "and chooses nothing")
        }
        // The keyboard goes along with the page: one opened from a button starts
        // on its Back, and going back returns to that button.
        function test_a_page_opened_by_keyboard_starts_on_back_data() {
            return [{ tag: "permissions", from: "View detailed permissions" }, { tag: "reviews", from: "See all reviews" }, { tag: "write", from: "Write a review" }]
        }
        function test_a_page_opened_by_keyboard_starts_on_back(data) {
            openWith()
            const from = byA11y(data.from)[0]
            from.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Return)
            compare(dialog.view, data.tag)
            tryVerify(() => focused().visible && focused().Accessible.name === "Back")
            keyClick(Qt.Key_Return)
            compare(dialog.view, "main")
            tryVerify(() => focused() === from)
        }
        // Two pages deep, and back from there step by step.
        function test_a_review_reported_by_keyboard_and_back() {
            openWith()
            const seeAll = byA11y("See all reviews")[0]
            seeAll.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Return)
            appHostBackend.appReviewsJson = JSON.stringify({ app: "jira-1", sort: "recent", count: 1, more: false, reviews: [{ id: "r1", title: "Great workflow", rating: 5, author: "Pat", when: "2 days ago", content: "", developer_reply: "" }] })
            tryVerify(() => focused().Accessible.name === "Back")
            tryVerify(() => byA11y("Report review").length > 0)
            const report = byA11y("Report review")[0]
            report.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Return)
            compare(dialog.view, "report")
            tryVerify(() => focused().visible && focused().Accessible.name === "Back")
            keyClick(Qt.Key_Return)
            compare(dialog.view, "reviews")
            tryVerify(() => focused() === report)
            // (The best reviews are asked for again; See all is there meanwhile.)
            dialog.back()
            compare(all(it => it.visible && it.text === "Be the first to write a review").length, 0)
            tryVerify(() => focused() === seeAll)
        }
        // Added, the button goes: the keyboard is on Close, where a second
        // Enter adds nothing twice.
        function test_the_add_button_goes_under_the_keyboard() {
            dialog.offerOpen = false
            const d = openWith()
            byName("hero-add").forceActiveFocus(Qt.TabFocusReason)
            d.installed = true
            appHostBackend.appDetailsJson = JSON.stringify({ app: d.id, details: d })
            verify(!byName("hero-add").visible)
            tryVerify(() => focused().visible && focused().Accessible.name === "Close")
        }
        // The mouse takes no focus, so there is none to take along; a page that
        // takes a field of its own keeps it there.
        function test_a_page_opened_by_mouse_or_with_a_field() {
            openWith()
            const at = focused()
            const from = byA11y("See all reviews")[0]
            dialog.revealFocused(from)
            waitForRendering(top)
            mouseClick(from)
            compare(dialog.view, "reviews")
            wait(50)
            compare(focused(), at)
            dialog.back()
            dialog.openRequest()
            const reason = focused()
            verify(reason.visible && reason !== at)
            wait(50)
            compare(focused(), reason)
        }

        function test_a_review_without_a_title() {
            const d = openWith()
            appHostBackend.appReviewsJson = JSON.stringify({ app: d.id, sort: "highest", count: 1, more: false,
                reviews: [{ id: "r1", title: "", rating: 5, author: "Pat", when: "2 days ago", content: "", developer_reply: "" }] })
            tryVerify(() => all(it => it.text === "Jira review").length > 0)
        }
    }
}
