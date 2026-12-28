// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A scheduled message's row while its cancel is on its way (TASK-1178): no
// Edit (an edit saved then would go onto a message about to be deleted),
// neither by its hover bar's act, the E key nor its menu, and no Delete
// again; a cancel that failed offers Edit and Delete again; a message sent
// before its cancel could go offers only Delete, which takes its note away.
// The chat's, a channel's and a post window's hover bars ask
// Theme.scheduledEditable; the menu and E go through MessageHost.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 900
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy" }) }) }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend; mockReturns: ({ translationSettingsJson: "{}" }) }
    AppHostBackend { id: appHostBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
        Backends.appHost = appHostBackend
    }

    TestCase {
        name: "ScheduledRowActions"
        when: windowShown

        function row(state) {
            return { id: "scheduled:1798000011785", draft_id: "1798000011785", mine: true, kind: "message", text: "at two",
                     scheduled_at: Date.now() + 3600000, cancel_state: state }
        }
        function host() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/MessageHost.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const h = createTemporaryObject(c, top, { width: 900, height: 700, messages: [] })
            verify(h)
            return h
        }
        function keys(h, m) { return h.messageMenuItems(m, false, "chat").map(it => it.key) }

        function test_cancelling_offers_no_edit_or_delete() {
            const h = host()
            const m = row("cancelling")
            verify(!theme.scheduledEditable(m), "no Edit act")
            compare(keys(h, m), [])
            h.startEdit(m)
            compare(h.editingId, "", "E doesn't open its edit")
        }
        // One Teams hasn't yet (TASK-1002) has nothing to edit or delete
        // there; while an edit is on its way, no other one starts.
        function test_on_its_way_data() {
            return [{ tag: "scheduling", menu: [] }, { tag: "waiting", menu: [] },
                    { tag: "saving", menu: ["delete-scheduled"] }, { tag: "unsaved", menu: ["delete-scheduled"] }]
        }
        function test_on_its_way(d) {
            const h = host()
            const m = row(d.tag)
            verify(!theme.scheduledEditable(m), "no Edit act")
            compare(keys(h, m), d.menu)
            h.startEdit(m)
            compare(h.editingId, "", "E doesn't open its edit")
        }
        function test_a_failed_cancel_offers_them_again() {
            const h = host()
            for (const st of ["", "failed"]) {
                const m = row(st)
                verify(theme.scheduledEditable(m), st)
                compare(keys(h, m), ["delete-scheduled"])
                h.editingId = ""
                h.startEdit(m)
                compare(h.editingId, m.id, st)
            }
        }
        function test_sent_first_offers_only_delete() {
            const h = host()
            const m = row("sent")
            verify(!theme.scheduledEditable(m))
            compare(keys(h, m), ["delete-scheduled"])
            h.startEdit(m)
            compare(h.editingId, "")
        }
    }
}
