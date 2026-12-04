#!/usr/bin/env bash

# Fork (giantswarm/agentgateway-upstream): fetches upstream `main` and every
# upstream release tag into refs/tags/upstream/ (FORK.md, "Re-pin"). The line's
# own release tags share upstream's v* names, so upstream's never land under
# refs/tags/v*: --no-tags keeps git from following them there.
#
#   fork-upstream-fetch.sh <remote>   # a remote configured with
#                                     # +refs/heads/*:refs/remotes/<remote>/*

set -o errexit -o nounset -o pipefail

remote="${1:?usage: fork-upstream-fetch.sh <remote>}"
git fetch --quiet --no-tags "${remote}" main '+refs/tags/v*:refs/tags/upstream/v*'
