// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The media player reads OST's own loopback server itself, not through
//! the user's proxy.
//!
//! Town hall streams and recap audio reach the player from a server of
//! OST's on 127.0.0.1 (teams_cli::calling::live_stream). FFmpeg, which
//! Qt's player reads them with, takes `http_proxy` from the environment
//! for every address `no_proxy` doesn't name, this device's included: the
//! proxy was asked for 127.0.0.1, and nothing played. So `main` names
//! 127.0.0.1 in OST's own `no_proxy`, and changes nothing else:
//! - Only when `http_proxy` is set. With `no_proxy` alone, Chromium (the
//!   web views) takes it that the user wants no proxy at all, and passes
//!   over the desktop's proxy settings.
//! - The user's own exceptions stay, those of an upper-case `NO_PROXY`
//!   too: FFmpeg reads only the lower-case name, and Chromium reads the
//!   upper-case one only when the lower-case one isn't there.
//!
//! The programs OST starts inherit the longer list; it only spares them
//! the proxy for this device.

/// The address OST's own servers listen on.
const LOOPBACK: &str = "127.0.0.1";

/// What `no_proxy` has to be for the player to reach [`LOOPBACK`] itself,
/// given the environment's values (`get`); None to leave it as it is.
pub fn no_proxy_with_loopback(get: impl Fn(&str) -> Option<String>) -> Option<String> {
    // (FFmpeg uses an http:// proxy only.)
    get("http_proxy").filter(|p| p.starts_with("http://"))?;
    let own = get("no_proxy");
    let list = own.clone().or_else(|| get("NO_PROXY")).unwrap_or_default();
    // (As FFmpeg reads the list: by comma or space, and no address ranges.)
    let named = list.split([',', ' ']).any(|e| e == "*" || e == LOOPBACK);
    let list = match list.trim() {
        _ if named => list,
        "" => LOOPBACK.to_string(),
        user => format!("{user},{LOOPBACK}"),
    };
    (own.as_ref() != Some(&list)).then_some(list)
}

/// Sets it. Call it first thing in `main`, before any thread.
pub fn except_loopback() {
    if let Some(list) = no_proxy_with_loopback(|k| std::env::var(k).ok()) {
        // SAFETY: called first thing in `main`, before any thread exists, so
        // nothing else reads or writes the environment meanwhile.
        unsafe { std::env::set_var("no_proxy", list) };
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::no_proxy_with_loopback;

    fn with(env: &[(&str, &str)]) -> Option<String> {
        let get = |k: &str| env.iter().find(|(n, _)| *n == k);
        no_proxy_with_loopback(|k| get(k).map(|(_, v)| v.to_string()))
    }

    const PROXY: (&str, &str) = ("http_proxy", "http://proxy.example:3128");

    #[test]
    fn this_device_is_added_to_the_users_exceptions() {
        assert_eq!(with(&[PROXY]).as_deref(), Some("127.0.0.1"));
        assert_eq!(
            with(&[PROXY, ("no_proxy", "corp.example, .lan")]).as_deref(),
            Some("corp.example, .lan,127.0.0.1")
        );
        // Forms FFmpeg doesn't take for 127.0.0.1.
        for other in ["localhost", "127.0.0.0/8"] {
            assert_eq!(
                with(&[PROXY, ("no_proxy", other)]),
                Some(format!("{other},127.0.0.1"))
            );
        }
    }

    /// The upper-case list would be hidden by a lower-case one without it.
    #[test]
    fn an_upper_case_list_is_carried_over() {
        assert_eq!(
            with(&[PROXY, ("NO_PROXY", "corp.example")]).as_deref(),
            Some("corp.example,127.0.0.1")
        );
        // Even one that names this device already: FFmpeg doesn't read it.
        assert_eq!(
            with(&[PROXY, ("NO_PROXY", "corp.example,127.0.0.1")]).as_deref(),
            Some("corp.example,127.0.0.1")
        );
        // With both set, programs read the lower-case one today.
        assert_eq!(
            with(&[PROXY, ("no_proxy", "a.example"), ("NO_PROXY", "b.example")]).as_deref(),
            Some("a.example,127.0.0.1")
        );
    }

    #[test]
    fn the_environment_is_left_alone_otherwise() {
        // No proxy the player would use: `no_proxy` alone would turn the
        // desktop's proxy settings off for the web views.
        assert_eq!(with(&[]), None);
        assert_eq!(with(&[("no_proxy", "corp.example")]), None);
        assert_eq!(with(&[("HTTP_PROXY", "http://proxy.example:3128")]), None);
        assert_eq!(with(&[("https_proxy", "http://proxy.example:3128")]), None);
        assert_eq!(with(&[("http_proxy", "")]), None);
        assert_eq!(with(&[("http_proxy", "socks5://proxy.example:1080")]), None);
        // Named already, so a restart of OST adds nothing.
        for list in ["127.0.0.1", "*", "corp.example,127.0.0.1", "127.0.0.1 .lan"] {
            assert_eq!(with(&[PROXY, ("no_proxy", list)]), None, "{list}");
        }
    }

    #[test]
    fn it_is_set_before_any_thread() {
        let main = include_str!("main.rs");
        let main = &main[main.find("\nfn main() {").unwrap()..];
        let set = main.find("player_proxy::except_loopback();").expect("set");
        let first_use = main.find("let audio_start = audio_start::take();");
        assert!(set < first_use.unwrap(), "while main is the only thread");
    }
}
