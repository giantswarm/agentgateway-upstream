---
id: the-aws-sdk-config-ignores-the-host-region-in-tests
fork: agentgateway
theme: test-flakes
category: test
status: carried
commits:
  - 'fix(aws): isolate the cached SDK config from the host region in tests'
upstream:
  outcome: superseded
  refs: [agentgateway/agentgateway#4194]
  exit: 'drops at the re-pin onto upstream v1.8.0 or later, which contain agentgateway/agentgateway#4194 (`e2b88be4`)'
depends_on: []
verified: 2026-12-14
---
# The AWS SDK config ignores the host region in tests

## Change

In test builds the process-wide cached AWS SDK config (`sdk_config` in `crates/agentgateway/src/http/auth/aws.rs`) resolves no ambient region (`AWS_REGION`, `~/.aws/config`, IMDS), and `test_aws_sign_request_no_region_error` in `http/auth/tests.rs` no longer sets `AWS_PROFILE`. Test-only: release builds load the config as before.

## Reason

`test_aws_sign_request_no_region_error` failed intermittently under a parallel `cargo test -p agentgateway --lib` on a machine with a default AWS region: the cached config takes the region of whichever test loads it first, and the test's `AWS_PROFILE=/dev/null` only helped when it won that race, ignored `AWS_REGION` and leaked into concurrent tests. A flaky test in the proxy suite makes the line's `ci-ok` and local proofs unreliable.

## History

to file — prepared in the fork: branch `upstream/aws-sign-test-env-isolation` (`1e8ea861`, on the mirror `main` @ `955d56fa`). Drops at the re-pin onto a commit containing it

the `fix(aws): isolate the cached SDK config from the host region in tests` commit, from [giantswarm/agentgateway-upstream#93](https://github.com/giantswarm/agentgateway-upstream/issues/93)

2026-11-26, re-pin onto upstream v1.7.0: re-seated on v1.7.0's `sdk_config(client)`, which passes the gateway's HTTP client to the loader. Still to file.

2026-12-14: not filed. Upstream removed `test_aws_sign_request_no_region_error` in agentgateway/agentgateway#4194 (`e2b88be4`, in v1.8.0), the test that raced on the cached SDK config's region.
