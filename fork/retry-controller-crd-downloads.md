---
id: retry-controller-crd-downloads
fork: agentgateway
theme: test-flakes
category: test
status: carried
commits:
  - 'fix(ci): retry controller CRD downloads'
upstream:
  outcome: to-file
  refs: [giantswarm/agentgateway-upstream#149]
  exit: 'upstream retries these downloads'
depends_on: []
verified: 2026-12-17
---
# The controller retries CRD downloads

## Change

`gw-api-crds` and `gie-crds` in `controller/Makefile` retry release downloads before applying the local manifest and bound retries of remote Kustomize applies.

## Reason

A transient GitHub error can fail controller conformance, GIE conformance and controller end-to-end jobs during setup.

## History

Upstream main still fetches the Gateway API CRDs without retry and loads the GIE CRDs from the Go module. Quentin put upstream filing on hold.
