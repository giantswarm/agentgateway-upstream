---
id: skip-conformance-base-cleanup-in-ci
fork: agentgateway
theme: test-flakes
category: test
status: carried
commits:
  - 'fix(ci): skip Gateway API base cleanup on ephemeral clusters'
upstream:
  outcome: merged
  refs: [agentgateway/agentgateway#4183]
  exit: 'Drop when the upstream pin contains #4183.'
depends_on: []
verified: 2026-12-17
---
# Gateway API conformance base cleanup in CI

The Branch workflow runs the Gateway API suite on a disposable Kind cluster with
`-cleanup-base-resources=false`. The suite otherwise waits for its base namespace
to disappear, which can time out after the conformance cases pass.

## History

Upstream #4183 disables base cleanup in the test harness. The Branch workflow
uses the Gateway API flag to scope the same behavior to its disposable cluster.
