// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

use super::*;

/// The start, once per reason.
#[test]
fn a_renewal_start_names_why() {
    assert_eq!(
        start_line(Why::Refused),
        "silent sign-in renewal started (the refresh token was refused)"
    );
    assert_eq!(
        start_line(Why::EndsSoon),
        "silent sign-in renewal started (the refresh token ends soon)"
    );
}

/// Both outcomes (AC #2): renewed, and not renewed with its reason and what
/// follows. An answer's error keeps its codes and loses the description's
/// text, IDs and all, as Azure AD writes it.
#[test]
fn a_renewal_outcome_is_renewed_or_not_with_codes_only() {
    assert_eq!(RENEWED, "silent sign-in renewal: renewed");
    let azure = "Sign-in failed: interaction_required: AADSTS50058: A silent sign-in request \
                 was sent but no user is signed in. Trace ID: 0b7c2f1e-1a2b-4c3d-9e8f-001122334455 \
                 Correlation ID: 5f4e3d2c-aaaa-bbbb-cccc-0123456789ab Timestamp: 2026-12-15 16:00:27Z";
    let line = not_renewed_line(azure, Stage::Answer, Then::SignInPage);
    assert_eq!(
        line,
        "silent sign-in renewal: not renewed (interaction_required, AADSTS50058); the sign-in page next"
    );
    for leak in [
        "Trace",
        "0b7c2f1e",
        "Correlation",
        "5f4e3d2c",
        "Timestamp",
        "no user",
    ] {
        assert!(!line.contains(leak), "{leak} in {line}");
    }
    assert_eq!(
        not_renewed_line(
            "Sign-in failed: login_required",
            Stage::Answer,
            Then::KeepsRefreshToken
        ),
        "silent sign-in renewal: not renewed (login_required); carrying on with the refresh token"
    );
}

/// Without a code, a fixed phrase per stage: never the error's own words (a
/// redeem error may quote the token endpoint's answer or an address).
#[test]
fn a_reason_without_codes_is_a_fixed_phrase() {
    assert_eq!(
        reason("Sign-in answer doesn't match this sign-in", Stage::Answer),
        "an answer that isn't this sign-in's"
    );
    assert_eq!(
        reason("Sign-in returned no code", Stage::Answer),
        "no code in the answer"
    );
    assert_eq!(
        reason(
            "Unexpected sign-in return address: https://x.example/?u=someone",
            Stage::Answer
        ),
        "the answer couldn't be read"
    );
    assert_eq!(
        reason(
            "error sending request for url (https://login.microsoftonline.com/x/oauth2/v2.0/token)",
            Stage::Redeem
        ),
        "redeeming the code failed"
    );
    assert_eq!(
        reason(
            "token endpoint: invalid_grant: AADSTS70008: The provided authorization code expired",
            Stage::Redeem
        ),
        "AADSTS70008"
    );
    // (A code is only lowercase letters and underscores, at most 40.)
    assert_eq!(
        reason("Sign-in failed: Bad Thing", Stage::Answer),
        "the answer couldn't be read"
    );
    assert_eq!(
        reason(
            &format!("Sign-in failed: {}", "a".repeat(60)),
            Stage::Answer
        )
        .len(),
        40
    );
}

/// The lines go through the log's redaction (teams_cli::redact, as it is)
/// unchanged: nothing in them is taken for a credential or a person, so the
/// default log reads them whole.
#[test]
fn the_lines_pass_the_redaction_whole() {
    let lines = [
        start_line(Why::Refused).to_string(),
        start_line(Why::EndsSoon).to_string(),
        RENEWED.to_string(),
        not_renewed_line(
            "Sign-in failed: interaction_required: AADSTS50058: x",
            Stage::Answer,
            Then::SignInPage,
        ),
        not_renewed_line("x", Stage::Redeem, Then::KeepsRefreshToken),
    ];
    for l in lines {
        assert_eq!(teams_cli::redact::scrub_secrets(&l), l);
        assert_eq!(teams_cli::redact::mask_personal(&l), l);
    }
}

/// The Qt glue logs them at WARN (what the default log shows): the start in
/// renew_sign_in, "renewed" once the tokens are stored, and "not renewed" at
/// both places a silent renewal can stop (its answer, and redeeming it).
#[test]
fn the_glue_logs_them_at_warn() {
    let src: String = include_str!("backend_qobject.rs")
        .split_whitespace()
        .collect();
    let warns = |needle: &str| {
        src.matches(&format!("tracing::warn!(\"{{}}\",{needle}"))
            .count()
    };
    assert_eq!(warns("super::renewal_log::start_line(why)"), 1);
    assert_eq!(warns("super::renewal_log::RENEWED"), 1);
    assert_eq!(warns("super::renewal_log::not_renewed_line("), 2);
    for stage in ["Stage::Answer", "Stage::Redeem"] {
        assert_eq!(src.matches(stage).count(), 1, "{stage}");
    }
}
