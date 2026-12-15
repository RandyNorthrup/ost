// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// DeviceSignInCard.qml's view of the sign-in finished in the user's own
// browser (backend.deviceSignInJson; issue #402: a passkey in the browser
// or a password manager, which OST's web view can't reach, used through
// Microsoft's device-code sign-in). Tested by
// desktop/tests/device_sign_in.test.mjs.

/// The card for `json` (the backend's deviceSignInJson), or null when no
/// browser sign-in is under way: `step` ("starting", "waiting" or
/// "failed"), `code` and `url` (while waiting), `failure` ("declined",
/// "expired", "blocked" or "failed"), `detail` (a failure's first line),
/// `primary` (the main button: "open" the browser, "retry", or "" for
/// none) and `copy` (Copy code offered).
export function view(json) {
    let v;
    try {
        v = json ? JSON.parse(json) : null;
    } catch (e) {
        return null;
    }
    if (!v || typeof v !== "object") {
        return null;
    }
    const step = ["starting", "waiting", "failed"].indexOf(v.state) >= 0 ? v.state : "";
    if (!step) {
        return null;
    }
    const code = step === "waiting" && typeof v.code === "string" ? v.code : "";
    const url = step === "waiting" && typeof v.url === "string" && /^https:\/\//.test(v.url) ? v.url : "";
    const failure = step !== "failed" ? ""
        : ["declined", "expired", "blocked"].indexOf(v.failure) >= 0 ? v.failure : "failed";
    // Blocked by the organization: trying again can't help; the way on is
    // Microsoft's page in OST (another way to sign in).
    const primary = step === "waiting" && url ? "open" : step === "failed" && failure !== "blocked" ? "retry" : "";
    return {
        step,
        code,
        url,
        failure,
        detail: step === "failed" && typeof v.detail === "string" ? v.detail : "",
        primary,
        copy: code.length > 0,
    };
}
