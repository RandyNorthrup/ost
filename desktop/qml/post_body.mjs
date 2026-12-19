// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import { escape as escapeHtml } from "./html_text.mjs";

export function images(message) {
    return message ? (message.images || []).concat(message.media || []) : [];
}

function cardKind(type) {
    switch (type) {
    case "application/vnd.microsoft.card.adaptive": return "adaptive";
    case "application/vnd.microsoft.teams.card.o365connector": return "connector";
    case "application/vnd.microsoft.teams.card.list": return "list";
    case "application/vnd.microsoft.card.hero": return "hero";
    case "application/vnd.microsoft.card.thumbnail": return "thumbnail";
    default: return "";
    }
}

function attachments(cards) {
    const out = [];
    cards.forEach((card, index) => {
        if (card.content_type === "application/vnd.microsoft.card.fluidEmbedCard") {
            out.push({ fluid: String((card.content || {}).componentUrl || "") });
        } else {
            const kind = cardKind(card.content_type);
            // Action results belong to the original attachment, not its position in the body.
            if (kind && card.content) out.push({ card, kind, index });
        }
    });
    return out;
}

function appendFlow(out, flow, imgs, videos) {
    for (const p of flow) {
        if (p.pic !== undefined) out.push({ pic: imgs[p.pic], index: p.pic });
        else if (p.loop_url) out.push({ loop: p.loop_url });
        else if (p.video !== undefined) out.push({ video: videos[p.video] || {} });
        else if (p.quote !== undefined) out.push({ quote: p.quote });
        else if (p.code) out.push({ code: p.code });
        else if (p.html) out.push({ html: p.html });
    }
}

// A card's invoke thread: a post's card answers in its reply chain
// ("<channel>;messageid=<post>"), any other in its conversation.
export function replyChain(thread, postId) {
    return thread && postId && /^\d+$/.test(String(postId)) && !String(thread).includes(";") ? thread + ";messageid=" + postId : thread;
}

// A card's content as a comparable key.
export function sourceKey(content) {
    return JSON.stringify(content === undefined ? null : content);
}

// A bot's replacement card while the message still carries the card it
// replaced (its key when the invoke went), else none.
export function freshOverride(override, source, content) {
    return override && source === sourceKey(content) ? override : null;
}

// What was filled in on a card, kept with the card it was filled in on.
export function keptInputs(values, source) {
    return { values, source: sourceKey(source) };
}

// The kept values while the card is the same one (a redraw), else none (a
// card the bot replaced or edited on the server).
export function inputsFor(kept, source) {
    return kept && kept.source === sourceKey(source) ? kept.values : null;
}

// A channel post card's imBack, as the reply it sends: the bot mentioned
// first, as Teams does where the bot isn't the only one there (a channel bot
// hears only what mentions it; docs/spec/message-types.md, imBack). bot:
// {mri, app, name}; anyone but a bot ("28:") isn't mentioned.
export function imBackHtml(text, bot) {
    const body = escapeHtml(text).replace(/\n/g, "<br>");
    const mri = bot && String(bot.mri || "");
    if (!mri || !mri.startsWith("28:")) return "<p>" + body + "</p>";
    const target = bot.app ? "mention-bot:" + mri + "|" + bot.app : "mention:" + mri;
    return '<p><a href="' + escapeHtml(target) + '">' + escapeHtml(bot.name || "") + "</a>&nbsp;" + body + "</p>";
}

// A post card as drawn, by one rule (#496's table): the bot's replacement
// while the message still carries the card it replaced, else the message's
// card; with the answers filled in on exactly that card, else none.
// {content, values}.
export function cardView(original, override, overrideSource, kept) {
    const source = freshOverride(override, overrideSource, original) || original;
    const values = inputsFor(kept, source);
    return { source, values, content: withInputs(source, values) };
}

// A card's content with what was filled in on it (input id: value) as its
// inputs' values, for a card drawn again (a rebuilt post). An action's data
// is the bot's own and goes back to it as it came, even when it holds a card
// with inputs of the same ids.
export function withInputs(content, values) {
    if (!values || !Object.keys(values).length) return content;
    const walk = v => {
        if (Array.isArray(v)) return v.map(walk);
        if (!v || typeof v !== "object") return v;
        const o = {};
        const action = /^action\./i.test(String(v.type || ""));
        for (const k of Object.keys(v)) o[k] = action && k === "data" ? v[k] : walk(v[k]);
        if (/^input\./i.test(String(o.type || "")) && o.id && Object.prototype.hasOwnProperty.call(values, o.id)) o.value = values[o.id];
        return o;
    };
    return walk(content);
}

export function parts(message, imgs = images(message)) {
    if (!message) return [];
    if (message.deleted) return [{ deleted: true }];
    const out = [];
    const flow = message.flow || [];
    const cards = attachments(message.cards || []);
    // A card-only message's plain text is a preview, not part of its body.
    if (message.html) out.push({ html: message.html, plain: "" });
    else if (!flow.length && !imgs.length && !cards.length && message.text) {
        out.push({ html: "", plain: message.text });
    }
    if (flow.length) appendFlow(out, flow, imgs, message.videos || []);
    else imgs.forEach((pic, index) => out.push({ pic, index }));
    return out.concat(cards);
}
