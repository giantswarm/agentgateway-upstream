---
id: require-golang-org-x-net-v0-62
fork: agentgateway
theme: version-pins
category: pin
status: carried
commits:
  - 'fix(deps): require golang.org/x/net v0.62.0'
  - 'fix(deps): require golang.org/x/net v0.64.0'
upstream:
  outcome: drops-at-repin
  refs: [giantswarm/agentgateway-upstream#152, giantswarm/agentgateway-upstream#153, golang/go#82948, golang/go#82374]
  exit: 'Drop when the upstream pin selects golang.org/x/net v0.64.0 or later in both Go modules.'
depends_on: []
verified: 2026-12-14
---
# Require golang.org/x/net v0.64.0

The controller and development tools select x/net v0.64.0 for GO-2026-7051
and GO-2026-7052.

## History

The earlier v0.62.0 pin fixed GO-2026-6860 in the HTML parser used by the
Vertex pricing parser.
