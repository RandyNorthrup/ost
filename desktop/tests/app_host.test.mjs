// The TeamsJS host's origin checks (desktop/src/app_host.js, TASK-0353),
// with Node's own test runner and no packages: `node --test desktop/tests/`.
//
// The host runs in a sandbox that stands in for its page: the web channel
// object `ost` (config, native calls, events), the app's iframe (whose
// window records what the host posts to it) and the page's message
// listener, which the tests feed with messages from chosen origins and
// windows. URL parsing is Node's own, as the browser's would be.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const SOURCE = readFileSync(new URL("../src/app_host.js", import.meta.url), "utf8");

const APP = "https://tasks.office.com";
const VALID = "https://contoso.sharepoint.com";
const FOREIGN = "https://evil.example";
const DOMAINS = ["*.sharepoint.com", "outlook.office.com"];

// Load the host with `source` (app_host.js unless a test changes it).
async function host({ source = SOURCE, cfg = {}, fullTrust = false } = {}) {
    const posted = [];
    const requests = [];
    const events = [];
    const logs = [];
    const listeners = [];
    const signals = {};
    const signal = name => ({ connect: f => { signals[name] = f } });
    const config = Object.assign({
        hostId: "h1", appId: "app-1", title: "App", url: APP + "/Home/Planner", frameContext: "content",
        hostClientType: "desktop", context: { tid: "tenant", userObjectId: "user", loginHint: "u@test", userPrincipalName: "u@test", theme: "default" }
    }, cfg);
    let reply = null;
    const answers = {
        validDomains: () => JSON.stringify({ domains: DOMAINS, fullTrust }),
        sso: () => JSON.stringify({ token: "token" }),
        naa: () => "naa-answer",
        joinedTeams: () => JSON.stringify({ userJoinedTeams: [{ teamId: "t1" }] }),
        saveTab: () => JSON.stringify({ ok: true })
    };
    const ost = {
        config: JSON.stringify(config),
        theme: "dark",
        reply: { connect: f => { reply = f } },
        request: (kind, id, payload) => {
            requests.push({ kind, payload: plain(JSON.parse(payload)) });
            const a = answers[kind];
            setTimeout(() => reply(id, a ? a() : "{}"), 0);
        },
        event: (name, json) => events.push({ name, data: JSON.parse(json) }),
        log: text => logs.push(text),
        relaunchRequested: signal("relaunchRequested"),
        saveRequested: signal("saveRequested"),
        taskFinished: signal("taskFinished"),
        frameMessage: signal("frameMessage"),
        themeChanged: signal("themeChanged")
    };
    // The app frame's window: what the host posts to it, with the target
    // origin it names (the browser delivers only on a match).
    const appWindow = { postMessage: (data, target) => posted.push({ data: plain(data), target }) };
    const frame = {
        contentWindow: appWindow, style: {}, attributes: {}, src: "",
        setAttribute(k, v) { this.attributes[k] = v }
    };
    const sandbox = {
        qt: { webChannelTransport: {} },
        QWebChannel: function (transport, ready) { ready({ objects: { ost } }) },
        performance, URL, setTimeout, clearTimeout, console,
        addEventListener: (type, f) => { if (type === "message") listeners.push(f) },
        document: {
            createElement: tag => {
                if (tag === "iframe") return frame;
                return { setAttribute() {}, appendChild() {}, submit() {}, remove() {} };
            },
            body: { appendChild() {} }
        }
    };
    vm.createContext(sandbox);
    vm.runInContext("var window = globalThis;", sandbox);
    const win = vm.runInContext("globalThis", sandbox);
    vm.runInContext(source, sandbox, { filename: "app_host.js" });
    await settle();
    // A message as the browser hands it to the page.
    const message = (data, origin, source = appWindow) => {
        for (const f of listeners) f({ data, origin, source });
    };
    // A window nested in the app's frame (its top is the host page), and
    // one that isn't (another top-level window).
    const nestedWindow = () => ({ top: win, postMessage: (data, target) => posted.push({ data: plain(data), target, nested: true }) });
    const otherWindow = () => ({ top: {}, postMessage: (data, target) => posted.push({ data: plain(data), target, other: true }) });
    let n = 0;
    // A TeamsJS request; resolves with what the host answered (by id).
    const ask = async (func, origin, { args = [], source, extra = {} } = {}) => {
        const id = ++n;
        const before = posted.length;
        message(Object.assign({ id, uuidAsString: "u" + id, func, args }, extra), origin, source);
        await settle();
        return posted.slice(before).filter(p => p.data && p.data.id === id);
    };
    return { ask, message, posted, requests, events, logs, signals, frame, nestedWindow, otherWindow };
}

// A copy made in this realm: the sandbox's arrays and objects have its own
// prototypes, which deepStrictEqual tells apart.
function plain(x) {
    return x === undefined ? x : JSON.parse(JSON.stringify(x));
}

// Let the host's promises and timers (native answers) run.
async function settle() {
    for (let i = 0; i < 5; i++) await new Promise(r => setTimeout(r, 0));
}

// Teams' events the host sends the app (here: the theme changing).
async function eventTargets(h) {
    const before = h.posted.length;
    h.signals.themeChanged();
    await settle();
    return h.posted.slice(before).filter(p => p.data && p.data.func === "themeChange").map(p => p.target);
}

test("the app's first origin is answered, to that origin", async () => {
    const h = await host();
    assert.equal(h.frame.src, APP + "/Home/Planner");
    for (const func of ["initialize", "getContext", "authentication.getUser"]) {
        const r = await h.ask(func, APP);
        assert.equal(r.length, 1, func);
        assert.equal(r[0].target, APP, func);
        assert.equal(r[0].data.origin, APP, func);
    }
});

test("a page outside the app's domains gets no answers and no token", async () => {
    const h = await host();
    for (const func of ["initialize", "getContext", "authentication.getUser", "authentication.getAuthToken", "navigateCrossDomain",
        "nestedAppAuth.execute", "settings.getSettings"]) {
        const r = await h.ask(func, FOREIGN, { args: func === "navigateCrossDomain" ? [VALID + "/x"] : [] });
        assert.deepEqual(r, [], func);
        assert.ok(h.logs.some(l => l.startsWith("ignored " + func + " from a page outside")), func);
    }
    assert.deepEqual(h.requests.filter(q => q.kind !== "validDomains"), [], "no native call (sso, naa) for a foreign page");
    assert.equal(h.frame.src, APP + "/Home/Planner", "a foreign page can't navigate the frame");
});

test("Teams' events go to the app's current origin only", async () => {
    const h = await host();
    await h.ask("registerHandler", APP, { args: ["themeChange"] });
    assert.deepEqual(await eventTargets(h), [APP]);
    // A foreign page doesn't become the current origin.
    await h.ask("getContext", FOREIGN);
    assert.deepEqual(await eventTargets(h), [APP]);
});

test("a valid domain is answered and becomes the current origin", async () => {
    const h = await host();
    await h.ask("registerHandler", APP, { args: ["themeChange"] });
    const r = await h.ask("getContext", VALID);
    assert.equal(r.length, 1);
    assert.equal(r[0].target, VALID);
    assert.deepEqual(await eventTargets(h), [VALID]);
    // The first origin is still the app's.
    assert.equal((await h.ask("getContext", APP)).length, 1);
    assert.deepEqual(await eventTargets(h), [APP]);
});

test("look-alike and non-https origins are not the app's", async () => {
    const h = await host();
    for (const from of ["http://tasks.office.com", "https://tasks.office.com.evil.example", "https://contoso.sharepoint.com.evil.example",
        "https://a.b.sharepoint.com", "https://sharepoint.com", "https://outlook.office.com.evil.example", "null", ""]) {
        assert.deepEqual(await h.ask("getContext", from), [], from);
    }
    assert.equal((await h.ask("getContext", "https://OUTLOOK.office.com")).length, 1, "domains match without case");
});

test("getAuthToken asks OST with the asking origin", async () => {
    const h = await host();
    const r = await h.ask("authentication.getAuthToken", APP, { args: [{ resources: [APP] }] });
    assert.deepEqual(r.map(p => p.data.args), [[true, "token"]]);
    const sso = h.requests.filter(q => q.kind === "sso");
    assert.equal(sso.length, 1);
    assert.equal(sso[0].payload.origin, APP);
    // From a page on one of the app's other domains: that page's origin,
    // which OST checks before minting (sso_origin_allowed).
    await h.ask("authentication.getAuthToken", VALID, { args: [{ resources: [VALID] }] });
    assert.deepEqual(h.requests.filter(q => q.kind === "sso").map(q => q.payload.origin), [APP, VALID]);
});

test("frames nested in the app may only use nestedAppAuth, with their own origin for the broker", async () => {
    const h = await host({ cfg: { deepNaa: true } });
    const nested = h.nestedWindow();
    // NAA's broker checks the nested page's origin itself: OST passes it on.
    const r = await h.ask("nestedAppAuth.execute", FOREIGN, { source: nested, extra: { data: "{\"request\":1}" } });
    assert.deepEqual(r.map(p => [p.target, p.data.args]), [[FOREIGN, [null, "naa-answer"]]]);
    const naa = h.requests.filter(q => q.kind === "naa");
    assert.equal(naa.length, 1);
    assert.equal(naa[0].payload.origin, FOREIGN);
    assert.equal(naa[0].payload.nested, true);
    assert.equal(naa[0].payload.requestedTrust, false);
    // Anything else from a nested frame, even on the app's origin, is dropped.
    for (const func of ["getContext", "authentication.getAuthToken", "initialize"]) assert.deepEqual(await h.ask(func, APP, { source: h.nestedWindow() }), [], func);
    // A window that isn't in the app's frame gets nothing, NAA included.
    for (const func of ["getContext", "nestedAppAuth.execute"]) assert.deepEqual(await h.ask(func, APP, { source: h.otherWindow() }), [], func);
    assert.equal(h.requests.filter(q => q.kind === "naa").length, 1);
});

test("nested NAA is off for an app without deeply nested auth", async () => {
    const h = await host({ cfg: { deepNaa: false } });
    assert.deepEqual(await h.ask("nestedAppAuth.execute", APP, { source: h.nestedWindow(), extra: { data: "{}" } }), []);
    assert.equal(h.requests.filter(q => q.kind === "naa").length, 0);
});

test("nested NAA is off unless the host says it is on (H-01)", async () => {
    // No deepNaa in the configuration (the context call failed): off, and
    // the runtime doesn't offer it either.
    const h = await host();
    assert.deepEqual(await h.ask("nestedAppAuth.execute", APP, { source: h.nestedWindow(), extra: { data: "{}" } }), []);
    assert.equal(h.requests.filter(q => q.kind === "naa").length, 0);
    const [init] = await h.ask("initialize", APP, { args: ["2.0"] });
    const runtime = JSON.parse(init.data.args[3]);
    assert.equal(runtime.isDeeplyNestedAuthSupported, false);
    assert.equal(runtime.canParentManageNAATrustedOrigins, false);
    // The app's own frame still has NAA, and says it isn't nested.
    await h.ask("nestedAppAuth.execute", APP, { extra: { data: "{}" } });
    assert.deepEqual(h.requests.filter(q => q.kind === "naa").map(q => q.payload.nested), [false]);
});

test("teams.fullTrust and joinedTeams are for full-trust apps only (M-02.3)", async () => {
    const supportsTeams = async h => {
        const [init] = await h.ask("initialize", APP, { args: ["2.0"] });
        return "teams" in JSON.parse(init.data.args[3]).supports;
    };
    const plain = await host();
    assert.equal(await supportsTeams(plain), false, "not advertised to other apps");
    const r = await plain.ask("getUserJoinedTeams", APP);
    assert.deepEqual(r.map(p => p.data.args), [[{ userJoinedTeams: [] }]]);
    assert.equal(plain.requests.filter(q => q.kind === "joinedTeams").length, 0, "OST isn't even asked");

    const trusted = await host({ fullTrust: true });
    assert.equal(await supportsTeams(trusted), true);
    const t = await trusted.ask("getUserJoinedTeams", APP);
    assert.deepEqual(t.map(p => p.data.args), [[{ userJoinedTeams: [{ teamId: "t1" }] }]]);
});

test("joinedTeams and getChatMembers name the asking page, for OST to check", async () => {
    const h = await host({ fullTrust: true, cfg: { context: { tid: "tenant", chatId: "19:chat@thread.v2", userObjectId: "user", loginHint: "u@test", userPrincipalName: "u@test", theme: "default" } } });
    await h.ask("getUserJoinedTeams", APP);
    await h.ask("getChatMembers", APP);
    for (const kind of ["joinedTeams", "chatMembers"]) {
        const q = h.requests.filter(r => r.kind === kind);
        assert.equal(q.length, 1, kind);
        assert.equal(q[0].payload.origin, APP, kind);
    }
});

test("only an app with deeply nested NAA manages trusted origins (Q25)", async () => {
    // Without deeply nested NAA, adding its own origin makes nothing trusted.
    const off = await host({ cfg: { deepNaa: false } });
    const [r] = await off.ask("nestedAppAuth.manageNAATrustedOrigins", APP, { args: [{ action: "ADD", appOrigins: [APP] }] });
    assert.equal(r.data.args[0].status, "limited");
    await off.ask("nestedAppAuth.execute", APP, { extra: { data: "{}" } });
    assert.deepEqual(off.requests.filter(q => q.kind === "naa").map(q => q.payload.requestedTrust), [false]);
    // With it, the app's own page adds origins as before.
    const on = await host({ cfg: { deepNaa: true } });
    const [ok] = await on.ask("nestedAppAuth.manageNAATrustedOrigins", APP, { args: [{ action: "ADD", appOrigins: [FOREIGN] }] });
    assert.equal(ok.data.args[0].status, "success");
    await on.ask("nestedAppAuth.execute", FOREIGN, { source: on.nestedWindow(), extra: { data: "{}" } });
    assert.deepEqual(on.requests.filter(q => q.kind === "naa").map(q => q.payload.requestedTrust), [true]);
});

test("a dialog's page must be on the app's domains (M-02.2a)", async () => {
    const h = await host();
    const started = () => h.events.filter(e => e.name === "startTask");
    for (const url of [FOREIGN + "/dialog", "http://contoso.sharepoint.com/x", "javascript:alert(1)", "https://contoso.sharepoint.com.evil.example/x"]) {
        const r = await h.ask("tasks.startTask", APP, { args: [{ url, title: "x" }] });
        assert.deepEqual(r.map(p => p.data.args), [[{ errorCode: 4000, message: "Url is invalid" }, null]], url);
    }
    assert.equal(started().length, 0);
    // Q25: the tab's own origin doesn't count when it isn't one of the
    // app's valid domains (Teams: "The URL's domain must be in the app's
    // validDomains array").
    const own = await h.ask("tasks.startTask", APP, { args: [{ url: APP + "/dialog" }] });
    assert.deepEqual(own.map(p => p.data.args), [[{ errorCode: 4000, message: "Url is invalid" }, null]]);
    // Valid domains open; a card dialog (no url) goes on as before.
    for (const info of [{ url: VALID + "/sites/x/dialog" }, { card: {} }]) {
        assert.deepEqual(await h.ask("tasks.startTask", APP, { args: [info] }), [], "answered when the dialog closes");
    }
    assert.deepEqual(started().map(e => e.data.taskInfo.url), [VALID + "/sites/x/dialog", undefined]);
});

test("a dialog's own page loads only from the app's valid domains or its launch's (Q25)", async () => {
    // A bot's or message extension's task module: framed only on a valid
    // domain.
    const bad = await host({ cfg: { frameContext: "task", url: FOREIGN + "/task" } });
    assert.equal(bad.frame.src, "");
    assert.deepEqual(bad.events.map(e => e.name), ["failure"]);
    assert.ok(bad.logs.some(l => l.startsWith("dialog refused")));
    assert.deepEqual(await bad.ask("getContext", FOREIGN), [], "its page is never answered");
    const good = await host({ cfg: { frameContext: "task", url: VALID + "/sites/x/task" } });
    assert.equal(good.frame.src, VALID + "/sites/x/task");
    assert.equal((await good.ask("getContext", VALID)).length, 1);
    // A Microsoft-owned launch's own domains count (Workflows).
    const launched = await host({ cfg: { frameContext: "task", url: "https://flow.example/x", launchMicrosoftOwned: true, launchDomains: ["flow.example"] } });
    assert.equal(launched.frame.src, "https://flow.example/x");
    // A tab still frames its own address as before.
    const tab = await host({ cfg: { url: FOREIGN + "/tab" } });
    assert.equal(tab.frame.src, FOREIGN + "/tab");
});

test("a content page saves only an address on the app's domains (M-02.2c)", async () => {
    const h = await host();
    const r = await h.ask("settings.setSettings", APP, { args: [{ entityId: "e", contentUrl: FOREIGN + "/tab" }] });
    assert.deepEqual(r.map(p => p.data.args), [[false, { errorCode: 4000, message: "Url is invalid" }]]);
    assert.equal(h.requests.filter(q => q.kind === "saveTab").length, 0);
    const ok = await h.ask("settings.setSettings", APP, { args: [{ entityId: "e", contentUrl: VALID + "/tab" }] });
    assert.deepEqual(ok.map(p => p.data.args), [[true]]);
    const saved = h.requests.filter(q => q.kind === "saveTab");
    assert.equal(saved.length, 1);
    assert.equal(saved[0].payload.settings.contentUrl, VALID + "/tab");
    assert.ok("teamSiteDomain" in saved[0].payload, "OST gets the context's sites to check it again");
});

test("prints: the app's own pages only, under their own origin, a few seconds apart (H-06)", async () => {
    const prints = h => h.events.filter(e => e.name === "printHtml").map(e => e.data);
    const print = (h, origin, base, source) => { h.message({ ostPrint: "<!DOCTYPE html><html></html>", base }, origin, source); return settle(); };
    // The app's frame, with its own document's address.
    let h = await host();
    await print(h, APP, APP + "/Home/Print?x=1");
    assert.deepEqual(prints(h).map(p => p.base), [APP + "/Home/Print?x=1"]);
    // Again at once: refused.
    await print(h, APP, APP + "/again");
    assert.equal(prints(h).length, 1);
    assert.ok(h.logs.some(l => l.startsWith("print refused: too soon")));
    // Another site's address as the base: the sender's own origin instead.
    h = await host();
    await print(h, APP, "https://bank.example/account");
    assert.deepEqual(prints(h).map(p => p.base), [APP + "/"]);
    h = await host();
    await print(h, APP, "javascript:alert(1)");
    assert.deepEqual(prints(h).map(p => p.base), [APP + "/"]);
    // A frame nested in the app on a valid domain prints; one from another
    // site, or a window outside the app, doesn't.
    h = await host();
    await print(h, VALID, VALID + "/doc", h.nestedWindow());
    assert.deepEqual(prints(h).map(p => p.base), [VALID + "/doc"]);
    for (const [origin, from] of [[FOREIGN, "nested"], [FOREIGN, "frame"], ["http://tasks.office.com", "frame"], [APP, "other"]]) {
        const g = await host();
        const source = from === "nested" ? g.nestedWindow() : from === "other" ? g.otherWindow() : undefined;
        await print(g, origin, origin + "/x", source);
        assert.equal(prints(g).length, 0, origin + " " + from);
    }
    // A nested print doesn't make its origin the frame's current one.
    await h.ask("registerHandler", APP, { args: ["themeChange"] });
    assert.deepEqual(await eventTargets(h), [APP]);
});

test("navigateCrossDomain loads only the app's valid domains", async () => {
    const h = await host();
    const go = async url => (await h.ask("navigateCrossDomain", APP, { args: [url] })).map(p => p.data.args);
    for (const url of [FOREIGN + "/", "http://contoso.sharepoint.com/x", "javascript:alert(1)", "https://user:pw@contoso.sharepoint.com/x",
        "https://contoso.sharepoint.com.evil.example/x"]) {
        assert.deepEqual(await go(url), [[false, "Url is invalid"]], url);
        assert.equal(h.frame.src, APP + "/Home/Planner", url);
    }
    assert.deepEqual(await go(VALID + "/sites/x"), [[true]]);
    assert.equal(h.frame.src, VALID + "/sites/x");
});

// The red check: the same host with its origin check taken out answers the
// foreign page, so the tests above fail without it (they don't pass merely
// because the sandbox never delivers).
test("without the origin check a foreign page would be answered (red check)", async () => {
    const gate = "const appOrigin = async from => {";
    assert.ok(SOURCE.includes(gate), "app_host.js still has its appOrigin check");
    const h = await host({ source: SOURCE.replace(gate, "const appOrigin = async from => true; const unusedOriginCheck = async from => {") });
    assert.equal((await h.ask("getContext", FOREIGN)).length, 1);
    await h.ask("authentication.getAuthToken", FOREIGN, { args: [{ resources: [FOREIGN] }] });
    assert.equal(h.requests.filter(q => q.kind === "sso").length, 1);
});

// The device store's cart (review H9): adding, updating, removing and the
// status each answer [null, cart] with the change made (the handler once
// named an undeclared `func`, so each threw and was never answered).
test("the store's cart actions answer with the changed cart (H9)", async () => {
    const cart = { id: "c1", cartInfo: { status: "Open", updatedAt: "" }, cartItems: [{ id: "i1", name: "Phone", quantity: 1 }] };
    const h = await host({ cfg: { cart } });
    const answer = async (func, args) => {
        const r = await h.ask(func, APP, { args });
        assert.equal(r.length, 1, func + " is answered");
        return r[0].data.args;
    };
    let [err, c] = await answer("marketplace.addOrUpdateCartItems", [{ cartId: "c1", cartItems: [{ id: "i1", quantity: 2 }, { id: "i2", name: "Headset", quantity: 1 }] }]);
    assert.equal(err, null);
    assert.deepEqual(c.cartItems.map(i => [i.id, i.quantity]), [["i1", 2], ["i2", 1]]);
    assert.equal(c.cartItems[0].name, "Phone", "an update keeps the item's other fields");
    [err, c] = await answer("marketplace.removeCartItems", [{ cartId: "c1", cartItemIds: ["i1"] }]);
    assert.equal(err, null);
    assert.deepEqual(c.cartItems.map(i => i.id), ["i2"]);
    [err, c] = await answer("marketplace.updateCartStatus", [{ cartId: "c1", cartStatus: "Processing" }]);
    assert.equal(err, null);
    assert.equal(c.cartInfo.status, "Processing");
    assert.deepEqual(c.cartItems.map(i => i.id), ["i2"], "a status change keeps the items");
    assert.equal(h.events.filter(e => e.name === "cart").length, 3, "each change goes back to the Store");
    // Without a cart, Teams' error 100.
    const none = await host();
    const r = await none.ask("marketplace.addOrUpdateCartItems", APP, { args: [{ cartItems: [] }] });
    assert.deepEqual(r.map(p => p.data.args), [[{ errorCode: 100 }]]);
});

// A configuration page setting up a new tab: its address must be one of
// the app's too (the dialog adds the tab with these settings).
test("a configuration page sets only an address on the app's domains", async () => {
    const h = await host({ cfg: { frameContext: "settings" } });
    const r = await h.ask("settings.setSettings", APP, { args: [{ entityId: "e", contentUrl: FOREIGN + "/tab" }] });
    assert.deepEqual(r.map(p => p.data.args), [[false, { errorCode: 4000, message: "Url is invalid" }]]);
    assert.equal(h.events.filter(e => e.name === "settings").length, 0);
    const ok = await h.ask("settings.setSettings", APP, { args: [{ entityId: "e", contentUrl: VALID + "/tab" }] });
    assert.deepEqual(ok.map(p => p.data.args), [[true]]);
    assert.deepEqual(h.events.filter(e => e.name === "settings").map(e => e.data.contentUrl), [VALID + "/tab"]);
    assert.equal(h.requests.filter(q => q.kind === "saveTab").length, 0, "the dialog saves it, not the page");
});

// The Loop app (More apps ▸ Loop) asks webStorage.isWebStorageClearedOnUserLogOut
// before it draws anything, and TeamsJS waits for the answer with no time
// limit: unanswered, the page stayed blank (TASK-0551). Teams desktop answers
// true (its hub SDK's sdkHostType "Desktop").
test("webStorage.isWebStorageClearedOnUserLogOut is answered true, as Teams desktop does", async () => {
    const h = await host();
    const init = await h.ask("initialize", APP);
    const runtime = JSON.parse(init[0].data.args[3]);
    assert.ok(runtime.supports.webStorage, "the runtime says webStorage is supported");
    const r = await h.ask("webStorage.isWebStorageClearedOnUserLogOut", APP);
    assert.deepEqual(r.map(p => p.data.args), [[true]]);
    assert.ok(!h.logs.some(l => l.includes("unhandled webStorage")), "not left unhandled");
});

// A video app's log lines and drawn frames (ostTexture "log" and "out") are
// taken from its frame only while it is on the app's own origin, the one
// its frames are posted to (Q25, TASK-0566).
test("a video app's log lines come only from the app's own origin", async () => {
    const h = await host({ cfg: { video: { socket: "ws://127.0.0.1:1/x", appOrigin: APP } } });
    h.message({ ostTexture: "log", text: "foreign" }, FOREIGN);
    h.message({ ostTexture: "log", text: "valid" }, VALID);
    h.message({ ostTexture: "log", text: "other window" }, APP, h.otherWindow());
    h.message({ ostTexture: "log", text: "own" }, APP);
    await settle();
    assert.deepEqual(h.logs.filter(l => l.startsWith("app: ")), ["app: own"]);
});
