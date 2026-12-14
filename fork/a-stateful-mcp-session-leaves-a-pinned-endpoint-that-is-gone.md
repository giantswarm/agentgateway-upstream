---
id: a-stateful-mcp-session-leaves-a-pinned-endpoint-that-is-gone
fork: agentgateway
theme: mcp-forwarder
category: bugfix
status: carried
commits:
  - 'fix(mcp): drop a stateful session''s pin when its endpoint is gone'
  - 'test(mcp): exercise session replacement over Streamable HTTP'
upstream:
  outcome: merged
  refs: [agentgateway/agentgateway#4132, agentgateway/agentgateway#4710]
  exit: 'drops at the re-pin onto an upstream release containing agentgateway/agentgateway#4710 (`c1178ce1`); v1.8.1 does not'
depends_on: []
verified: 2026-12-14
---
# A stateful MCP session leaves a pinned endpoint that is gone

## Change

A stateful MCP target through a Service backend stays pinned to the endpoint of its first response only while that endpoint lives: before a request, a pin whose endpoint has left the service is dropped (`EndpointSet::has_override`), and a request whose dial to the pinned endpoint fails (no matching endpoint, a connect error or its timeout) drops the pin. The next request is balanced across the live endpoints and pins the target to the one that answers. Replacing an endpoint does not preserve its MCP session: the new endpoint refuses the old session ID, and a new session requires initialization. A request that reached the pinned endpoint keeps the pin, whatever it answered. The pool's connect timeout surfaces as `ProxyError::UpstreamConnectTimeout`, answered like `UpstreamCallTimeout` (504), so a connect timeout is told apart from a request timeout (`agent_pool::Error::is_connect`, `client/mod.rs`, `proxy/mod.rs`)

## Reason

A stateful MCP session through a Service-backed target stayed pinned to the pod IP of its first response: once that pod was replaced, every request of the session failed (`500` "no healthy backends", or a connect error after the dial timeout while the old endpoint was still listed) until the client initialized a new session ([giantswarm/agentgateway-upstream#90](https://github.com/giantswarm/agentgateway-upstream/issues/90)). A `static.host` target is an opaque backend and is never pinned

## History

to file — prepared in the fork: branch `upstream/mcp-unpin-gone-endpoint`; upstream `main` @ `884c2e6e` keeps the pin for the life of the session (`McpHttpClient` in `mcp/upstream/client.rs`). Drops at the re-pin onto a commit containing it

the `fix(mcp): drop a stateful session's pin when its endpoint is gone` commit

2026-10-26: filed upstream on 2026-10-24 as agentgateway/agentgateway#4132 (draft, branch `upstream/mcp-session-unpin` @ `9188c95d`): 404 only when the pinned endpoint left the Service; a connect failure keeps its status. The code comments and commit message are rewritten by hand before it leaves draft.

2026-11-26, re-pin onto upstream v1.7.0: replayed clean. agentgateway/agentgateway#4132 open. Upstream `main` past v1.7.0 has agentgateway#4532 (`5e2e8da4`, MCP session upstreams rebuilt on each request) and #4437 (`d4b3790f`), which may cover this at the next re-pin onto a release that contains them.

2026-12-04: merged upstream as agentgateway/agentgateway#4710 (`c1178ce1`), which carries agentgateway/agentgateway#4132; #4132 closed. It is in no release yet: v1.8.0 and v1.8.1 predate it.
