// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// AppAuthWindow.qml's check of an app sign-in address against the app's
// validDomains (Teams' F6, 197100): https, the host matched label by label
// on the parsed address, `*` standing for one label (or part of one),
// without case; Teams' local.teams.office.com always passes. A domain with
// a port or a path takes only that port, or that path and what's under it;
// a message origin (`originOnly`: no path) needs only the host and port.
// Tested by desktop/tests/app_auth_domain.test.mjs.
//
// Source text, not a function: it runs in the window's hidden host page
// (Chromium), and compiled QML keeps no function source to send.
export const OK_DOMAIN_SOURCE = String.raw`const okDomain = (u, list, originOnly) => {
    let url;
    try { url = new URL(String(u)) } catch (e) { return false }
    if (url.protocol !== "https:" || url.username || url.password) return false;
    const label = /^[a-z0-9-]+$/;
    const host = url.hostname.toLowerCase().split(".");
    if (!host.every(l => label.test(l))) return false;
    const path = url.pathname.toLowerCase();
    return (Array.isArray(list) ? list : []).concat(["local.teams.office.com"]).some(d => {
        d = String(d || "").trim().toLowerCase().replace(/^https:\/\//, "").replace(/\/+$/, "");
        if (!d) return false;
        const slash = d.indexOf("/");
        const hostPort = slash < 0 ? d : d.slice(0, slash), dPath = slash < 0 ? "" : d.slice(slash);
        const colon = hostPort.indexOf(":");
        const dHost = colon < 0 ? hostPort : hostPort.slice(0, colon);
        let dPort = colon < 0 ? "" : hostPort.slice(colon + 1);
        if (dPort === "443") dPort = "";
        if (dPort !== url.port) return false;
        const labels = dHost.split(".");
        if (labels.length !== host.length) return false;
        const ok = labels.every((p, i) => {
            if (!/^[a-z0-9*-]+$/.test(p)) return false;
            if (p.indexOf("*") < 0) return p === host[i];
            return new RegExp("^" + p.split("*").join("[a-z0-9-]+") + "$").test(host[i]);
        });
        if (!ok) return false;
        return originOnly || !dPath || path === dPath || path.indexOf(dPath + "/") === 0;
    });
};`;
