// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// OneDrive Copilot's knowledge agent (OdspCopilotPane.qml): its tools are
// kept only on Microsoft's CDN, *.public.onecdn.static.microsoft (Q25,
// TASK-0566). Matched on the parsed address: https, no user or password,
// the default port, and the host ending in that domain on a label
// boundary. Tested by desktop/tests/ka_tools_url.test.mjs.

const CDN = ".public.onecdn.static.microsoft";

/// Whether `u` is a knowledge-agent tools address on Microsoft's CDN.
export function isKaToolsUrl(u) {
    let url;
    try {
        url = new URL(String(u));
    } catch (e) {
        return false;
    }
    if (url.protocol !== "https:" || url.username || url.password || url.port) return false;
    const host = url.hostname.toLowerCase();
    if (!host.endsWith(CDN)) return false;
    return host.slice(0, -CDN.length).split(".").every(l => /^[a-z0-9-]+$/.test(l));
}
