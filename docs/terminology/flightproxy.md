# FlightProxy

Microsoft's front door for Teams calling services: the conversation service (`epconv`) and its call-leg callbacks are reached through it.

## Endpoint

```
api.flightproxy.teams.microsoft.com
```

It is not a TURN relay: Teams' media relays are `default.relay.teams.microsoft.com` and the relays it redirects to (see [TURN](turn.md)).

## Related Terms

- [TURN](turn.md)
- [ICE](ice.md)
