#!/usr/bin/env bash
# Tests for ci/run-decision.sh: builds a throwaway git repo and asserts the
# decision (run=true or run=false) for each case. Exits non-zero, naming the
# case, on any wrong decision; prints a count of cases passed. The Actions API
# lookup is answered by a stub curl on PATH, from a table of "<sha>
# <conclusion>" lines (the last line for a sha wins; "null" = unfinished).
# The throwaway repo carries its own docs rules (refugium-wallet's design/**
# or **/*.md, with one protected file). The last section checks the real
# repo: ci.yml's paths-ignore may ignore only docs paths.
#
# usage: bash ci/run-decision-test.sh
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
decide="$here/run-decision.sh"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/repo"
cd "$work/repo"

# A repo that ignores the caller's git config (signing, hooks, identity).
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid
export GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid
git init -q -b main .

commit() { # commit FILE... : write each file, commit, print the new sha
  local f
  for f in "$@"; do
    mkdir -p "$(dirname "$f")"
    echo "$RANDOM $f" >> "$f"
  done
  git add -A
  git commit -q -m "touch $*"
  git rev-parse HEAD
}

# The stub curl: logs the URL it was asked for, fails when told to, and
# answers like the Actions "list workflow runs" endpoint and, for
# .../actions/runs/<id>/jobs, the "list jobs" endpoint (pretty-printed, steps
# carry their own conclusion). A table line is "<sha> <conclusion> [WIN]":
# WIN is the conclusion of the run's Windows job (default success; "absent"
# leaves the job out). The run id is the table line number of the sha's last
# line. RD_TEST_JOBS_FAIL=1 fails only the jobs lookup.
mkdir "$work/stub"
cat > "$work/stub/curl" <<'STUB'
#!/usr/bin/env bash
url=${!#}
echo "$*" >> "$RD_TEST_CURL_LOG"
[ "${RD_TEST_CURL_FAIL:-}" = 1 ] && exit 22
if [[ $url =~ /actions/runs/([0-9]+)/jobs ]]; then
  [ "${RD_TEST_JOBS_FAIL:-}" = 1 ] && exit 22
  w=$(awk -v n="${BASH_REMATCH[1]}" 'NR == n { print ($3 == "" ? "success" : $3) }' "$RD_TEST_RUNS")
  printf '{\n  "total_count": 2,\n  "jobs": [\n    {\n      "id": 1,\n      "name": "other job",\n      "conclusion": "success",\n      "steps": [{"name": "s", "conclusion": "success"}]\n    }'
  if [ "$w" != absent ] && [ -n "$w" ]; then
    printf ',\n    {\n      "id": 2,\n      "name": "%s",\n      "conclusion": "%s",\n      "steps": [{"name": "s", "conclusion": "success"}]\n    }' "$WINJOB" "$w"
  fi
  printf '\n  ]\n}\n'
  exit 0
fi
sha=$(sed -n 's/.*head_sha=\([0-9a-f]*\).*/\1/p' <<<"$url")
c=$(awk -v s="$sha" '$1 == s { c = $2; id = NR } END { print c; print id }' "$RD_TEST_RUNS")
id=$(sed -n 2p <<<"$c"); c=$(sed -n 1p <<<"$c")
if [ -z "$c" ]; then echo '{"total_count":0,"workflow_runs":[]}'; exit 0; fi
if [ "$c" = null ]; then cv=null; else cv="\"$c\""; fi
# RD_TEST_OTHER_SHA=1 answers as if GitHub ignored the head_sha filter.
[ "${RD_TEST_OTHER_SHA:-}" = 1 ] && sha=ffffffffffffffffffffffffffffffffffffffff
# The commit message quotes a success conclusion; it must never count.
printf '{"total_count":1,"workflow_runs":[{"id":%s,"head_sha":"%s","status":"x","conclusion":%s,"pull_requests":[],"created_at":"2026-01-01T00:00:00Z","head_commit":{"timestamp":"2000-01-01T00:00:00Z","message":"m \\"conclusion\\": \\"success\\""}}]}\n' "$id" "$sha" "$cv"
STUB
chmod +x "$work/stub/curl"
export PATH="$work/stub:$PATH"
export WINJOB='cargo test (windows)'
export RD_TEST_RUNS="$work/runs" RD_TEST_CURL_LOG="$work/curl.log"
: > "$RD_TEST_RUNS"
export RD_API_URL=https://api.example.invalid RD_REPO=o/r RD_WORKFLOW_FILE=ci.yml RD_TOKEN=t
ran() { echo "$*" >> "$RD_TEST_RUNS"; } # ran SHA CONCLUSION [WINDOWS_CONCLUSION]

ZERO=0000000000000000000000000000000000000000
passed=0
failed=0

expect() { # expect WANT NAME EVENT ACTION REF BEFORE AFTER [REASON_TEXT]
  local want=$1 name=$2 out got
  out=$(RD_EVENT=$3 RD_ACTION=$4 RD_REF=$5 RD_BEFORE=$6 RD_AFTER=$7 bash "$decide")
  got=$(sed -n 's/^run=//p' <<<"$out")
  # With REASON_TEXT the reason must hold it too, so a row decided by another
  # rule (e.g. the run lookup) fails.
  if [ "$got" = "$want" ] && { [ $# -lt 8 ] || grep -qF -- "$8" <<<"$(sed -n 's/^reason=//p' <<<"$out")"; }; then
    passed=$((passed + 1))
    echo "ok   $name: run=$got ($(sed -n 's/^reason=//p' <<<"$out"))"
  else
    failed=$((failed + 1))
    echo "FAIL $name: want run=$want${8:+ and a reason holding '$8'}, got:" >&2
    echo "$out" >&2
  fi
}

PR=refs/pull/1/merge
MAIN=refs/heads/main
BASEREF=refs/heads/master

# The test repo's docs rules: design/** or *.md, one file protected.
mkdir -p ci
printf '%s\n' '# test rules' '+ ^design/' '+ \.md$' '- ^design/SPEC_read_by_a_test\.md$' >ci/docs-only-paths.txt
base=$(commit src/lib.rs README.md)

# --- pull_request synchronize -------------------------------------------
git checkout -q -b pr "$base"
c1=$(commit src/lib.rs)
docs=$(commit design/agent-reports/r.md design/FOLLOWUPS.md)
docs2=$(commit docs/notes.md)
ran "$c1" success
ran "$docs2" success
expect false "docs-only synchronize" pull_request synchronize "$PR" "$c1" "$docs2"
expect false "docs-only synchronize, one commit" pull_request synchronize "$PR" "$c1" "$docs"
design_nonmd=$(commit design/data.json)
expect false "design/** non-md file" pull_request synchronize "$PR" "$docs2" "$design_nonmd"
grep -qF -- "-H Authorization: Bearer t" "$RD_TEST_CURL_LOG" ||
  { failed=$((failed + 1)); echo "FAIL lookup sends no token" >&2; }
grep -qF "https://api.example.invalid/repos/o/r/actions/workflows/ci.yml/runs?head_sha=$docs2&event=pull_request&per_page=1" "$RD_TEST_CURL_LOG" &&
  { passed=$((passed + 1)); echo "ok   lookup URL names the workflow, before and the pull_request event"; } ||
  { failed=$((failed + 1)); echo "FAIL lookup URL: $(cat "$RD_TEST_CURL_LOG")" >&2; }

# --- docs-only synchronize, but before's run did not pass ---------------
nr=$(commit design/no-run.md)
expect true "docs-only, before has no run" pull_request synchronize "$PR" "$design_nonmd" "$nr"
ran "$design_nonmd" null
expect true "docs-only, before's run unfinished" pull_request synchronize "$PR" "$design_nonmd" "$nr"
ran "$design_nonmd" cancelled
expect true "docs-only, before's run cancelled" pull_request synchronize "$PR" "$design_nonmd" "$nr"
ran "$design_nonmd" failure
expect true "docs-only, before's run failed" pull_request synchronize "$PR" "$design_nonmd" "$nr"
ran "$design_nonmd" success
expect false "docs-only, before's newest run passed" pull_request synchronize "$PR" "$design_nonmd" "$nr"
RD_TEST_CURL_FAIL=1 expect true "docs-only, lookup fails" pull_request synchronize "$PR" "$design_nonmd" "$nr"
RD_TOKEN= expect true "docs-only, no token" pull_request synchronize "$PR" "$design_nonmd" "$nr"
RD_WORKFLOW_FILE= expect true "docs-only, no workflow file" pull_request synchronize "$PR" "$design_nonmd" "$nr"
RD_TEST_OTHER_SHA=1 expect true "docs-only, lookup answers for another commit" pull_request synchronize "$PR" "$design_nonmd" "$nr"

# Path classification (review r2 I-1): each row's before has a passing run,
# so only a path can decide run, and the reason must name that path.
code=$(commit src/main.rs)
ran "$nr" success
expect true "one code file" pull_request synchronize "$PR" "$nr" "$code" "touches src/main.rs"
mixed=$(commit design/x.md Cargo.toml)
ran "$code" success
expect true "mixed (one commit, docs and code)" pull_request synchronize "$PR" "$code" "$mixed" "touches Cargo.toml"
d3=$(commit design/y.md)
c3=$(commit build.rs)
ran "$mixed" success
expect true "mixed (docs commit then code commit)" pull_request synchronize "$PR" "$mixed" "$c3" "touches build.rs"
c4=$(commit .github/workflows/ci.yml)
ran "$c3" success
expect true "workflow file" pull_request synchronize "$PR" "$c3" "$c4" "touches .github/workflows/ci.yml"
up=$(commit README.MD)
ran "$c4" success
expect true "upper-case .MD is not *.md" pull_request synchronize "$PR" "$c4" "$up" "touches README.MD"
nested=$(commit crates/x/design/a.rs)
ran "$up" success
expect true "design/ not at the root" pull_request synchronize "$PR" "$up" "$nested" "touches crates/x/design/a.rs"

git mv src/main.rs design/main.rs
git commit -q -m "move code into design"
mv_out=$(git rev-parse HEAD)
ran "$mv_out" success
ran "$nested" success
expect true "rename out of code into design/" pull_request synchronize "$PR" "$nested" "$mv_out" "touches src/main.rs"

git commit -q --allow-empty -m empty
empty=$(git rev-parse HEAD)
d4=$(commit design/z.md)
expect false "docs commit after an empty commit" pull_request synchronize "$PR" "$mv_out" "$d4"

# A file name holding a newline must not inject a line into $GITHUB_OUTPUT.
ran "$d4" success
git checkout -q -b nl "$d4"
nl=$(commit $'src/x\nrun=false')
out=$(RD_EVENT=pull_request RD_ACTION=synchronize RD_REF="$PR" RD_BEFORE="$d4" RD_AFTER="$nl" bash "$decide")
if [ "$(wc -l <<<"$out")" = 2 ] && [ "$(grep -c '^run=' <<<"$out")" = 1 ] && grep -qx 'run=true' <<<"$out"; then
  passed=$((passed + 1)); echo "ok   newline in a file name: run=true, two output lines"
else
  failed=$((failed + 1)); echo "FAIL newline in a file name injects output:" >&2; echo "$out" >&2
fi
git checkout -q pr

expect true "before == after (empty range)" pull_request synchronize "$PR" "$d4" "$d4"

# A merge of main into the PR branch (e.g. "Update branch").
git checkout -q main
mainmove=$(commit design/main-only.md)
git checkout -q pr
git merge -q --no-edit main
prmerge=$(git rev-parse HEAD)
expect true "merge commit in the range" pull_request synchronize "$PR" "$d4" "$prmerge"

# A docs path the rules protect (`- `) is code (review r1 C-1).
ran "$prmerge" success
spec=$(commit design/SPEC_read_by_a_test.md)
expect true "docs-only push touching a protected file (C-1)" pull_request synchronize "$PR" "$prmerge" "$spec" "touches design/SPEC_read_by_a_test.md"
ran "$spec" success
spec_mixed=$(commit design/agent-reports/r2.md design/SPEC_read_by_a_test.md)
expect true "docs-only push, a report and a protected file (C-1)" pull_request synchronize "$PR" "$spec" "$spec_mixed" "touches design/SPEC_read_by_a_test.md"
ran "$spec_mixed" success
after_list=$(commit design/agent-reports/not-listed.md)
expect false "docs-only push after the protected file, unlisted report" pull_request synchronize "$PR" "$spec_mixed" "$after_list"

# --- the docs rules file ----------------------------------------------------
# Each row's range is docs-only and its before passed, so only the rules file
# can decide run, and the reason must say why.
RD_DOCS_RULES=$work/none.txt expect true "rules file missing" pull_request synchronize "$PR" "$spec_mixed" "$after_list" "cannot read $work/none.txt"
printf '+ ^design/\nnonsense\n' >"$work/bad1.txt"
RD_DOCS_RULES=$work/bad1.txt expect true "rules line that is not a rule" pull_request synchronize "$PR" "$spec_mixed" "$after_list" "unparseable line in $work/bad1.txt: nonsense"
printf '# none\n- ^x$\n' >"$work/bad2.txt"
RD_DOCS_RULES=$work/bad2.txt expect true "rules without a + rule" pull_request synchronize "$PR" "$spec_mixed" "$after_list" "no + rules"
printf '+ ^design/(\n' >"$work/bad3.txt"
RD_DOCS_RULES=$work/bad3.txt expect true "bad + pattern" pull_request synchronize "$PR" "$spec_mixed" "$after_list" "bad pattern in $work/bad3.txt: ^design/("
printf '+ ^design/\n- ^design/(\n' >"$work/bad4.txt"
RD_DOCS_RULES=$work/bad4.txt expect true "bad - pattern" pull_request synchronize "$PR" "$spec_mixed" "$after_list" "bad pattern in $work/bad4.txt: ^design/("
printf '+ ^design/agent-reports/\r\n- ^design/agent-reports/r2\\.md$\r\n' >"$work/crlf.txt"
RD_DOCS_RULES=$work/crlf.txt expect false "CRLF rules file" pull_request synchronize "$PR" "$spec_mixed" "$after_list"
printf '+ ^design/agent-reports/\n- ^design/agent-reports/not-listed\\.md$\n' >"$work/deny.txt"
RD_DOCS_RULES=$work/deny.txt expect true "a - rule beats a + rule" pull_request synchronize "$PR" "$spec_mixed" "$after_list" "touches design/agent-reports/not-listed.md"
printf '+ ^docs/\n' >"$work/narrow.txt"
RD_DOCS_RULES=$work/narrow.txt expect true "a path no + rule matches" pull_request synchronize "$PR" "$spec_mixed" "$after_list" "touches design/agent-reports/not-listed.md"

# --- pull_request other actions -----------------------------------------
expect true "opened" pull_request opened "$PR" "" "$d4"
expect true "reopened" pull_request reopened "$PR" "" "$d4"
expect true "ready_for_review" pull_request ready_for_review "$PR" "" "$d4"

# --- synchronize with an unusable before --------------------------------
expect true "zero before" pull_request synchronize "$PR" "$ZERO" "$d4"
expect true "empty before" pull_request synchronize "$PR" "" "$d4"
expect true "malformed before" pull_request synchronize "$PR" "not-a-sha" "$d4"
missing=1234567890abcdef1234567890abcdef12345678
expect true "before not fetchable" pull_request synchronize "$PR" "$missing" "$d4"
expect true "after not fetchable" pull_request synchronize "$PR" "$c1" "$missing"

# Force-push: rewrite the branch so the old head is not an ancestor.
git checkout -q -b forced "$c1"
fp=$(commit design/after-force.md)
expect true "force-push (before not an ancestor of after)" pull_request synchronize "$PR" "$d4" "$fp"
expect false "same docs commit, honest before" pull_request synchronize "$PR" "$c1" "$fp"

# --- push ----------------------------------------------------------------
# A push to the base branch (refs/heads/master) skips when its work already
# ran: a successful run at the pushed sha, or its tree equals its second
# parent's tree (Brian 2026-11-20, batched landing). Every other push runs.
git checkout -q main
git checkout -q -b feat
f1=$(commit src/feat.rs)
ran "$f1" success
git checkout -q main
git merge -q --no-ff --no-edit feat
m_same=$(git rev-parse HEAD)
[ "$(git rev-parse "$m_same^{tree}")" = "$(git rev-parse "$m_same^2^{tree}")" ] || { echo "push setup: tree != parent 2" >&2; exit 1; }
expect false "push to base: merge, tree == parent 2" push "" "$BASEREF" "$base" "$m_same" "second parent"
nonmerge=$(commit src/direct.rs)
expect true "push to base: first/direct commit, no prior run" push "" "$BASEREF" "$m_same" "$nonmerge" "no successful run"
ran "$nonmerge" success
expect false "push to base: prior green run at the sha" push "" "$BASEREF" "$m_same" "$nonmerge" "already has a successful"
grep -qF "https://api.example.invalid/repos/o/r/actions/workflows/ci.yml/runs?head_sha=$nonmerge&status=completed&per_page=1" "$RD_TEST_CURL_LOG" &&
  { passed=$((passed + 1)); echo "ok   push lookup URL asks for the newest completed run at the sha"; } ||
  { failed=$((failed + 1)); echo "FAIL push lookup URL: $(cat "$RD_TEST_CURL_LOG")" >&2; }
# C1: a green run counts only when its Windows job passed.
ran "$nonmerge" success skipped
expect true "push to base: green run but Windows skipped" push "" "$BASEREF" "$m_same" "$nonmerge" "no successful run"
grep -qE "https://api.example.invalid/repos/o/r/actions/runs/[0-9]+/jobs\\?per_page=100" "$RD_TEST_CURL_LOG" &&
  { passed=$((passed + 1)); echo "ok   push jobs lookup URL asks for the run's jobs"; } ||
  { failed=$((failed + 1)); echo "FAIL push jobs lookup URL: $(cat "$RD_TEST_CURL_LOG")" >&2; }
ran "$nonmerge" success failure
expect true "push to base: green run but Windows failed" push "" "$BASEREF" "$m_same" "$nonmerge" "no successful run"
ran "$nonmerge" success absent
expect true "push to base: green run with no Windows job" push "" "$BASEREF" "$m_same" "$nonmerge" "no successful run"
ran "$nonmerge" success success
RD_TEST_JOBS_FAIL=1 expect true "push to base: green run, jobs lookup fails" push "" "$BASEREF" "$m_same" "$nonmerge" "no successful run"
expect false "push to base: green run, Windows passed" push "" "$BASEREF" "$m_same" "$nonmerge" "Windows job passed"
ran "$nonmerge" failure
expect true "push to base: the sha's newest run failed" push "" "$BASEREF" "$m_same" "$nonmerge"
ran "$nonmerge" null
expect true "push to base: the sha's run unfinished" push "" "$BASEREF" "$m_same" "$nonmerge"
ran "$nonmerge" success
RD_TEST_CURL_FAIL=1 expect true "push to base: lookup fails" push "" "$BASEREF" "$m_same" "$nonmerge"
RD_TOKEN= expect true "push to base: no token" push "" "$BASEREF" "$m_same" "$nonmerge"
RD_TEST_OTHER_SHA=1 expect true "push to base: lookup answers for another commit" push "" "$BASEREF" "$m_same" "$nonmerge"
expect true "push to base: after not fetchable" push "" "$BASEREF" "$m_same" "1234567890abcdef1234567890abcdef12345678"
expect true "push to base: empty after" push "" "$BASEREF" "$m_same" ""
# A merge whose tree differs from its second parent's (the base moved on).
git checkout -q -b feat2 "$m_same"
f2=$(commit src/feat2.rs)
git checkout -q main
other=$(commit src/other.rs)
git merge -q --no-ff --no-edit feat2
m_diff=$(git rev-parse HEAD)
[ "$(git rev-parse "$m_diff^{tree}")" != "$(git rev-parse "$m_diff^2^{tree}")" ] || { echo "push setup: tree == parent 2" >&2; exit 1; }
ran "$f2" success
expect true "push to base: merge, tree != parent 2, no run at the sha" push "" "$BASEREF" "$other" "$m_diff" "no successful run"
# I1: tree == second parent skips only when the parent's own run passed Windows.
git checkout -q -b feat3 "$m_diff"
f3=$(commit src/feat3.rs)
git checkout -q main
git merge -q --no-ff --no-edit feat3
m_p2none=$(git rev-parse HEAD)
[ "$(git rev-parse "$m_p2none^{tree}")" = "$(git rev-parse "$m_p2none^2^{tree}")" ] || { echo "push setup: tree != parent 2" >&2; exit 1; }
expect true "push to base: tree == parent 2, no run at parent 2" push "" "$BASEREF" "$m_diff" "$m_p2none" "no successful run"
ran "$f3" success skipped
expect true "push to base: tree == parent 2, parent 2 green but Windows skipped" push "" "$BASEREF" "$m_diff" "$m_p2none" "no successful run"
ran "$f3" success success
expect false "push to base: tree == parent 2, parent 2 Windows-green" push "" "$BASEREF" "$m_diff" "$m_p2none" "second parent"
RD_TEST_JOBS_FAIL=1 expect true "push to base: tree == parent 2, parent 2 jobs lookup fails" push "" "$BASEREF" "$m_diff" "$m_p2none" "no successful run"
# Every other branch and event decides as before.
ran "$m_same" success
expect true "push to a feature branch: tree == parent 2 and a green run" push "" refs/heads/feat "$base" "$m_same" "push to refs/heads/feat always runs"
expect true "push to a ci/land branch: a green run" push "" refs/heads/ci/land-x-1 "$base" "$m_same" "always runs"
expect true "pull_request opened at a green sha" pull_request opened "$PR" "" "$m_same" "always runs"
expect true "pull_request synchronize with a green after and a code change" pull_request synchronize "$PR" "$f1" "$nonmerge"

# --- workflow_dispatch and unknown events ------------------------------
expect true "workflow_dispatch" workflow_dispatch "" "$MAIN" "" "$m_same"
expect true "unknown event" schedule "" "$MAIN" "" "$m_same"

# --- not a git repo -----------------------------------------------------
mkdir "$work/nogit"
out=$(cd "$work/nogit" && GIT_CEILING_DIRECTORIES="$work" RD_EVENT=pull_request RD_ACTION=synchronize RD_REF="$PR" RD_BEFORE="$c1" RD_AFTER="$docs2" bash "$decide")
if grep -qx 'run=true' <<<"$out" && grep -qx 'reason=not a git repository' <<<"$out"; then
  passed=$((passed + 1)); echo "ok   no git repo: run=true"
else
  failed=$((failed + 1)); echo "FAIL no git repo: $out" >&2
fi

# --- the real repo: ci.yml's paths-ignore ignores only docs paths ---------
# A path-ignored push or pull request never runs CI at all, so every tracked
# file that a paths-ignore pattern matches must be docs under the real
# ci/docs-only-paths.txt. Supported pattern shapes: a literal path, or a
# literal directory followed by /** (bash's * also matches /, so any other
# shape is checked more widely than GitHub applies it, never less).
root=$(cd "$here/.." && pwd)
mapfile -t ignores < <(sed -n "s/^ *paths-ignore: \[\(.*\)\]$/\1/p" "$root/.github/workflows/ci.yml" |
  tr ',' '\n' | sed "s/^ *['\"]\{0,1\}//; s/['\"]\{0,1\} *$//")
# Exactly one paths-ignore key, a one-line list (push; alpha mode has no pull_request trigger):
# a block-style list would not be parsed above, so it must fail here.
nkeys=$(grep -cE '^[[:space:]]*paths-ignore:' "$root/.github/workflows/ci.yml" || true)
# The same shape the sed above parses, so a list it skips is not counted.
nflow=$(grep -c '^ *paths-ignore: \[.*\]$' "$root/.github/workflows/ci.yml" || true)
if [ "$nkeys" != 1 ] || [ "$nflow" != 1 ]; then
  failed=$((failed + 1)); echo "FAIL ci.yml has $nkeys paths-ignore key(s), $nflow of them one-line; want exactly one one-line list (push)" >&2
fi
notdocs=$(cd "$root" && bash -c '
  source ci/run-decision.sh
  load_docs_rules
  git ls-files -z | while IFS= read -r -d "" f; do
    for g in "$@"; do
      p=${g//\*\*/*}
      # shellcheck disable=SC2053
      if [[ $f == $p ]] && ! docs_path "$f"; then echo "$f (ignored by $g)"; fi
    done
  done' _ "${ignores[@]}")
if [ -z "$notdocs" ]; then
  passed=$((passed + 1)); echo "ok   ci.yml's paths-ignore ($(printf '%s ' "${ignores[@]}")) ignores only docs paths"
else
  failed=$((failed + 1)); echo "FAIL ci.yml's paths-ignore ignores files that are not docs:" >&2; echo "$notdocs" >&2
fi
# --- the real repo: every docs path is paths-ignored (the reverse) --------
# The docs rules must not accept a tracked file that paths-ignore does not
# ignore: such a file starts CI, and the run decision would then skip the
# gated jobs for it. Same pattern parsing as the row above.
# The paths-ignore list is pinned. Bash cannot read GitHub's filter
# syntax faithfully (its * stops at /, ! negates, and the list is split
# here by hand), and the run decision skips only on pull_request, where
# GitHub applies that list alone. So any edit to the list fails here
# until this pin is updated by hand, after checking the new list against
# ci/docs-only-paths.txt.
pin="paths-ignore: ['design/agent-reports/**', 'design/FOLLOWUPS.md']"
npinned=$(grep -E '^[[:space:]]*paths-ignore:' "$root/.github/workflows/ci.yml" | sed 's/^[[:space:]]*//' | grep -cxF -- "$pin" || true)
if [ "$nkeys" != 1 ] || [ "$npinned" != 1 ]; then
  failed=$((failed + 1)); echo "FAIL ci.yml's paths-ignore list is not the pin in ci/run-decision-test.sh: $pin" >&2
fi
notignored=$(cd "$root" && bash -c '
  source ci/run-decision.sh
  load_docs_rules
  git ls-files -z | while IFS= read -r -d "" f; do
    docs_path "$f" || continue
    hit=
    for g in "$@"; do
      p=${g//\*\*/*}
      # shellcheck disable=SC2053
      if [[ $f == $p ]]; then hit=1; break; fi
    done
    [ -n "$hit" ] || echo "$f"
  done' _ "${ignores[@]}")
if [ -z "$notignored" ]; then
  passed=$((passed + 1)); echo "ok   every tracked file ci/docs-only-paths.txt accepts is in ci.yml's paths-ignore"
else
  failed=$((failed + 1)); echo "FAIL ci/docs-only-paths.txt accepts tracked files that ci.yml's paths-ignore does not ignore:" >&2; echo "$notignored" >&2
fi

echo "run-decision tests: $passed passed, $failed failed"
[ "$failed" = 0 ]
