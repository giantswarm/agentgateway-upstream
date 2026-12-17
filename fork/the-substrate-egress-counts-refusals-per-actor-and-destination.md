---
id: the-substrate-egress-counts-refusals-per-actor-and-destination
fork: agentgateway
theme: egress-policies
category: feature
status: carried
commits:
  - 'feat(substrate): the egress counts refusals per actor and destination'
  - 'fix(metrics): expose refusal counters through metric encoding'
upstream:
  outcome: to-file
  refs: []
  exit: 'the upstream pin exports the bounded per-actor, per-destination refusal counter; the prepared branch is filed with the exporter encoding and its tests'
depends_on: [a-policy-denial-names-the-destination-and-where-it-is-allowed]
verified: 2026-12-17
---
# The Substrate egress counts refusals per actor and destination

## Change

Every destination an actor's egress policy refuses is counted in `agentgateway_atenet_egress_refusals_total`, one
series per actor and destination: `ate_atespace`, `ate_actor_name`, `scheme` (`http`, `https` for a decrypted request
or a TLS connection refused by its SNI, `tcp`), `host` (the authority, the SNI or the tcp address, lowercased; a host that is neither a valid name nor an address reads `other`) and `port` (the
port the actor dialed). The three policy denials record it (`http/substrate/egress.rs` `record_refusal`: `apply` for a
request, `authorize_tls` for a ClientHello, `authorize_tcp` for a connection); a denial for another reason (no
identity, an upgrade, an unavailable control API) is not a refusal of a destination and is not counted. The actor names
the hosts, so the series are bounded (`telemetry/metrics.rs` `EgressRefusals`): an actor's destinations beyond 16 fold
into `host="other"` and `port="0"`, all series beyond 4096 into `ate_actor_name="other"`, and a series no refusal
touched for an hour is dropped from the exporter (the scraper keeps its samples).

## Reason

The gateway decides every refusal and logged none above debug, and its only metric was `requests_total` with status
`403`, which names no actor: the people who use and write an agent could not be shown which host their Session was
refused. The actor in the series is what lets a refusal be shown on the Session or run that met it.

## History

Upstream: to file — prepared in the fork: branch `upstream/egress-refusals-per-actor-v2`.

2026-11-26, re-pin onto upstream v1.7.0: replayed clean on the denial row. Still to file; the metric `agentgateway_atenet_egress_refusals_total` keeps its name and labels.

2026-12-17: the commit `fix(substrate): a tcp rule reaches metadata services and the gateway only by a narrow CIDR` is the TCP relay's guardrail and is named by [`the-substrate-egress-relays-tcp-a-tcp-rule-allows.md`](the-substrate-egress-relays-tcp-a-tcp-rule-allows.md). This row keeps the counter (`feat(substrate): the egress counts refusals per actor and destination`) and its exporter encoding (`fix(metrics): expose refusal counters through metric encoding`) in `crates/agentgateway/src/telemetry/metrics.rs` and the refusal call sites. Queued for agentgateway as the prepared branch [`upstream/egress-refusals-per-actor-v2`](https://github.com/giantswarm/agentgateway-upstream/tree/upstream/egress-refusals-per-actor-v2) (`154e3a7f`), to be filed after GA; it takes the exporter encoding and its tests before filing, which the branch does not carry yet.
