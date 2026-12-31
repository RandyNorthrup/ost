// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The lobby's mic switch and the call that waits there (Main.qml, TASK-1258):
// Main.qml's own functions, run on stand-ins for the pre-join's window and
// the call's backend. `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const main = readFileSync(new URL("../qml/Main.qml", import.meta.url), "utf8");
const names = ["lobbyMicSwitched", "lobbyConsentMutes", "lobbyMicFollows", "lobbyScreenTakesCall"];
const source = names
    .map(name => {
        const m = main.match(new RegExp(`^    function ${name}\\(.*?^    }$`, "ms"));
        assert.ok(m, name);
        return m[0];
    })
    .join("\n");

/// A pre-join with its mic on in the lobby of its meeting's call. `clicks`:
/// what its switch told the backend as a click of yours.
function lobby(calls = {}) {
    const clicks = [];
    const headset = [];
    const scope = {
        lobbyMicTaking: false,
        // (What a headset hears: whether the screen shows the mic on.)
        syncHeadset() { headset.push(this.window.calls.lobbyMicOn()); },
        window: { muteOnJoin: false },
        preJoin: {
            visible: true, lobby: true, joinUrl: "one", mic: true, note: false,
            get micOn() { return this.mic; },
            set micOn(on) { if (on !== this.mic) { this.mic = on; scope.lobbyMicSwitched(this); } },
            micOffAsRecorded() { this.micOn = false; this.note = true; }
        }
    };
    scope.window.calls = {
        callMuted: false, agreedMicWaits: false, agreedWaits: false, callRecordingConsentRequired: false, asked: null,
        isLobbyJoin: url => url === "one",
        lastJoinJson: () => "{}",
        lobbyMic(url, muted) { clicks.push(muted); this.asked = muted; return "taken"; },
        lobbyMicOn() { return !(this.asked === null ? this.callMuted : this.asked) || this.agreedMicWaits; },
        ...calls
    };
    // (Main.qml's functions read these by name; `with` finds them.)
    Object.assign(scope, new Function("scope", `with (scope) { ${source}\nreturn { ${names.join(", ")} } }`)(scope));
    return { ...scope, scope, clicks, headset, p: scope.preJoin, calls: scope.window.calls, window: scope.window };
}

test("the recording's question turns the switch off with its note, which is no click", () => {
    const l = lobby({ callRecordingConsentRequired: true });
    l.lobbyConsentMutes();
    assert.deepEqual([l.p.micOn, l.p.note, l.window.muteOnJoin, l.clicks], [false, true, true, []]);
});

test("agreed before joining: the switch stays on until that counts or doesn't", () => {
    const l = lobby({ callRecordingConsentRequired: true, callMuted: true, agreedWaits: true, agreedMicWaits: true });
    l.lobbyScreenTakesCall(l.p);
    l.lobbyConsentMutes();
    l.lobbyMicFollows();
    assert.deepEqual([l.p.micOn, l.p.note, l.window.muteOnJoin], [true, false, false]);
    l.calls.agreedWaits = false;
    l.calls.agreedMicWaits = false;
    l.lobbyMicFollows();
    assert.deepEqual([l.p.micOn, l.window.muteOnJoin, l.clicks], [false, true, []]);
});

test("a Yes that opens the call's mic, and a headset's mute, move the switch", () => {
    const l = lobby({ callMuted: true });
    l.lobbyScreenTakesCall(l.p);
    assert.equal(l.p.micOn, false);
    l.calls.asked = false;
    l.calls.callMuted = false;
    l.lobbyMicFollows();
    assert.deepEqual([l.p.micOn, l.window.muteOnJoin], [true, false]);
    l.calls.asked = true;
    l.calls.callMuted = true;
    l.lobbyMicFollows();
    assert.deepEqual([l.p.micOn, l.window.muteOnJoin, l.clicks], [false, true, []]);
});

test("on and off again quickly: the call's late answer to the first doesn't turn it back on", () => {
    const l = lobby({ callMuted: true });
    l.lobbyScreenTakesCall(l.p);
    l.p.micOn = true;
    l.p.micOn = false;
    l.calls.callMuted = false;
    l.lobbyMicFollows();
    assert.deepEqual([l.p.micOn, l.window.muteOnJoin, l.clicks], [false, true, [false, true]]);
    // A headset heard each press as asked, before the call had done it.
    assert.deepEqual(l.headset, [true, false]);
});

test("another meeting's pre-join keeps its switch", () => {
    const l = lobby({ callMuted: true, callRecordingConsentRequired: true });
    l.p.joinUrl = "two";
    l.lobbyConsentMutes();
    l.lobbyMicFollows();
    assert.deepEqual([l.p.micOn, l.p.note, l.window.muteOnJoin], [true, false, false]);
});
