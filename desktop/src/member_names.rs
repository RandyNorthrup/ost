// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A list of a chat's members asks again for the names no lookup gave
//! (TASK-1350): someone whose name was missing stays "Unknown user" only
//! until a later look finds it, not for as long as the chat stays open.

use serde_json::Value;
use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// When a list with a name missing is read again: ever more rarely, then
/// not until it is opened again. (Teams asks for an unknown person at most
/// once an hour after two failures, and stops after five.)
const AGAIN: [Duration; 4] = [
    Duration::from_secs(60),
    Duration::from_secs(4 * 60),
    Duration::from_secs(16 * 60),
    Duration::from_secs(60 * 60),
];

/// The reads of one view's list: only the newest one goes on.
pub(super) struct Turns(AtomicU64);

/// The open chat's list.
pub(super) static CHAT: Turns = Turns::new();
/// The call's list.
pub(super) static CALL: Turns = Turns::new();

impl Turns {
    pub(super) const fn new() -> Self {
        Self(AtomicU64::new(0))
    }

    /// A new read's turn: the one before stops.
    pub(super) fn take(&self) -> u64 {
        self.0.fetch_add(1, Ordering::SeqCst) + 1
    }

    fn is(&self, turn: u64) -> bool {
        self.0.load(Ordering::SeqCst) == turn
    }
}

/// Whether member `m` (`chat_members`' JSON) is somebody else without a name.
fn nameless(m: &Value) -> bool {
    m["me"].as_bool() != Some(true) && m["name"].as_str().is_none_or(|n| n.trim().is_empty())
}

/// `name`, or what stands for it where people are listed and no lookup gave
/// it (Conversation.qml's memberTitle for the chat's own list).
pub(super) fn or_unknown(name: &str) -> String {
    if name.trim().is_empty() {
        teams_cli::i18n::tr_id("Unknown user", "messaging:kmddh5x4")
    } else {
        name.to_string()
    }
}

/// Whether member `m` is somebody else whose name no lookup gave. (A bot's is
/// never looked up.)
fn unnamed(m: &Value) -> bool {
    nameless(m) && !m["mri"].as_str().is_some_and(|m| m.starts_with("28:"))
}

/// `members` (a JSON array) without the people no lookup named: for a list
/// to pick from by name, such as the call's suggestions (Teams leaves them
/// out of those too).
pub(super) fn named_only(members: &str) -> String {
    let Ok(mut list) = serde_json::from_str::<Vec<Value>>(members) else {
        return members.to_string();
    };
    list.retain(|m| !nameless(m));
    serde_json::to_string(&list).unwrap_or_else(|_| members.to_string())
}

/// Read a member list and `show` it, then again after each of [`AGAIN`]
/// while it shows someone without a name and `turn` is still the newest. A
/// read that fails later leaves the shown list as it is.
pub(super) async fn read_until_named<R, Fut>(
    turns: &Turns,
    turn: u64,
    read: R,
    show: impl Fn(anyhow::Result<String>),
) where
    R: Fn() -> Fut,
    Fut: Future<Output = anyhow::Result<String>>,
{
    let mut missing = false;
    for wait in AGAIN.into_iter().map(Some).chain([None]) {
        let result = read().await;
        if !turns.is(turn) {
            return;
        }
        if let Ok(text) = &result {
            missing = serde_json::from_str::<Vec<Value>>(text).is_ok_and(|l| l.iter().any(unnamed));
        }
        show(result);
        let Some(wait) = wait.filter(|_| missing) else {
            return;
        };
        tokio::time::sleep(wait).await;
        if !turns.is(turn) {
            return;
        }
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use std::sync::Mutex;

    const NAMED: &str = r#"[{"mri":"8:me","name":"","me":true},{"mri":"8:a","name":"Ann"}]"#;
    const MISSING: &str = r#"[{"mri":"8:me","name":"","me":true},{"mri":"8:a","name":""}]"#;

    /// Read with `answers` in turn (the last one again and again; "" is a
    /// failed read): the minutes at which the list was read, and what was
    /// shown.
    async fn reads(answers: &[&str]) -> (Vec<u64>, Vec<Option<String>>) {
        let start = tokio::time::Instant::now();
        let (at, shown) = (Mutex::new(Vec::new()), Mutex::new(Vec::new()));
        let turns = Turns::new();
        let turn = turns.take();
        read_until_named(
            &turns,
            turn,
            || async {
                let n = {
                    let mut at = at.lock().unwrap();
                    at.push(start.elapsed().as_secs() / 60);
                    at.len() - 1
                };
                match answers[n.min(answers.len() - 1)] {
                    "" => Err(anyhow::anyhow!("offline")),
                    text => Ok(text.to_string()),
                }
            },
            |r| shown.lock().unwrap().push(r.ok()),
        )
        .await;
        (at.into_inner().unwrap(), shown.into_inner().unwrap())
    }

    #[tokio::test(start_paused = true)]
    async fn a_list_with_every_name_is_read_once() {
        let (at, shown) = reads(&[NAMED]).await;
        assert_eq!(at, [0]);
        assert_eq!(shown, [Some(NAMED.to_string())]);
        // (Nor is a chat with a bot, which has no name here.)
        let bot = r#"[{"mri":"8:me","name":"Me","me":true},{"mri":"28:b","name":""}]"#;
        assert_eq!(reads(&[bot]).await.0, [0]);
        assert_eq!(named_only(bot).matches("mri").count(), 1);
        // (One that couldn't be read at all isn't asked for again here.)
        assert_eq!(reads(&[""]).await.0, [0]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_missing_name_is_asked_for_again_until_it_is_there() {
        let (at, shown) = reads(&[MISSING, MISSING, NAMED]).await;
        assert_eq!(at, [0, 1, 5]);
        assert_eq!(shown.last().unwrap().as_deref(), Some(NAMED));
    }

    #[tokio::test(start_paused = true)]
    async fn a_name_nobody_knows_is_asked_for_ever_more_rarely_then_no_more() {
        assert_eq!(reads(&[MISSING]).await.0, [0, 1, 5, 21, 81]);
        // A later read that fails doesn't end it.
        assert_eq!(reads(&[MISSING, "", NAMED]).await.0, [0, 1, 5]);
    }

    #[tokio::test(start_paused = true)]
    async fn an_older_read_stops_when_the_list_is_read_anew() {
        let (turns, shown, asked) = (Turns::new(), Mutex::new(0), Mutex::new(0));
        let old = turns.take();
        let read = || async {
            *asked.lock().unwrap() += 1;
            Ok(MISSING.to_string())
        };
        let show = |_| *shown.lock().unwrap() += 1;
        // Another chat opens half a minute after this one's list showed.
        tokio::join!(read_until_named(&turns, old, read, show), async {
            tokio::time::sleep(Duration::from_secs(30)).await;
            turns.take();
        });
        assert_eq!(*shown.lock().unwrap(), 1);
        assert_eq!(*asked.lock().unwrap(), 1, "nothing is asked for it again");
        // And an answer that comes after that isn't shown.
        read_until_named(&turns, old, read, show).await;
        assert_eq!(*shown.lock().unwrap(), 1);
    }

    #[test]
    fn a_list_to_pick_from_by_name_leaves_the_nameless_out() {
        let names = |json: &str| -> Vec<String> {
            serde_json::from_str::<Vec<Value>>(&named_only(json))
                .unwrap()
                .iter()
                .map(|m| m["mri"].as_str().unwrap().to_string())
                .collect()
        };
        assert_eq!(names(MISSING), ["8:me"]);
        assert_eq!(names(NAMED), ["8:me", "8:a"]);
        assert_eq!(named_only("not json"), "not json");
        // (Where they are listed, they have something to be called by.)
        assert_eq!(
            [or_unknown("Ann"), or_unknown("")],
            ["Ann".to_string(), "Unknown user".to_string()]
        );
    }
}
