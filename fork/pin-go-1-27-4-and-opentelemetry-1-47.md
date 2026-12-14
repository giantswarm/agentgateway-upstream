---
id: pin-go-1-27-4-and-opentelemetry-1-47
fork: agentgateway
theme: version-pins
category: pin
status: carried
commits:
  - 'build: use Go 1.27.4 and OpenTelemetry 1.47.0'
  - 'build: the tools module uses Go 1.27.4'
  - 'build: use Go 1.27.5 for the controller and tools'
upstream:
  outcome: merged
  refs: [agentgateway/agentgateway#4371, agentgateway/agentgateway#4404, agentgateway/agentgateway#4759]
  exit: 'Drop when the upstream pin contains #4371, #4404, and #4759.'
depends_on: []
verified: 2026-12-14
---
# Go and OpenTelemetry security pins

Build and scan with Go 1.27.5 and OpenTelemetry 1.47.0. The Go patch release
fixes the December standard-library advisories reported by govulncheck.

## History

The Go 1.27.4 and OpenTelemetry pins follow upstream #4371 and #4404.
The Go 1.27.5 toolchain pins follow #4759, and the CircleCI controller image
uses the same patch release.
