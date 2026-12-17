---
id: substrate-egress-applies-credential-header-by-request-path-prefix
fork: agentgateway
theme: credential-injection
category: feature
status: carried
commits:
  - 'fix(substrate): apply a credential header by its request path prefix'
  - 'feat(substrate): read path-scoped header effects'
  - 'refactor(substrate): name path-scoped header replacements'
  - 'fix(substrate): match path-scoped credentials after one decode'
upstream:
  outcome: to-file
  refs: [agent-substrate/substrate#4493, agent-substrate/substrate#2541, agent-substrate/substrate#2515, agentgateway/agentgateway#3985, agentgateway/agentgateway#4505, agentgateway/agentgateway#4669]
  exit: "once agent-substrate/substrate#4493 settles the `path_header_replacements` wire shape, the current list reader and its matcher go to agentgateway as one pull request; drops at the re-pin onto an upstream release whose reader takes the list, once the Substrate line's writers no longer send the legacy `CredentialHeader.path_prefix` field 5"
depends_on: [agent-substrate/substrate#4493]
verified: 2026-12-17
---
# The Substrate egress applies a credential header by its request path prefix

## Change

The gateway also reads the separate `HttpRuleEffects.path_header_replacements` list. The longest matching prefix wins for each placeholder header across both formats. A scoped credential in the new list is invisible to readers that only understand host-wide replacements. [Upstream proposal](https://github.com/agent-substrate/substrate/pull/4493)

The gateway also reads the fork's older `CredentialHeader.path_prefix` field 5. Both formats use the same matcher. For GitLab project, file, branch, and tag paths, it matches an encoded slash (`%2F`) as written and validates segments after one decode. A path containing `%252F` gets only the rule-wide replacement, when configured. Otherwise the placeholder stays unchanged.

## Reason

The Substrate line carries `path_prefix` (giantswarm/substrate#349, for giantswarm/substrate#344): one host takes `Basic` for Git over HTTPS and `Bearer` for its REST API under `/api/`. Without this change the egress applied every entry for a header, the last one winning on every path, so a path-scoped credential reached every path of the host and the Substrate line's agentgateway e2e failed `TestActorEgressCredentialInjection`.

Drops at the re-pin onto an upstream commit that contains the upstream change.

## History

to file — prepared in the fork: branch [`upstream/substrate-egress-path-prefix`](https://github.com/giantswarm/agentgateway-upstream/tree/upstream/substrate-egress-path-prefix) on upstream `main` @ `50067185`. It follows [agent-substrate/substrate#2515](https://github.com/agent-substrate/substrate/pull/2515) (open), which adds the field to Substrate's API.

the `fix(substrate): apply a credential header by its request path prefix` commit on `giantswarm`, a `cherry-pick -x` of the upstream branch's commit (`substrate: …` upstream), from [#65](https://github.com/giantswarm/agentgateway-upstream/pull/65) ([#62](https://github.com/giantswarm/agentgateway-upstream/issues/62))

[agentgateway#3985](https://github.com/agentgateway/agentgateway/pull/3985) (merged 2026-10-15 as `38a50f69`) adds `CredentialHeader` field 4 (`actor_jwt`) but no `path_prefix`, so it is the base this change rebases on, not its exit, and the outcome stays to-file (checked 2026-10-20).

2026-10-20, decided on internal issue 38652, comment 6301541135: class 6 fork-only, follower of the Substrate path_prefix row; destination agentgateway/agentgateway, the dataplane half of whichever shape Substrate takes (a prefix comparison in apply_effects under the scheme-keyed entry); first step after Substrate answers; branch `upstream/substrate-egress-path-prefix` @ `efb30d4f`; test `substrate_egress_replaces_only_requested_credentials`; depends on no theme; re-check 2026-11-17; owner unassigned; draft: internal issue 38652, comment 6301547887.

2026-11-26, re-pin onto upstream v1.7.0: carried, the field kept at `CredentialHeader.path_prefix = 5` beside v1.7.0's `actor_jwt = 4` (field 5 is free in kagent-dev/substrate v1.0.1's `substrate.ateapi.v1` too, so the Substrate line sends it at the same number). The 2026-11-17 exit lapsed with agent-substrate/substrate#2515 closed unmerged for inactivity (2026-11-20); the issue agent-substrate/substrate#2541 stays open with a second use case (one path of a host taking another token), and the carry stays in upstreamable shape until it is answered.

2026-12-17: the exit follows the open draft [agent-substrate/substrate#4493](https://github.com/agent-substrate/substrate/pull/4493), the separate `path_header_replacements` list; [agent-substrate/substrate#2541](https://github.com/agent-substrate/substrate/issues/2541) stays open as the use case and is history here. Upstream agentgateway merged a reader of the old field in [agentgateway#4505](https://github.com/agentgateway/agentgateway/pull/4505) and removed it in [agentgateway#4669](https://github.com/agentgateway/agentgateway/pull/4669). The legacy reader branch `upstream/substrate-egress-path-prefix` is superseded and is not filed; the current list reader and matcher are queued for agentgateway once the wire shape settles, to be filed after GA. The gateway keeps reading both encodings (`crates/agentgateway/src/http/substrate/egress.rs`) until the writers stop sending field 5.
