#!/usr/bin/env node
// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// teams_cdp.mjs: time Microsoft Teams (web in Chrome, or desktop through its WebView2) over the
// Chrome DevTools Protocol, for docs/perf/benchmarks.md. Node 24, no npm dependencies.
//
// Usage:
//   node teams_cdp.mjs run     --port P --client teams-web|teams-desktop --host linuxlt|testpc1
//                              --out results.jsonl [--runs 5] [--metrics a,b,...] [--load "note"]
//                              [--targets tools/perf/targets.json] [--gap 2000]
//   node teams_cdp.mjs receive --port P --client ... --host ... --out ... --sender-host linuxlt [--secs 150]
//                              receive_latency: time each "OST perf ping <ms>" (tools/perf/ping.sh) shown
//   node teams_cdp.mjs open20  --port P   open targets.json chats20 (ram_20chats_mb)
//   node teams_cdp.mjs startup --port P --t0 <epoch ms of launch, same machine as Teams>
//                              --kind cold|warm --client ... --host ... --out ... --run i [--load ...]
//
// Timing is done inside the page with Date.now(): the start is the time the page saw the input
// event (capture-phase pointerdown / keydown / beforeinput listener), the stop is the time the
// condition became true plus one presented frame (requestAnimationFrame + setTimeout(0)).
// Conditions are checked from a MutationObserver and a 16 ms poll. Input is sent as real CDP
// input events (Input.dispatchMouseEvent / dispatchKeyEvent / insertText), not element.click().
//
// Selectors (new Teams, client 26304.x / teams.cloud.microsoft, Dec 2026). All stable data-tid /
// role / aria attributes; none of the hashed Fluent class names are used:
//   chat list            [data-tid=simple-collab-dnd-rail] (role=tree, the scroller)
//   chat rows            [role=treeitem][data-item-type=chat]   (aria-labelledby title-chat-list-item_<id>)
//   team / channel rows  [role=treeitem][data-item-type=team|channel]
//   app bar              [data-tid=app-bar-wrapper] button[aria-label=Chat|Calendar|OneDrive|...]
//   chat title           [data-tid=chat-title]
//   messages             [data-tid=chat-pane-message][data-mid]  (in [data-tid=message-pane-list-viewport])
//   channel posts        [data-tid=channel-pane-message]         (in [data-tid=channel-pane-viewport])
//   compose              [data-tid=ckeditor]
//   sent state           <span>Sent</span> (or Seen) inside the message's [data-tid=chat-pane-item]
//   delete               right-click message -> [data-tid=message-actions-delete]
//   search box           [data-tid=AUTOSUGGEST_INPUT], popup [data-tid=ms-searchux-popup]
//   people suggestions   [role=option][data-tid^="AUTOSUGGEST_SUGGESTION_TOPHITS8:"] / ..._PEOPLE8:
// The rest (calendar, OneDrive, meeting, call) are documented next to their metric below.

import fs from 'node:fs';
import { execFileSync, spawn } from 'node:child_process';

// ---------------------------------------------------------------- args
const argv = process.argv.slice(2);
const cmd = argv[0];
const opt = {};
const pos = [];
for (let i = 1; i < argv.length; i++) {
  if (argv[i].startsWith('--')) { const k = argv[i].slice(2); const v = argv[i + 1]; if (v === undefined || v.startsWith('--')) opt[k] = true; else { opt[k] = v; i++; } }
  else pos.push(argv[i]);
}
const PORT = Number(opt.port || 9538);
const sleep = ms => new Promise(r => setTimeout(r, ms));
const log = (...a) => console.error(new Date().toISOString().slice(11, 23), ...a);

// ---------------------------------------------------------------- CDP
class Cdp {
  constructor(ws) { this.ws = ws; this.id = 0; this.pending = new Map(); this.handlers = [];
    ws.onmessage = e => { const m = JSON.parse(e.data);
      if (m.id && this.pending.has(m.id)) { const { res, rej } = this.pending.get(m.id); this.pending.delete(m.id); m.error ? rej(new Error(m.error.message)) : res(m.result); }
      else if (m.method) for (const h of this.handlers) h(m); };
    ws.onclose = () => { for (const { rej } of this.pending.values()) rej(new Error('ws closed')); this.pending.clear(); this.closed = true; };
  }
  send(method, params = {}, timeoutMs = 150000) { const id = ++this.id; this.ws.send(JSON.stringify({ id, method, params })); return new Promise((res, rej) => { const to = setTimeout(() => { this.pending.delete(id); rej(new Error('cdp timeout ' + method)); }, timeoutMs); to.unref(); this.pending.set(id, { res: v => { clearTimeout(to); res(v); }, rej: e => { clearTimeout(to); rej(e); } }); }); }
  close() { try { this.ws.close(); } catch {} }
}
const TEAMS_URL = /^https:\/\/(teams\.(cloud\.)?microsoft(\.com)?|teams\.live\.com)\//;
async function findTarget(port, timeoutMs = 0) {
  const end = Date.now() + timeoutMs;
  for (;;) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
      // the main Teams page: a 'page' on the Teams origin that isn't a worker/iframe/popout
      const cands = list.filter(t => t.type === 'page' && TEAMS_URL.test(t.url));
      if (cands.length === 1) return cands[0];
      // Teams desktop has extra hidden pages (a 1x1 deep-link host, a small preload window):
      // the main window is the page with the most chat-list rows / data-tid elements
      let best = null, bestScore = -1;
      for (const t of cands) {
        const c = await connect(t).catch(() => null); if (!c) continue;
        const s = await ev(c, `document.querySelectorAll('[role=treeitem]').length * 1000 + document.querySelectorAll('[data-tid]').length + innerWidth / 1e4`, 3000).catch(() => -1);
        c.close(); if (s > bestScore) { best = t; bestScore = s; }
      }
      if (best) return best;
    } catch {}
    if (Date.now() > end) throw new Error('no Teams page target on port ' + port);
    await sleep(50);
  }
}
async function connect(t) {
  const ws = new WebSocket(t.webSocketDebuggerUrl);
  await new Promise((res, rej) => { ws.onopen = res; ws.onerror = rej; setTimeout(() => rej(new Error('ws connect timeout')), 5000).unref(); });
  return new Cdp(ws);
}
// cross-origin iframes Teams hosts (Calendar = outlook.office.com/hosted/calendar, OneDrive =
// *.sharepoint.com / onedrive) are separate CDP targets of type 'iframe'
async function frameTarget(port, re, timeoutMs = 0) {
  const end = Date.now() + timeoutMs;
  for (;;) {
    const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json().catch(() => []);
    const t = list.find(t => t.type === 'iframe' && re.test(t.url));
    if (t || Date.now() > end) return t || null;
    await sleep(30);
  }
}
async function ev(c, expr, timeoutMs = 120000) {
  const r = await Promise.race([
    c.send('Runtime.evaluate', { expression: expr, awaitPromise: true, returnByValue: true, userGesture: true }),
    new Promise((_, rej) => setTimeout(() => rej(new Error('evaluate timeout')), timeoutMs).unref()),
  ]);
  if (r.exceptionDetails) throw new Error('page: ' + (r.exceptionDetails.exception?.description || r.exceptionDetails.text).slice(0, 400));
  return r.result.value;
}
// click the element a JS expression returns, with real mouse events at its centre
async function click(c, elExpr, button = 'left') {
  const p = await ev(c, `(()=>{const el=(${elExpr}); if(!el) return null; el.scrollIntoView({block:'nearest'}); const r=el.getBoundingClientRect(); return {x:r.x+r.width/2,y:r.y+r.height/2}})()`);
  if (!p) throw new Error('click: no element for ' + elExpr.slice(0, 120));
  const b = { x: p.x, y: p.y, button, clickCount: 1 };
  await c.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: p.x, y: p.y });
  await c.send('Input.dispatchMouseEvent', { type: 'mousePressed', ...b });
  await c.send('Input.dispatchMouseEvent', { type: 'mouseReleased', ...b });
}
const KEYS = { Enter: [13, 'Enter', '\r'], Escape: [27, 'Escape'], Backspace: [8, 'Backspace'], a: [65, 'KeyA'], End: [35, 'End'], Home: [36, 'Home'] };
async function key(c, k, modifiers = 0) {
  const [vk, code, text] = KEYS[k];
  await c.send('Input.dispatchKeyEvent', { type: text && !modifiers ? 'keyDown' : 'rawKeyDown', key: k, code, windowsVirtualKeyCode: vk, modifiers, ...(text && !modifiers ? { text } : {}) });
  await c.send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, windowsVirtualKeyCode: vk, modifiers });
}
const typeText = (c, text) => c.send('Input.insertText', { text });

// ---------------------------------------------------------------- in-page helpers
// Installed once per document (idempotent). __ost.arm(cond) starts watching, __ost.result() resolves
// to {t0, t1, ms}. t0 = last input event the page saw (or explicit start), t1 = condition true + one frame.
const LIB = String.raw`(() => {
  if (window.__ost && window.__ost.v === 4) return 'ok';
  const o = window.__ost = { lastInput: 0, v: 4 };
  for (const t of ['pointerdown', 'mousedown', 'keydown', 'beforeinput'])
    window.addEventListener(t, () => { if (!o.inputSeen) { o.inputSeen = true; o.lastInput = Date.now(); } }, true);
  o.presented = () => new Promise(r => requestAnimationFrame(() => setTimeout(r, 0)));
  o.q = (s, r) => (r || document).querySelector(s);
  o.qa = (s, r) => [...(r || document).querySelectorAll(s)];
  o.vis = el => { if (!el) return false; const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0 && r.bottom > 0 && r.top < innerHeight; };
  o.chatRow = name => o.qa('[role=treeitem][data-item-type=chat]').find(e => (e.querySelector('[id^="title-chat-list-item"]') || e).textContent.trim().replace(/\s+/g, ' ').startsWith(name));
  // the chat list is virtualized and new meeting chats push old ones down: scroll until the row exists
  // a chat row by its id (aria-labelledby names title-chat-list-item_<id>), scrolled into the
  // virtualized list as findChat does
  o.chatRowId = id => o.qa('[role=treeitem][data-item-type=chat]').find(e => (e.getAttribute('aria-labelledby') || '').split(' ').includes('title-chat-list-item_' + id));
  o.findChatId = async id => { const s = o.q('[data-tid=simple-collab-dnd-rail]'); let r = o.chatRowId(id);
    for (let y = 0; !r && s && y <= s.scrollHeight; y += 300) { s.scrollTop = y; await new Promise(res => setTimeout(res, 300)); r = o.chatRowId(id); }
    if (r) r.scrollIntoView({ block: 'center' }); return !!r; };
  o.findChat = async name => { const s = o.q('[data-tid=simple-collab-dnd-rail]'); let r = o.chatRow(name);
    for (let y = 0; !r && s && y <= s.scrollHeight; y += 300) { s.scrollTop = y; await new Promise(res => setTimeout(res, 300)); r = o.chatRow(name); }
    if (r) r.scrollIntoView({ block: 'center' }); return !!r; };
  o.mark = sel => { for (const e of o.qa(sel)) e.__ostOld = 1; };
  o.arm = (cond, timeoutMs = 60000) => {
    o.inputSeen = false; o.lastInput = 0; o.res = null;
    o.pending = new Promise((resolve) => {
      let done = false, mo, iv, to;
      const check = async () => {
        if (done) return; let ok = false; try { ok = cond(); } catch (e) {}
        if (!ok || !o.inputSeen) return;
        done = true; mo.disconnect(); clearInterval(iv); clearTimeout(to);
        const tc = Date.now(); await o.presented(); const t1 = Date.now();
        resolve({ t0: o.lastInput, tc, t1, ms: t1 - o.lastInput });
      };
      mo = new MutationObserver(check); mo.observe(document, { subtree: true, childList: true, attributes: true, characterData: true });
      iv = setInterval(check, 16);
      to = setTimeout(() => { if (!done) { done = true; mo.disconnect(); clearInterval(iv); resolve({ timeout: true }); } }, timeoutMs);
    });
    return 'armed';
  };
  o.result = () => o.pending;
  return 'installed';
})()`;
async function lib(c) { return ev(c, LIB); }

// one timed interaction: arm(cond) in page, perform the input from CDP, await result
async function timed(c, condSrc, act, timeoutMs = 60000) {
  await lib(c);
  await ev(c, `__ost.arm(${condSrc}, ${timeoutMs})`);
  await act();
  const r = await ev(c, '__ost.result()', timeoutMs + 5000);
  if (r.timeout) throw new Error('timeout waiting for ' + condSrc.slice(0, 160));
  return r.ms;
}

// ---------------------------------------------------------------- output
// --load-cmd <program>: run before each measurement; its output is that run's
// load note (the wrappers pass their own `loadnote`), so a batch that starts
// quiet and gets loaded marks its later runs (summarize.py drops them).
let runLoad = '';
function refreshLoad() {
  if (!opt['load-cmd']) return;
  try { runLoad = execFileSync(opt['load-cmd'], ['loadnote'], { encoding: 'utf8', timeout: 120000 }).trim(); }
  catch (e) { runLoad = 'load unknown: ' + e.message.slice(0, 80); }
}
function emit(rec) {
  const line = JSON.stringify({ client: opt.client, host: opt.host, ...rec, load: runLoad || opt.load || '', ts: new Date().toISOString() });
  if (opt.out) fs.appendFileSync(opt.out, line + '\n');
  console.log(line);
}

// ---------------------------------------------------------------- navigation helpers
const T = JSON.parse(fs.readFileSync(opt.targets || new URL('./targets.json', import.meta.url), 'utf8'));
// A value as a JavaScript literal inside page code: JSON, with the characters
// that could end a script or a line in it escaped as well.
const J = v => JSON.stringify(v).replace(/[<>/\u2028\u2029]/g, ch => '\\u' + ch.charCodeAt(0).toString(16).padStart(4, '0'));
const appBtn = name => `__ost.q('[data-tid=app-bar-wrapper] button[aria-label="${name}"]') || __ost.qa('button').find(b => (b.getAttribute('aria-label')||'').startsWith(${J(name)}) && b.closest('[data-tid=app-bar-wrapper]'))`;
const NEUTRAL_CHAT = opt.neutral || 'OST Test 3';
// the chats section shows ~20 rows and then a 'See more' row (needs a real click to expand)
async function ensureChat(c, name) {
  if (await ev(c, `__ost.findChat(${J(name)})`)) return true;
  const more = `__ost.qa('[role=treeitem][data-item-type=chats] [role=treeitem]').find(e => /^See more/.test(e.textContent.trim()))`;
  if (await ev(c, `!!(${more})`)) { await click(c, more); await sleep(2500); }
  return ev(c, `__ost.findChat(${J(name)})`);
}
async function goChat(c, name, wait = 2500) {
  await lib(c);
  if (!(await ev(c, `!!__ost.chatRow(${J(name)})`))) { await click(c, appBtn('Chat')); await sleep(1500); }
  if (!(await ensureChat(c, name))) throw new Error('chat not in list: ' + name);
  await sleep(400); await click(c, `__ost.chatRow(${J(name)})`);
  await sleep(wait);
}
async function neutral(c) { // Chat app, a chat that is none of the targets open, search closed
  await lib(c);
  await key(c, 'Escape').catch(() => {});
  if (await ev(c, `!!__ost.q('[data-tid=hangup-main-btn]')`)) await hangup(c);
  if (await ev(c, `!!__ost.q('[data-tid=cqf-dismiss-button]')`)) { await click(c, `__ost.q('[data-tid=cqf-dismiss-button]')`).catch(() => {}); await sleep(1000); }
  await goChat(c, NEUTRAL_CHAT, 2000);
}
// condition: a chat is open whose title is `name` and whose messages are newly rendered
const chatShown = name => `() => { const t = __ost.q('[data-tid=chat-title]'); if (!t || !t.textContent.trim().startsWith(${J(name)})) return false;
  return __ost.qa('[data-tid=message-pane-list-viewport] [data-tid=chat-pane-message]').some(m => !m.__ostOld && __ost.vis(m)); }`;

// ---------------------------------------------------------------- metrics
const M = {};

M.open_chat_1to1 = async c => { await neutral(c); if (!(await ensureChat(c, T.chat_1to1))) throw new Error('chat not in list'); await sleep(500);
  await ev(c, `__ost.mark('[data-tid=chat-pane-message]')`);
  return { ms: await timed(c, chatShown(T.chat_1to1), () => click(c, `__ost.chatRow(${J(T.chat_1to1)})`)) }; };
M.open_chat_group = async c => { await neutral(c); if (!(await ensureChat(c, T.group_chat))) throw new Error('chat not in list'); await sleep(500);
  await ev(c, `__ost.mark('[data-tid=chat-pane-message]')`);
  return { ms: await timed(c, chatShown(T.group_chat), () => click(c, `__ost.chatRow(${J(T.group_chat)})`)) }; };

// scrollback_200: open the 1:1 chat, then repeatedly scroll its message list to the top (as a user
// dragging up would) until 200 more distinct message ids (data-mid) than at the start have been
// rendered. Start = first scroll; stop = the 200th new id is in the DOM + one frame.
M.scrollback_200 = async c => {
  await neutral(c); await goChat(c, T.chat_1to1, 4000);
  const r = await ev(c, `(async () => {
    const vp = __ost.q('[data-tid=message-pane-list-viewport]');
    const seen = new Set(__ost.qa('[data-tid=chat-pane-message][data-mid]').map(m => m.dataset.mid));
    const base = seen.size; const t0 = Date.now(); let last = Date.now();
    const mo = new MutationObserver(() => { for (const m of __ost.qa('[data-tid=chat-pane-message][data-mid]')) if (!seen.has(m.dataset.mid)) { seen.add(m.dataset.mid); last = Date.now(); } });
    mo.observe(vp, { subtree: true, childList: true });
    // The 200th message behind the newest: 201 distinct messages rendered in all
    // (the first screen counts, as OST's harness counts its first page).
    while (seen.size < 201) {
      vp.scrollTop = 0; vp.dispatchEvent(new WheelEvent('wheel', { deltaY: -1000, bubbles: true }));
      await new Promise(r => setTimeout(r, 16));
      // Nothing new for 8 s: the history is exhausted only if older messages did come
      // and nothing is still loading (a progress bar or a busy list); else it stalled.
      if (Date.now() - last > 8000) {
        mo.disconnect();
        const loading = !!vp.querySelector('[role=progressbar], [aria-busy=true]');
        if (seen.size === base || loading) return { stalled: seen.size - base };
        return { short: seen.size - base, ms: last - t0 };
      }
    }
    mo.disconnect(); await __ost.presented(); return { ms: Date.now() - t0 }; })()`, 180000);
  // ost-test1's 1:1 with OST Test 2 had its history removed (2026-11), so fewer than 200 older
  // messages exist; then the record is 'scrollback_all' (to the start of history) with the count.
  if (r.stalled !== undefined) throw new Error(`history loading stalled after ${r.stalled} older messages`);
  if (r.short !== undefined) return { metric: 'scrollback_all', ms: r.ms, note: `history exhausted after ${r.short} older messages (< 200)` };
  return { ms: r.ms };
};

// send_delivered: Enter in the compose box -> the new message shows Teams' "Sent" (or "Seen") state.
const sent = [];
M.send_delivered = async c => {
  await neutral(c); await goChat(c, T.chat_1to1, 3000);
  const nonce = Math.random().toString(36).slice(2, 10);
  const text = 'OST perf ' + nonce;
  await click(c, `__ost.q('[data-tid=ckeditor]')`);
  await typeText(c, text); await sleep(300);
  // The test message is deleted again even when timing it fails.
  sent.push(text);
  try {
    const ms = await timed(c, `() => { const m = __ost.qa('[data-tid=chat-pane-message]').find(m => m.textContent.includes(${J(text)})); if (!m) return false;
      const it = m.closest('[data-tid=chat-pane-item]') || m.parentElement; return /^\\d+$/.test(m.dataset.mid || '') && __ost.qa('span,[aria-label]', it).some(s => /^(Sent|Seen)$/.test((s.getAttribute('aria-label') || s.textContent).trim())); }`,
      () => key(c, 'Enter'));
    return { ms };
  } finally {
    await sleep(1500); await deleteMine(c, text).catch(e => log('send_delivered: delete failed: ' + e.message));
  }
};
async function deleteMine(c, text) {
  for (let i = 0; i < 3; i++) {
    const has = await ev(c, `!!__ost.qa('[data-tid=chat-pane-message]').find(m => m.textContent.includes(${J(text)}) && !/has been deleted/.test(m.textContent))`);
    if (!has) return true;
    await click(c, `__ost.qa('[data-tid=chat-pane-message]').find(m => m.textContent.includes(${J(text)}))`, 'right'); await sleep(700);
    await click(c, `__ost.q('[data-tid=message-actions-delete]')`).catch(e => log('delete:', e.message)); await sleep(1500);
  }
  log('WARN could not delete', text); return false;
}

// chat-list scroll: scroll [data-tid=simple-collab-dnd-rail] top->bottom at 4000 px/s (scrollTop set
// each frame from elapsed time), recording rAF intervals. All sections are expanded first.
M.chatlist_scroll = async c => {
  await neutral(c);
  const r = await ev(c, `(async () => {
    const s = __ost.q('[data-tid=simple-collab-dnd-rail]'); s.scrollTop = 0; await new Promise(r => setTimeout(r, 1000));
    const max = s.scrollHeight - s.clientHeight; const iv = []; let prev = performance.now(); const start = prev;
    await new Promise(res => { const f = now => { iv.push(now - prev); prev = now; const y = (now - start) * 4; s.scrollTop = Math.min(y, max);
      if (y >= max && s.scrollTop >= s.scrollHeight - s.clientHeight - 1) res(); else requestAnimationFrame(f); }; requestAnimationFrame(f); });
    iv.shift(); iv.sort((a, b) => a - b);
    const pct = p => iv[Math.min(iv.length - 1, Math.ceil(p / 100 * iv.length) - 1)];
    const r = { p50: pct(50), p90: pct(90), jank: 100 * iv.filter(x => x > 25).length / iv.length, frames: iv.length, px: max };
    s.scrollTop = 0; return r; })()`);
  return { multi: [['chatlist_scroll_p50', { ms: +r.p50.toFixed(2) }], ['chatlist_scroll_p90', { ms: +r.p90.toFixed(2) }], ['chatlist_scroll_jank', { pct: +r.jank.toFixed(2) }]], note: `frames=${r.frames} px=${r.px}` };
};

// switch_teams (unified Chat and Teams view, the layout both clients show in this tenant): choose
// a team in "Teams and channels" (its header row, collapsed first) until its channel rows are shown.
// Start = the click the page saw; stop = a channel row of that team has a box + one frame. The team
// is targets.json switch_team (default: the channel's team). Both clients keep the channel list
// locally, so this times the UI, not the network. The team is left expanded, as it starts.
const SWITCH_TEAM = T.switch_team || T.channel.split('/')[0];
const teamRow = `__ost.qa('[role=treeitem][data-item-type=team]').find(e => (e.querySelector(':scope > .fui-TreeItemLayout') || e).textContent.trim().startsWith(${J(SWITCH_TEAM)}))`;
const teamHead = `((${teamRow}) || document.createElement('i')).querySelector(':scope > .fui-TreeItemLayout')`;
const teamOpen = `(() => { const t = ${teamRow}; return !!t && t.getAttribute('aria-expanded') === 'true' && [...t.querySelectorAll('[role=treeitem][data-item-type=channel]')].some(e => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0; }); })()`;
M.switch_teams = async c => {
  await neutral(c);
  if (!(await ev(c, `!!(${teamHead})`))) throw new Error('team not in Teams and channels: ' + SWITCH_TEAM);
  if (await ev(c, `(${teamRow}).getAttribute('aria-expanded') === 'true'`)) { await click(c, teamHead); await sleep(1500); }
  if (await ev(c, teamOpen)) throw new Error('team still expanded before the click');
  await sleep(500);
  const ms = await timed(c, `() => ${teamOpen}`, () => click(c, teamHead));
  const channels = await ev(c, `(${teamRow}).querySelectorAll('[role=treeitem][data-item-type=channel]').length`);
  return { ms, note: `team ${SWITCH_TEAM}, ${channels} channels` };
};

const [teamName, chanName] = T.channel.split('/');
const chanRow = `__ost.qa('[role=treeitem][data-item-type=channel]').find(e => e.textContent.trim() === ${J(chanName)} && (e.closest('[role=treeitem][data-item-type=team]') || e.parentElement.closest('[role=treeitem]'))?.textContent.trim().startsWith(${J(teamName)}))`;
M.open_channel = async c => { await neutral(c); await ev(c, `__ost.mark('[data-tid=channel-pane-message]')`);
  return { ms: await timed(c, `() => __ost.qa('[data-tid=channel-pane-message]').some(m => !m.__ostOld && __ost.vis(m))`, () => click(c, chanRow)) }; };

// open_thread: in the channel, click the post's "Open N replies" button; stop when the replies
// (reply messages that weren't on screen before) are shown.
M.open_thread = async c => {
  await neutral(c); await click(c, chanRow); await sleep(4000);
  const btn = `__ost.qa('[data-tid=response-summary-button], button').find(b => /^Open \\d+ repl/.test(b.getAttribute('aria-label') || b.textContent))`;
  await ev(c, `(${btn})?.scrollIntoView({block:'center'}), __ost.mark('[data-tid=chat-pane-message],[data-tid=reply-message-header],[data-tid=channel-pane-message]')`); await sleep(800);
  // thread view: [data-tid=channel-replies-viewport] holds the root post ([data-tid=channel-replies-pane-message])
  // and its replies (each with [data-tid=reply-message-header]); stop when >= 2 new replies are shown
  const ms = await timed(c, `() => !!__ost.q('[data-tid=channel-replies-viewport]') && __ost.qa('[data-tid=channel-replies-viewport] [data-tid=reply-message-header]').filter(m => !m.__ostOld && __ost.vis(m)).length >= 2`, () => click(c, btn));
  return { ms };
};

// search_people: focus the empty search box, then type the query as one input event; stop when a
// new person suggestion (TOPHITS/PEOPLE option for an OST test user) is shown.
async function clearSearch(c) {
  await click(c, `__ost.q('[data-tid=AUTOSUGGEST_INPUT]')`); await sleep(300);
  await key(c, 'a', 2); await key(c, 'Backspace'); await sleep(1200);
}
M.search_people = async c => {
  await neutral(c); await clearSearch(c);
  await ev(c, `__ost.mark('[data-tid=ms-searchux-popup] [role=option]')`);
  const ms = await timed(c, `() => __ost.qa('[data-tid=ms-searchux-popup] [role=option]').some(o => !o.__ostOld && /^AUTOSUGGEST_SUGGESTION_(TOPHITS|PEOPLE)8:/.test(o.dataset.tid || '') && /OST Test/.test(o.textContent) && __ost.vis(o))`,
    () => typeText(c, T.search_people));
  await key(c, 'a', 2); await key(c, 'Backspace'); await key(c, 'Escape');
  return { ms };
};
// search_messages: query typed, Enter -> the results page (All tab) shows message results:
// [data-tid=all-messages] [data-tid=search-message-card].
M.search_messages = async c => {
  await neutral(c); await clearSearch(c);
  await typeText(c, T.search_messages); await sleep(1500);
  await ev(c, `__ost.mark('[data-tid=search-message-card]')`);
  const ms = await timed(c, `() => __ost.qa('[data-tid=search-message-card]').some(e => !e.__ostOld && __ost.vis(e))`, () => key(c, 'Enter'));
  await sleep(1000); await key(c, 'Escape');
  return { ms };
};

// ---- metrics inside Teams' hosted cross-origin iframes (separate CDP targets) ----
// The watcher runs in the frame; t0 is the input time seen by the main page; both are Date.now()
// on the same machine. If the frame doesn't exist before the click, we attach as soon as it appears
// (the record then carries note 'frame attached after click').
const FRAME_WATCH = cond => `(() => { if (window.__ostF?.stop) window.__ostF.stop(); const s = window.__ostF = { t1: 0, t0: 0 }; if (!window.__ostFin) { window.__ostFin = 1; for (const t of ['pointerdown', 'mousedown', 'keydown']) window.addEventListener(t, () => { if (window.__ostF && !window.__ostF.t0) window.__ostF.t0 = Date.now(); }, true); }
  const check = () => { if (s.tc) return; let ok = false; try { ok = (${cond})(); } catch (e) {}
    if (ok) { s.tc = Date.now(); s.stop(); requestAnimationFrame(() => setTimeout(() => { s.t1 = Date.now(); }, 0)); } };
  const mo = new MutationObserver(check); mo.observe(document, { subtree: true, childList: true, attributes: true });
  const iv = setInterval(check, 16); s.stop = () => { mo.disconnect(); clearInterval(iv); }; check(); return 'ok'; })()`;
async function frameConn(re) { const f = await frameTarget(PORT, re, 0); if (!f) return null; return connect(f); }
async function timedFrame(c, re, cond, act, prepFrame = null, timeoutMs = 60000) {
  await lib(c); await ev(c, '__ost.inputSeen = false, __ost.lastInput = 0');
  let fc = await frameConn(re), late = false;
  if (fc) { if (prepFrame) await ev(fc, prepFrame); await ev(fc, FRAME_WATCH(cond)); }
  await act();
  const end = Date.now() + timeoutMs;
  try {
    for (;;) {
      if (Date.now() > end) throw new Error('timeout waiting in frame ' + re);
      if (!fc) { fc = await frameConn(re); if (fc) { await ev(fc, FRAME_WATCH(cond)); late = true; } }
      if (fc) { const f = await ev(fc, 'window.__ostF ? [window.__ostF.t1, window.__ostF.t0] : [0, 0]', 5000).catch(() => [0, 0]); const t1 = f[0];
        if (t1) { const t0 = (await ev(c, '__ost.lastInput')) || f[1]; if (!t0) throw new Error('no input timestamp'); return { ms: t1 - t0, ...(late ? { note: 'frame attached after click' } : {}) }; } }
      await sleep(25);
    }
  } finally { fc?.close(); }
}
// click inside an OOPIF: element rect in the frame + the iframe element's offset in the page
async function frameClick(c, re, iframeSrcRe, elExpr) {
  const fc = await frameConn(re); if (!fc) throw new Error('no frame ' + re);
  try {
    const r = await ev(fc, `(()=>{const el=(${elExpr}); if(!el) return null; el.scrollIntoView({block:'nearest'}); const r=el.getBoundingClientRect(); return {x:r.x+r.width/2,y:r.y+r.height/2,w:r.width}})()`);
    if (!r) throw new Error('frameClick: no element ' + elExpr.slice(0, 100));
    if (!r.w) { // hidden (OneDrive collapses its left nav in Teams desktop's 1024 px window): click from JS, stamp t0 first
      await ev(fc, `(()=>{ if (window.__ostF && !window.__ostF.t0) window.__ostF.t0 = Date.now(); (${elExpr}).click(); return 1; })()`);
      return;
    }
    const o = await ev(c, `(()=>{const f=__ost.qa('iframe').filter(f=>__ost.vis(f) && ${iframeSrcRe}.test(f.src))[0]; if(!f) return null; const b=f.getBoundingClientRect(); return {x:b.x,y:b.y}})()`);
    if (!o) throw new Error('frameClick: iframe element not visible');
    const x = o.x + r.x, y = o.y + r.y, b = { x, y, button: 'left', clickCount: 1 };
    await c.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
    await c.send('Input.dispatchMouseEvent', { type: 'mousePressed', ...b });
    await c.send('Input.dispatchMouseEvent', { type: 'mouseReleased', ...b });
  } finally { fc.close(); }
}

// calendar_week: Chat -> click Calendar (app bar). The calendar is outlook.office.com/hosted/calendar
// in an iframe; stop when the event 'OST perf meeting' (this week) has a laid-out box:
// [role=button][aria-label*="OST perf meeting"]. Outlook gives hidden events a zero-size box.
const CAL_RE = /outlook\.office\.com\/hosted\/calendar/;
M.calendar_week = async c => { await neutral(c);
  return timedFrame(c, CAL_RE, `() => [...document.querySelectorAll('[role=button][aria-label*="OST perf meeting"]')].some(e => e.getBoundingClientRect().width > 0)`, () => click(c, appBtn('Calendar'))); };

// OneDrive: app bar OneDrive opens SharePoint's filebrowser.aspx (iframe, Home = recent files).
// onedrive_root: click 'My files' in its left nav ([data-automationid=main-left-nav] a 'My files');
// stop when list rows ([role=row][data-automationid^=row-], not row-header; Home uses row-SPO@..., My files row-<n>) that weren't there before are shown.
// onedrive_folder300: from My files, click the 'OST perf 300' row's name; stop when a screenful of
// new rows (>= 15) is shown.
const OD_RE = /sharepoint\.com\/.*filebrowser\.aspx/; const OD_IFR = '/sharepoint\\.com/';
const ODROWS = `[...document.querySelectorAll('[role=row][data-automationid^="row-"]:not([data-automationid=row-header])')]`;
async function oneDriveHome(c) {
  await neutral(c); await click(c, appBtn('OneDrive')); await sleep(5000);
  await frameClick(c, OD_RE, OD_IFR, `[...document.querySelectorAll('[data-automationid=main-left-nav] a')].find(a => a.textContent.trim() === 'Home')`).catch(() => {});
  await sleep(3000);
}
const MYFILES = `[...document.querySelectorAll('[data-automationid=main-left-nav] a')].find(a => a.textContent.trim() === 'My files')`;
M.onedrive_root = async c => {
  await oneDriveHome(c);
  return timedFrame(c, OD_RE, `() => ${ODROWS}.some(r => !r.__ostOld && (r.querySelector('[role=rowheader],[role=gridcell]') || r).getBoundingClientRect().height > 0)`,
    () => frameClick(c, OD_RE, OD_IFR, MYFILES), `${ODROWS}.forEach(r => r.__ostOld = 1)`);
};
M.onedrive_folder300 = async c => {
  await oneDriveHome(c); await frameClick(c, OD_RE, OD_IFR, MYFILES); await sleep(4000);
  const row = `${ODROWS}.find(r => /^OST perf 300/.test(r.querySelector('[data-automationid=field-LinkFilename]')?.textContent.trim() || ''))`;
  const fc0 = await frameConn(OD_RE); const has = await ev(fc0, `!!(${row})`).finally(() => fc0.close());
  if (!has) throw new Error("folder 'OST perf 300' not in My files");
  return timedFrame(c, OD_RE, `() => ${ODROWS}.filter(r => !r.__ostOld && (r.querySelector('[role=rowheader],[role=gridcell]') || r).getBoundingClientRect().height > 0).length >= 15`,
    () => frameClick(c, OD_RE, OD_IFR, `(${row}).querySelector('[data-automationid=field-LinkFilename] [role=button]')`), `${ODROWS}.forEach(r => r.__ostOld = 1)`);
};

// join_meeting: the pre-join screen is reached through search ('OST perf meeting' -> the meeting
// card's [data-tid=calv2-join-button]); start = click on [data-tid=prejoin-join-button] (Join now);
// stop = [data-tid=call-duration] shows a running mm:ss timer and [data-tid=hangup-main-btn] exists.
// Leave with hangup-main-btn; the call-quality screen ([data-tid=cqf-dismiss-button]) is dismissed by neutral().
const CONNECTED = `() => { const d = __ost.qa('[data-tid=call-duration]').find(e => __ost.vis(e) && /\\d+:\\d\\d/.test(e.textContent)); return !!d && !!__ost.q('[data-tid=hangup-main-btn]'); }`;
async function hangup(c) { for (let i = 0; i < 3; i++) { const has = await ev(c, `!!__ost.q('[data-tid=hangup-main-btn]')`, 5000).catch(() => false); if (!has) return; await click(c, `__ost.q('[data-tid=hangup-main-btn]')`).catch(() => {}); await sleep(2500); } }
// Teams desktop opens the pre-join screen and calls in their own windows (separate page targets,
// titled "Meeting join | ..." / the call); Teams web keeps them in the main page. pageWith() finds
// the page that has the element, whichever it is.
async function pageWith(expr, timeoutMs = 30000) {
  const end = Date.now() + timeoutMs;
  for (;;) {
    const list = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json().catch(() => []);
    for (const t of list.filter(t => t.type === 'page' && TEAMS_URL.test(t.url))) {
      const pc = await connect(t).catch(() => null); if (!pc) continue;
      if (await ev(pc, `!!(${expr})`, 2000).catch(() => false)) return pc;
      pc.close();
    }
    if (Date.now() > end) return null;
    await sleep(150);
  }
}
const CALL_UI = `document.querySelector('[data-tid=call-duration],[data-tid=hangup-main-btn]')`;
async function hangupAll() { for (let i = 0; i < 3; i++) { const pc = await pageWith(`document.querySelector('[data-tid=hangup-main-btn]')`, 1000); if (!pc) break; await lib(pc); await hangup(pc); pc.close(); await sleep(1500); } await closeEcho(); }
// the echo test call ends on a device-check screen ('Show Device Settings' + 'Close'); desktop shows it in its own window
async function closeEcho() { const pc = await pageWith(`[...document.querySelectorAll('button')].some(b => b.textContent.trim() === 'Show Device Settings')`, 6000); if (!pc) return; await lib(pc); await click(pc, `__ost.qa('button').find(b => b.textContent.trim() === 'Close')`).catch(() => {}); pc.close(); await sleep(1500); }
M.join_meeting = async c => {
  await neutral(c); await clearSearch(c); await typeText(c, 'OST perf meeting'); await sleep(800); await key(c, 'Enter'); await sleep(5000);
  const joinBtn = `__ost.qa('[data-tid=calv2-join-button]').find(b => (b.closest('[data-tid=search-card]') || b.parentElement).textContent.includes('OST perf meeting'))`;
  let pc = null;
  for (let i = 0; i < 3 && !pc; i++) { // the first click on a fresh results page is sometimes ignored
    await click(c, joinBtn); log('join: clicked meeting Join');
    pc = await pageWith(`document.querySelector('[data-tid=prejoin-join-button]')`, 12000);
  }
  if (!pc) throw new Error('no pre-join screen');
  await lib(pc); await sleep(3000); log('join: pre-join ready'); // devices enumerated
  try { return { ms: await timed(pc, CONNECTED, () => click(pc, `__ost.q('[data-tid=prejoin-join-button]')`)) }; }
  finally { await sleep(1500); await hangup(pc).catch(() => {}); pc.close(); await sleep(2000); await key(c, 'Escape').catch(() => {}); }
};
// call_connect: Settings (more-options-header -> settings-button-menu) -> Devices ([data-tid=devices])
// -> 'Make a test call' (button by text; it has no data-tid). The echo bot hangs up by itself after
// ~25 s; we hang up right after the stop.
async function testCallButton(c) {
  await neutral(c); await click(c, `__ost.q('[data-tid=more-options-header]')`); await sleep(800);
  await click(c, `__ost.q('[data-tid=settings-button-menu]')`); await sleep(2500);
  await click(c, `__ost.q('[data-tid=devices]')`); await sleep(2500);
}
const TESTCALL = `__ost.qa('button').find(b => /^Make a test call$/.test(b.textContent.trim()))`;
// start = the click in the main page (its input listener), stop = connected in whichever page shows
// the call (same machine clock); if the call UI was already connected when we found it: upper bound
async function startTestCall(c) {
  await testCallButton(c);
  await ev(c, '__ost.inputSeen = false, __ost.lastInput = 0');
  await click(c, TESTCALL);
  const pc = await pageWith(CALL_UI, 30000);
  if (!pc) throw new Error('no call window');
  await lib(pc);
  const late = await ev(pc, `(${CONNECTED})()`);
  const t1 = await ev(pc, `new Promise(r => { const f = ${CONNECTED}; let done = false; const chk = async () => { if (done || !f()) return; done = true; mo.disconnect(); clearInterval(iv); await __ost.presented(); r(Date.now()); };
    const mo = new MutationObserver(chk); mo.observe(document, { subtree: true, childList: true, characterData: true, attributes: true }); const iv = setInterval(chk, 16); chk(); setTimeout(() => r(0), 60000); })`, 70000);
  const t0 = await ev(c, '__ost.lastInput');
  return { pc, t0, t1, late };
}
M.call_connect = async c => {
  const { pc, t0, t1, late } = await startTestCall(c);
  try { if (!t1 || !t0) throw new Error('call did not connect'); return { ms: t1 - t0, ...(late ? { note: 'call UI found already connected (upper bound)' } : {}) }; }
  finally { await sleep(1000); await hangup(pc).catch(() => {}); pc.close(); await sleep(2000); await closeEcho(); }
};

const METRIC_ORDER = ['open_chat_1to1', 'open_chat_group', 'scrollback_200', 'send_delivered', 'chatlist_scroll', 'switch_teams', 'open_channel', 'open_thread', 'search_people', 'search_messages', 'calendar_week', 'onedrive_root', 'onedrive_folder300', 'join_meeting', 'call_connect'];
export { M, METRIC_ORDER };

// ---------------------------------------------------------------- startup
// Attach as soon as the page target exists, register the watcher for new documents too, and wait
// for: chat list (first chat row shown) and interactive (chat list + the open chat's messages shown).
const STARTUP_WATCH = String.raw`(() => { if (window.__ostStart) return; const s = window.__ostStart = {};
  const vis = el => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; };
  const check = () => {
    if (!s.chatlistC) { const row = document.querySelector('[role=treeitem][data-item-type=chat]'); if (row && vis(row)) { s.chatlistC = Date.now(); requestAnimationFrame(() => setTimeout(() => { s.chatlist = Date.now(); }, 0)); } }
    if (s.chatlistC && !s.interactiveC) { const m = document.querySelector('[data-tid=message-pane-list-viewport] [data-tid=chat-pane-message]'); if (m && vis(m)) { s.interactiveC = Date.now(); requestAnimationFrame(() => setTimeout(() => { s.interactive = Date.now(); }, 0)); } }
    if (s.interactive) { mo.disconnect(); clearInterval(iv); }
  };
  const mo = new MutationObserver(check); const start = () => { mo.observe(document, { subtree: true, childList: true, attributes: true }); check(); };
  if (document.documentElement) start(); else document.addEventListener('readystatechange', start, { once: true });
  const iv = setInterval(check, 16);
})()`;
async function startup() {
  const t0 = Number(opt.t0); if (!t0) throw new Error('--t0 required');
  const deadline = Date.now() + Number(opt.timeout || 120000);
  const conns = new Map(); // target id -> Cdp; every Teams page gets the watcher (desktop has several)
  const run = Number(opt.run || 1);
  try {
    for (;;) {
      if (Date.now() > deadline) throw new Error('startup timeout');
      let list = [];
      try { list = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json(); } catch {}
      for (const t of list.filter(t => t.type === 'page' && TEAMS_URL.test(t.url))) {
        if (conns.has(t.id) && !conns.get(t.id).closed) continue;
        try { const c = await connect(t); conns.set(t.id, c);
          await c.send('Page.enable', {}, 5000).catch(() => {}); log('attached', t.url.slice(0, 60));
          await c.send('Page.addScriptToEvaluateOnNewDocument', { source: STARTUP_WATCH }, 5000).catch(() => {});
          await ev(c, STARTUP_WATCH, 5000).catch(() => {});
          // a chat row already present when we installed means we attached late: flag it
          await ev(c, `window.__ostStart && (window.__ostStart.lateAttach = !!window.__ostStart.chatlistC)`, 3000).catch(() => {});
        } catch {}
      }
      for (const c of conns.values()) {
        if (c.closed) continue;
        const s = await ev(c, 'window.__ostStart ? JSON.stringify(window.__ostStart) : null', 3000).catch(() => null);
        if (!s) continue; const v = JSON.parse(s); if (!v.interactive) continue;
        const to = await ev(c, 'performance.timeOrigin').catch(() => 0);
        const note = `page timeOrigin-t0=${Math.round(to - t0)}ms${v.lateAttach ? '; CDP attached after the chat list was shown (upper bound)' : ''}`;
        emit({ metric: `startup_${opt.kind}_chatlist`, run, ms: v.chatlist - t0, note });
        emit({ metric: `startup_${opt.kind}_interactive`, run, ms: v.interactive - t0, ...(v.lateAttach ? { note } : {}) });
        return;
      }
      await sleep(30);
    }
  } finally { for (const c of conns.values()) c.close(); }
}

// ---------------------------------------------------------------- receive_latency
// receive --sender-host H [--secs 150] [--chat name]: open the chat (targets.json receive_chat) and time
// each new "OST perf ping <epoch ms>" until it is shown in the open chat + one frame.
// The epoch is the sender's clock (tools/perf/ping.sh on H, e.g. linuxlt as OST Test 2), the page's
// Date.now() is Teams' machine's: both are put on this machine's clock with offsets measured over
// round trips (the sample with the shortest round trip, error at most half of it), before and after.
// latency = (shown - page offset) - (sent - sender offset).
async function offsetOf(sample, n = 15) { // sample() -> [local before, remote, local after]
  let best = null;
  for (let i = 0; i < n; i++) { const [a, r, b] = await sample(); if (!best || b - a < best.rtt) best = { rtt: b - a, off: r - (a + b) / 2 }; await sleep(50); }
  return best;
}
function hostClock(host) { // a shell on host printing its epoch ms for each line sent to it
  const p = spawn('ssh', ['-o', 'BatchMode=yes', '-T', host, `python3 -u -c 'import sys,time
for l in sys.stdin: print(int(time.time()*1000), flush=True)'`], { stdio: ['pipe', 'pipe', 'ignore'] });
  let buf = '', waiters = [], gone = null;
  // (A request fails when the session ends, or after 10 s, instead of waiting for ever.)
  const fail = why => { gone = gone || why; for (const w of waiters.splice(0)) w.rej(new Error(gone)); };
  p.on('exit', code => fail(`clock session on ${host} ended (${code})`));
  p.on('error', e => fail(`clock session on ${host}: ${e.message}`));
  p.stdin.on('error', e => fail(`clock session on ${host}: ${e.message}`));
  p.stdout.on('data', d => { buf += d; let i; while ((i = buf.indexOf('\n')) >= 0) { const line = buf.slice(0, i); buf = buf.slice(i + 1); const w = waiters.shift(); if (w) w.res(Number(line)); } });
  const ask = () => new Promise((res, rej) => {
    if (gone) { rej(new Error(gone)); return; }
    const to = setTimeout(() => fail(`no answer from the clock on ${host} in 10 s`), 10000); to.unref();
    waiters.push({ res: v => { clearTimeout(to); res(v); }, rej: e => { clearTimeout(to); rej(e); } });
    p.stdin.write('\n');
  });
  return { ask, close: () => p.kill() };
}
async function receive(c) {
  const host = opt['sender-host'] || 'linuxlt';
  const secs = Number(opt.secs || 150);
  const chat = opt.chat || T.receive_chat;
  await neutral(c); await goChat(c, chat, 3000);
  const clock = hostClock(host); await clock.ask(); // (the ssh session is up)
  const offsets = async () => ({
    page: await offsetOf(async () => { const a = Date.now(); const r = await ev(c, 'Date.now()'); return [a, r, Date.now()]; }),
    sender: await offsetOf(async () => { const a = Date.now(); const r = await clock.ask(); return [a, r, Date.now()]; }),
  });
  const before = await offsets();
  log('offsets before', JSON.stringify(before));
  // In the page: every message node with a ping's text that wasn't there before, timed when it
  // appears and after the frame that shows it.
  await ev(c, String.raw`(() => { const w = window.__ostRecv = { seen: new Set(), out: [] };
    const scan = () => { for (const m of document.querySelectorAll('[data-tid=message-pane-list-viewport] [data-tid=chat-pane-message]')) {
      const g = /OST perf ping (\d{13})/.exec(m.textContent); if (!g || w.seen.has(g[1])) continue; w.seen.add(g[1]);
      if (!w.armed) continue; const tc = Date.now();
      requestAnimationFrame(() => setTimeout(() => w.out.push({ sent: Number(g[1]), tc, t1: Date.now(), mid: m.dataset.mid || '' }), 0)); } };
    scan(); w.armed = true; w.mo = new MutationObserver(scan); w.mo.observe(document, { subtree: true, childList: true, characterData: true }); w.iv = setInterval(scan, 16); return w.seen.size; })()`);
  const title = await ev(c, `(__ost.q('[data-tid=chat-title]') || {}).textContent || ''`);
  log(`receive: watching "${title.trim()}" for ${secs} s; send the pings now (tools/perf/ping.sh as another account on ${host})`);
  const end = Date.now() + secs * 1000; let got = [];
  while (Date.now() < end) { await sleep(1000); got = await ev(c, 'window.__ostRecv.out'); }
  await ev(c, 'window.__ostRecv.mo.disconnect(), clearInterval(window.__ostRecv.iv), 0');
  const after = await offsets(); clock.close();
  log('offsets after', JSON.stringify(after));
  const pageOff = (before.page.off + after.page.off) / 2, sendOff = (before.sender.off + after.sender.off) / 2;
  const err = Math.round((Math.max(before.page.rtt, after.page.rtt) + Math.max(before.sender.rtt, after.sender.rtt)) / 2);
  const drift = Math.round(Math.abs(after.page.off - before.page.off) + Math.abs(after.sender.off - before.sender.off));
  for (const [i, g] of got.entries()) {
    refreshLoad();
    const ms = Math.round((g.t1 - pageOff) - (g.sent - sendOff));
    emit({ metric: 'receive_latency', run: i + 1, ms, note: `sender ${host}; page offset ${Math.round(pageOff)} ms, sender offset ${Math.round(sendOff)} ms (±${err} ms, drift ${drift} ms); shown-to-frame ${g.t1 - g.tc} ms; mid ${g.mid}` });
  }
  if (!got.length) log('receive: no pings arrived');
}

// ---------------------------------------------------------------- main
async function main() {
  if (cmd === 'startup') return startup();
  if (cmd === 'close') { // graceful browser quit (Chrome for Teams web), so the next start has no restore bubble
    const v = await (await fetch(`http://127.0.0.1:${PORT}/json/version`)).json();
    const ws = new WebSocket(v.webSocketDebuggerUrl); await new Promise(r => ws.onopen = r);
    const b = new Cdp(ws); await Promise.race([b.send('Browser.close').catch(() => {}), sleep(5000)]); b.close(); return;
  }
  const c = await connect(await findTarget(PORT, 30000));
  await lib(c);
  if (cmd === 'neutral') { await neutral(c); c.close(); return; }
  if (cmd === 'open20') { // ram_20chats_mb: open 20 different chats, 1.5 s apart
    await neutral(c);
    const more = `__ost.qa('[role=treeitem][data-item-type=chats] [role=treeitem]').find(e => /^See more/.test(e.textContent.trim()))`;
    if (await ev(c, `!!(${more})`)) { await click(c, more); await sleep(2500); }
    // targets.json chats20: the 20 chats both clients open, by id (each with messages, only test
    // accounts in it; OST's chats20 step opens the same ones). Without it, the rows in list order.
    const ids = Array.isArray(T.chats20) ? T.chats20 : null;
    const rowOf = id => `__ost.chatRowId(${J(id)})`;
    const rows = `__ost.qa('[role=treeitem][data-item-type=chat]')`;
    const total = ids ? ids.length : await ev(c, `${rows}.length`);
    // A chat counts once its messages are shown (new message nodes within 15 s);
    // fewer than 20 such chats fails the command, so no RAM sample is taken.
    let n = 0;
    for (let i = 0; i < total && n < 20; i++) {
      try {
        await ev(c, `__ost.mark('[data-tid=chat-pane-message]')`);
        if (ids && !(await ev(c, `__ost.findChatId(${J(ids[i])})`, 60000))) { log('open20', ids[i], 'not in the chat list'); continue; }
        await click(c, ids ? rowOf(ids[i]) : `${rows}[${i}]`);
        const shown = await ev(c, `(async () => { const t = Date.now(); while (Date.now() - t < 15000) {
            if (__ost.qa('[data-tid=chat-pane-message]').some(m => !m.__ostOld && __ost.vis(m))) return true;
            await new Promise(r => setTimeout(r, 50)); } return false; })()`, 30000);
        if (shown) n++; else log('open20 row', i, ids ? ids[i] : '', 'no messages within 15 s');
      } catch (e) { log('open20 row', i, e.message); }
      await sleep(1500);
    }
    console.log('opened=' + n); c.close();
    if (n < 20) throw new Error(`open20: only ${n} of 20 chats showed their messages`);
    return;
  }
  if (cmd === 'receive') { await receive(c); c.close(); return; }
  if (cmd === 'testcall') { // start the echo-bot test call and return once connected
    const { pc, t1 } = await startTestCall(c); pc.close();
    // (A call that never connected: no call to sample, so the wrappers stop.)
    if (!t1) { c.close(); throw new Error('testcall: the call never connected'); }
    console.log('connected=' + t1); c.close(); return;
  }
  if (cmd === 'hangup') { await hangupAll(); await neutral(c).catch(() => {}); c.close(); return; }
  if (cmd === 'key') { await key(c, pos[0], Number(opt.mod || 0)); c.close(); return; }
  if (cmd === 'type') { await typeText(c, pos[0]); c.close(); return; }
  if (cmd !== 'run') throw new Error('unknown command ' + cmd);
  const runs = Number(opt.runs || 5); const gap = Number(opt.gap || 2000);
  const metrics = opt.metrics ? opt.metrics.split(',') : METRIC_ORDER;
  for (const name of metrics) {
    for (let i = 1; i <= runs; i++) {
      refreshLoad();
      try {
        const r = await M[name](c);
        if (r.multi) for (const [id, v] of r.multi) emit({ metric: id, run: i, ...v, ...(r.note ? { note: r.note } : {}) });
        else emit({ metric: name, run: i, ...r });
      } catch (e) { log(`${name} run ${i} FAILED: ${e.message}`); emit({ metric: name, run: i, error: e.message.slice(0, 300) }); }
      await sleep(gap);
    }
  }
  await neutral(c).catch(() => {});
  c.close();
}
main().catch(e => { console.error('ERROR', e.message); process.exit(1); });
