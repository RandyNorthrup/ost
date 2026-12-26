// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Sign out asks first, as Teams does (TASK-1212): where the main window
//! wires its question (the dialog's own behaviour: tst_sign_out_dialog.qml).

/// The text of `src` from `start` to the end of its line block `end`.
fn between<'a>(src: &'a str, start: &str, end: &str) -> &'a str {
    let at = src.find(start).unwrap_or_else(|| panic!("no {start}"));
    let rest = &src[at..];
    &rest[..rest
        .find(end)
        .unwrap_or_else(|| panic!("no {end} after {start}"))]
}

// The profile menu's Sign out asks; only the question's Sign out signs out
// (no other way in Main.qml), and the question gets its words from the call
// and from whether drafts roam, its Learn more only as an https link.
#[test]
fn sign_out_asks_first_and_only_its_answer_signs_out() {
    let main = include_str!("../qml/Main.qml");
    let bar = between(main, "    TitleBar {\n        id: titleBar", "\n    }\n");
    assert!(bar.contains("onSignOut: window.askSignOut()"), "{bar}");
    assert_eq!(
        main.matches("backend.signOut()").count(),
        1,
        "one way to sign out"
    );
    let dialog = between(main, "    SignOutDialog {", "\n    }\n");
    for line in [
        "onConfirmed: backend.signOut()",
        "onCancelled: titleBar.focusProfile()",
        "onAddAccount: backend.addAccount()",
        "onLearnMore: link => backend.openExternal(link)",
        // The call as it is now, live (not read once at opening).
        "callState: callBackend.callState",
        "heldCallsJson: callBackend.callHeldCallsJson",
    ] {
        assert!(dialog.contains(line), "{line} in:\n{dialog}");
    }
    let ask = between(main, "    function askSignOut() {", "\n    }\n");
    assert!(!ask.contains("inCall"), "set once: {ask}");
    for line in [
        "d.draftsRoam = backend.draftsRoam()",
        "backend.ecsSetting(\"auth\", \"disableAddAccountWhenSigningOut\") !== \"true\"",
        "url.startsWith(\"https://\")",
        "d.ask()",
    ] {
        assert!(ask.contains(line), "{line} in:\n{ask}");
    }
    // Nothing in the question hangs up: a call ends on the way out.
    let qml = include_str!("../qml/SignOutDialog.qml");
    for word in ["hangUp", "leaveCall", "callBackend"] {
        assert!(!qml.contains(word), "{word} in SignOutDialog.qml");
    }
}

// Its words are Teams', by their ids.
#[test]
fn the_question_uses_teams_strings_by_id() {
    let qml = include_str!("../qml/SignOutDialog.qml");
    for id in [
        "auth:kbflmkjra",
        "auth:k7pedd1z7",
        "auth:kdgtq4yd1",
        "auth:k2ho0aria",
        "auth:kaplin8y3",
        "auth:k757h3k1e",
        "auth:kam895gjx",
        "auth:k3zqen0rm",
        "auth:k9tizcm7v",
        "auth:k8pmti1y7",
        "auth:k6ak3v8wp",
    ] {
        assert!(qml.contains(&format!("\"{id}\")")), "{id}");
    }
}
