// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! What this run knows of where you have read each chat to, so that opening
//! a chat with nothing new writes no read position (TASK-1402).
//!
//! Teams (26334, the shared worker's setConsumptionHorizon, read
//! 2026-12-28) leaves the write out when the chat's own horizon is known, is
//! at or past the newest message and isn't one whose write failed; chats and
//! meeting chats alike. OST does the same from the chat list's rows, its own
//! writes and the pushes that name a chat's properties. It clears a "Mark
//! as unread" by a horizon written after it, so with one standing it writes.
//! Anything it doesn't know for certain is written, as before: a write too
//! many costs a request, a missing one leaves a read chat unread on your
//! other devices.

use std::collections::HashMap;

/// What is known of one chat.
#[derive(Default)]
struct Mark {
    /// The change (of [`Marks::changes`]) that last left its state unknown.
    changed: u64,
    /// The furthest horizon seen of it: message id and client message id.
    furthest: Option<(u64, String)>,
    /// The horizon this run wrote last, whole: how its echo is told from
    /// another client's change.
    own: String,
    /// Its row says that you have read all of it, with no "Mark as unread"
    /// on it, and nothing has said otherwise since.
    read: bool,
}

impl Mark {
    fn seen(&mut self, id: u64, client_id: &str) {
        if self.furthest.as_ref().is_none_or(|(f, _)| *f < id) {
            self.furthest = Some((id, client_id.to_string()));
        }
    }
}

#[derive(Default)]
struct Marks {
    changes: u64,
    /// The change that began this sign-in: what was asked for before it is
    /// another account's.
    since: u64,
    chats: HashMap<String, Mark>,
}

impl Marks {
    /// `chat`'s state isn't known from here on ([`changed`]).
    fn unknown(&mut self, chat: &str) -> &mut Mark {
        self.changes += 1;
        let mark = self.chats.entry(chat.to_string()).or_default();
        mark.changed = self.changes;
        mark.read = false;
        mark
    }

    fn row(&mut self, chat: &str, row: &Row, asked: u64) {
        if asked < self.since {
            return;
        }
        let mark = self.chats.entry(chat.to_string()).or_default();
        let known = row.horizon.and_then(parts);
        if let Some((id, _, client_id)) = known {
            mark.seen(id, client_id);
        }
        if mark.changed <= asked {
            mark.read =
                known.is_some_and(|(_, at, _)| !row.unread && !marked_unread(row.bookmark, at));
        }
    }

    fn writing(&mut self, chat: &str, horizon: &str) -> u64 {
        let mark = self.unknown(chat);
        mark.own = horizon.to_string();
        mark.changed
    }

    fn wrote(&mut self, chat: &str, number: u64) {
        let Some(mark) = self.chats.get_mut(chat).filter(|m| m.changed == number) else {
            return;
        };
        let own = mark.own.clone();
        if let Some((id, _, client_id)) = parts(&own) {
            mark.seen(id, client_id);
            mark.read = true;
        }
    }

    fn pushed(&mut self, chat: &str, horizon: Option<&str>, bookmark: Option<&str>) {
        let known = horizon.and_then(parts);
        let echo = self.chats.get(chat).is_some_and(|mark| {
            horizon == Some(mark.own.as_str())
                && known.is_some_and(|(_, at, _)| !marked_unread(bookmark, at))
        });
        if echo {
            return;
        }
        let mark = self.unknown(chat);
        if let Some((id, _, client_id)) = known {
            mark.seen(id, client_id);
        }
    }

    fn to_write(
        &self,
        chat: &str,
        newest: &(String, String),
        current: bool,
    ) -> Option<(String, String)> {
        let id = newest.0.parse::<u64>().ok();
        let mark = self.chats.get(chat);
        match (id, mark.and_then(|m| m.furthest.as_ref())) {
            (Some(id), Some((far, _))) if *far >= id && current && mark.is_some_and(|m| m.read) => {
                None
            }
            (Some(id), Some((far, client_id))) if *far > id => {
                Some((far.to_string(), client_id.clone()))
            }
            _ => Some(newest.clone()),
        }
    }

    fn forget(&mut self) {
        self.changes += 1;
        self.since = self.changes;
        self.chats.clear();
    }
}

#[cfg(not(test))]
static MARKS: std::sync::Mutex<Option<Marks>> = std::sync::Mutex::new(None);

#[cfg(not(test))]
fn with<T>(f: impl FnOnce(&mut Marks) -> T) -> T {
    f(MARKS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(Default::default))
}

// (Each test thread keeps its own: tests sign out on many threads at once.)
#[cfg(test)]
thread_local! {
    static MARKS: std::cell::RefCell<Marks> = std::cell::RefCell::default();
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
fn with<T>(f: impl FnOnce(&mut Marks) -> T) -> T {
    MARKS.with(|m| f(&mut m.borrow_mut()))
}

/// A horizon's parts, "{id};{time};{client message id}"; None when it has
/// no message.
fn parts(horizon: &str) -> Option<(u64, u64, &str)> {
    let mut parts = horizon.split(';');
    let id = parts.next()?.parse().ok().filter(|id| *id > 0)?;
    let time = parts.next().and_then(|t| t.parse().ok()).unwrap_or(0);
    Some((id, time, parts.next().unwrap_or("0")))
}

/// Whether a "Mark as unread" stands on a chat read at `read_at`: its
/// bookmark isn't from before that.
fn marked_unread(bookmark: Option<&str>, read_at: u64) -> bool {
    bookmark
        .and_then(parts)
        .is_some_and(|(_, at, _)| at >= read_at)
}

/// What a row of the chat list says of its chat's read state.
pub(crate) struct Row<'a> {
    /// `properties.consumptionhorizon`.
    pub(crate) horizon: Option<&'a str>,
    /// `properties.consumptionHorizonBookmark`.
    pub(crate) bookmark: Option<&'a str>,
    /// Unread by Teams' rule (`messages::is_unread`).
    pub(crate) unread: bool,
}

/// How many changes there have been: said before the chat list is asked
/// for, given with its rows ([`row`]).
pub(crate) fn changes() -> u64 {
    with(|m| m.changes)
}

/// `chat`'s `row` in a chat list asked for at `asked` ([`changes`]). One
/// from before the chat's last change says nothing of it now.
pub(crate) fn row(chat: &str, row: &Row, asked: u64) {
    with(|m| m.row(chat, row, asked));
}

/// `horizon` is being written to `chat`. Its state isn't known until
/// [`wrote`]: a write that fails leaves it so, and the next open writes
/// again.
pub(crate) fn writing(chat: &str, horizon: &str) -> u64 {
    with(|m| m.writing(chat, horizon))
}

/// The write [`writing`] numbered `number` was taken.
pub(crate) fn wrote(chat: &str, number: u64) {
    with(|m| m.wrote(chat, number));
}

/// `chat` is marked as unread here: not known until its row is read again.
pub(crate) fn changed(chat: &str) {
    with(|m| {
        m.unknown(chat);
    });
}

/// A push named `chat`'s properties (a read, "Mark as unread", a hide or a
/// mute on any of your devices), with the horizon and the bookmark it
/// carries. The echo of this run's own write tells nothing new.
pub fn pushed(chat: &str, horizon: Option<&str>, bookmark: Option<&str>) {
    with(|m| m.pushed(chat, horizon, bookmark));
}

/// The read position (message id, client message id) an open of `chat`
/// writes when its newest message is `newest`; None: you have read it all
/// already and the service has it so. `current`: no push was lost since the
/// chat list was read. A chat that was read further on another device isn't
/// set back: it is written as far as it was read.
pub fn to_write(chat: &str, newest: &(String, String), current: bool) -> Option<(String, String)> {
    with(|m| m.to_write(chat, newest, current))
}

/// The account signed out or another one signed in.
pub(crate) fn forget() {
    with(Marks::forget);
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn newest(id: u64) -> (String, String) {
        (id.to_string(), format!("c{id}"))
    }

    const CHAT: &str = "19:marks@thread.v2";

    impl Marks {
        fn written(&self, id: u64) -> Option<(String, String)> {
            self.to_write(CHAT, &newest(id), true)
        }

        /// The chat's row, asked for now.
        fn listed(&mut self, horizon: Option<&str>, bookmark: Option<&str>, unread: bool) {
            let row = Row {
                horizon,
                bookmark,
                unread,
            };
            self.row(CHAT, &row, self.changes);
        }
    }

    /// Read up to the newest message, by the row or by this run's write:
    /// nothing to write. Not known, or pushes lost since: written.
    #[test]
    fn a_chat_read_to_its_newest_message_is_not_written_again() {
        let mut m = Marks::default();
        assert_eq!(m.written(100), Some(newest(100)), "nothing known");
        m.listed(Some("100;5000;c100"), None, false);
        assert_eq!(m.written(100), None);
        assert_eq!(m.to_write(CHAT, &newest(100), false), Some(newest(100)));
        assert_eq!(m.written(101), Some(newest(101)), "arrived meanwhile");
        let number = m.writing(CHAT, "101;6000;c101");
        m.wrote(CHAT, number);
        assert_eq!(m.written(101), None);
        // A message id that is no number; a row without a horizon.
        let odd = ("x1".to_string(), "c".to_string());
        assert_eq!(m.to_write(CHAT, &odd, true), Some(odd));
        for none in [None, Some(""), Some("0;0;0")] {
            m = Marks::default();
            m.listed(none, None, false);
            assert_eq!(m.written(100), Some(newest(100)), "{none:?}");
        }
    }

    /// "Mark as unread" in OST (nothing known until the row is read again),
    /// in Teams (a push that carries it or not, or the row's bookmark), and
    /// a row that is unread by Teams' rule.
    #[test]
    fn a_chat_marked_as_unread_is_written() {
        let mut m = Marks::default();
        let read = "100;5000;c100";
        m.listed(Some(read), None, false);
        assert_eq!(m.written(100), None);
        let asked = m.changes;
        m.unknown(CHAT);
        assert_eq!(m.written(100), Some(newest(100)));
        // A list asked for before the mark doesn't take it away.
        let row = Row {
            horizon: Some(read),
            bookmark: None,
            unread: false,
        };
        m.row(CHAT, &row, asked);
        assert_eq!(m.written(100), Some(newest(100)));
        for (horizon, bookmark) in [
            (None, None),
            (None, Some("99;6000;c100")),
            (Some(read), Some("99;6000;c100")),
        ] {
            m.listed(Some(read), None, false);
            assert_eq!(m.written(100), None);
            m.pushed(CHAT, horizon, bookmark);
            assert_eq!(
                m.written(100),
                Some(newest(100)),
                "{horizon:?} {bookmark:?}"
            );
        }
        m.listed(Some(read), Some("99;6000;c100"), false);
        assert_eq!(m.written(100), Some(newest(100)));
        m.listed(Some(read), Some("99;4000;c100"), false);
        assert_eq!(m.written(100), None, "read since that mark");
        m.listed(Some(read), None, true);
        assert_eq!(m.written(100), Some(newest(100)));
    }

    /// A write that failed, or that another change overtook, leaves the
    /// chat to be written at the next open; the echo of one that went
    /// through changes nothing, unless it carries a later mark.
    #[test]
    fn a_failed_write_goes_out_at_the_next_open() {
        let mut m = Marks::default();
        m.listed(Some("100;5000;c100"), None, false);
        m.writing(CHAT, "101;6000;c101");
        assert_eq!(m.written(101), Some(newest(101)));
        let own = "101;7000;c101";
        let number = m.writing(CHAT, own);
        m.pushed(CHAT, Some(own), None);
        m.wrote(CHAT, number);
        assert_eq!(m.written(101), None);
        m.pushed(CHAT, Some(own), Some("99;6500;c100"));
        assert_eq!(m.written(101), None, "its echo");
        m.pushed(CHAT, Some(own), Some("100;8000;c101"));
        assert_eq!(m.written(101), Some(newest(101)), "marked elsewhere");
        let number = m.writing(CHAT, "101;9000;c101");
        m.unknown(CHAT);
        m.wrote(CHAT, number);
        assert_eq!(m.written(101), Some(newest(101)), "marked meanwhile");
    }

    /// Read further on another device: not set back, whether its row has
    /// been read again since or not.
    #[test]
    fn a_chat_read_further_elsewhere_is_not_set_back() {
        let mut m = Marks::default();
        m.listed(Some("100;5000;c100"), None, false);
        m.pushed(CHAT, Some("105;6000;c105"), None);
        assert_eq!(m.written(100), Some(newest(105)));
        assert_eq!(m.written(106), Some(newest(106)));
        m.listed(Some("105;6000;c105"), None, false);
        assert_eq!(m.written(100), None);
        assert_eq!(m.written(105), None);
        assert_eq!(m.to_write(CHAT, &newest(100), false), Some(newest(105)));
    }

    /// Nothing of one account's chats is taken for another's: not what was
    /// known, nor what was on its way.
    #[test]
    fn nothing_known_outlives_the_sign_in() {
        let mut m = Marks::default();
        m.listed(Some("100;5000;c100"), None, false);
        let asked = m.changes;
        let number = m.writing(CHAT, "100;6000;c100");
        m.forget();
        assert_eq!(m.written(90), Some(newest(90)));
        let row = Row {
            horizon: Some("100;5000;c100"),
            bookmark: None,
            unread: false,
        };
        m.row(CHAT, &row, asked);
        m.wrote(CHAT, number);
        assert_eq!(m.written(100), Some(newest(100)));
        assert_eq!(m.written(90), Some(newest(90)));
    }
}
