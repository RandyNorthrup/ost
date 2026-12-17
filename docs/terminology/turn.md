# TURN - Traversal Using Relays around NAT

Relay protocol (RFC 5766) for NAT traversal when direct peer-to-peer connection fails. Traffic is relayed through a TURN server.

## Teams TURN Service

Teams' media relays: `default.relay.teams.microsoft.com`, reached as Teams' iceServers name it (`turn:…:3478?transport=udp`, `turn:…:443?transport=tcp`, `turns:…:443`). Over UDP the default relay answers an Allocate with 300 Try Alternate and the relay to use. The realm is `rtcmedia`. OST: `src/calling/relays.rs` (configuration, credentials, gathering) and `src/calling/turn.rs` (the client).

The same relays answer STUN Binding requests: OST's server-reflexive candidates come from them, as Teams' do.

## Authentication

Long-term credentials from a TRAP token: `GET https://teams.microsoft.com/trap/tokens` with the calling token (`Authorization: Bearer` with the IC3 token, or `X-Skypetoken` for a personal account), answered with `{expires, tokens: [{realm, username, password}]}`.

## Related Terms

- [ICE](ice.md)
- [STUN](stun.md)
- [FlightProxy](flightproxy.md)
