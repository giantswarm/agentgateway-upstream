---
id: pin-go-1-27-4-and-opentelemetry-1-47
fork: agentgateway
theme: version-pins
category: pin
status: carried
commits:
  - 'build: use Go 1.27.4 and OpenTelemetry 1.47.0'
  - 'build: the tools module uses Go 1.27.4'
upstream:
  outcome: merged
  refs: [agentgateway/agentgateway#4371, agentgateway/agentgateway#4404]
  exit: 'Drop when the upstream pin contains both #4371 and #4404.'
depends_on: []
verified: 2026-12-08
---
# Go and OpenTelemetry security pins

Build and scan with Go 1.27.4 and OpenTelemetry 1.47.0. These versions address
GO-2026-6859 in net/http and GO-2026-6974 in the OpenTelemetry SDK and trace API.
Upstream provides these pins in #4371 and #4404.

## History

These pins follow upstream #4371 and #4404.
