// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Whose sign-in a call's requests go with (TASK-1172).
//!
//! A call notes the stored account when it begins (an invitation taken in,
//! a call placed or joined, a meeting's conversation kept), and the Skype
//! token it began with: its [`CallKey`]. Every token a call's request
//! carries comes from here:
//!
//! - the stored token, when the store is still the call's account. The
//!   account and the token come from one read of the store (one
//!   [`Config::shared`]), so a sign-in landing between a check and a read
//!   can't hand the call another account's token;
//! - else the call's own token while it is valid;
//! - else none, and the request isn't sent.
//!
//! Another account's sign-in is never renewed for a call, and an empty
//! store (signed out) counts as another account. A renewal that began for
//! the call's account and ends after another account signed in isn't
//! saved (`oauth`'s session: a sign-in starts a new one) and isn't handed
//! to the call (the store is read again, with its account, after it).

use crate::auth::{StoredToken, TokenStore};
use crate::config::Config;
use crate::identity::AccountIdentity;
use anyhow::Result;

/// An account as a call compares it: its object id and tenant (lowercase;
/// no tenant for a personal account). Never compared by its tokens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallAccount {
    oid: String,
    tenant: Option<String>,
}

impl CallKey {
    /// The test sign-in's key ([`crate::test_support::signed_in_config`]'s
    /// account) with `own` as its own token: the stored token while a test
    /// is signed in, else `own`.
    #[cfg(any(test, feature = "test-support"))]
    #[cfg_attr(ost_coverage, coverage(off))]
    pub fn for_tests(own: &str) -> Self {
        Self {
            account: Some(CallAccount {
                oid: crate::test_support::ME_OID.to_ascii_lowercase(),
                tenant: Some(crate::test_support::TENANT.to_ascii_lowercase()),
            }),
            own: Some(StoredToken::new(own.into(), Some(3600))),
        }
    }
}

/// A call's sign-in: the account it began under and the Skype token it
/// began with. The default knows no account: only its own token, which it
/// hasn't either.
#[derive(Clone, Debug, Default)]
pub struct CallKey {
    account: Option<CallAccount>,
    own: Option<StoredToken>,
}

impl CallKey {
    /// The stored sign-in now, from one read of the store: what a call
    /// that begins now notes. Signed out: no account.
    pub fn of_store() -> Self {
        match Config::shared() {
            Ok(c) => Self::of(&c),
            Err(_) => Self::default(),
        }
    }

    /// The sign-in `c` (one read of the store) holds.
    pub(crate) fn of(c: &Config) -> Self {
        Self {
            account: account_in(c),
            own: c.get_skype_token(),
        }
    }

    /// `account` with `own` as the call's own token.
    pub fn new(account: Option<CallAccount>, own: Option<StoredToken>) -> Self {
        Self { account, own }
    }

    /// This key with `own` as the call's own token: the one it was answered
    /// or placed with, when it had a newer one than when it was noted.
    pub fn with_own(mut self, own: StoredToken) -> Self {
        self.own = Some(own);
        self
    }

    pub fn account(&self) -> Option<&CallAccount> {
        self.account.as_ref()
    }

    /// Whether the store holds this call's account now.
    pub fn is_the_store(&self) -> bool {
        self.store().is_some()
    }

    /// The Skype token the call's request goes with now, without renewing.
    pub fn skype_token_now(&self) -> Option<String> {
        self.store()
            .and_then(|c| usable(c.get_skype_token()))
            .or_else(|| usable(self.own.clone()))
    }

    /// The Skype token the call's request goes with, the stored sign-in
    /// renewed first when it's the call's account and its token lapsed.
    pub async fn skype_token(&self) -> Option<String> {
        if self
            .store()
            .is_some_and(|c| usable(c.get_skype_token()).is_none())
            && let Err(e) = crate::auth::oauth::refresh_expired().await
        {
            tracing::debug!("token renewal for a call request: {e:#}");
        }
        // (Read again with its account: another may have signed in
        // meanwhile.)
        self.skype_token_now()
    }

    /// [`Self::skype_token`], or why there is none: the request isn't
    /// sent then.
    pub async fn token_or_err(&self) -> Result<String> {
        self.skype_token().await.ok_or_else(gone)
    }

    /// The calling token a call's conversation request goes with (a work
    /// account's IC3 token, a personal account's Skype token,
    /// [`super::consumer::calling_token`]) and whether the account is a
    /// personal one, from one read: the stored one, renewed first when
    /// stale, only while the store is the call's account. None otherwise.
    async fn calling_token(&self) -> Option<(bool, String)> {
        let c = self.store()?;
        if !super::consumer::calling_token_stale(&c) {
            return calling_token_of(&c);
        }
        if let Err(e) = crate::auth::oauth::refresh().await {
            tracing::debug!("calling token renewal for a call request: {e:#}");
            return None;
        }
        // (Read again with its account: another may have signed in
        // meanwhile.)
        calling_token_of(&*self.store()?)
    }

    /// The authentication headers of a call's conversation request with
    /// its calling token ([`super::consumer::auth_headers_for`]); None
    /// when the store isn't the call's account.
    pub async fn calling_headers(&self) -> Option<reqwest::header::HeaderMap> {
        let (personal, token) = self.calling_token().await?;
        Some(super::consumer::auth_headers_for(personal, &token))
    }

    /// A work account's IC3 token for the call's conversation requests
    /// (Teams' calling stack signs them with it, `Authorization: Bearer`
    /// with `X-MS-Migration: True`; a Skype-token request of a Meet now's
    /// notes fails, TASK-0212); None for a personal account, which signs
    /// them with its Skype token, and when the store isn't the call's
    /// account (the request then goes with the call's own Skype token).
    pub async fn ic3_token(&self) -> Option<String> {
        match self.calling_token().await? {
            (false, token) => Some(token),
            (true, _) => None,
        }
    }

    /// The store, as one read has it, when it is still this call's
    /// account.
    fn store(&self) -> Option<std::sync::Arc<Config>> {
        let account = self.account.as_ref()?;
        let c = Config::shared().ok()?;
        #[cfg(test)]
        tests::after_read();
        (account_in(&c).as_ref() == Some(account)).then_some(c)
    }
}

/// The account a read of the store holds: a work account's from its access
/// token (kept with the Skype token, in the same secret), else the account
/// the config records. None when signed out.
fn account_in(c: &Config) -> Option<CallAccount> {
    let me = c
        .get_access_token()
        .and_then(|t| AccountIdentity::from_work_token(&t.token))
        .or_else(|| c.identity().cloned())?;
    let oid = me.object_id.trim().to_ascii_lowercase();
    (!oid.is_empty()).then(|| CallAccount {
        oid,
        tenant: me
            .tenant_id
            .map(|t| t.trim().to_ascii_lowercase())
            .filter(|t| !t.is_empty()),
    })
}

/// A token that may go: present, not empty, not expired.
fn usable(t: Option<StoredToken>) -> Option<String> {
    t.filter(|t| !t.is_expired() && !t.token.is_empty())
        .map(|t| t.token)
}

fn calling_token_of(c: &Config) -> Option<(bool, String)> {
    let personal = super::consumer::is_personal_config(c);
    let t = if personal {
        c.get_skype_token()
    } else {
        c.get_ic3_token()
    };
    usable(t).map(|t| (personal, t))
}

pub(crate) fn gone() -> anyhow::Error {
    anyhow::anyhow!("The call's sign-in is gone (another account signed in): not sent")
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "call_account_tests.rs"]
mod tests;
