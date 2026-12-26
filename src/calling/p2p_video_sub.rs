// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams' P2P video subscription (TASK-0949): how a 1:1 peer asks for the
//! size its video tile shows. Teams 26334's web calling (calling-pluginless)
//! runs it on the 1:1 data channel, data id 32, as JSON: each side sends
//! `{"type":"p2p-capability","supportedProtocols":["video-subscription-v1"]}`
//! when the channel connects and answers the other's with
//! `p2p-capability-ack`; the receiver then sends
//! `{"type":"p2p-video-sub","sequenceNumber":n,"fmtParams":{"max-fs",
//! "max-mbps","max-fps"}}` for its tile (again on every change), and the
//! sender holds its camera to it. Without an answer within 5 s Teams falls
//! back to an SDP re-offer carrying the same fmtParams.
//!
//! Everything here comes from the peer: a message is read only when it's
//! short, a number only when it's in range, and a subscription only when
//! it's newer than the last.

use serde_json::{Value, json};

/// The data id Teams keeps for the subscription (reserved for its own use).
pub const DATA_ID: u8 = 32;
/// The protocol both sides name.
pub const PROTOCOL: &str = "video-subscription-v1";
/// The longest message read (Teams' are under 200 bytes).
pub const MAX_LEN: usize = 1024;
/// The largest frame size a subscription may name: level 5.2's 36864
/// macroblocks (4096x2304); more is no tile.
const MAX_FS: u64 = 36_864;
/// The most macroblocks a second (level 5.2's 2073600).
const MAX_MBPS: u64 = 2_073_600;
/// max-fps is in hundredths (3000: 30 fps): from 1 to 60 fps.
const MAX_FPS_RANGE: std::ops::RangeInclusive<u64> = 100..=6000;

/// What a peer's tile takes of our camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Request {
    /// Macroblocks a frame.
    pub max_fs: u32,
    /// Frames a second: its max-fps, and what its max-mbps leaves at
    /// `max_fs`; 30 where it names neither.
    pub max_fps: u32,
}

/// A message of the protocol, as read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// The peer speaks it (or not: another version only).
    Capability { supported: bool },
    /// The peer's answer to ours.
    CapabilityAck { supported: bool },
    /// A subscription: its sequence number and what it asks for.
    Subscription { seq: u64, request: Request },
}

/// A message from `payload` (the data channel message's body), or None:
/// too long, not JSON, an unknown type, or a subscription with a missing,
/// zero or out-of-range value.
pub fn parse(payload: &[u8]) -> Option<Message> {
    if payload.len() > MAX_LEN {
        return None;
    }
    let v: Value = serde_json::from_slice(payload).ok()?;
    let supported = || {
        v.get("supportedProtocols")
            .and_then(Value::as_array)
            .is_some_and(|l| l.iter().any(|p| p.as_str() == Some(PROTOCOL)))
    };
    match v.get("type")?.as_str()? {
        "p2p-capability" => Some(Message::Capability {
            supported: supported(),
        }),
        "p2p-capability-ack" => Some(Message::CapabilityAck {
            supported: supported(),
        }),
        "p2p-video-sub" => {
            let seq = v.get("sequenceNumber")?.as_u64()?;
            let fmtp = v.get("fmtParams")?.as_object()?;
            // A number in range, or none at all when it may be missing.
            let num = |k: &str, range: std::ops::RangeInclusive<u64>| -> Option<Option<u64>> {
                match fmtp.get(k) {
                    None => Some(None),
                    Some(x) => x.as_u64().filter(|n| range.contains(n)).map(Some),
                }
            };
            let fs = num("max-fs", 1..=MAX_FS)??;
            let mbps = num("max-mbps", 1..=MAX_MBPS)?;
            let fps = num("max-fps", MAX_FPS_RANGE)?;
            let by_fps = fps.map_or(30, |f| f / 100);
            let by_mbps = mbps.map_or(u64::MAX, |m| m / fs);
            Some(Message::Subscription {
                seq,
                request: Request {
                    max_fs: fs as u32,
                    max_fps: by_fps.min(by_mbps).clamp(1, 30) as u32,
                },
            })
        }
        _ => None,
    }
}

/// Our side's capability message.
pub fn capability() -> Vec<u8> {
    json!({"type": "p2p-capability", "supportedProtocols": [PROTOCOL]})
        .to_string()
        .into_bytes()
}

/// Our answer to the peer's capability message.
pub fn capability_ack() -> Vec<u8> {
    json!({"type": "p2p-capability-ack", "supportedProtocols": [PROTOCOL]})
        .to_string()
        .into_bytes()
}

/// How often a peer's subscription may change our camera: each change of
/// size is a new encoder and a keyframe, so a peer resizing its window (or
/// one sending on purpose) moves it at most four times a second.
pub const APPLY_EVERY: std::time::Duration = std::time::Duration::from_millis(250);
/// A taken subscription is logged at info at most once a second; the rest
/// at debug.
pub const LOG_EVERY: std::time::Duration = std::time::Duration::from_secs(1);

/// The subscriptions a peer has sent on one channel: only a newer one
/// counts, and what it asks for goes to our camera paced
/// ([`APPLY_EVERY`]), the last one always (a dragged window's final size
/// is the one that counts).
#[derive(Debug, Default)]
pub struct Subscriptions {
    last: Option<u64>,
    /// In force, and since when.
    applied: Option<(Request, std::time::Instant)>,
    /// Newer than what's in force, waiting for its turn.
    pending: Option<Request>,
    /// When a taken one was last logged at info.
    logged: Option<std::time::Instant>,
    /// Whether the peer's capability and its ack have been logged at info.
    capability_seen: bool,
    ack_seen: bool,
}

impl Subscriptions {
    /// Subscription `seq`: whether it's newer than any before (a repeated
    /// or older one, sent again or out of order, is ignored).
    pub fn accept(&mut self, seq: u64) -> bool {
        if self.last.is_some_and(|l| seq <= l) {
            return false;
        }
        self.last = Some(seq);
        true
    }

    /// A newer subscription's request at `now`: what goes to the camera now
    /// (None: nothing yet; it waits for [`Self::due`], or it is what's in
    /// force already).
    pub fn offer(&mut self, r: Request, now: std::time::Instant) -> Option<Request> {
        match self.applied {
            Some((a, _)) if a == r => {
                self.pending = None;
                None
            }
            Some((_, at)) if now.saturating_duration_since(at) < APPLY_EVERY => {
                self.pending = Some(r);
                None
            }
            _ => {
                self.pending = None;
                self.applied = Some((r, now));
                Some(r)
            }
        }
    }

    /// When the waiting request may go, if one waits.
    pub fn due(&self) -> Option<std::time::Instant> {
        self.pending?;
        self.applied.map(|(_, at)| at + APPLY_EVERY)
    }

    /// The waiting request, once it's due at `now`.
    pub fn take_due(&mut self, now: std::time::Instant) -> Option<Request> {
        if self.due().is_none_or(|d| now < d) {
            return None;
        }
        let r = self.pending.take()?;
        self.applied = Some((r, now));
        Some(r)
    }

    /// Whether a request just taken is logged at info at `now`: at most
    /// once a [`LOG_EVERY`].
    pub fn log_taken(&mut self, now: std::time::Instant) -> bool {
        if self
            .logged
            .is_some_and(|l| now.saturating_duration_since(l) < LOG_EVERY)
        {
            return false;
        }
        self.logged = Some(now);
        true
    }

    /// Whether the peer's capability message is logged at info: the first.
    pub fn log_capability(&mut self) -> bool {
        !std::mem::replace(&mut self.capability_seen, true)
    }

    /// Whether the peer's ack is logged at info: the first.
    pub fn log_ack(&mut self) -> bool {
        !std::mem::replace(&mut self.ack_seen, true)
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "p2p_video_sub_tests.rs"]
mod tests;
