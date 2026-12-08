---
id: pin-istio-and-go-jose-for-controller-cves
fork: agentgateway
theme: version-pins
category: pin
status: carried
commits:
  - 'build(deps): bump github.com/go-jose/go-jose/v4 from 4.1.5 to 4.1.6 in the go_modules group across 1 directory'
  - 'fix(deps): require istio.io/istio f36614deb086 for its December CVEs'
upstream:
  outcome: merged
  refs: [agentgateway/agentgateway#4192, agentgateway/agentgateway#4739]
  exit: 'Drop at the re-pin onto an upstream release that contains both agentgateway/agentgateway#4192 and agentgateway/agentgateway#4739.'
depends_on: []
verified: 2026-12-08
---
# Controller security pins: istio and go-jose

## Change

The controller requires `github.com/go-jose/go-jose/v4` v4.1.6 (a `cherry-pick -x` of upstream's `2d009429`) and `istio.io/istio` `v0.0.0-20261203004201-f36614deb086`, the version upstream `main` requires since agentgateway/agentgateway#4739. The istio bump moves the istio API and client modules and the shared Kubernetes, gRPC and Gateway API modules the same way upstream did. The dependency license list is regenerated.

## Reason

The publish pipeline's Trivy scan of the controller image failed on the first build of the v1.7.0 line (`2.7.0-rc.1`) with nine fixable HIGH advisories in the controller binary: CVE-2026-116587 in go-jose v4.1.5, and CVE-2026-145238, -145240, -145364, -145366, -145368, -145370, -145371 and -145372 in istio `5a51fa09a7ea`. v1.7.0 predates both upstream fixes.

## History

2026-12-08: added after the landing of the re-pin onto v1.7.0. The upstream istio commit `cf3e0232` does not apply to v1.7.0's `go.mod` (upstream `main` moved the neighbouring requirements), so the bump is a `go get` of the same version instead of a pick.
