---
id: pin-go-1-27-4-and-opentelemetry-1-47
fork: agentgateway
theme: version-pins
category: pin
status: carried
commits:
  - 'build: use Go 1.27.4 and OpenTelemetry 1.47.0'
upstream:
  outcome: merged
  refs: [agentgateway/agentgateway#4371, agentgateway/agentgateway#4404, agentgateway/agentgateway#4759]
  exit: 'Drop when the upstream pin contains agentgateway/agentgateway#4371, #4404 and #4759: the Go 1.27.4 and 1.27.5 builds and OpenTelemetry 1.47.0.'
depends_on: []
verified: 2026-12-17
---
# Go and OpenTelemetry security pins

## Change

The commit `build: use Go 1.27.4 and OpenTelemetry 1.47.0` changes only the CircleCI controller builder,
`.circleci/Dockerfile.controller`, from `golang:1.27.3` to `golang:1.27.4`. The rest of the pin lives in hunks of
other carried commits: `chore(deps): line pins` sets the Go 1.27.5 toolchain in `go.mod` and `tools/go.mod` and
OpenTelemetry 1.47.0 in `go.mod`, and `fix(deps): require istio.io/istio f36614deb086 for its December CVEs`
([`pin-istio-and-go-jose-for-controller-cves.md`](pin-istio-and-go-jose-for-controller-cves.md)) moves the controller
builder to its final `golang:1.27.5`. These are shared hunks; this row owns only the Go 1.27.4 builder step.

## Reason

Build and scan with Go 1.27.5 and OpenTelemetry 1.47.0. The Go patch release
fixes the December standard-library advisories reported by govulncheck.

## History

The Go 1.27.4 and OpenTelemetry pins follow upstream #4371 and #4404.
The Go 1.27.5 toolchain pins follow #4759, and the CircleCI controller image
uses the same patch release.

2026-12-17: the commit's subject overstates it: it is to read `build: use Go 1.27.4 for the CircleCI controller
builder`. The line has landed it, so the reword is applied at the line's next compaction, which also moves `commits`
here to that subject.
