---
id: require-golang-org-x-net-v0-62
fork: agentgateway
theme: version-pins
category: pin
status: carried
commits:
  - 'fix(deps): require golang.org/x/net v0.62.0'
upstream:
  outcome: drops-at-repin
  refs: [giantswarm/agentgateway-upstream#152, giantswarm/agentgateway-upstream#153]
  exit: 'Drop when the upstream pin selects golang.org/x/net v0.62.0 or later.'
depends_on: []
verified: 2026-11-30
---
# Require golang.org/x/net v0.62.0

The controller and development tools select the fixed x/net release for
GO-2026-6860. The Vertex pricing parser reaches the vulnerable html.Parse
implementation in v0.61.0.

## History

The security scan identifies v0.62.0 as the fixed release for GO-2026-6860.
