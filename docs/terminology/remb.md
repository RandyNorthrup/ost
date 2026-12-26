# REMB - Receiver Estimated Maximum Bitrate

RTCP feedback message communicating the receiver's bandwidth estimate to the sender.

## Format

```
RTCP PSFB (payload type 206), FMT 15, identifier "REMB"
Contains: bitrate (6-bit exponent, 18-bit mantissa), SSRC list
```

SDP: `a=rtcp-fb:* goog-remb`.

## Usage

Receiver calculates available bandwidth and tells sender the maximum bitrate it can handle.

In OST, 1:1 calls only: Teams desktop's offer carries `goog-remb` and abs-send-time instead of transport-wide feedback. OST estimates its downlink from the senders' abs-send-time stamps (`src/calling/recv_bwe.rs`) and sends it as REMB about once a second (at once on a large drop); Teams sizes the camera it sends by it. Teams' own REMB bounds OST's send-side estimate (`src/calling/send_bwe.rs`). Meetings use transport-wide feedback and none of this (`src/calling/remb.rs`).

## Related Terms

- [BWE](bwe.md)
- [RTCP](rtcp.md)
- [GCC](gcc.md)
