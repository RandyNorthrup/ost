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

/// The subscriptions a peer has sent: only a newer one counts.
#[derive(Debug, Default)]
pub struct Subscriptions {
    last: Option<u64>,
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
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
#[path = "p2p_video_sub_tests.rs"]
mod tests;
