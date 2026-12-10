// Run only in the opt-in work sign-in view, before Microsoft checks WebAuthn.
// This does not select an MFA method or change what the tenant requires.
export const withoutPasskeys = `(() => {
    if (location.origin !== "https://login.microsoftonline.com") return;

    const credentials = navigator.credentials;
    if (credentials) {
        for (const action of ["get", "create"]) {
            if (typeof credentials[action] !== "function") continue;
            const invoke = credentials[action].bind(credentials);
            credentials[action] = (...args) => args[0]?.publicKey
                ? Promise.reject(new DOMException("Passkeys are unavailable in this sign-in", "NotSupportedError"))
                : invoke(...args);
        }
    }
    delete globalThis.PublicKeyCredential;
    delete globalThis.AuthenticatorAssertionResponse;
    delete globalThis.AuthenticatorAttestationResponse;
})();`;
