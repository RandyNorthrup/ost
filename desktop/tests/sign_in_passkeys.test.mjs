import { test } from "node:test";
import assert from "node:assert/strict";
import { runInNewContext } from "node:vm";
import { withoutPasskeys } from "../qml/sign_in_passkeys.mjs";

function page(origin) {
    const context = {
        location: { origin },
        PublicKeyCredential: class {},
        navigator: { credentials: {
            get: async ({ password }) => password,
            create: async ({ password }) => password,
        } },
        DOMException,
    };
    runInNewContext(withoutPasskeys, context);
    return context;
}

test("Microsoft work sign-in cannot start a passkey prompt but can use passwords", async () => {
    const context = page("https://login.microsoftonline.com");
    assert.equal(context.PublicKeyCredential, undefined);
    for (const action of ["get", "create"]) {
        const credentials = context.navigator.credentials;
        await assert.rejects(credentials[action]({ publicKey: {} }), { name: "NotSupportedError" });
        assert.equal(await credentials[action]({ password: true }), true);
    }
});

test("other origins retain passkey support", () => {
    for (const origin of ["https://login.live.com", "https://login.microsoftonline.com.example", "http://login.microsoftonline.com"]) {
        assert.equal(typeof page(origin).PublicKeyCredential, "function");
    }
});
