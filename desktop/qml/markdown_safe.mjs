// Markdown from a service (Copilot's meeting notes and template previews)
// made safe for Text.MarkdownText (TASK-0459, security review H-05): outside
// code, images become links (their text stays) and raw HTML shows as text,
// because Qt's Markdown loads <img> and ![](url) pictures with no click.
// Code spans and fenced code blocks are left exactly as they are: Markdown
// shows them literally (no images, no HTML, no entities decoded), so an
// escape there would show up as "&lt;". Tested by
// desktop/tests/markdown_safe.test.mjs.

// One line outside a fence: escape what isn't inside a code span.
function line(s) {
    let out = "";
    let i = 0;
    while (i < s.length) {
        const tick = s.indexOf("`", i);
        if (tick < 0) {
            out += plain(s.slice(i));
            break;
        }
        out += plain(s.slice(i, tick));
        let run = tick;
        while (s[run] === "`") run++;
        const n = run - tick;
        // The span closes at the next run of exactly n backticks.
        let close = -1;
        for (let j = s.indexOf("`", run); j >= 0; j = s.indexOf("`", j)) {
            let k = j;
            while (s[k] === "`") k++;
            if (k - j === n) {
                close = k;
                break;
            }
            j = k;
        }
        if (close < 0) {
            // No closing run: the backticks are text.
            out += s.slice(tick, run);
            i = run;
        } else {
            out += s.slice(tick, close);
            i = close;
        }
    }
    return out;
}

function plain(s) {
    return s.replace(/!\[/g, "[").replace(/</g, "&lt;");
}

export function safeMarkdown(t) {
    const text = t === undefined || t === null ? "" : String(t);
    let fence = "";
    return text
        .split("\n")
        .map((l) => {
            const f = /^ {0,3}(`{3,}|~{3,})/.exec(l);
            if (fence) {
                if (f && f[1][0] === fence[0] && f[1].length >= fence.length && !/\S/.test(l.slice(f[0].length)))
                    fence = "";
                return l;
            }
            if (f) {
                fence = f[1];
                return l;
            }
            return line(l);
        })
        .join("\n");
}
