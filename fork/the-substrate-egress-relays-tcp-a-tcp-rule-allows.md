---
id: the-substrate-egress-relays-tcp-a-tcp-rule-allows
fork: agentgateway
theme: egress-policies
category: feature
status: carried
commits:
  - 'feat(substrate): relay TCP a tcp rule allows'
  - 'fix(substrate): tcp rules decide an actor stream that sends nothing'
  - 'fix(substrate): a tcp rule reaches metadata services and the gateway only by a narrow CIDR'
upstream:
  outcome: to-file
  refs: [agent-substrate/substrate#3243, agent-substrate/substrate#3873, giantswarm/substrate#164, agentgateway/agentgateway#4093]
  exit: "agent-substrate/substrate#3873 (which took over agent-substrate/substrate#3243) settles the explicit TCP rule in Substrate's egress API, then the relay, its handling of a stream that sends nothing and its local-address safeguard (the gateway, its node and the metadata services reached only through a narrow CIDR, `crates/agentgateway/src/http/substrate/egress.rs` and `crates/agentgateway/src/proxy/gateway.rs`) go to agentgateway together as one pull request; drops at the re-pin onto a release whose policy is equivalent on all three"
depends_on: [giantswarm/substrate#164]
verified: 2026-12-17
---
# The Substrate egress relays TCP a tcp rule allows

## Change

`EgressRule` in `crates/protos/proto/ateapi.proto` gains `tcp` (field 4, `TCPRule`: `hostnames`, `cidrs`, `ports`). An actor stream on the internal `AUTO` bind that is neither a TLS ClientHello nor an HTTP request, or that sends nothing before the protocol detection's timeout or closes first (a server-first protocol such as SSH, a connect-only probe), reaches `proxy_tcp` (`crates/agentgateway/src/proxy/gateway.rs`), which no longer closes it outright: `substrate::authorize_tcp` (`crates/agentgateway/src/http/substrate/egress.rs`) fetches the actor's policy and allows it when a `tcp` rule on the CONNECT's port names a CIDR containing the CONNECT's address, or a hostname the gateway's resolver (`Client::resolve_all`, every address of the cached answer) resolves to it. The backend is pinned to that address (`DynamicBackendOverride`), whatever the TCP route names. Only a CONNECT that named an IP literal carries the address (`EgressConnectAddress`); unspecified, multicast and broadcast addresses are refused, and the gateway's and its node's addresses (loopback, link-local with the metadata service at 169.254.169.254, AWS's IPv6 metadata service, Alibaba Cloud's metadata service, Azure's WireServer, every address of the gateway's network interfaces and the one the CONNECT arrived on, both families on a dual-stack pod, and their NAT64 forms) are reached only through a CIDR inside those ranges, never through a hostname or a wider CIDR. A refused stream is closed with no bytes, as before. A rule with more than one union member allows nothing, and the other members' matching skips a rule that sets `tcp`. Unit tests in `egress.rs` and `client/dns_tests.rs`; `substrate_egress_relays_raw_tcp_a_tcp_rule_allows` in `tests/tests/substrate.rs` relays a client-first and a server-first exchange on a listed port and closes an unlisted one without dialing, client-first, server-first or connect-only, each refusal counted.

## Reason

The Substrate line carries the `tcp` rule ([giantswarm/substrate#164](https://github.com/giantswarm/substrate/issues/164)): an agent uses git over SSH or a database whose protocol is not TLS only when its author declares the host and port. agentgateway is that line's egress dataplane, so the rule takes effect only with this change; without it every such stream is closed.

Drops at the re-pin onto an upstream commit that contains the upstream change.

## History

to file — prepared in the fork: branch `upstream/substrate-egress-tcp-rule-v3` (every address of the gateway local, both families). Branches `upstream/substrate-egress-tcp-rule` and `upstream/substrate-egress-tcp-rule-v2` are superseded by it and are not filed. It follows the Substrate API's `tcp` rule, prepared on the Substrate line's branch `upstream/egress-tcp-rule` ([giantswarm/substrate#164](https://github.com/giantswarm/substrate/issues/164)).

the `feat(substrate): relay TCP a tcp rule allows` commit on `giantswarm`

2026-11-26, re-pin onto upstream v1.7.0: carried, the rule kept at `EgressRule.tcp = 4` (`TCPRule`, free in v1.7.0 and in kagent-dev/substrate v1.0.1). Re-seated on agentgateway#4093 (`42c0902c`): a TLS destination no rule covers is refused at the ClientHello, so `EgressTlsMode` has no `InterceptDenied` and a stream reaches the tcp decision only when it carries no TLS mode. Without this carry a v1.7.0 egress skips a tcp-only rule as an invalid union and refuses the stream.

2026-12-14: agent-substrate/substrate#3243 is now tracked in agent-substrate/substrate#3873 (comment of 2026-11-23).

2026-12-17: names `fix(substrate): a tcp rule reaches metadata services and the gateway only by a narrow CIDR`, the narrow-CIDR guardrail, which the refusal counter's row named before. The prepared branch is now [`upstream/substrate-egress-tcp-rule-v4`](https://github.com/giantswarm/agentgateway-upstream/tree/upstream/substrate-egress-tcp-rule-v4) (`0ef9307c`), superseding `-v3`; the relay, the silent-stream handling and the local-address safeguards are queued together against the API shape agent-substrate/substrate#3873 tracks, to be filed after GA.
