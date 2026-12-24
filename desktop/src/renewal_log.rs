// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The silent sign-in renewal in the default log (TASK-0838): its start and
//! its outcome, once each, at WARN, the level the default log shows (stderr's
//! filter is "warn"; the file keeps INFO). A report of "OST asked me to sign
//! in again" then shows whether a renewal ran and how it ended. No token,
//! account or ID: the reason a renewal didn't renew is the service's error
//! code (the OAuth `error` and an AADSTS number), never the description's
//! text, which carries trace and correlation IDs; and every line still goes
//! through teams_cli::redact as all lines do.

/// Why a renewal started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    /// The browser sign-in's refresh token ends soon (renewSignInIfDue).
    EndsSoon,
    /// The refresh token was refused (at the start, or by a load).
    Refused,
}

/// What follows a renewal that didn't renew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Then {
    /// Signed out: the sign-in page.
    SignInPage,
    /// A personal account carries on with its refresh token until it ends.
    KeepsRefreshToken,
}

/// Where a renewal that didn't renew stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// The sign-in's answer in the web view (an error, or no code).
    Answer,
    /// Redeeming the answer's code for tokens.
    Redeem,
}

pub(crate) fn start_line(why: Why) -> &'static str {
    match why {
        Why::EndsSoon => "silent sign-in renewal started (the refresh token ends soon)",
        Why::Refused => "silent sign-in renewal started (the refresh token was refused)",
    }
}

pub(crate) const RENEWED: &str = "silent sign-in renewal: renewed";

/// The outcome line of a renewal that didn't renew; `error` is the error's
/// whole text (`{e:#}`), of which only codes are kept.
pub(crate) fn not_renewed_line(error: &str, stage: Stage, then: Then) -> String {
    format!(
        "silent sign-in renewal: not renewed ({}); {}",
        reason(error, stage),
        match then {
            Then::SignInPage => "the sign-in page next",
            Then::KeepsRefreshToken => "carrying on with the refresh token",
        }
    )
}

/// The OAuth error code ("Sign-in failed: <code>…", spa.rs code_from) and
/// the first AADSTS number anywhere in the text; failing both, a fixed
/// phrase for the stage. Nothing else of the text.
pub(crate) fn reason(error: &str, stage: Stage) -> String {
    let code = error
        .find("Sign-in failed: ")
        .map(|i| &error[i + "Sign-in failed: ".len()..])
        .map(|r| {
            r.chars()
                .take_while(|c| c.is_ascii_lowercase() || *c == '_')
                .take(40)
                .collect::<String>()
        })
        .filter(|c| !c.is_empty());
    let aadsts = error.match_indices("AADSTS").find_map(|(i, _)| {
        let digits: String = error[i + 6..]
            .chars()
            .take_while(char::is_ascii_digit)
            .take(8)
            .collect();
        (!digits.is_empty()).then(|| format!("AADSTS{digits}"))
    });
    match (code, aadsts) {
        (Some(c), Some(a)) => format!("{c}, {a}"),
        (Some(c), None) => c,
        (None, Some(a)) => a,
        (None, None) => match stage {
            Stage::Answer if error.contains("doesn't match this sign-in") => {
                "an answer that isn't this sign-in's".into()
            }
            Stage::Answer if error.contains("returned no code") => "no code in the answer".into(),
            Stage::Answer => "the answer couldn't be read".into(),
            Stage::Redeem => "redeeming the code failed".into(),
        },
    }
}

#[cfg(test)]
#[path = "renewal_log_tests.rs"]
mod tests;
