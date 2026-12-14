---
id: a-request-the-upstream-refused-unprocessed-is-retried
fork: agentgateway
theme: session-lifecycle
category: bugfix
status: carried
commits:
  - 'fix(proxy): retry a request the upstream refused before processing it'
upstream:
  outcome: open
  refs: [agentgateway/agentgateway#4908, agentgateway/agentgateway#4909]
  exit: 'agentgateway/agentgateway#4909 merged and in the pin'
depends_on: []
verified: 2026-12-14
---
# A request the upstream refused unprocessed is retried on a fresh connection

## Change

A request whose HTTP/2 stream the upstream reset with `REFUSED_STREAM`, or which sat above the last stream id of the upstream's `GOAWAY`, is retried once on a fresh connection when no retry policy applies, whatever its method; a retry policy counts it as a retryable upstream failure as before. The pool retires the connection that refused the stream, so the retry opens a new one; the streams already on it run to completion (`agent_pool::Error::is_unprocessed`, `H2CapacityGuard::retire` in `crates/pool`, the attempt loop in `proxy/httpproxy.rs`)

## Reason

Substrate's egress gateway answered `503` to an actor's `POST .../git-upload-pack` to github.com when a pooled HTTP/2 connection the upstream was closing refused the new stream, and the actor's skill fetch failed ([giantswarm/substrate#401](https://github.com/giantswarm/substrate/issues/401)). A refused stream was never processed by the server, so RFC 9113, section 8.7, makes it safe to retry

## History

to file — prepared in the fork: branch `upstream/retry-unprocessed-h2-stream` (`d1ca056a6`, on the mirror `main` @ `f112c57e`); upstream `main` has no retry of a refused HTTP/2 stream (searched 2026-10-14: "refused", "goaway", "unprocessed"). Drops at the re-pin onto a commit containing it

the `fix(proxy): retry a request the upstream refused before processing it` commit

2026-11-26, re-pin onto upstream v1.7.0: re-seated on v1.7.0's retry loop, which counts retries (`max_retries`) instead of attempts: without a route retry policy one retry is kept for an unprocessed request. Still to file.

2026-12-14: filed upstream as agentgateway/agentgateway#4908 (issue) and agentgateway/agentgateway#4909 (pull request, branch `upstream/retry-unprocessed-h2-stream` @ `bb745d67`, the line's commit rebased onto upstream `main` @ `4689b2f9`). The rebase follows upstream's reworked `H2Pool::reserve`, which pops a connection before checking it, and `H2Load`'s `peer_max_streams`. Upstream `main` still retries a refused stream only under a route retry policy; its Substrate default retry covers a stale actor assignment only.
