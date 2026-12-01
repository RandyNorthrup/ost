//! Taking secrets and personal data out of log text.
//!
//! Two passes over every line. The structured pass finds the JSON in the
//! line (a request or reply body, a header map) and redacts fields by name:
//! any key that names a token, secret or password (`access_token`,
//! `refreshToken`, `skypetoken`, `Authorization`, `client_secret`, `sig`…),
//! however it is cased or punctuated, and JSON carried as a string inside
//! it. The pattern pass then catches what isn't parsable JSON: header
//! lines, bearer and Skype tokens, JWTs, refresh tokens, cookies, token and
//! signature parameters in addresses and forms, meeting passcodes, sharing
//! links, truncated bodies, long opaque runs.
//!
//! [`Level::Secrets`] is what every log writer applies ([`Scrubbed`]): no
//! log OST writes holds a credential. [`Level::Personal`] also hides what
//! identifies people (names, e-mail addresses and UPNs, phone numbers,
//! message text and subjects); OST's log file uses it ([`Masked`]), and the
//! logs a report takes go further still (`feedback::mask_line`).

use std::sync::OnceLock;

use regex::{Captures, Regex};
use serde_json::Value;

/// How much a line loses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Credentials only: tokens, secrets, passwords, signatures, cookies,
    /// passcodes and sharing links.
    Secrets,
    /// Credentials, and what identifies people.
    Personal,
}

const REDACTED: &str = "<redacted>";
const HIDDEN: &str = "<hidden>";
/// JSON values looked for in one line, at most (a line full of unmatched
/// braces costs no more than this many parse attempts).
const MAX_JSON_STARTS: usize = 64;

/// A JSON key as compared: lower case, without `_`, `-` and `.`
/// ("access_token", "accessToken" and "Access-Token" are one key).
fn norm(key: &str) -> String {
    key.chars()
        .filter(|c| !matches!(c, '_' | '-' | '.'))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Keys whose value is a credential, besides every `…token`, `…secret` and
/// `…password` key.
const SECRET_KEYS: &[&str] = &[
    "authorization",
    "proxyauthorization",
    "cookie",
    "setcookie",
    "passwd",
    "pwd",
    "passcode",
    "meetingpasscode",
    "assertion",
    "clientassertion",
    "sig",
    "signature",
    "tempauth",
    "apikey",
    "authkey",
    "accesskey",
    "privatekey",
    "sharedaccesskey",
    "subscriptionkey",
    "otc",
    "credential",
    "credentials",
];

fn is_secret_key(n: &str) -> bool {
    n.ends_with("token")
        || n.ends_with("secret")
        || n.ends_with("password")
        || SECRET_KEYS.contains(&n)
}

/// Keys whose value identifies a person or is what they wrote.
const PERSONAL_KEYS: &[&str] = &[
    "displayname",
    "imdisplayname",
    "fromdisplaynameinternal",
    "givenname",
    "surname",
    "userprincipalname",
    "upn",
    "mail",
    "email",
    "emailaddress",
    "smtpaddress",
    "phone",
    "phonenumber",
    "mobilephone",
    "businessphones",
    "homephones",
    "telephonenumber",
    "content",
    "body",
    "text",
    "richtext",
    "messagetext",
    "preview",
    "subject",
    "topic",
    "threadtopic",
];

/// Redact `v` in place; whether anything changed.
fn redact_value(v: &mut Value, level: Level) -> bool {
    match v {
        Value::Object(map) => {
            let mut changed = false;
            for (k, val) in map.iter_mut() {
                let n = norm(k);
                if is_secret_key(&n) {
                    changed |= redact_secret(val, level);
                } else if n == "code" {
                    // An OAuth code, not an error code ("Forbidden",
                    // "InvalidAuthenticationToken").
                    if val.as_str().is_some_and(|s| s.len() > 64) {
                        *val = Value::String(REDACTED.into());
                        changed = true;
                    }
                } else if level == Level::Personal && PERSONAL_KEYS.contains(&n.as_str()) {
                    changed |= hide_all(val);
                } else {
                    changed |= redact_value(val, level);
                }
            }
            changed
        }
        Value::Array(items) => {
            let mut changed = false;
            for item in items {
                changed |= redact_value(item, level);
            }
            changed
        }
        // JSON carried as a string (a body logged inside another).
        Value::String(s) if s.len() > 1 && (s.starts_with('{') || s.starts_with('[')) => {
            let Ok(mut inner) = serde_json::from_str::<Value>(s) else {
                return false;
            };
            if !redact_value(&mut inner, level) {
                return false;
            }
            *s = inner.to_string();
            true
        }
        _ => false,
    }
}

/// A credential field's value: strings go; an object or list is looked into
/// (`"skypeToken": {"skypetoken": "…", "expiresIn": 86399, "skypeid": "…"}`
/// keeps its expiry and Skype ID): its credential fields go by name, and
/// any other opaque string long enough to be a credential goes too;
/// numbers and booleans aren't secrets.
fn redact_secret(v: &mut Value, level: Level) -> bool {
    match v {
        Value::String(s) if s != REDACTED => {
            *s = REDACTED.into();
            true
        }
        Value::Object(_) | Value::Array(_) => {
            let changed = redact_value(v, level);
            opaque_strings_to(v, REDACTED) | changed
        }
        _ => false,
    }
}

/// Strings of 32 characters or more without spaces (a token's shape), in
/// a credential field's object.
fn opaque_strings_to(v: &mut Value, with: &str) -> bool {
    match v {
        Value::String(s) if s.len() >= 32 && !s.contains(char::is_whitespace) => {
            *s = with.into();
            true
        }
        Value::Object(map) => map
            .values_mut()
            .fold(false, |c, val| opaque_strings_to(val, with) | c),
        Value::Array(items) => items
            .iter_mut()
            .fold(false, |c, val| opaque_strings_to(val, with) | c),
        _ => false,
    }
}

/// A personal field's value: every string in it is hidden.
fn hide_all(v: &mut Value) -> bool {
    strings_to(v, HIDDEN)
}

fn strings_to(v: &mut Value, with: &str) -> bool {
    match v {
        Value::String(s) if s != with && !s.is_empty() => {
            *s = with.into();
            true
        }
        Value::Object(map) => map
            .values_mut()
            .fold(false, |c, val| strings_to(val, with) | c),
        Value::Array(items) => items
            .iter_mut()
            .fold(false, |c, val| strings_to(val, with) | c),
        _ => false,
    }
}

/// The JSON values in `text`, redacted; None when nothing changed.
fn redact_json_in(text: &str, level: Level) -> Option<String> {
    if !text.contains(['{', '[']) {
        return None;
    }
    let bytes = text.as_bytes();
    let mut out = String::new();
    let mut copied = 0;
    let mut starts = 0;
    let mut i = 0;
    while i < bytes.len() {
        if matches!(bytes[i], b'{' | b'[') && starts < MAX_JSON_STARTS {
            starts += 1;
            // (`{` and `[` are ASCII, so `i` is on a character boundary.)
            let mut values = serde_json::Deserializer::from_str(&text[i..]).into_iter::<Value>();
            if let Some(Ok(mut v)) = values.next()
                && (v.is_object() || v.is_array())
            {
                let end = i + values.byte_offset();
                if redact_value(&mut v, level) {
                    out.push_str(&text[copied..i]);
                    out.push_str(&v.to_string());
                    copied = end;
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
    (copied > 0).then(|| {
        out.push_str(&text[copied..]);
        out
    })
}

fn compile(list: Vec<(String, &'static str)>) -> Vec<(Regex, &'static str)> {
    list.into_iter()
        .map(|(p, r)| (Regex::new(&p).expect("redaction pattern"), r))
        .collect()
}

fn apply(res: &[(Regex, &'static str)], text: String) -> String {
    let mut out = text;
    for (re, with) in res {
        if re.is_match(&out) {
            out = re.replace_all(&out, *with).into_owned();
        }
    }
    out
}

/// The credential patterns, in order.
fn secret_patterns() -> &'static [(Regex, &'static str)] {
    static RES: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    RES.get_or_init(|| {
        // Address, fragment and form parameters that carry a credential.
        const PARAMS: &str = "access_?token|refresh_?token|id_?token|auth_?token|sso_?token|token|skypetoken|code|client_?secret|client_?assertion|assertion|password|passwd|pwd|passcode|sig|signature|tempauth|key|api_?key|auth_?key|otc|session_?token|sharing_?token";
        // JSON keys that carry one (any `…token`, `…secret`, `…password`).
        const KEYS: &str = "[a-z0-9_.-]*token|[a-z0-9_.-]*secret|[a-z0-9_.-]*password|passwd|pwd|passcode|meeting_?passcode|authorization|proxy-authorization|cookie|set-cookie|assertion|client_?assertion|sig|signature|tempauth|api_?key|auth_?key|access_?key|otc|credentials?";
        compile(vec![
            // Headers and their values, to the end of the value.
            (
                r#"(?i)\b(authorization|proxy-authorization|x-skypetoken|cookie|set-cookie|x-ms-auth[a-z-]*)(\s*[:=]\s*)"?[^\r\n"]+"?"#.into(),
                "$1$2<redacted>",
            ),
            (
                r"(?i)\b(bearer)(\s+)[A-Za-z0-9._~+/=%!*$-]{4,}".into(),
                "$1$2<token>",
            ),
            (
                r"(?i)\b(skype_token|skypetoken)([\s=:]+)[A-Za-z0-9._~+/=%!*$-]{20,}".into(),
                "$1$2<token>",
            ),
            // JSON fields (also in bodies cut short, which don't parse),
            // and their Rust Debug form (`"key": String("…")`).
            (
                format!(r#"(?i)"({KEYS})"(\s*:\s*)"(?:[^"\\]|\\.)*""#),
                "\"$1\"$2\"<redacted>\"",
            ),
            (
                format!(r#"(?i)"({KEYS})"(\s*:\s*)String\("(?:[^"\\]|\\.)*"\)"#),
                "\"$1\"$2String(\"<redacted>\")",
            ),
            // The same inside JSON carried as a string (\"key\":\"…\").
            (
                format!(r#"(?i)\\"({KEYS})\\"(\s*:\s*)\\"(?:[^"\\]|\\[^"])*\\""#),
                r#"\"$1\"$2\"<redacted>\""#,
            ),
            // An OAuth code; an error code ("Forbidden") stays.
            (
                r#"(?i)"code"(\s*:\s*)"[^"\\]{65,}""#.into(),
                "\"code\"$1\"<redacted>\"",
            ),
            (
                format!(r#"(?i)([?&#;]|\b)({PARAMS})=[^&#\s"'<>]+"#),
                "$1$2=<redacted>",
            ),
            // Short query parameters that are credentials in Microsoft's
            // links: a meeting's passcode (teams.microsoft.com/meet/<id>?p=),
            // a sharing link's token (SharePoint's ?e=, ?share=).
            (
                r#"([?&])(e|p|share)=[^&#\s"'<>]+"#.into(),
                "$1$2=<redacted>",
            ),
            // Sharing links whose path is the credential: SharePoint's and
            // OneDrive's /:w:/g/… and /:b:/s/… links, OneDrive's 1drv.ms.
            (
                r#"(?i)(https?://[^\s/"'<>]+/:[a-z]:/[a-z])/[^\s?#"'<>]+"#.into(),
                "$1/<link>",
            ),
            (
                r#"(?i)(https?://1drv\.ms/[a-z])/[^\s?#"'<>]+"#.into(),
                "$1/<link>",
            ),
            // JWTs (three parts) and JWEs (five: a personal account's
            // service tokens).
            (
                r"eyJ[A-Za-z0-9_-]{8,}(?:\.[A-Za-z0-9_-]*){1,4}".into(),
                "<token>",
            ),
            // Entra refresh tokens, Microsoft accounts' refresh tokens and
            // opaque access tokens.
            (r"\b[01]\.A[A-Za-z0-9_.-]{40,}".into(), "<token>"),
            (
                r"\bM\.C\d+_[A-Za-z0-9]+\.[A-Za-z0-9!*$_.-]{20,}".into(),
                "<token>",
            ),
            (r"\bEw[A-Za-z0-9+/]{100,}={0,2}".into(), "<token>"),
            // Any long opaque run (not across '/': long paths stay
            // readable).
            (r"[A-Za-z0-9+_.%=-]{200,}".into(), "<long value>"),
        ])
    })
}

/// The patterns for what identifies people, in order.
fn personal_patterns() -> &'static [(Regex, &'static str)] {
    static RES: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    RES.get_or_init(|| {
        compile(vec![
            // Personal JSON fields in bodies cut short.
            (
                r#"(?i)"(displayName|imDisplayName|fromDisplayNameInternal|givenName|surname|userPrincipalName|upn|mail|email|emailAddress|smtpAddress|phone|phoneNumber|mobilePhone|telephoneNumber|content|body|text|richText|messageText|preview|subject|topic|threadTopic)"(\s*:\s*)"(?:[^"\\]|\\.)*""#.into(),
                "\"$1\"$2\"<hidden>\"",
            ),
            // A OneDrive or SharePoint personal site's owner
            // (/personal/first_last_contoso_com/).
            (r"(?i)(/personal/)[A-Za-z0-9_.-]+".into(), "$1<user>"),
            // Phone numbers: international, (555) 010-2030, 555-010-2030.
            (
                r"\+\d[\d\s().-]{7,}\d|\(\d{3}\)\s?\d{3}[-.\s]\d{4}|\b\d{3}[-.\s]\d{3}[-.\s]\d{4}\b".into(),
                "<number>",
            ),
        ])
    })
}

/// E-mail addresses and UPNs; Teams' thread and space ids
/// (`19:…@thread.v2`, `…@unq.gbl.spaces`) aren't addresses and stay.
fn mask_emails(text: String) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"[A-Za-z0-9._%+-]+@([A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,})")
            .expect("e-mail pattern")
    });
    if !text.contains('@') {
        return text;
    }
    re.replace_all(&text, |c: &Captures| {
        let domain = c[1].to_ascii_lowercase();
        if domain.starts_with("thread.") || domain.starts_with("unq.gbl.") || domain == "p2p" {
            c[0].to_string()
        } else {
            "<email>".to_string()
        }
    })
    .into_owned()
}

/// `text` with what `level` covers taken out.
pub fn redact(text: &str, level: Level) -> String {
    let structured = redact_json_in(text, level).unwrap_or_else(|| text.to_string());
    let out = apply(secret_patterns(), structured);
    match level {
        Level::Secrets => out,
        Level::Personal => mask_emails(apply(personal_patterns(), out)),
    }
}

/// Credentials taken out of log text ([`Level::Secrets`]). OST's log writers
/// ([`Scrubbed`], [`Masked`]) apply this to every event before it is
/// written, so logs never hold a token.
pub fn scrub_secrets(text: &str) -> String {
    redact(text, Level::Secrets)
}

/// Credentials and what identifies people taken out of log text
/// ([`Level::Personal`]).
pub fn mask_personal(text: &str) -> String {
    redact(text, Level::Personal)
}

/// A log writer factory whose writers take credentials out of each event
/// ([`scrub_secrets`]) before the wrapped writer sees it: for the terminal
/// (stderr) and the TUI's log pane.
pub struct Scrubbed<M>(pub M);

/// A log writer factory whose writers also take out what identifies people
/// ([`mask_personal`]): for log files kept on disk.
pub struct Masked<M>(pub M);

impl<'a, M: tracing_subscriber::fmt::MakeWriter<'a>> tracing_subscriber::fmt::MakeWriter<'a>
    for Scrubbed<M>
{
    type Writer = ScrubWriter<M::Writer>;
    fn make_writer(&'a self) -> Self::Writer {
        ScrubWriter::new(self.0.make_writer(), Level::Secrets)
    }
}

impl<'a, M: tracing_subscriber::fmt::MakeWriter<'a>> tracing_subscriber::fmt::MakeWriter<'a>
    for Masked<M>
{
    type Writer = ScrubWriter<M::Writer>;
    fn make_writer(&'a self) -> Self::Writer {
        ScrubWriter::new(self.0.make_writer(), Level::Personal)
    }
}

/// A log writer factory at a level chosen at run time.
pub struct Redacting<M>(pub Level, pub M);

impl<'a, M: tracing_subscriber::fmt::MakeWriter<'a>> tracing_subscriber::fmt::MakeWriter<'a>
    for Redacting<M>
{
    type Writer = ScrubWriter<M::Writer>;
    fn make_writer(&'a self) -> Self::Writer {
        ScrubWriter::new(self.1.make_writer(), self.0)
    }
}

/// One event's writer: collects the event, then writes it redacted.
pub struct ScrubWriter<W: std::io::Write> {
    inner: W,
    buf: Vec<u8>,
    level: Level,
}

impl<W: std::io::Write> ScrubWriter<W> {
    fn new(inner: W, level: Level) -> Self {
        Self {
            inner,
            buf: Vec::new(),
            level,
        }
    }

    fn emit(&mut self) -> std::io::Result<()> {
        if self.buf.is_empty() {
            return Ok(());
        }
        let text = redact(&String::from_utf8_lossy(&self.buf), self.level);
        self.buf.clear();
        self.inner.write_all(text.as_bytes())?;
        self.inner.flush()
    }
}

impl<W: std::io::Write> std::io::Write for ScrubWriter<W> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.buf.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        // Whole events only: a token split across two writes is caught
        // when the event is complete (on drop).
        Ok(())
    }
}

impl<W: std::io::Write> Drop for ScrubWriter<W> {
    fn drop(&mut self) {
        let _ = self.emit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gone(line: &str, level: Level, markers: &[&str]) -> String {
        let out = redact(line, level);
        for m in markers {
            assert!(!out.contains(m), "{m} left in {out}");
        }
        out
    }

    #[test]
    fn secret_json_fields_go_by_name_however_they_are_spelled() {
        let line = r#"INFO reply {"accessToken":"SECRETa","refresh_token":"SECRETb","id_token":"SECRETc","skypeToken":{"skypetoken":"SECRETd","expiresIn":86399,"skypeid":"live:.cid.ca27","value":"SECRETopaqueVALUExxxxxxxxxxxxxxxxxxxxxx"},"Client-Secret":"SECRETe","nested":[{"Authorization":"Basic SECRETf"}],"trouterToken":"SECRETg","password":"SECRETh","tokenType":"Bearer","expires_in":3599}"#;
        let out = gone(line, Level::Secrets, &["SECRET"]);
        // What isn't a credential stays: the expiry, the Skype ID, the token type.
        assert!(
            out.contains("86399")
                && out.contains("live:.cid.ca27")
                && out.contains("\"tokenType\":\"Bearer\"")
        );
        assert!(out.starts_with("INFO reply {"));
    }

    #[test]
    fn oauth_codes_go_but_error_codes_stay() {
        let out = redact(
            r#"{"error":{"code":"InvalidAuthenticationToken","message":"x"},"code":"0.AXEAsecretOAUTHcodeXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX"}"#,
            Level::Secrets,
        );
        assert!(out.contains("InvalidAuthenticationToken"), "{out}");
        assert!(!out.contains("secretOAUTH"), "{out}");
    }

    #[test]
    fn bodies_cut_short_and_bodies_inside_strings_are_covered() {
        // A body cut at 2000 characters doesn't parse: the patterns catch it.
        gone(
            r#"DEBUG Phase 1 response body: {"x":1,"refreshToken":"SECRETa","clientSecret":"SECRETb","callbackToken":"SECRETc"#,
            Level::Secrets,
            &["SECRETa", "SECRETb"],
        );
        // JSON inside a JSON string.
        gone(
            r#"{"body":"{\"access_token\":\"SECRETa\",\"ok\":true}"}"#,
            Level::Secrets,
            &["SECRET"],
        );
        // Rust's Debug form of a JSON value.
        gone(
            r#"Object {"skypetoken": String("SECRETa"), "n": Number(1)}"#,
            Level::Secrets,
            &["SECRET"],
        );
        // A header map's Debug form.
        gone(
            r#"headers: {"authorization": "MSAuth1.0 usertoken=\"SECRETa\"", "x-skypetoken": "SECRETb"}"#,
            Level::Secrets,
            &["SECRET"],
        );
    }

    #[test]
    fn links_lose_their_credentials() {
        let lines = [
            // A meeting join link's passcode.
            "join https://teams.microsoft.com/meet/2345678901234?p=SECRETpass",
            "join https://teams.live.com/meet/9876543210?p=SECRETpass&anon=true",
            // SharePoint and OneDrive sharing links.
            "open https://contoso-my.sharepoint.com/:w:/g/personal/first_last_contoso_com/EaSECRETshareIdXX?e=SECRETe",
            "open https://contoso.sharepoint.com/:b:/s/Team/ESECRETshare?e=abc",
            "open https://1drv.ms/w/s!ASECRETsharelink",
            "open https://onedrive.live.com/redir?resid=ABC!1&authkey=!SECRETauthkey",
            "open https://contoso.sharepoint.com/sites/x/_layouts/15/guestaccess.aspx?share=SECRETshare",
            // Signed file addresses: SAS signatures, tempauth.
            "GET https://x.blob.core.windows.net/c/f.png?sv=2024&se=2026&sp=r&sig=SECRET%2Bsig",
            "GET https://contoso-my.sharepoint.com/_layouts/15/download.aspx?UniqueId=1&tempauth=v1.SECRETtempauth",
            // Tokens in camelCase parameters.
            "redirect https://x/#accessToken=SECRETa&refreshToken=SECRETb",
        ];
        for l in lines {
            gone(l, Level::Secrets, &["SECRET"]);
        }
    }

    #[test]
    fn personal_level_hides_people_and_what_they_wrote() {
        let line = r#"INFO roster {"participants":[{"displayName":"Randy Northrup","upn":"ost-test1@scnetsolutions.com","phone":"+1 555 010 2030"}],"message":{"content":"<p>the launch date is Friday</p>","subject":"Plans"},"id":"19:abc@thread.v2"} from first.last@contoso.com call 555-010-2030 site /personal/first_last_contoso_com/Documents"#;
        let out = gone(
            line,
            Level::Personal,
            &[
                "Randy",
                "ost-test1",
                "555",
                "launch date",
                "Plans",
                "first.last",
                "first_last",
            ],
        );
        // Thread ids aren't addresses; the shape of the line stays.
        assert!(out.contains("19:abc@thread.v2"), "{out}");
        assert!(out.starts_with("INFO roster {"), "{out}");
        // The secrets level keeps people (the terminal's log is yours).
        let secrets = redact(line, Level::Secrets);
        assert!(secrets.contains("Randy Northrup"));
    }

    #[test]
    fn personal_fields_in_bodies_cut_short() {
        gone(
            r#"DEBUG body: {"from":{"user":{"displayName":"Randy Northrup","email":"x@contoso.com"}},"body":{"content":"secret plans"#,
            Level::Personal,
            &["Randy", "x@contoso.com"],
        );
    }

    #[test]
    fn plain_lines_stay_as_they_are() {
        for plain in [
            "2026-11-25T10:00:00Z  INFO Teams GET https://x.teams.microsoft.com/v1/users/ME/conversations?view=msnp24Equivalent took 120 ms",
            "WARN Authentication failed: HTTP 401",
            "INFO call ended [1, 2, 3] {not json}",
            "INFO took 1234567 ms at 2026-11-10T10:00:00.123Z",
        ] {
            assert_eq!(redact(plain, Level::Personal), plain);
        }
    }

    #[test]
    fn many_braces_cost_little() {
        let line = "{".repeat(10_000);
        assert_eq!(redact(&line, Level::Personal), line);
    }

    #[test]
    fn the_file_writer_masks_people_and_the_terminal_writer_keeps_them() {
        use std::io::Write;
        use tracing_subscriber::fmt::MakeWriter;
        #[derive(Clone, Default)]
        struct Sink(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
        impl Write for Sink {
            fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(b);
                Ok(b.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let line = b"INFO signed in as ost-test1@scnetsolutions.com with Bearer SECRETtoken\n";
        let (file, term) = (Sink::default(), Sink::default());
        {
            let f = file.clone();
            let mut w = Masked(move || f.clone()).make_writer();
            w.write_all(line).unwrap();
            let t = term.clone();
            let mut w = Scrubbed(move || t.clone()).make_writer();
            w.write_all(line).unwrap();
        }
        let file = String::from_utf8(file.0.lock().unwrap().clone()).unwrap();
        let term = String::from_utf8(term.0.lock().unwrap().clone()).unwrap();
        assert!(
            !file.contains("ost-test1") && !file.contains("SECRET"),
            "{file}"
        );
        assert!(
            term.contains("ost-test1") && !term.contains("SECRET"),
            "{term}"
        );
    }
}
