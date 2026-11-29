#!/usr/bin/env bash
# Decides whether a CI run does its build and test work, or skips it
# because that exact work has already run. ci.yml calls it from its "run
# decision" job; ci/run-decision-test.sh tests it. Ported from
# refugium-wallet's ci/run-decision.sh; the one change is that the docs paths
# come from ci/docs-only-paths.txt (below) instead of a fixed pattern.
#
# Skip (run=false) in exactly two cases, (A) and (B); every other case, and any doubt,
# runs (fail open):
#   (A) pull_request "synchronize": every commit in BEFORE..AFTER is a
#       non-merge commit that touches only docs: paths that
#       ci/docs-only-paths.txt marks as docs (renames count as a delete plus
#       an add, so moving code into a docs path runs).
#       Runs instead when BEFORE is empty, all zeros or malformed, either
#       commit is missing from the clone, BEFORE is not an ancestor of AFTER
#       (a force-push), the range is empty, or any commit is a merge.
# It also requires that BEFORE has a pull_request run of this same workflow
# whose newest run concluded "success". A run that skipped concludes success
# only through this same rule, so a skipped head is green only when a
# passing full run covers its code. A cancelled, failed, unfinished or
# missing run, or a failed lookup, means run.
#   (B) push to the base branch (BASE_REF below), when its work has already
#       run. A run counts only when it is the newest completed run of this
#       same workflow at that commit (whatever its conclusion, so an older
#       green run never hides a newer red one), concluded success, and its
#       Windows job (WINDOWS_JOB below) concluded success: a draft, ci/**
#       push or run-skipped run concludes success with Windows skipped and
#       does not count. Two rules, the reason text names the one that fired:
#       (1) such a run exists at AFTER (any event, e.g. a batch run
#       dispatched on a ci/land-* branch at the tip that was then
#       fast-forwarded); (2) AFTER's tree equals its second parent's tree (a
#       merge that added nothing to the PR head) and the second parent has
#       such a run. Runs instead when AFTER is unusable or not in the clone,
#       any lookup fails, jq is missing, there is no second parent (a first
#       or direct commit) or the trees differ. (Brian 2026-11-20, batched landing: the fast-forward of an
#       already-tested tree needs no second run.)
# Every other push, to any other branch, runs, and so do workflow_dispatch
# and every other event.
#
# Input (environment): RD_EVENT (github.event_name), RD_ACTION
# (github.event.action), RD_REF (github.ref), RD_BEFORE and RD_AFTER
# (github.event.before and github.event.after). It reads the git repository
# in the current directory, which must hold both commits (a full clone).
# The run lookup calls curl on the Actions API with RD_API_URL
# (github.api_url), RD_REPO (github.repository), RD_WORKFLOW_FILE
# (ci.yml) and RD_TOKEN (a token with actions: read); without all four it
# finds no run, so the decision is run.
#
# Output (stdout, for $GITHUB_OUTPUT): two lines, "run=true|false" and
# "reason=<text>". It always exits 0: a failure inside it decides run=true.

set -u

# The base branch of this repository: a push to it may skip (B).
BASE_REF=refs/heads/master

EVENT=${RD_EVENT:-}
ACTION=${RD_ACTION:-}
REF=${RD_REF:-}
BEFORE=${RD_BEFORE:-}
AFTER=${RD_AFTER:-}

# The reason can quote a file name; every non-printable byte (a newline
# would add a line to $GITHUB_OUTPUT) becomes "?".
say() { echo "run=$1"; printf 'reason=%s\n' "$(printf '%s' "$2" | LC_ALL=C tr -c '[:print:]' '?')"; exit 0; }
decide_run() { say true "$1"; }
decide_skip() { say false "$1"; }

is_sha() { [[ $1 =~ ^([0-9a-f]{40}|[0-9a-f]{64})$ ]]; }
is_zero() { [[ $1 =~ ^0+$ ]]; }
have_commit() { git cat-file -e "$1^{commit}" 2>/dev/null; }

have_api() {
  [ -n "${RD_API_URL:-}" ] && [ -n "${RD_REPO:-}" ] && [ -n "${RD_WORKFLOW_FILE:-}" ] &&
    [ -n "${RD_TOKEN:-}" ]
}

api_get() { # api_get URL: the body on stdout; non-zero on failure
  curl -fsS --max-time 30 --retry 2 \
    -H "Authorization: Bearer $RD_TOKEN" -H "Accept: application/vnd.github+json" "$1"
}

# Sets RUN_CONCLUSION and RUN_ID from this workflow's newest run on commit $1
# that matches the query filter $2 (default: event=pull_request), or leaves
# them empty. A run object has no nested "conclusion" or
# "head_sha" key before its own (its pull_requests entries hold none;
# head_commit comes after), and a quote inside a string value is escaped, so
# the first match of each is the run's own. The run must be for commit $1
# (the head_sha filter honoured).
RUN_CONCLUSION=
RUN_ID=
run_lookup() {
  RUN_CONCLUSION=
  RUN_ID=
  have_api || return 0
  local json head
  json=$(api_get "$RD_API_URL/repos/$RD_REPO/actions/workflows/$RD_WORKFLOW_FILE/runs?head_sha=$1&${2:-event=pull_request}&per_page=1") ||
    return 0
  head=$(grep -o '"head_sha": *"[0-9a-f]*"' <<<"$json" | head -n 1 | sed 's/.*"\([0-9a-f]*\)"$/\1/')
  [ "$head" = "$1" ] || return 0
  RUN_CONCLUSION=$(grep -o '"conclusion": *"[a-z_]*"' <<<"$json" | head -n 1 | sed 's/.*"\([a-z_]*\)"$/\1/')
  RUN_ID=$(grep -o '"id": *[0-9]*' <<<"$json" | head -n 1 | sed 's/[^0-9]//g')
}

# The Windows job of ci.yml; a run counts for (B) only when it concluded
# success. Fails (so the decision is run) on a bad id, a failed lookup or a
# missing jq. The Actions API is pretty-printed and step objects carry their
# own conclusion, so the answer is read with jq, not grep.
WINDOWS_JOB='cargo test (windows)'
windows_passed() { # $1 run id
  local jobs
  [[ $1 =~ ^[0-9]+$ ]] || return 1
  jobs=$(api_get "$RD_API_URL/repos/$RD_REPO/actions/runs/$1/jobs?per_page=100") || return 1
  command -v jq >/dev/null 2>&1 || return 1
  jq -e --arg n "$WINDOWS_JOB" '[.jobs[] | select(.name == $n and .conclusion == "success")] | length == 1' <<<"$jobs" >/dev/null
}

# True when commit $1 has a qualifying run: its newest completed run of this
# workflow (any event) concluded success and its Windows job passed.
has_windows_green_run() {
  run_lookup "$1" "status=completed"
  [ "$RUN_CONCLUSION" = success ] && windows_passed "$RUN_ID"
}

require_passed_run() { # $1 sha, $2 what it is
  run_lookup "$1"
  [ "$RUN_CONCLUSION" = success ] ||
    decide_run "$2 $1 has no successful ${RD_WORKFLOW_FILE:-?} pull_request run (newest: '${RUN_CONCLUSION}')"
}

# Docs paths: ci/docs-only-paths.txt (RD_DOCS_RULES overrides it, for the
# tests), in the format of the public repos' ci/docs-only.sh rules: one rule
# per line; `+ <ERE>` marks a path as docs, `- <ERE>` keeps a path out even
# when a `+` rule matches, `#` starts a comment, blank lines are ignored. A
# path is docs iff it matches a `+` rule and no `-` rule (bash =~, POSIX
# ERE: no \d, \w or \b). ci.yml's paths-ignore must ignore only docs paths,
# which ci/run-decision-test.sh checks; ci/code-docs-check.sh fails when code
# names a docs file. A missing rules file, a line that is not a rule, no `+`
# rule or a bad pattern decides run.
RULES=${RD_DOCS_RULES:-ci/docs-only-paths.txt}
DOCS_ALLOW=()
DOCS_DENY=()
load_docs_rules() {
  local line rc
  [ -r "$RULES" ] || decide_run "cannot read $RULES"
  while IFS= read -r line || [ -n "$line" ]; do
    line=${line%$'\r'}
    case $line in
      '+ '?*) DOCS_ALLOW+=("${line#+ }") ;;
      '- '?*) DOCS_DENY+=("${line#- }") ;;
      '' | '#'*) ;;
      *) decide_run "unparseable line in $RULES: $line" ;;
    esac
  done <"$RULES"
  [ ${#DOCS_ALLOW[@]} -gt 0 ] || decide_run "no + rules in $RULES"
  for line in "${DOCS_ALLOW[@]}" "${DOCS_DENY[@]}"; do
    rc=0
    [[ x =~ $line ]] || rc=$?
    [ "$rc" -le 1 ] || decide_run "bad pattern in $RULES: $line"
  done
}

docs_path() {
  local p
  for p in "${DOCS_DENY[@]}"; do [[ $1 =~ $p ]] && return 1; done
  for p in "${DOCS_ALLOW[@]}"; do [[ $1 =~ $p ]] && return 0; done
  return 1
}

# Sourced (ci/run-decision-test.sh checks ci.yml's paths-ignore with
# load_docs_rules and docs_path): stop here.
[ "${BASH_SOURCE[0]}" = "$0" ] || return 0

git rev-parse --git-dir >/dev/null 2>&1 || decide_run "not a git repository"

pr_synchronize() {
  [ "$ACTION" = synchronize ] || decide_run "pull_request action '${ACTION}' always runs"
  is_sha "$BEFORE" || decide_run "no usable before commit ('${BEFORE}')"
  is_zero "$BEFORE" && decide_run "before is all zeros"
  is_sha "$AFTER" || decide_run "no usable after commit ('${AFTER}')"
  have_commit "$BEFORE" || decide_run "before $BEFORE is not in the clone"
  have_commit "$AFTER" || decide_run "after $AFTER is not in the clone"
  [ "$BEFORE" != "$AFTER" ] || decide_run "empty range (before == after)"
  git merge-base --is-ancestor "$BEFORE" "$AFTER" 2>/dev/null ||
    decide_run "before is not an ancestor of after (force-push)"

  local commits merges c path n=0
  commits=$(git rev-list "$BEFORE..$AFTER") || decide_run "cannot list $BEFORE..$AFTER"
  [ -n "$commits" ] || decide_run "no commits in $BEFORE..$AFTER"
  merges=$(git rev-list --min-parents=2 "$BEFORE..$AFTER") || decide_run "cannot list merges"
  [ -z "$merges" ] || decide_run "the range holds a merge commit"
  load_docs_rules

  for c in $commits; do
    n=$((n + 1))
    # NUL-separated so no file name can split or hide a path.
    exec 3< <(git diff-tree --no-commit-id --name-only -r --no-renames -z "$c"; echo -n "status=$?")
    while IFS= read -r -d '' path <&3; do
      docs_path "$path" || decide_run "commit $c touches $path"
    done
    # The trailing status (no NUL after it) is left in $path.
    [ "$path" = "status=0" ] || decide_run "cannot read the paths of commit $c"
    exec 3<&-
  done
  require_passed_run "$BEFORE" "before"
  decide_skip "all $n commit(s) in $BEFORE..$AFTER touch only docs (per $RULES), and before's run passed"
}

push_to_base() {
  is_sha "$AFTER" || decide_run "push to ${REF}: no usable after commit ('${AFTER}')"
  have_commit "$AFTER" || decide_run "push to ${REF}: after $AFTER is not in the clone"
  local p2 t t2
  if p2=$(git rev-parse -q --verify "$AFTER^2^{commit}" 2>/dev/null); then
    t=$(git rev-parse "$AFTER^{tree}" 2>/dev/null) && t2=$(git rev-parse "$p2^{tree}" 2>/dev/null) &&
      [ "$t" = "$t2" ] && has_windows_green_run "$p2" &&
      decide_skip "push to ${REF}: $AFTER has the tree of its second parent $p2, whose ${RD_WORKFLOW_FILE:-?} run succeeded with its Windows job passed"
  fi
  has_windows_green_run "$AFTER" &&
    decide_skip "push to ${REF}: $AFTER already has a successful ${RD_WORKFLOW_FILE:-?} run whose Windows job passed"
  decide_run "push to ${REF}: no successful run with a passing Windows job at $AFTER, and its tree is not that of a second parent with one"
}

case "$EVENT" in
  pull_request) pr_synchronize ;;
  push) if [ "$REF" = "$BASE_REF" ]; then push_to_base; else decide_run "push to ${REF} always runs"; fi ;;
  workflow_dispatch) decide_run "manual run always runs" ;;
  *) decide_run "event '${EVENT}' always runs" ;;
esac
decide_run "no decision reached"
