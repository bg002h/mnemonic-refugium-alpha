#!/usr/bin/env bash
# scripts/plan-gate-w14-stage2.sh -- the W-14 stage 2 mr build's gate, from its
# plan (design/PLAN_build_w14-stage2.md §10) to its phase close. Every CI job
# of this repository that runs on Linux, plus the plan's own checks. Modelled
# on scripts/plan-gate-batch-3.sh (plan/batch-3).
#
# Usage (from anywhere in the repository): bash scripts/plan-gate-w14-stage2.sh
#
# Environment:
#   CARGO_TARGET_DIR  build directory (default /scratch/cache/w14-stage2-build-target;
#                     keep it off /tmp, which may be a small tmpfs)
#   GATE_LOG_DIR      where each step's output is captured (default
#                     $CARGO_TARGET_DIR/plan-gate-w14-stage2)
#   GATE_STEPS        comma-separated step numbers to run (default: all, 1-16)
#   GATE_PLAN         the plan to read (default design/PLAN_build_w14-stage2.md)
#   GATE_COVERAGE     the coverage map (default design/PLAN_build_w14-stage2-coverage.tsv)
#   TOOLKIT_REPO      a mnemonic-toolkit clone (default /scratch/code/shibboleth/mnemonic-toolkit)
#   TOOLKIT_LINT_REV  lint this toolkit commit's chapter instead of the pin in
#                     ci/toolkit-manual.rev (the toolkit branch head, plan step 9);
#                     the pin's first-parent check is then skipped
#   MR_BITCOIN_BIN    a Bitcoin Core bin directory for the regtest rows (default:
#                     the nix Core 31.1 below; /usr/bin and /usr/local/bin hold
#                     Bitcoin Satellite v0.2.4 on this machine, which every Core
#                     row refuses, papercuts 2026-10-07)
#
# Steps (each PASS, FAIL, OWED or SKIP; OWED = an item the build still owes,
# such as a plan row not written yet; SKIP = a step that does not apply here):
#    1 toolchain (Rust 1.85.0's cargo and clippy first on PATH, cargo-nextest)
#    2 cargo nextest run --locked --workspace --all-targets --all-features
#      --no-fail-fast, captured once to a file, then grepped
#    3 the plan's rows (§5's gate-rows table, between its markers): ONE nextest
#      run of their exact names (-E 'test(/(^|::)(a|b|...)$/)'), captured once;
#      each row's PASS count must equal its Count; a row no test matches is
#      MISSING (OWED); a short, long or failing count is FAIL
#    4 cargo test --locked --workspace --doc --all-features
#    5 cargo fmt --all --check
#    6 cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
#    7 RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
#      --document-private-items --all-features
#    8 bash ci/repro/vendor-freshness.sh
#    9 the trace job: test_trace_quote_check.py, trace-quote-check.py,
#      test_trace_runs_check.py, trace-runs-check.py (python3 -I)
#   10 the W-14 stage 2 ledger lines still owed: "test not found: w14s2_" lines
#      in scripts/trace-runs-allowlist.txt and the 11 entries spec PR 119 added
#      to scripts/trace-quote-allowlist.txt (OWED while any is left)
#   11 the coverage map: every quote occurs in the spec (whitespace collapsed,
#      \" read as "), every row name in its third column occurs in the plan,
#      every "step <n>" names a plan step
#   12 the plan: every row of TRACE's "W-14, stage 2" section above its
#      *Typed results* sub-block is in the gate's row list, the list's names
#      are unique, every «…» quote of the plan occurs in the spec or in TRACE,
#      and the plan's tests-that-change table equals spec §11.2's list (names,
#      files, tags) with each test's steps the ones its tags give
#   13 CI's decide job: run-decision-test.sh, shared-ci.sha256,
#      code-docs-check.test.sh, code-docs-check.sh, pr-merge-check.test.sh
#   14 the toolkit manual lint of the mr chapter, as CI's manual-mr job runs it
#      (the pin on toolkit master's first-parent history; lint.sh unmodified,
#      the mr lines of cli-subcommands.list only, markdownlint, cspell and
#      lychee off PATH as on the CI runners)
#   15 the regtest rows: bash scripts/regtest-spend/run.sh <Core bin dir>, the
#      bin dir's bitcoind first checked to be Bitcoin Core
#   16 probe P3 (architect w14s2-freeze, MD-3 (c)), plan time only: while
#      crates/ is the spec base's (dd7cf5c7), one detached worktree of HEAD
#      under the log dir is patched with Build impact (15) as MD-3 (b) reads it
#      and its suite run once (its own target dir) against step 2's run as the
#      control; PASS when the failures beyond the control are exactly
#      jf4_items::jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each.
#      SKIP once crates/ has moved (the build's own suite supersedes it)
#
# Exit: 0 every step run PASS (or SKIP); 3 no FAIL but at least one OWED;
# 1 any FAIL.
#
# What it does NOT cover: whether a row's test asserts what its TRACE Rule
# cell and the plan say (a reviewer reads the tests); the mutants (plan §5,
# run by hand at each GREEN); that a RED commit's rows fail for the reason the
# plan gives; that a golden commit's new values are the spec's (the plan's D5
# check, run by hand); CI's Windows and macOS jobs; the toolkit repository's
# own CI (its manual workflow's audit, flag-lint mutation test and PDF/HTML
# builds); printed text in the toolkit chapter (its lint checks flags only);
# the API stub (scripts/api-stub-check.sh, the typed-results PR's); the
# FOLLOWUPS statuses (plan step 10 greps them); and step 16 once the build
# has changed crates/.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

TC="$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin"
export PATH="$TC:$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/scratch/cache/w14-stage2-build-target}"
export CARGO_TERM_COLOR=never
export MR_REQUIRE_TOOLS=1
export MR_REQUIRE_SHELLS="${MR_REQUIRE_SHELLS:-fish,zsh}"
LOG="${GATE_LOG_DIR:-$CARGO_TARGET_DIR/plan-gate-w14-stage2}"
PLAN="${GATE_PLAN:-design/PLAN_build_w14-stage2.md}"
COV="${GATE_COVERAGE:-design/PLAN_build_w14-stage2-coverage.tsv}"
SPEC=design/SPEC_refugium_mr1.md
TRACE=design/TRACE_mr_v0_1.md
TOOLKIT_REPO="${TOOLKIT_REPO:-/scratch/code/shibboleth/mnemonic-toolkit}"
NIX_CORE=/nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin
SPEC_BASE=dd7cf5c7
mkdir -p "$LOG" || exit 1

declare -a RESULTS=()
fails=0
oweds=0
suite_ran=""
record() { # status step detail
    RESULTS+=("$(printf '%-5s %2s  %s' "$1" "$2" "$3")")
    case $1 in FAIL) fails=$((fails + 1)) ;; OWED) oweds=$((oweds + 1)) ;; esac
    printf '[gate] %s %s: %s\n' "$1" "$2" "$3"
}
want() { # step -> 0 when the step is to run
    [ -z "${GATE_STEPS:-}" ] && return 0
    case ",${GATE_STEPS}," in *",$1,"*) return 0 ;; esac
    return 1
}
run_to() { # logfile cmd... -> the command's exit code; output captured once
    local f=$1; shift
    "$@" >"$f" 2>&1
}
failed_tests() { # nextest log -> the names of its failing tests, sorted
    grep -E '^ +(FAIL|SIGSEGV|SIGABRT|TIMEOUT|LEAK) \[' "$1" |
        sed -E 's/^ +[A-Z]+ \[[^]]*\] (\( *[0-9]+\/[0-9]+\) )?//' | sort -u
}

# ---- 1. toolchain -------------------------------------------------------------
if want 1; then
    v=$(cargo clippy --version 2>&1)
    n=$(cargo nextest --version 2>&1 | head -1)
    if [ "$v" = "clippy 0.1.85 (4d91de4e48 2025-02-17)" ] && [[ $n == cargo-nextest* ]]; then
        record PASS 1 "$v; $n"
    else
        record FAIL 1 "toolchain: '$v' / '$n' (want clippy 0.1.85 (4d91de4e48 2025-02-17) and cargo-nextest)"
    fi
fi

# ---- 2. the whole suite, captured once ------------------------------------------
if want 2; then
    run_to "$LOG/nextest.log" cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast
    rc=$?
    suite_ran=yes
    sum=$(grep -E '^ +Summary \[' "$LOG/nextest.log" | tail -1 | sed -E 's/^ +//')
    if [ $rc -eq 0 ] && [ -n "$sum" ] && ! grep -qE '[0-9]+ failed' <<<"$sum"; then
        record PASS 2 "$sum"
    else
        bad=$(failed_tests "$LOG/nextest.log" | head -20)
        record FAIL 2 "exit $rc; ${sum:-no Summary line}; $(tr '\n' ';' <<<"$bad")"
    fi
fi

# ---- 3. the plan's rows by exact name, one run, captured once --------------------
rows_of_plan() { # -> "name count" per line, from the plan's gate-rows table
    sed -n '/<!-- gate-rows-begin -->/,/<!-- gate-rows-end -->/p' "$PLAN" |
        sed -nE 's/^\| `([A-Za-z0-9_]+)` \| [^|]+ \| [^|]+ \| ([0-9]+) \|$/\1 \2/p'
}
if want 3; then
    mapfile -t ROWS < <(rows_of_plan)
    if [ ${#ROWS[@]} -eq 0 ]; then
        record FAIL 3 "no rows read from $PLAN's gate-rows table"
    else
        names=$(printf '%s\n' "${ROWS[@]}" | cut -d' ' -f1 | paste -sd'|')
        run_to "$LOG/rows.log" cargo nextest run --locked --workspace --all-targets --all-features \
            --no-fail-fast --no-tests=pass -E "test(/(^|::)($names)\$/)"
        missing=() ; bad=() ; ok=0
        for r in "${ROWS[@]}"; do
            name=${r% *}; count=${r#* }
            p=$(grep -E "^ +PASS \[" "$LOG/rows.log" | grep -cE "[ :]${name}\$")
            f=$(grep -E "^ +(FAIL|SIGSEGV|SIGABRT|TIMEOUT|LEAK) \[" "$LOG/rows.log" | grep -E "[ :]${name}\$" | sed -E 's/^ +[A-Z]+ \[[^]]*\] (\( *[0-9]+\/[0-9]+\) )?//' | sort -u | wc -l)
            if [ "$p" -eq 0 ] && [ "$f" -eq 0 ]; then
                missing+=("$name")
            elif [ "$f" -ne 0 ] || [ "$p" -ne "$count" ]; then
                bad+=("$name (want $count PASS, got $p PASS, $f FAIL)")
            else
                ok=$((ok + 1))
            fi
        done
        detail="${#ROWS[@]} rows: $ok PASS at their counts"
        [ ${#bad[@]} -gt 0 ] && record FAIL 3 "$detail; FAIL: $(printf '%s; ' "${bad[@]}")"
        if [ ${#missing[@]} -gt 0 ]; then
            record OWED 3 "$detail; ${#missing[@]} MISSING: $(printf '%s ' "${missing[@]}")"
        elif [ ${#bad[@]} -eq 0 ]; then
            record PASS 3 "$detail"
        fi
    fi
fi

# ---- 4-8. doc tests, fmt, clippy, rustdoc, vendor ----------------------------------
if want 4; then
    if run_to "$LOG/doctest.log" cargo test --locked --workspace --doc --all-features; then
        record PASS 4 "doc tests: $(grep -E '^test result:' "$LOG/doctest.log" | awk '{p+=$4; f+=$6} END {print p" passed, "f" failed"}')"
    else record FAIL 4 "cargo test --doc: see $LOG/doctest.log"; fi
fi
if want 5; then
    if run_to "$LOG/fmt.log" cargo fmt --all --check; then record PASS 5 "cargo fmt --check"
    else record FAIL 5 "cargo fmt --check: see $LOG/fmt.log"; fi
fi
if want 6; then
    if run_to "$LOG/clippy.log" cargo clippy --locked --workspace --all-targets --all-features -- -D warnings; then
        record PASS 6 "cargo clippy -D warnings"
    else record FAIL 6 "cargo clippy: $(grep -m1 -E '^(error|warning)' "$LOG/clippy.log")"; fi
fi
if want 7; then
    if RUSTDOCFLAGS="-D warnings" run_to "$LOG/doc.log" cargo doc --locked --workspace --no-deps --document-private-items --all-features; then
        record PASS 7 "cargo doc -D warnings"
    else record FAIL 7 "cargo doc: $(grep -m1 -E '^(error|warning)' "$LOG/doc.log")"; fi
fi
if want 8; then
    if run_to "$LOG/vendor.log" bash ci/repro/vendor-freshness.sh; then record PASS 8 "vendor-freshness: $(tail -1 "$LOG/vendor.log")"
    else record FAIL 8 "vendor-freshness: $(tail -1 "$LOG/vendor.log")"; fi
fi

# ---- 9. the trace job --------------------------------------------------------------
if want 9; then
    t9=()
    for s in test_trace_quote_check.py trace-quote-check.py test_trace_runs_check.py trace-runs-check.py; do
        if run_to "$LOG/$s.log" python3 -I "scripts/$s"; then t9+=("$s ok")
        else t9+=("$s FAILED: $(tail -1 "$LOG/$s.log")"); fi
    done
    if printf '%s\n' "${t9[@]}" | grep -q FAILED; then record FAIL 9 "$(printf '%s; ' "${t9[@]}")"
    else record PASS 9 "$(tail -1 "$LOG/trace-quote-check.py.log" | cut -c1-120)…; $(tail -1 "$LOG/trace-runs-check.py.log" | cut -c1-90)…"; fi
fi

# ---- 10. the W-14 stage 2 ledger lines still owed --------------------------------------
QUOTE_OWED='fi_create_root_t6_no_role_form|fi_shapes_file_template_or_preset_blocks|m10a_kit_helper_all_mk1|m13a_create_flag_role|m13a_create_preset_default_delta|m13a_create_preset_menu_privacy|m13a_create_suggest_delta_default|m9_guard_dates_9min|p13s_move_step2_helper_runs|pr43_remint_heir_card_modes|w14s1_hdr_horizon_vectors'
if want 10; then
    nr=$(grep -c '"test not found: w14s2_' scripts/trace-runs-allowlist.txt)
    nq=$(grep -cE "^\[\"($QUOTE_OWED)\", " scripts/trace-quote-allowlist.txt)
    if [ "$nr" -eq 0 ] && [ "$nq" -eq 0 ]; then record PASS 10 "no W-14 stage 2 owed line left"
    else record OWED 10 "$nr owed \"test not found: w14s2_\" lines in scripts/trace-runs-allowlist.txt; $nq of spec PR 119's 11 entries in scripts/trace-quote-allowlist.txt"; fi
fi

# ---- 11, 12. the coverage map and the plan (one Python check each) ---------------------
if want 11; then
    out=$(python3 -I - "$SPEC" "$PLAN" "$COV" <<'PY'
import re, sys
spec, plan, cov = (open(p, encoding="utf-8").read() for p in sys.argv[1:4])
norm = lambda t: re.sub(r"\s+", " ", t.replace('\\"', '"')).strip()
spec_n = norm(spec)
steps = set(re.findall(r"^### Step ([0-9]+)\b", plan, re.M))
names = set(re.findall(r"\b[a-z0-9]+(?:_[a-z0-9]+)+\b", plan))
lines = cov.rstrip("\n").split("\n")
bad, kinds = [], {"row": 0, "covered by": 0, "step": 0, "not this plan's": 0}
if lines[0] != "quote\tsection\trow or owner":
    bad.append("header line is not 'quote<TAB>section<TAB>row or owner'")
for i, l in enumerate(lines[1:], 2):
    f = l.split("\t")
    if len(f) != 3 or not all(x.strip() for x in f):
        bad.append(f"line {i}: not three non-empty fields"); continue
    q, _, t = f
    if norm(q) not in spec_n:
        bad.append(f"line {i}: quote not in the spec: {q[:70]!r}")
    if "E61" in q:
        bad.append(f"line {i}: a quote holding the provisional erratum number, which step 0 renumbers")
    if t.startswith("not this plan's: "):
        kinds["not this plan's"] += 1; continue
    m = re.match(r"step ([0-9]+)\b", t)
    if m:
        kinds["step"] += 1
        if m.group(1) not in steps:
            bad.append(f"line {i}: names step {m.group(1)}, which the plan does not have")
    elif t.startswith("covered by "):
        kinds["covered by"] += 1
    else:
        kinds["row"] += 1
    refs = re.findall(r"\b[a-z0-9]+(?:_[a-z0-9]+)+\b", t)
    if not m and not refs:
        bad.append(f"line {i}: names no row: {t[:70]!r}")
    for r in refs:
        if r not in names:
            bad.append(f"line {i}: row {r} is not in the plan")
print(f"{len(lines) - 1} entries: " + ", ".join(f"{v} {k}" for k, v in kinds.items()))
for b in bad:
    print("BAD " + b)
sys.exit(1 if bad else 0)
PY
)
    rc=$?
    if [ $rc -eq 0 ]; then record PASS 11 "coverage map: $out"
    else record FAIL 11 "coverage map: $(tr '\n' ';' <<<"$out")"; fi
fi
if want 12; then
    out=$(python3 -I - "$SPEC" "$TRACE" "$PLAN" <<'PY'
import re, sys
spec, trace, plan = (open(p, encoding="utf-8").read() for p in sys.argv[1:4])
norm = lambda t: re.sub(r"\s+", " ", t.replace('\\"', '"')).strip()
spec_n, trace_n = norm(spec), norm(trace)
bad = []
# TRACE's stage 2 rows, above the Typed results sub-block (owed to the typed-results PR).
sec = re.search(r"^## W-14, stage 2: roles, refuges and timelocks \(spec\)\n(.*?)(?=^## )", trace, re.M | re.S)
trows = []
if not sec:
    bad.append("TRACE has no section 'W-14, stage 2: roles, refuges and timelocks (spec)'")
else:
    body = sec.group(1).split("\n**Typed results**")[0]
    for l in body.split("\n"):
        m = re.search(r"\| ([a-z0-9]+(?:_[a-z0-9]+)+) \|[^|]*\|$", l)
        if l.startswith("| §") and m:
            trows.append(m.group(1))
blk = re.search(r"<!-- gate-rows-begin -->(.*?)<!-- gate-rows-end -->", plan, re.S)
gate = re.findall(r"^\| `([A-Za-z0-9_]+)` \|", blk.group(1), re.M) if blk else []
if not gate:
    bad.append("the plan has no gate-rows table")
dups = sorted({g for g in gate if gate.count(g) > 1})
if dups:
    bad.append("rows listed twice: " + " ".join(dups))
for r in trows:
    if r not in gate:
        bad.append(f"TRACE row {r} is not in the plan's gate-rows table")
quotes = re.findall(r"«(.*?)»", plan, re.S)
miss = [q for q in quotes if norm(q) and norm(q) not in spec_n and norm(q) not in trace_n]
for q in miss:
    bad.append(f"«…» quote in neither the spec nor TRACE: {norm(q)[:80]!r}")
# The tests that change: the plan's table against spec §11.2's list.
s = spec[spec.index("### 11.2 Stage 2"):]
s = s[s.index("**Tests that change**"):s.index("**Red by design at this PR's head**")]
want = {}
for line in s.split("\n"):
    m = re.match(r"^- `([a-z0-9_]+)`: (.*)$", line)
    if m:
        for t, tags in re.findall(r"`([A-Za-z0-9_]+)` \(([a-z0-9, ]+)(?:;[^)]*)?\)", m.group(2)):
            want[t] = (m.group(1), tags.replace(" ", ""))
tb = re.search(r"<!-- tests-begin -->(.*?)<!-- tests-end -->", plan, re.S)
got = {}
step_of = {"d": "1", "b": "1", "k": "3", "c2": "4", "p": "5", "r3": "8"}
for l in (tb.group(1).split("\n") if tb else []):
    m = re.match(r"^\| `([A-Za-z0-9_]+)` \| `([a-z0-9_]+)` \| ([a-z0-9,]+) \| ([0-9, ]+) \|", l)
    if not m:
        continue
    t, f, tags, steps = m.groups()
    if t in got:
        bad.append(f"tests table lists {t} twice")
    got[t] = (f, tags)
    st = {x.strip() for x in steps.split(",")}
    need = {step_of[g] for g in tags.split(",") if g in step_of}
    if not need <= st:
        bad.append(f"tests table: {t} ({tags}) lacks step(s) {sorted(need - st)}")
    if "t2" in tags.split(",") and not st - need:
        bad.append(f"tests table: {t} (t2) names no step for its t2 text")
    if not st <= {"1", "2", "3", "4", "5", "6", "7", "8"}:
        bad.append(f"tests table: {t} names a step that changes no test: {sorted(st)}")
if not tb:
    bad.append("the plan has no tests table")
for t in sorted(set(want) - set(got)):
    bad.append(f"spec §11.2 test {t} is not in the plan's tests table")
for t in sorted(set(got) - set(want)):
    bad.append(f"tests table test {t} is not in spec §11.2's list")
for t in sorted(set(want) & set(got)):
    if want[t] != got[t]:
        bad.append(f"tests table {t}: {got[t]} but §11.2 gives {want[t]}")
files = {f for f, _ in want.values()}
print(f"{len(trows)} TRACE W14S2 rows, all in the gate's {len(gate)} rows; {len(quotes)} «…» quotes, {len(quotes) - len(miss)} found; tests table {len(got)} = §11.2's {len(want)} in {len(files)} files"
      if not bad else f"{len(trows)} TRACE W14S2 rows, {len(gate)} gate rows, {len(quotes)} quotes, tests {len(got)}/{len(want)}")
for b in bad:
    print("BAD " + b)
sys.exit(1 if bad else 0)
PY
)
    rc=$?
    if [ $rc -eq 0 ]; then record PASS 12 "plan: $out"
    else record FAIL 12 "plan: $(tr '\n' ';' <<<"$out")"; fi
fi

# ---- 13. CI's decide job ---------------------------------------------------------------
if want 13; then
    t13=()
    run_to "$LOG/run-decision-test.log" bash ci/run-decision-test.sh || t13+=("run-decision-test.sh")
    run_to "$LOG/shared-ci.log" sha256sum --check --strict ci/shared-ci.sha256 || t13+=("shared-ci.sha256")
    run_to "$LOG/code-docs-test.log" bash ci/code-docs-check.test.sh || t13+=("code-docs-check.test.sh")
    run_to "$LOG/code-docs.log" bash ci/code-docs-check.sh || t13+=("code-docs-check.sh: $(tail -1 "$LOG/code-docs.log")")
    run_to "$LOG/pr-merge-test.log" bash scripts/pr-merge-check.test.sh || t13+=("pr-merge-check.test.sh")
    if [ ${#t13[@]} -eq 0 ]; then record PASS 13 "decide job: 5 checks"
    else record FAIL 13 "decide job: $(printf '%s; ' "${t13[@]}")"; fi
fi

# ---- 14. the toolkit manual lint of the mr chapter (CI's manual-mr) --------------------------
if want 14; then
    pin=$(grep -vE '^[[:space:]]*(#|$)' ci/toolkit-manual.rev)
    rev=${TOOLKIT_LINT_REV:-$pin}
    why=""
    if ! [[ $pin =~ ^[0-9a-f]{40}$ ]]; then why="ci/toolkit-manual.rev holds no 40-hex sha: '$pin'"
    elif ! git -C "$TOOLKIT_REPO" fetch -q origin 2>"$LOG/toolkit-fetch.log"; then why="git fetch in $TOOLKIT_REPO failed"
    elif [ -z "${TOOLKIT_LINT_REV:-}" ]; then
        git -C "$TOOLKIT_REPO" rev-list --first-parent origin/master >"$LOG/toolkit-first-parent.txt"
        grep -qxF -- "$pin" "$LOG/toolkit-first-parent.txt" || why="the pin $pin is not on toolkit master's first-parent history"
    fi
    if [ -z "$why" ]; then
        tk="$LOG/toolkit-$rev"
        [ -e "$tk" ] && rm -r -- "$tk"
        mkdir -p "$tk/tests"
        if ! git -C "$TOOLKIT_REPO" archive "$rev" docs/manual | tar -x -C "$tk"; then why="git archive $rev docs/manual failed"
        elif ! run_to "$LOG/build-mr.log" cargo build --locked --bin mr; then why="cargo build --bin mr failed"
        else
            manual="$tk/docs/manual"
            cp -R "$manual/tests/." "$tk/tests/"
            grep -E '^mr( |$)' "$manual/tests/cli-subcommands.list" >"$tk/tests/cli-subcommands.list"
            # CI's runners have no markdownlint, cspell or lychee: keep them off PATH.
            lint_path="$TC:/usr/local/bin:/usr/bin:/bin"
            env PATH="$lint_path" bash "$manual/tests/lint.sh" SRC_DIR="$manual/src" TESTS_DIR="$tk/tests" \
                MNEMONIC_BIN=true MD_BIN=true MS_BIN=true MK_BIN=true MR_BIN="$CARGO_TARGET_DIR/debug/mr" \
                >"$LOG/toolkit-lint.log" 2>&1
            lrc=$?
            if [ $lrc -ne 0 ]; then why="lint.sh exit $lrc: $(grep -m1 'FAIL' "$LOG/toolkit-lint.log")"
            elif grep -q 'MR_BIN unset' "$LOG/toolkit-lint.log"; then why="the lint skipped the mr lines (MR_BIN unset)"
            fi
        fi
        rm -r -- "$tk"
    fi
    if [ -z "$why" ]; then record PASS 14 "toolkit manual lint of the mr chapter at ${rev:0:8}$([ -n "${TOOLKIT_LINT_REV:-}" ] && echo ' (TOOLKIT_LINT_REV)')"
    else record FAIL 14 "toolkit manual lint: $why"; fi
fi

# ---- 15. the regtest rows ------------------------------------------------------------------
if want 15; then
    bin=${MR_BITCOIN_BIN:-$NIX_CORE}
    ver=$("$bin/bitcoind" -version 2>/dev/null | head -1)
    if [[ $ver != "Bitcoin Core"* ]]; then
        record FAIL 15 "no Bitcoin Core at $bin (bitcoind -version: '${ver:-none}'); set MR_BITCOIN_BIN"
    else
        run_to "$LOG/regtest.log" bash scripts/regtest-spend/run.sh "$bin"
        rc=$?
        sum=$(grep -E '^ +Summary \[' "$LOG/regtest.log" | tail -1 | sed -E 's/^ +//')
        if [ $rc -eq 0 ]; then record PASS 15 "regtest ($ver): $sum"
        else record FAIL 15 "regtest exit $rc ($ver): ${sum:-see $LOG/regtest.log}"; fi
    fi
fi

# ---- 16. probe P3, plan time only -------------------------------------------------------------
if want 16; then
    if ! git diff --quiet "$SPEC_BASE" HEAD -- crates/; then
        record SKIP 16 "P3: crates/ has moved from $SPEC_BASE (the build's own suite supersedes the probe)"
    elif [ -z "$suite_ran" ]; then
        record FAIL 16 "P3 needs step 2's run of this head as its control: run it with step 2"
    elif [ "$(failed_tests "$LOG/nextest.log" | wc -l)" -ne 0 ]; then
        record FAIL 16 "P3: the control (step 2) has failures; fix them first"
    else
        wt="$LOG/p3-wt"; tgt="$LOG/p3-target"
        git worktree remove --force "$wt" 2>/dev/null
        [ -e "$wt" ] && rm -r -- "$wt"
        if ! git worktree add -q --detach "$wt" HEAD 2>"$LOG/p3-worktree.log"; then
            record FAIL 16 "P3: git worktree add failed: $(tail -1 "$LOG/p3-worktree.log")"
        elif ! python3 -I - "$wt" >"$LOG/p3-patch.log" 2>&1 <<'PY'
# Build impact (15) as MD-3 (b) reads it (architect w14s2-freeze, "P3 re-run"):
# guard::Unengraved gains one_seed_card, set by create from the card's seats
# (every seat's KitCard::seat_seed equal); guard.rs' item and kits.rs' "for
# seed <L>" line drop --seeds on such a card, and guard.rs prints no words
# prefix before that item; the Δ line's condition is fold r3's; the four other
# literals keep their text (false) and jf4's is the one-seed card (true).
import sys
root = sys.argv[1]
EDITS = [
 ("crates/mr-codec/src/guard.rs",
  "    pub extra_plate_seeds: Vec<char>,\n",
  "    pub extra_plate_seeds: Vec<char>,\n    /// P3 probe: every seat's seed is one seed.\n    pub one_seed_card: bool,\n"),
 ("crates/mr-codec/src/guard.rs",
  "    for l in &u.extra_plate_seeds {\n        if u.root {\n            out.push(crate::error::WORDS_PREFIX.to_owned());\n        }\n        out.push(format!(\n            \"run {v} --seeds \\\"EVERY_SEED_BUT_{l}\\\" --keys {EXTRA_PLATE_VALUES}` before storing \\\n",
  "    for l in &u.extra_plate_seeds {\n        if u.root && !u.one_seed_card {\n            out.push(crate::error::WORDS_PREFIX.to_owned());\n        }\n        let seeds_arg = if u.one_seed_card { String::new() } else { format!(\" --seeds \\\"EVERY_SEED_BUT_{l}\\\"\") };\n        out.push(format!(\n            \"run {v}{seeds_arg} --keys {EXTRA_PLATE_VALUES}` before storing \\\n"),
 ("crates/mr-codec/src/kits.rs",
  "        prints.push(format!(\n            \"for seed {l}: run `mr verify {} --network {} --seeds \\\"{}\\\" --keys {}` before storing them ({}), and check each seat it prints against the plate's label\",\n            crate::guard::CARD_PLACEHOLDER,\n            card.network,\n            others.join(\",\"),\n",
  "        let one_seed_card = (0..card.seats.len()).all(|i| card.seat_seed(i as u8) == card.seat_seed(0));\n        let seeds_arg = if one_seed_card { String::new() } else { format!(\" --seeds \\\"{}\\\"\", others.join(\",\")) };\n        prints.push(format!(\n            \"for seed {l}: run `mr verify {} --network {}{} --keys {}` before storing them ({}), and check each seat it prints against the plate's label\",\n            crate::guard::CARD_PLACEHOLDER,\n            card.network,\n            seeds_arg,\n"),
 ("crates/mr-codec/src/app/create.rs",
  "    if preset.is_some() && a.delta_blocks.is_none() {\n",
  "    if preset.is_some() && a.delta_blocks.is_none() && !spec0.is_some_and(|x| x.delta_blocks.is_some()) {\n"),
 ("crates/mr-codec/src/app/create.rs",
  "        extra_plate_seeds: extra_seeds,\n",
  "        extra_plate_seeds: extra_seeds,\n        one_seed_card: (0..kc.seats.len()).all(|i| kc.seat_seed(i as u8) == kc.seat_seed(0)),\n"),
 ("crates/mr-cli/tests/fi8_checklist.rs", "        extra_plate_seeds: vec!['B'],\n", "        extra_plate_seeds: vec!['B'],\n        one_seed_card: false,\n"),
 ("crates/mr-codec/tests/m9_guard.rs", "        extra_plate_seeds: extra,\n", "        extra_plate_seeds: extra,\n        one_seed_card: false,\n"),
 ("crates/mr-codec/tests/pr41_build.rs", "        extra_plate_seeds: Vec::new(),\n", "        extra_plate_seeds: Vec::new(),\n        one_seed_card: false,\n"),
 ("crates/mr-codec/tests/jf_items.rs", "        extra_plate_seeds: vec!['B'],\n", "        extra_plate_seeds: vec!['B'],\n        one_seed_card: false,\n"),
 ("crates/mr-cli/tests/jf4_items.rs", "        extra_plate_seeds: vec!['A'],\n", "        extra_plate_seeds: vec!['A'],\n        one_seed_card: true,\n"),
]
for path, old, new in EDITS:
    p = f"{root}/{path}"
    t = open(p, encoding="utf-8").read()
    n = t.count(old)
    if n != 1:
        sys.exit(f"P3 patch: anchor occurs {n} times in {path}: {old[:60]!r}")
    open(p, "w", encoding="utf-8").write(t.replace(old, new, 1))
    print(f"patched {path}")
PY
        then
            record FAIL 16 "P3: the patch did not apply: $(tail -1 "$LOG/p3-patch.log")"
        else
            (cd "$wt" && CARGO_TARGET_DIR="$tgt" cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast) >"$LOG/p3-nextest.log" 2>&1
            sum=$(grep -E '^ +Summary \[' "$LOG/p3-nextest.log" | tail -1 | sed -E 's/^ +//')
            failed_tests "$LOG/nextest.log" >"$LOG/p3-control-fails.txt"
            failed_tests "$LOG/p3-nextest.log" >"$LOG/p3-probe-fails.txt"
            extra=$(comm -13 "$LOG/p3-control-fails.txt" "$LOG/p3-probe-fails.txt")
            expect="mr-cli::cli_tests jf4_items::jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each"
            if [ -z "$sum" ]; then record FAIL 16 "P3: the probe's suite did not run (see $LOG/p3-nextest.log)"
            elif [ "$extra" = "$expect" ]; then record PASS 16 "P3: ${sum}; beyond the control: only the jf4 test (§11.2's list unchanged)"
            else record FAIL 16 "P3: ${sum}; beyond the control: $(tr '\n' ';' <<<"${extra:-none}") (want only the jf4 test)"; fi
        fi
        git worktree remove --force "$wt" 2>/dev/null
        [ -e "$wt" ] && rm -r -- "$wt"
        [ -e "$tgt" ] && rm -r -- "$tgt"
    fi
fi

# ---- summary ---------------------------------------------------------------------------------
echo
echo "== plan-gate-w14-stage2 summary ($(git rev-parse --short HEAD); logs in $LOG)"
printf '%s\n' "${RESULTS[@]}"
echo "NOT COVERED: whether each row's test asserts its TRACE Rule cell and the plan's text (review); the mutants (plan §5, by hand); a RED's rows failing for the plan's reason; a golden commit's values being the spec's (plan D5, by hand); CI's Windows and macOS jobs; the toolkit's own CI; printed text in the toolkit chapter; the API stub (typed-results PR); FOLLOWUPS statuses (plan step 10); step 16 once crates/ moves."
if [ $fails -gt 0 ]; then echo "RESULT: FAIL ($fails failed, $oweds owed)"; exit 1; fi
if [ $oweds -gt 0 ]; then echo "RESULT: OWED ($oweds steps owe build work; nothing failed)"; exit 3; fi
echo "RESULT: PASS"; exit 0
