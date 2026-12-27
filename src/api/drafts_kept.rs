// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Your drafts list (scheduled messages and roamed drafts), kept in this
//! run (TASK-0935, TASK-1099): Teams' store has it, kept up to date by its
//! pushes, so opening a chat reads none; OST read it on each open.
//!
//! Only a reader that says so ([`for_open`]) gets the kept list; whoever
//! checks a write of its own (`api::scheduled`) reads a new one. It is read
//! again once anything may have changed it: a write to a draft here or a
//! push naming `48:drafts` (both through [`missing::changed`]), pushes lost
//! ([`missing::forget_all`]), a scheduled message in it coming due, an hour
//! passing. It counts as read when it was read, not when it is taken again
//! ([`When`]): what is judged by a list "read after a cancel" isn't by one
//! from before it. It goes from memory with the sign-in
//! ([`forget_account`]).

use super::client::TeamsClient;
use super::missing::{self, What};
use anyhow::Result;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How long the list is kept at most.
pub const KEPT_FOR: Duration = Duration::from_secs(60 * 60);
/// How long after a write the service may still give the list from before
/// it: one read sooner is read once more after that.
pub const LAG: Duration = Duration::from_secs(60);

/// When a list was read: its reader's own mark (the order of reads and
/// cancels, `scheduled_cancels::tick`) and the time, both as it was asked
/// for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct When {
    pub mark: u64,
    pub ms: i64,
}

struct Kept {
    page: Arc<Value>,
    when: When,
    asked: missing::Asked,
    /// Asked for soon after a draft was written here ([`early`]).
    early: bool,
    /// How many reads for no open there had been ([`Account::elsewhere`]).
    elsewhere: u64,
    /// When its first scheduled message goes (epoch ms).
    due_ms: Option<i64>,
}

impl Kept {
    /// Whether it stands at `now_ms`, nothing having changed it.
    fn stands(&self, now_ms: i64) -> bool {
        let age = now_ms - self.when.ms;
        let most = if self.early { LAG } else { KEPT_FOR };
        (0..most.as_millis() as i64).contains(&age) && self.due_ms.is_none_or(|due| now_ms < due)
    }
}

/// An account's list.
#[derive(Default)]
struct Account {
    /// Its lock held while a read of it is on its way: a second open
    /// meanwhile takes that read's answer.
    kept: tokio::sync::Mutex<Option<Kept>>,
    /// How often it was read for something else than an open (an edit that
    /// checks its message first): what that found out, the kept list may
    /// not have, so it goes.
    elsewhere: AtomicU64,
}

type Slot = Arc<Account>;

static SLOTS: Mutex<Option<HashMap<String, Slot>>> = Mutex::new(None);

fn slot(client: &TeamsClient) -> Slot {
    SLOTS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Default::default)
        .entry(missing::account_key(client))
        .or_default()
        .clone()
}

/// When the first scheduled message in `page` goes.
fn first_due(page: &Value) -> Option<i64> {
    super::scheduled::scheduled_from(page, "", "")
        .iter()
        .map(|s| s.send_at_ms)
        .min()
}

/// Whether a list asked for at `asked_ms`, its request going at `now_ms`,
/// may be from before a draft written here, or be judged so: a cancelled
/// message still in it stays hidden when the list was asked for within
/// [`LAG`] of the cancel's answer, however long its request waited (a 429's
/// hold, a new token), and that answer may be told later than the write.
fn early(asked_ms: i64, now_ms: i64) -> bool {
    let waited = u64::try_from(now_ms - asked_ms).unwrap_or_default();
    missing::drafts_written_within(LAG * 2 + Duration::from_millis(waited))
}

tokio::task_local! {
    /// The open asking for the list, and when what it got was read.
    static OPEN: (When, Arc<Mutex<Option<When>>>);
}

/// Run `read` (what reads the list through `drafts::page`) for a chat's
/// open asked for at `asked`: the list may be the kept one. Its answer, and
/// when the list in it was read.
pub async fn for_open<T>(asked: When, read: impl Future<Output = T>) -> (T, When) {
    let got = Arc::new(Mutex::new(None));
    let answer = OPEN.scope((asked, got.clone()), read).await;
    let when = got.lock().unwrap_or_else(|e| e.into_inner()).take();
    (answer, when.unwrap_or(asked))
}

/// The list by `read`, a request; for an open, the kept one while it
/// stands, and `read`'s kept.
pub(super) async fn page<F>(client: &TeamsClient, read: impl FnOnce() -> F) -> Result<Value>
where
    F: Future<Output = Result<Value>>,
{
    let slot = slot(client);
    let Ok((asked, got)) = OPEN.try_with(Clone::clone) else {
        slot.elsewhere.fetch_add(1, Ordering::SeqCst);
        return read().await;
    };
    let mut kept = slot.kept.lock().await;
    if let Some(k) = kept.as_ref()
        && k.elsewhere == slot.elsewhere.load(Ordering::SeqCst)
        && k.asked == missing::asked(What::Drafts)
        && k.stands(crate::clock::now_ms())
    {
        tracing::debug!("drafts list as kept");
        *got.lock().unwrap_or_else(|e| e.into_inner()) = Some(k.when);
        return Ok((*k.page).clone());
    }
    *kept = None;
    let at = missing::asked(What::Drafts);
    let elsewhere = slot.elsewhere.load(Ordering::SeqCst);
    let early = early(asked.ms, crate::clock::now_ms());
    let page = read().await?;
    *kept = Some(Kept {
        due_ms: first_due(&page),
        page: Arc::new(page.clone()),
        when: asked,
        asked: at,
        early,
        elsewhere,
    });
    Ok(page)
}

/// The sign-in has ended, or another was stored: no list it kept stays in
/// memory, nor does one whose read is on its way. (In tests, this test's
/// server's alone.)
pub(crate) fn forget_account() {
    let Some(scope) = missing::ended_scope() else {
        return;
    };
    if let Some(m) = SLOTS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        m.retain(|account, _| !account.ends_with(&scope));
    }
}

/// A new start, for tests: `client`'s list isn't kept.
#[cfg(any(test, feature = "test-support"))]
#[cfg_attr(ost_coverage, coverage(off))]
pub fn forget_for_tests(client: &TeamsClient) {
    if let Some(m) = SLOTS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        m.remove(&missing::account_key(client));
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use crate::test_support::MockServer;
    use serde_json::json;

    const DRAFTS: &str = "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/drafts";
    const CHAT: &str = "19:drafts-kept-unit0935@thread.v2";

    fn scheduled(id: &str, send_at_ms: i64) -> Value {
        json!({ "id": id, "messagetype": "RichText/Html", "content": "<p>later</p>",
                "from": "https://x/v1/users/ME/contacts/8:orgid:aaaa",
                "draftType": "ScheduledDraft", "innerThreadId": CHAT,
                "draftDetails": { "sendAt": send_at_ms.to_string() }, "version": id })
    }

    fn when(mark: u64) -> When {
        When {
            mark,
            ms: crate::clock::now_ms(),
        }
    }

    async fn open(client: &TeamsClient, asked: When) -> (Value, When) {
        let (page, read) = for_open(asked, crate::api::drafts::page(client)).await;
        (page.unwrap(), read)
    }

    /// An open's list is read once, then kept, and says when it was read; a
    /// draft written here, a push naming the drafts and pushes lost have it
    /// read again.
    #[tokio::test]
    async fn an_opens_list_is_read_again_only_when_it_may_have_changed() {
        let server = MockServer::start();
        let client = server.sign_in();
        let later = crate::clock::now_ms() + 3_600_000 * 24;
        server.json(
            "GET",
            DRAFTS,
            200,
            json!({ "drafts": [scheduled("1700000000001", later)] }),
        );
        server.json("DELETE", DRAFTS, 200, json!({}));
        let reads = || {
            server
                .requests()
                .iter()
                .filter(|r| r.method == "GET")
                .count()
        };
        let first = when(3);
        assert_eq!(open(&client, first).await.1, first);
        let (page, read) = open(&client, when(9)).await;
        assert_eq!(page["drafts"][0]["id"], "1700000000001");
        assert_eq!(read, first, "a kept list was read when it was read");
        assert_eq!(reads(), 1);
        crate::api::drafts::delete(&client, "1700000000002")
            .await
            .unwrap();
        assert_eq!(open(&client, when(10)).await.1.mark, 10);
        assert_eq!(reads(), 2, "a draft written here");
        missing::changed(What::Drafts);
        assert_eq!(open(&client, when(11)).await.1.mark, 11);
        assert_eq!(reads(), 3, "a push names 48:drafts");
        missing::forget_all();
        assert_eq!(open(&client, when(12)).await.1.mark, 12);
        assert_eq!(reads(), 4, "pushes were lost");
        assert_eq!(open(&client, when(13)).await.1.mark, 12);
        assert_eq!(reads(), 4);
    }

    /// Whoever checks its own write reads a new list, and what it saw the
    /// next open reads too.
    #[tokio::test]
    async fn a_read_for_something_else_is_a_new_one() {
        let server = MockServer::start();
        let client = server.sign_in();
        server.json("GET", DRAFTS, 200, json!({ "drafts": [] }));
        let reads = || server.requests_to(DRAFTS).len();
        open(&client, when(1)).await;
        crate::api::drafts::page(&client).await.unwrap();
        crate::api::drafts::page(&client).await.unwrap();
        assert_eq!(reads(), 3);
        assert_eq!(open(&client, when(2)).await.1.mark, 2);
        assert_eq!(reads(), 4);
        open(&client, when(3)).await;
        assert_eq!(reads(), 4);
    }

    /// A push that comes while the list it outdates is on its way: that
    /// answer isn't kept. Two opens at once share a read.
    #[tokio::test]
    async fn a_list_changed_while_it_was_read_isnt_kept() {
        let server = MockServer::start();
        let client = server.sign_in();
        server.on("GET", DRAFTS, |_| {
            std::thread::sleep(Duration::from_millis(200));
            crate::test_support::Reply::json(200, json!({ "drafts": [] }))
        });
        let push = async {
            while server.requests_to(DRAFTS).is_empty() {
                tokio::task::yield_now().await;
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            missing::changed(What::Drafts);
        };
        tokio::join!(open(&client, when(1)), push);
        let (a, b) = tokio::join!(open(&client, when(2)), open(&client, when(3)));
        assert_eq!((a.1.mark, b.1.mark), (2, 2));
        assert_eq!(server.requests_to(DRAFTS).len(), 2);
    }

    /// It stands an hour, a minute when read soon after a draft was written
    /// here (the service may still have given the one from before), and
    /// until its first scheduled message goes.
    #[test]
    fn it_stands_until_its_time() {
        let t = 1_797_000_000_000;
        let kept = |early: bool, due_ms: Option<i64>| Kept {
            page: Arc::new(json!({})),
            when: When { mark: 1, ms: t },
            asked: missing::asked(What::Drafts),
            early,
            elsewhere: 0,
            due_ms,
        };
        let (hour, minute) = (3_600_000, 60_000);
        assert!(kept(false, None).stands(t + hour - 1));
        assert!(!kept(false, None).stands(t + hour));
        assert!(kept(true, None).stands(t + minute - 1));
        assert!(!kept(true, None).stands(t + minute));
        assert!(kept(false, Some(t + 500)).stands(t + 499));
        assert!(!kept(false, Some(t + 500)).stands(t + 500));
        // (The clock set back: read again.)
        assert!(!kept(false, None).stands(t - 1));
        let page = json!({ "drafts": [scheduled("2", t + 9), scheduled("1", t + 7)] });
        assert_eq!(first_due(&page), Some(t + 7));
    }

    /// A list whose request waited (a 429's hold, a new token) is judged by
    /// when it was asked for: a cancelled message still in it, asked for
    /// within [`LAG`] of the cancel, stays hidden, so that list stands no
    /// longer than one read at once.
    #[tokio::test]
    async fn a_list_that_waited_is_from_when_it_was_asked_for() {
        let server = MockServer::start();
        let client = server.sign_in();
        server.json("GET", DRAFTS, 200, json!({ "drafts": [] }));
        let reads = || server.requests_to(DRAFTS).len();
        // Asked for 70 s after the draft was written (its cancel's answer
        // was told up to a minute after that), sent 61 s later.
        missing::drafts_written_for_tests(Duration::from_secs(131));
        let mut asked = when(1);
        asked.ms -= 61_000;
        open(&client, asked).await;
        open(&client, when(2)).await;
        assert_eq!(reads(), 2);
        // Written long before: kept, however long the request waited.
        missing::drafts_written_for_tests(LAG * 10);
        missing::changed(What::Drafts);
        let mut asked = when(3);
        asked.ms -= 61_000;
        open(&client, asked).await;
        assert_eq!(open(&client, when(4)).await.1.mark, 3);
        assert_eq!(reads(), 3);
    }

    /// A sign-in's end takes the list from memory, and one on its way isn't
    /// kept after it: the same account signing in again has heard of no
    /// change meanwhile.
    #[tokio::test]
    async fn a_list_doesnt_outlive_the_sign_in() {
        let server = MockServer::start();
        let client = server.sign_in();
        let reads = || server.requests_to(DRAFTS).len();
        let sign_out = crate::auth::oauth::forget_opened_chats;
        server.json("GET", DRAFTS, 200, json!({ "drafts": [] }));
        open(&client, when(1)).await;
        assert_eq!(open(&client, when(2)).await.1.mark, 1);
        sign_out();
        assert_eq!(open(&client, when(3)).await.1.mark, 3);
        sign_out();
        server.on("GET", DRAFTS, |_| {
            std::thread::sleep(Duration::from_millis(200));
            crate::test_support::Reply::json(200, json!({ "drafts": [] }))
        });
        let meanwhile = async {
            while reads() < 3 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            sign_out();
        };
        tokio::join!(open(&client, when(4)), meanwhile);
        assert_eq!(open(&client, when(5)).await.1.mark, 5);
        assert_eq!(reads(), 4);
    }

    /// Another account's opens never get this one's.
    #[tokio::test]
    async fn another_account_gets_its_own() {
        let server = MockServer::start();
        let client = server.sign_in();
        server.json("GET", DRAFTS, 200, json!({ "drafts": [] }));
        open(&client, when(1)).await;
        let mut other = crate::test_support::signed_in_config();
        other.set_identity(crate::identity::AccountIdentity::work(
            "22222222-3333-4444-5555-666666666666",
            Some(crate::test_support::TENANT.into()),
            None,
            None,
        ));
        let other = server.sign_in_with(other);
        assert_ne!(client.self_mri(), other.self_mri());
        assert_eq!(open(&other, when(2)).await.1.mark, 2);
        assert_eq!(server.requests_to(DRAFTS).len(), 2);
    }
}
