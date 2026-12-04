#!/usr/bin/env bash

# Fork (giantswarm/agentgateway-upstream): prints the upstream ref a re-pin's
# `pin` names (FORK.md, "Re-pin"): refs/tags/upstream/<pin> when upstream has
# that tag, or the full id of a commit an upstream ref contains
# (refs/remotes/upstream/* or refs/tags/upstream/*). Every other name is
# refused with exit 1, the line's own bare v* releases included: a re-pin
# rebases onto upstream history only.
#
#   fork-pin-ref.sh <pin>   # v1.7.0 -> refs/tags/upstream/v1.7.0

set -o errexit -o nounset -o pipefail

pin="${1:?usage: fork-pin-ref.sh <pin>}"
ref="refs/tags/upstream/${pin}"
if git check-ref-format "${ref}" && git rev-parse --verify --quiet "${ref}^{commit}" >/dev/null; then
  echo "${ref}"
  exit 0
fi
# A hex name can also be a ref of the fork's; the resolved id must start with
# the name, so only a commit id passes.
if [[ "${pin}" =~ ^[0-9a-f]{7,40}$ ]]; then
  sha="$(git rev-parse --verify --quiet "${pin}^{commit}" || true)"
  if [[ "${sha}" == "${pin}"* ]] &&
    [[ -n "$(git for-each-ref --count=1 --contains "${sha}" refs/remotes/upstream/ refs/tags/upstream/)" ]]; then
    echo "${sha}"
    exit 0
  fi
fi
echo "fork-pin-ref: '${pin}' is neither an upstream tag (${ref}) nor a commit an upstream ref contains" >&2
exit 1
