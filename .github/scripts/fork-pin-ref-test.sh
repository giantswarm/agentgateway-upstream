#!/usr/bin/env bash

# Fork (giantswarm/agentgateway-upstream): fixture runs of fork-upstream-fetch.sh
# and fork-pin-ref.sh against a stand-in upstream whose release tags share
# their names with the line's.

set -o errexit -o nounset -o pipefail

SCRIPTS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DIR="$(mktemp -d)"
trap 'rm -rf "${DIR}"' EXIT
failures=0

g() { git -C "$1" -c user.name=pin-test -c user.email=pin-test@example.invalid -c commit.gpgsign=false -c tag.gpgsign=false "${@:2}"; }

check() {
  local name="$1" got="$2" want="$3"
  if [[ "${got}" != "${want}" ]]; then
    echo "FAIL ${name}: got '${got}', want '${want}'"
    failures=$((failures + 1))
  else
    echo "ok   ${name}"
  fi
}

# pin <pin>: prints "<exit code> <output>" of fork-pin-ref.sh in the fork.
pin() {
  local out code=0
  out="$(cd "${DIR}/fork" && "${SCRIPTS}/fork-pin-ref.sh" "$1" 2>/dev/null)" || code=$?
  echo "${code} ${out}"
}

up="${DIR}/upstream"
g "${DIR}" init -q -b main upstream
g "${up}" commit -q --allow-empty -m upstream-1
g "${up}" tag -a v1.0.0 -m "upstream v1.0.0"
up1="$(g "${up}" rev-parse HEAD)"
g "${up}" commit -q --allow-empty -m upstream-2
up2="$(g "${up}" rev-parse HEAD)"

g "${DIR}" clone -q --no-tags "${up}" fork
fork="${DIR}/fork"
g "${fork}" remote rename origin upstream
g "${fork}" checkout -q -b giantswarm "${up1}"
g "${fork}" commit -q --allow-empty -m carried-1
carried="$(g "${fork}" rev-parse HEAD)"
g "${fork}" tag -a v1.0.0 -m "line v1.0.0"
g "${fork}" tag -a v1.18.0 -m "line v1.18.0"
g "${fork}" tag "${up1:0:12}" HEAD
line_v100="$(g "${fork}" rev-parse refs/tags/v1.0.0)"

code=0
(cd "${fork}" && "${SCRIPTS}/fork-upstream-fetch.sh" upstream) || code=$?
check "the fetch succeeds when upstream and the line both tag v1.0.0" "${code}" 0
check "upstream's v1.0.0 lands under upstream/" "$(g "${fork}" rev-parse refs/tags/upstream/v1.0.0)" "$(g "${up}" rev-parse refs/tags/v1.0.0)"
check "the line's v1.0.0 stays the line's" "$(g "${fork}" rev-parse refs/tags/v1.0.0)" "${line_v100}"
check "upstream main is fetched" "$(g "${fork}" rev-parse refs/remotes/upstream/main)" "${up2}"

check "an upstream tag resolves under upstream/" "$(pin v1.0.0)" "0 refs/tags/upstream/v1.0.0"
check "a line release with no upstream tag of that name is refused" "$(pin v1.18.0)" "1 "
check "a commit upstream main contains resolves to its full id" "$(pin "${up2}")" "0 ${up2}"
check "an abbreviated upstream commit resolves to its full id" "$(pin "${up2:0:12}")" "0 ${up2}"
check "a commit only the line carries is refused" "$(pin "${carried}")" "1 "
check "a line tag named like an upstream commit id is refused" "$(pin "${up1:0:12}")" "1 "
check "a line branch is refused" "$(pin giantswarm)" "1 "
check "a name escaping the upstream namespace is refused" "$(pin ../../heads/giantswarm)" "1 "

if [[ "${failures}" -gt 0 ]]; then
  echo "${failures} case(s) failed"
  exit 1
fi
