---
id: fork-infrastructure
fork: agentgateway
theme: ci-publish-infra
category: infra
status: carried
commits:
  - 'ci(fork): a pull request closes no issue by keyword'
  - 'fork: the Giant Swarm line of agentgateway — FORK.md, publish and sync workflows, CI on the giantswarm branch'
  - 'fork(publish): verify every chart reference after release-charts, retry a missing push, fail on an absent one'
  - 'ci(fork): run the Branch workflow on sync/** pushes'
  - 'ci: publish the line''s images to gsoci from CircleCI'
  - 'ci: publish through the orb''s stock jobs with decoupled versions'
  - 'ci: pin giantswarm/architect orb 10.6.3'
  - 'ci: pin giantswarm/architect orb 10.10.0'
  - 'ci(sync): land a checked sync/** candidate on giantswarm instead of pushing an unchecked rebase'
  - 'ci(sync): fetch upstream''s tags into refs/tags/upstream'
  - 'ci(sync): resolve a pin only to upstream tags or upstream commits'
  - 'ci(fork): the ledger cites public repositories only'
  - 'ci(fork): drop the throwaway line'
  - 'chore: declare Renovate off on the fork line'
  - 'mcp: name the limit and the size when an upstream response exceeds the buffer'
  - 'revert(mcp): drop the named buffer error on an MCP upstream''s response'
  - 'fix(substrate): answer a gRPC caller with the resume''s own status'
  - 'revert(substrate): answer a gRPC caller of the ingress with the HTTP-to-gRPC fallback again'
  - 'test: throwaway private link, reverted in the next commit'
upstream:
  outcome: fork-only
  refs: []
  exit: 'keep; delete the 3 net-zero commit pairs (#17/#36, #44/#47, 8c6f5049/1184ee60) at the next re-pin'
depends_on: []
verified: 2026-10-20
---
# Fork infrastructure

## Change

Fork infrastructure: this file, the README pointer, `CLAUDE.md` (`@FORK.md`, so Claude Code sessions load this file), `CODEOWNERS`, `.circleci/config.yml` and `.circleci/Dockerfile.controller` (the publishing pipeline, see "Publishing"), `.github/workflows/sync-upstream.yaml`, `.trivyignore`; `pull_request.yml` on `giantswarm` and on `sync/**` pushes (a re-pin candidate is a rebased branch, so a pull request from it runs no `pull_request` workflow — the push runs `ci-ok`) with GitHub-hosted runners, Linux lanes only, `govulncheck`, the ledger's `public-links` check (`.github/scripts/fork-public-links.sh` with its fixture runs) and `ci-ok`; `release.yml` without its tag and `workflow_dispatch` triggers and `nightly.yml` without its `workflow_dispatch` trigger (upstream's registry pushes stay in the text, unreachable: no event runs them here — see "Publishing")

## Reason

the line's CI, publishing and sync. Three commit pairs on the branch cancel each other and replay at every re-pin: `6fd54c3b`/`69d08be0` (#17, reverted by #36), `af76adcf`/`3e7ce01b` (#44, reverted by #47) and `8c6f5049`/`1184ee60` (a throwaway private link and its removal)

## History

not for upstream; ours to keep

the `giantswarm` branch history

2026-11-26: the sync workflow fetches upstream's tags into `refs/tags/upstream/` (`--no-tags`) and resolves the pin there, so upstream's release tags and the line's own (`v2.x`, `v3.x`) never share a name.

2026-12-04: the fetch and the pin resolution are scripts (`.github/scripts/fork-upstream-fetch.sh`, `fork-pin-ref.sh`) with fixture runs in the `public-links` job: a same-name upstream and line tag, an upstream tag, an upstream commit, and the refusal of a line tag, a line commit or a line branch as the pin.
