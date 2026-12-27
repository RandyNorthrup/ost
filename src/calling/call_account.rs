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
//! - as a last resort, when a renewal couldn't be had, the stored token
//!   (the call's account) and then the call's own, until their real end
//!   ([`StoredToken::is_live`]: not the 5 minutes' margin a renewal keeps);
//! - else none, and the request isn't sent.
//!
//! Another account's sign-in is never renewed for a call, and an empty
//! store (signed out) counts as another account. A renewal that began for
//! the call's account and ends after another account signed in isn't
//! saved (`oauth`'s session: a sign-in starts a new one) and isn't handed
//! to the call (the store is read again, with its account, after it). A
//! renewal runs as a task of its own: a request dropped meanwhile leaves it
//! running to its save ([`renew_to_the_end`]).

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

    /// The token alone of [`Self::skype_token_now_with_end`] (tests).
    #[cfg(test)]
    #[cfg_attr(ost_coverage, coverage(off))]
    fn skype_token_now(&self) -> Option<String> {
        self.skype_token_now_with_end().map(|t| t.token)
    }

    /// The Skype token the call's request goes with now, without renewing,
    /// with its expiry: the stored one (one read, the call's account), else
    /// its own; as a last resort, either until its real end.
    fn skype_token_now_with_end(&self) -> Option<StoredToken> {
        let stored = self.store().and_then(|c| c.get_skype_token());
        may_go(stored.clone())
            .or_else(|| may_go(self.own.clone()))
            .or_else(|| last_resort(stored))
            .or_else(|| last_resort(self.own.clone()))
    }

    /// The Skype token the call's request goes with, the stored sign-in
    /// renewed first when it's the call's account and its token lapsed or
    /// is missing.
    pub async fn skype_token(&self) -> Option<String> {
        self.skype_token_with_end().await.map(|t| t.token)
    }

    /// [`Self::skype_token`] with its expiry: what an answered call keeps
    /// as its own token ([`Self::with_own`]).
    pub async fn skype_token_with_end(&self) -> Option<StoredToken> {
        // (A missing one is renewed in full: the background renewal leaves
        // a work sign-in's alone, and a sign-in whose Skype exchange failed
        // stores the other tokens without it; Codex on #1052. Not while the
        // call's own token is good: the keep-alive asks all through a call,
        // and a failing exchange would go to Azure AD each time.)
        let own_good = usable(self.own.clone()).is_some();
        let lapsed = self.store().and_then(|c| {
            let t = c.get_skype_token();
            let missing = t.as_ref().is_none_or(|t| t.token.is_empty());
            if usable(t).is_some() || (missing && own_good) {
                None
            } else {
                Some(missing)
            }
        });
        let renewed = match lapsed {
            Some(true) => Some(renew_to_the_end(crate::auth::oauth::refresh()).await),
            Some(false) => Some(renew_to_the_end(crate::auth::oauth::refresh_expired()).await),
            None => None,
        };
        if let Some(Err(e)) = renewed {
            tracing::debug!("token renewal for a call request: {e:#}");
        }
        // (Read again with its account: another may have signed in
        // meanwhile.)
        self.skype_token_now_with_end()
    }

    /// The service refused the call's token (401): the stored sign-in is
    /// renewed for the next request, to its save even when the call ends
    /// meanwhile. Only while it's the call's account: another's isn't the
    /// call's to renew.
    pub(super) async fn renew_refused(&self) {
        if self.is_the_store()
            && let Err(e) = renew_to_the_end(crate::auth::oauth::refresh()).await
        {
            tracing::warn!("token renewal after a call request's 401: {e:#}");
        }
    }

    /// [`Self::skype_token`], or why there is none: the request isn't
    /// sent then.
    pub async fn token_or_err(&self) -> Result<String> {
        match self.skype_token().await {
            Some(t) => Ok(t),
            None => Err(self.not_sent()),
        }
    }

    /// Why a call's request has no token and isn't sent: its account's
    /// sign-in is stored but couldn't be renewed, or another account (or
    /// none) is signed in.
    pub fn not_sent(&self) -> anyhow::Error {
        if self.is_the_store() {
            anyhow::anyhow!("The call's sign-in couldn't be renewed: not sent")
        } else {
            anyhow::anyhow!("The call's sign-in is gone (another account signed in): not sent")
        }
    }

    /// A token for `scope` minted from the stored sign-in
    /// ([`crate::auth::oauth::access_token_for`]) only while the store is
    /// the call's account, before the mint and after it (a sign-in during
    /// the mint): the recorder's, for its invitation and its commands.
    pub async fn access_token_for(&self, scope: &str) -> Result<String> {
        if !self.is_the_store() {
            return Err(self.not_sent());
        }
        let token = crate::auth::oauth::access_token_for(scope).await?;
        if !self.is_the_store() {
            return Err(self.not_sent());
        }
        Ok(token)
    }

    /// The calling token a call's conversation request goes with (a work
    /// account's IC3 token, a personal account's Skype token,
    /// [`super::consumer::calling_token`]) and whether the account is a
    /// personal one, from one read: the stored one, renewed first when
    /// stale, only while the store is the call's account. None otherwise.
    async fn calling_token(&self) -> Option<(bool, String)> {
        let c = self.store()?;
        if !super::consumer::calling_token_stale(&c) {
            return calling_token_of(&c, usable);
        }
        if let Err(e) = renew_to_the_end(crate::auth::oauth::refresh()).await {
            tracing::debug!("calling token renewal for a call request: {e:#}");
        }
        // (Read again with its account: another may have signed in
        // meanwhile. A renewal that failed leaves the stored one, until its
        // real end.)
        let c = self.store()?;
        calling_token_of(&c, usable).or_else(|| calling_token_of(&c, live))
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

    /// The media relays' (TRAP) request for the call: whether the account
    /// is a personal one, its calling token and a work account's Skype
    /// token (for a 401 that asks for it), each through the gate; None
    /// when the call has no calling token from its account.
    pub(crate) async fn relay_tokens(&self) -> Option<(bool, String, Option<String>)> {
        let (personal, token) = self.calling_token().await?;
        let skype = if personal {
            None
        } else {
            self.skype_token().await
        };
        Some((personal, token, skype))
    }

    /// The call's account as a cache key (its object id and tenant), empty
    /// when it has none.
    pub(crate) fn account_id(&self) -> String {
        self.account
            .as_ref()
            .map(|a| format!("{}/{}", a.oid, a.tenant.as_deref().unwrap_or_default()))
            .unwrap_or_default()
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
    may_go(t).map(|t| t.token)
}

/// [`usable`] with its expiry.
fn may_go(t: Option<StoredToken>) -> Option<StoredToken> {
    t.filter(|t| !t.is_expired() && !t.token.is_empty())
}

/// A renewal of the stored sign-in run as a task of its own, and awaited: a
/// call's request dropped meanwhile (gather's timeout, a hang-up) leaves it
/// running to its save, so a personal account's rotated refresh token (the
/// one used is spent) isn't lost between Azure AD's answer and the save.
async fn renew_to_the_end<F>(renewal: F) -> Result<bool>
where
    F: std::future::Future<Output = Result<bool>> + Send + 'static,
{
    match tokio::spawn(renewal).await {
        Ok(renewed) => renewed,
        Err(e) if e.is_panic() => std::panic::resume_unwind(e.into_panic()),
        Err(e) => Err(anyhow::anyhow!("the token renewal was stopped: {e}")),
    }
}

/// A token that may still go as a last resort: present, not empty, its
/// real end not reached.
fn live(t: Option<StoredToken>) -> Option<String> {
    last_resort(t).map(|t| t.token)
}

/// [`live`] with its expiry.
fn last_resort(t: Option<StoredToken>) -> Option<StoredToken> {
    t.filter(|t| t.is_live() && !t.token.is_empty())
}

fn calling_token_of(
    c: &Config,
    may_go: fn(Option<StoredToken>) -> Option<String>,
) -> Option<(bool, String)> {
    let personal = super::consumer::is_personal_config(c);
    let t = if personal {
        c.get_skype_token()
    } else {
        c.get_ic3_token()
    };
    may_go(t).map(|t| (personal, t))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "call_account_tests.rs"]
mod tests;
