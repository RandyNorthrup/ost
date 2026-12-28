// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A message with files as it goes once its files are up (TASK-1030,
//! TASK-1075). One with a channel post's fields, other channels or a time
//! is an [`api::outbox::Outgoing`] with the files' records in it, posted,
//! cross-posted or scheduled by what does that for a message without files;
//! any other goes as it always has (`api::files`). Either way it never waits
//! in the outbox: one that can't go comes back to its box whole.

use serde_json::{Value, json};
use teams_cli::api::{self, client::TeamsClient};

use super::super::NextPost;
use super::*;

/// What the box set for a message with files, besides its text and quote:
/// taken at Send, carried through its pictures' and files' upload.
#[derive(Clone, Debug, Default)]
pub(in crate::backend) struct FilesWith {
    /// Its delivery option.
    pub(super) importance: String,
    /// A channel post's composer fields (a Threads channel's subject).
    pub(super) post: Option<NextPost>,
    /// Schedule message: when it goes (epoch ms).
    pub(super) schedule_ms: Option<i64>,
    /// Its pasted pictures' references and BlurHashes, once uploaded.
    pub(super) pictures: StagedRefs,
    /// Sent from the box of the chat's own window, which keeps a draft of
    /// its own: back there if it can't go (TASK-1112).
    pub(super) own_window: bool,
}

impl FilesWith {
    /// A delivery option and a time: all a chat's own window or a reply
    /// sets.
    pub(super) fn timed(importance: String, schedule_ms: Option<i64>) -> Self {
        Self {
            importance,
            schedule_ms,
            ..Self::default()
        }
    }

    /// Whether the composer holds any field the writer set.
    fn post_is_set(&self) -> bool {
        let fields = self.post.as_ref().and_then(NextPost::to_json);
        post_set(fields.as_ref())
    }

    /// Its time and post fields into `draft`, the message as it goes back
    /// to its box (files_back_draft).
    pub(super) fn onto(&self, draft: &mut Value) {
        if let Some(ms) = self.schedule_ms {
            draft["scheduleAt"] = json!(ms);
        }
        if let Some(fields) = self.post.as_ref().and_then(NextPost::to_json) {
            draft["post"] = fields;
        }
    }
}

impl ChatRust {
    /// What a chat's or channel's files message takes of what its box set:
    /// its quote, and [`FilesWith`]. (A post's untouched fields stay for a
    /// Loop component, which goes after the files on its own.)
    pub(super) fn take_files_with(&mut self) -> (Option<api::messages::Quote>, FilesWith) {
        let (quote, importance) = self.take_files_compose();
        let with = FilesWith {
            importance,
            post: self.next_post.clone(),
            schedule_ms: self.next_schedule_ms.take(),
            ..FilesWith::default()
        };
        if with.post_is_set() {
            self.next_post = None;
        }
        (quote, with)
    }

    /// The uploaded pictures' references and BlurHashes set for the
    /// message that goes now.
    pub(super) fn take_picture_refs(&mut self) -> StagedRefs {
        (
            std::mem::take(&mut self.next_ams_refs),
            std::mem::take(&mut self.next_blur_hash),
        )
    }
}

/// Whether a window lists `conversation`'s scheduled messages: a channel's
/// (`is_channel`: thread windows, channel pop-outs), and a chat's in its own
/// window (TASK-1075).
pub(super) fn window_lists(conversation: &str, is_channel: impl Fn(&str) -> bool) -> bool {
    is_channel(conversation) || is_chat_id(conversation)
}

/// The sign-in changed since a files message's Send: nothing of it goes
/// under the other account.
#[derive(Debug)]
struct OtherSignIn;
impl std::fmt::Display for OtherSignIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the sign-in changed")
    }
}
impl std::error::Error for OtherSignIn {}

/// A message with files, ready but for its files.
#[derive(Debug)]
pub(super) struct FilesMessage {
    conversation: String,
    /// Its plain text, or its Teams HTML and mentions.
    text: String,
    rich: Option<(String, String)>,
    importance: String,
    /// With a post's fields, other channels or a time: the message that
    /// carries them.
    carried: Option<Box<api::outbox::Outgoing>>,
    schedule_ms: Option<i64>,
    /// The sign-in it was sent under.
    session: u64,
    banner_failed: bool,
}

impl FilesMessage {
    /// The message to `conversation`: its plain `text`, or `rich` (its
    /// HTML, the `quote`'s card already before it, and mentions).
    pub(super) fn new(
        teams: &QString,
        conversation: &str,
        text: &str,
        rich: Option<(String, String)>,
        quote: Option<api::messages::Quote>,
        with: &FilesWith,
        session: u64,
    ) -> Self {
        let carried = (with.schedule_ms.is_some() || with.post_is_set()).then(|| {
            let (html, mentions) = rich
                .clone()
                .unwrap_or_else(|| (plain_files_html(text), String::new()));
            let mut o = new_outgoing(
                teams,
                conversation.split(';').next().unwrap_or_default(),
                conversation.to_string(),
                html,
                mentions,
                None,
                with.importance.clone(),
            );
            // (Its card is in the HTML already.)
            o.quote = quote;
            (o.ams_references, o.blur_hash) = with.pictures.clone();
            if let Some(p) = with.post.clone() {
                apply_post(&mut o, p, teams);
            }
            Box::new(o)
        });
        Self {
            conversation: conversation.to_string(),
            text: text.to_string(),
            rich,
            importance: with.importance.clone(),
            carried,
            schedule_ms: with.schedule_ms,
            session,
            banner_failed: false,
        }
    }

    pub(super) fn is_scheduled(&self) -> bool {
        self.schedule_ms.is_some()
    }

    /// An error once another sign-in is the one here.
    pub(super) fn still_ours(&self) -> anyhow::Result<()> {
        if self.session == teams_cli::auth::session() {
            return Ok(());
        }
        Err(OtherSignIn.into())
    }

    /// Send it with its `files` (their records, all up). `posted`: whether
    /// the message itself was asked for, its answer lost or not.
    pub(super) async fn send(
        &mut self,
        client: &TeamsClient,
        files: Vec<Value>,
        posted: &mut bool,
    ) -> anyhow::Result<()> {
        if self.carried.is_some() {
            return self.send_carried(client, files, posted).await;
        }
        self.still_ours()?;
        *posted = true;
        match &self.rich {
            Some((html, mentions)) => {
                api::files::send_html_with_files_as(
                    client,
                    &self.conversation,
                    html,
                    files,
                    &self.importance,
                    mentions,
                )
                .await
            }
            None if !self.importance.is_empty() => {
                api::files::send_with_files_marked(
                    client,
                    &self.conversation,
                    &self.text,
                    files,
                    &self.importance,
                )
                .await
            }
            None => {
                api::files::send_with_files(client, &self.conversation, &self.text, files).await
            }
        }
    }

    async fn send_carried(
        &mut self,
        client: &TeamsClient,
        files: Vec<Value>,
        posted: &mut bool,
    ) -> anyhow::Result<()> {
        // (Its time can pass while its files, or its banner, upload: then
        // it isn't sent at once, and says so.)
        self.may_go()?;
        let o = self.carried.as_mut().context("No message")?;
        o.files = files;
        if let Err(e) = upload_banner(client, o).await {
            self.banner_failed = true;
            return Err(e);
        }
        self.may_go()?;
        let o = self.carried.as_mut().context("No message")?;
        // (It was made at Send, before its files went up.)
        o.compose_time = teams_cli::clock::now_iso_ms();
        o.arrival_ms = o.arrival_ms.max(teams_cli::clock::now_ms());
        *posted = true;
        match self.schedule_ms {
            Some(ms) => {
                schedule_as(client, o, ms).await?;
            }
            None => api::outbox::post_once(client, o).await?,
        }
        // (Gone: its banner's file here is done with.)
        outbox().release_files_of(o);
        Ok(())
    }

    /// Whether it may go now: under its own sign-in, not too large, its
    /// time still ahead.
    fn may_go(&self) -> anyhow::Result<()> {
        self.still_ours()?;
        let len = self.carried.as_ref().map_or(0, |o| o.content.len());
        match refusal(len, self.schedule_ms, teams_cli::clock::now_ms()) {
            Some(why) => Err(anyhow::anyhow!(why)),
            None => Ok(()),
        }
    }

    /// The files' names as the status line may show them, for a message
    /// that went back `to`: none once another account is the one here.
    pub(super) fn names_to_say(&self, to: Returned, names: Vec<String>) -> Vec<String> {
        if to == Returned::Nowhere && self.still_ours().is_err() {
            return Vec::new();
        }
        names
    }

    /// What the status line says of it not going: `said`
    /// (files_not_sent_text), or that its banner's picture didn't upload,
    /// or that it may have been scheduled.
    pub(super) fn not_sent_words(&self, to: Returned, said: String) -> String {
        if self.banner_failed && to == Returned::Box {
            return tr("Couldn't upload the banner picture. The post is back in its box.");
        }
        if self.is_scheduled() {
            return said.replacen(
                &tr("Couldn't confirm that the message with files was sent."),
                &tr("Couldn't confirm that the message with files was scheduled."),
                1,
            );
        }
        said
    }

    /// `told` (not_sent_words) with the names of the message's files that
    /// are no longer on this device (their lines, `gone`), as far as they
    /// may be named (names_to_say).
    pub(super) fn with_gone_files(&self, to: Returned, told: String, gone: &[String]) -> String {
        let names = self.names_to_say(to, file_line_names(gone));
        if names.is_empty() {
            return told;
        }
        let gone = tr("No longer on this device: %1").replace("%1", &names.join(", "));
        format!("{told} {gone}")
    }
}

#[cfg(test)]
#[path = "backend_chat_files_post_tests.rs"]
mod tests;
