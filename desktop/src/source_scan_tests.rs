// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Reading Rust source in the tests that check the source itself (what
//! holds the restart, account_restart_tests.rs; what the log carries,
//! log_lint_tests.rs): a parenthesis in a string or a comment is no code.

/// Rust source with every string, raw, byte or C string, character
/// literal and comment (nested block comments too) blanked to spaces,
/// lines and byte positions kept; a lifetime ('a) stays.
pub(crate) fn code_only(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = b.to_vec();
    let at = |i: usize, p: &str| b[i..].starts_with(p.as_bytes());
    let find = |from: usize, p: &str| {
        (from..b.len())
            .find(|&k| b[k..].starts_with(p.as_bytes()))
            .map_or(b.len(), |k| k + p.len())
    };
    let word = |i: usize| i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
    let mut i = 0;
    while i < b.len() {
        let end = if at(i, "//") {
            (i..b.len()).find(|&k| b[k] == b'\n').unwrap_or(b.len())
        } else if at(i, "/*") {
            let (mut depth, mut j) = (0, i);
            while j < b.len() {
                if at(j, "/*") {
                    depth += 1;
                    j += 2;
                } else if at(j, "*/") {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    j += 1;
                }
            }
            j
        } else if !word(i) && (at(i, "r") || at(i, "br") || at(i, "cr")) && {
            let r = i + if at(i, "r") { 1 } else { 2 };
            let q = (r..b.len()).find(|&k| b[k] != b'#').unwrap_or(b.len());
            q < b.len() && b[q] == b'"'
        } {
            // A raw string: r"..", r#".."#, br"..", cr".." (a raw name r#x is no
            // string).
            let r = i + if at(i, "r") { 1 } else { 2 };
            let q = (r..b.len()).find(|&k| b[k] != b'#').unwrap();
            find(q + 1, &format!("\"{}", "#".repeat(q - r)))
        } else if b[i] == b'"' {
            let mut j = i + 1;
            while j < b.len() && b[j] != b'"' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            j + 1
        } else if b[i] == b'\'' {
            // A character ('x', '\n', '\'', '\u{..}', 'é'), or a lifetime
            // ('a, 'static): no closing quote right after one character.
            if at(i + 1, "\\") {
                find(i + 3, "'")
            } else {
                let mut chars = src[i + 1..].char_indices().skip(1);
                match chars.next() {
                    Some((k, '\'')) => i + 1 + k + 1,
                    _ => i + 1,
                }
            }
        } else {
            i += 1;
            continue;
        };
        if end > i + 1 {
            for c in &mut out[i..end.min(b.len())] {
                if *c != b'\n' {
                    *c = b' ';
                }
            }
        }
        i = end.max(i + 1);
    }
    String::from_utf8(out).expect("only whole literals and comments blanked")
}

/// The byte positions of the parentheses still open at the end of `code`
/// (literals and comments already blanked).
pub(crate) fn open_parens(code: &str) -> Vec<usize> {
    let mut open = Vec::new();
    for (i, c) in code.bytes().enumerate() {
        match c {
            b'(' => open.push(i),
            b')' => {
                open.pop();
            }
            _ => {}
        }
    }
    open
}

/// The scan's own reading of Rust: a parenthesis in a string, a raw
/// string, a character or a comment counts for nothing; a lifetime is no
/// character; a call after a closed opener is outside it.
#[test]
fn the_scan_reads_only_code() {
    let src = r##"fn f<'a>(x: &'a str) { let s = "(\"("; let r = r#"(("#; let c = '('; let e = '\''; /* ( /* é ( */ ( */ // – (
    let r#type = b'('; let n = '\u{28}'; let t: &'static str = br"("; let c = cr#"" ("#; g(x) }"##;
    let code = code_only(src);
    assert_eq!(code.len(), src.len());
    assert_eq!(code.lines().count(), src.lines().count());
    assert!(code.contains("fn f<'a>(x: &'a str)"), "{code}");
    assert_eq!(code.matches('(').count(), 2, "{code}");
    assert!(open_parens(&code).is_empty(), "{code}");
    let line = "crate::account_restart::download(async {}).await; let p = files::save_unique(";
    let open = open_parens(&code_only(line));
    assert_eq!(open, vec![line.len() - 1]);
    let wrapped = "crate::account_restart::download(files::save_unique(";
    let open = open_parens(&code_only(wrapped));
    assert!(
        open.iter()
            .any(|&p| wrapped[..=p].ends_with("crate::account_restart::download("))
    );
}
