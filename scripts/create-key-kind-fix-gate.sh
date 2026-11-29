#!/usr/bin/env bash
# scripts/create-key-kind-fix-gate.sh -- gate for design/FIX_create_key_kind.md
# (xr item U: `create` refuses a `--keys`, `--keys-file` or `--hot-key` key of the
# other network's kind). Author: Claude Opus 5.5 (claude-opus-5-5).
#
# Stages (no argument runs spec cli rows trace; `pre` is run by name, on master):
#   pre    the master state: every OLD spec text the FIX replaces is present once,
#          no NEW text and no errata E87 yet.
#   spec   the spec delta applied: every NEW text present once (S1-S3), the OLD
#          S2/S3 forms gone, errata E87 present, TRACE's XRKK section holds the
#          nine row names.
#   cli    builds `mr` (`cargo build --locked --bin mr`, or uses $MR) and runs FIX
#          section 4's signet rows R1 (with its both, control and printed-check
#          legs), R2, R3 and R5, asserting each exit code and stderr's last line.
#          On master R1-R3 FAIL (exit 0) and R5 and the controls PASS.
#   rows   the nine TRACE rows by exact name with nextest; fails unless 9 run and
#          9 pass.
#   trace  python3 scripts/trace-quote-check.py and scripts/trace-runs-check.py.
#   manual-pre | manual-post  (run by name) the toolkit manual's 45-mr.md given in
#          $TOOLKIT_MANUAL: FIX section 8's OLD texts present once (pre, toolkit
#          2e0e3748) or its NEW texts present once (post, the lockstep PR's head).
#
# Does NOT cover: R4 (mainnet) and R6-R9 outside stage `rows` (their fixtures are
# test code); the full suite, clippy, fmt, doc, Windows, macOS and regtest CI jobs;
# the toolkit's own CI for the manual change (FIX section 8; its
# doc-flag-lint mutation self-test) and the ci/toolkit-manual.rev bump; the
# mutation gate; the whole-diff review; whether the texts are the right product
# wording (the architect confirmed them).
#
# Usage: scripts/create-key-kind-fix-gate.sh [pre|spec|cli|rows|trace|manual-pre|manual-post ...]
#   env TOOLKIT_MANUAL=<45-mr.md>   for the manual stages.
#   env MR=/path/to/mr   use this binary for stage cli instead of building one.

set -u
cd "$(dirname "$0")/.." || exit 2
export PATH="$HOME/.cargo/bin:$PATH"
stages="${*:-spec cli rows trace}"
fail=0
has() { case " $stages " in *" $1 "*) return 0;; esac; return 1; }
bad() { echo "FAIL: $*"; fail=1; }
ok() { echo "ok: $*"; }

ROWS="xrkk_keys_other_kind_refused xrkk_keys_file_other_kind_refused xrkk_plate_other_kind_refused xrkk_keys_tpub_on_main_refused xrkk_off_path_before_kind xrkk_hot_key_other_kind_refused xrkk_hot_key_upgrade_unchanged xrkk_hot_seat_key_other_kind xrkk_root_record_key_other_kind"

# ---------------------------------------------------------------- spec texts
textcheck() { # $1 = pre | post
python3 -I - "$1" "$ROWS" <<'PY'
import re, sys
mode, rows = sys.argv[1], sys.argv[2].split()
def norm(s): return re.sub(r"\s+", " ", s)
def read(p): return norm(open(p, encoding="utf-8").read())
spec = read("design/SPEC_refugium_mr1.md")
err = read("design/SPEC_ERRATA_mr_v0_1.md")
trace = read("design/TRACE_mr_v0_1.md")
S1_KEEP = "record whose xpub is not at the path it names is refused first, in every verb (§2, E52 R2-3)."
S1_NEW = "Then, when no key is refused so, `create` refuses (exit 1) a `--keys` or `--keys-file` key, record or plate, whose xpub is of the other network's kind"
S2_OLD = "readings of PRs 45 and 47, item 17). (e) One fingerprint across"
S2_NEW = "readings of PRs 45 and 47, item 17); then, in `create` only, records whose xpub is of the other network's kind, every one named in value order,"
S3_OLD = "the tip check; rounds and keys; the seeds;"
S3_NEW = "the tip check; rounds and keys (the off-path refusal, then a key of the other network's kind, above); the seeds;"
E87 = "## E87 (erratum): xr item U, `create` refuses a key of the other network's kind"
TSEC = "## FIX create key kind: `create` refuses a key of the other network's kind (xr item U)"
bad = 0
def want(text, s, n, what):
    global bad
    c = text.count(s)
    if c != n:
        print(f"FAIL: {what}: found {c}, want {n}"); bad = 1
    else:
        print(f"ok: {what} ({n})")
want(spec, S1_KEEP, 1, "S1 anchor")
if mode == "pre":
    want(spec, S1_NEW, 0, "S1 new absent"); want(spec, S2_OLD, 1, "S2 old"); want(spec, S2_NEW, 0, "S2 new absent")
    want(spec, S3_OLD, 1, "S3 old"); want(spec, S3_NEW, 0, "S3 new absent"); want(err, E87, 0, "E87 absent")
else:
    want(spec, S1_NEW, 1, "S1 new"); want(spec, S2_OLD, 0, "S2 old gone"); want(spec, S2_NEW, 1, "S2 new")
    want(spec, S3_OLD, 0, "S3 old gone"); want(spec, S3_NEW, 1, "S3 new"); want(err, E87, 1, "E87")
    want(trace, TSEC, 1, "TRACE XRKK section")
    if trace.count(TSEC) == 1:
        sec = trace[trace.index(TSEC):]
        nxt = sec.find(" ## ", 1)
        sec = sec[:nxt] if nxt > 0 else sec
        for r in rows:
            want(sec, f"| {r} |", 1, f"TRACE row {r}")
sys.exit(bad)
PY
}
if has pre; then echo "== pre"; textcheck pre || fail=1; fi
if has spec; then echo "== spec"; textcheck post || fail=1; fi

# ---------------------------------------------------------------- manual texts
mancheck() { # $1 = pre | post
python3 -I - "$1" "${TOOLKIT_MANUAL:-}" <<'PY'
import re, sys
mode, path = sys.argv[1], sys.argv[2]
if not path:
    print("FAIL: set TOOLKIT_MANUAL to the toolkit's docs/manual/src/40-cli-reference/45-mr.md"); sys.exit(1)
n = lambda s: re.sub(r"\s+", " ", s)
m = n(open(path, encoding="utf-8").read())
OLD = ["by the typed number its kit line names). When a tie and a seed disagree,",
       "give the hot child's record at <path> ```) and one master fingerprint across the records, not `00000000`."]
NEW = ["When every key is at its seat's path, a key whose xpub is of the other network's kind",
       "in `create`, a record whose xpub is of the other network's kind, ``` `--hot-key` record 5's xpub is for mainnet"]
bad = 0
for q in (OLD if mode == "pre" else NEW):
    c = m.count(n(q))
    print(("ok" if c == 1 else "FAIL") + f": manual {mode} {q[:60]!r} ({c})"); bad |= c != 1
sys.exit(bad)
PY
}
if has manual-pre; then echo "== manual-pre"; mancheck pre || fail=1; fi
if has manual-post; then echo "== manual-post"; mancheck post || fail=1; fi

# ---------------------------------------------------------------- cli rows
REC0='@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ'
REC1='@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn'
X0='@0=[9a6a2580/270028h/1h/0h]xpub6BpwahpMR1UJJULH5h3yvSrvFum7YBQi3TWtLZFL382pzspsSZm1TxPVYzmnxmxJydvzo8bXBp6jECtrF12jcuXLRNgc8HhCPDvrHW73xXv'
X1='@1=[5d388376/270028h/1h/1h]xpub6C1FXXU87otEEYxN7XpUH1KE6Ltr5tf8U3KFGiWyfjZM12FcfTmDhXsECst2spGneeWS2tgTrpN2xivwwbHh7Ft9Dmb7jN37TjYGiwzjRXU'
# The two strings `mk encode --xpub <X1's xpub> --origin-fingerprint 5d388376 --origin-path "m/270028'/1'/1'" --policy-id-stub 0aeaa2ea` prints.
P1='@1=mk1qpn9kwpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqfz9jrccqhdw0x6u65620g08tmhcu86w4a6jz8xu7jhnhvwadt48367l6 mk1qpn9kwpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ejm8vcs9yysfuq6easva0s'
OFF0='@0=[5d388376/270028h/1h/1h]xpub6C1FXXU87otEEYxN7XpUH1KE6Ltr5tf8U3KFGiWyfjZM12FcfTmDhXsECst2spGneeWS2tgTrpN2xivwwbHh7Ft9Dmb7jN37TjYGiwzjRXU'
OFF1='@1=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ'
TAIL=', but `--network` is signet: export each key named again with its signer set to a test network (a tpub, at the same path), then rerun'
T_R1="mr: seat @1: record 2's xpub is for mainnet$TAIL"
T_BOTH="mr: seat @0: record 1's xpub is for mainnet; seat @1: record 2's xpub is for mainnet$TAIL"
T_R3="mr: seat @1: plate 2's xpub is for mainnet$TAIL"
T_R5="mr: seat @0: record 1 is at m/270028'/1'/1', not at this seat's path m/270028'/1'/0'; seat @1: record 2 is at m/270028'/1'/0', not at this seat's path m/270028'/1'/1'; see \"If a seat's key is in doubt\" in \`mr --help\`"

if has cli; then
  echo "== cli"
  if [ -z "${MR:-}" ]; then
    nice -n 19 cargo build --locked -j 4 --bin mr >/dev/null 2>&1 || { bad "cargo build"; }
    MR=target/debug/mr
  fi
  echo "mr: $("$MR" --version)"
  work=$(mktemp -d "${TMPDIR:-/tmp}/ckk-gate.XXXXXX")
  base=(--network signet create --template-preset owner-heir --preset none --height 324700 --time 1790985704 --seat-map B,P --role owner=creator:B --role heir=heir:P --no-other-cards-on-these-paths)
  row() { # name want-exit want-last-line args...
    local name=$1 wexit=$2 wline=$3; shift 3
    "$MR" "${base[@]}" "$@" >"$work/$name.out" 2>"$work/$name.err" </dev/null
    local e=$? last; last=$(tail -n 1 "$work/$name.err")
    if [ "$e" != "$wexit" ]; then bad "$name: exit $e, want $wexit (last: ${last:0:160})"; return; fi
    if [ -n "$wline" ] && [ "$last" != "$wline" ]; then bad "$name: last stderr line ${last:0:200}"; return; fi
    if [ "$wexit" = 1 ] && grep -q "mk encode" "$work/$name.out"; then bad "$name: refused run printed an mk encode line"; return; fi
    ok "$name (exit $e)"
  }
  row R1 1 "$T_R1" --keys "$REC0" "$X1"
  row R1-both 1 "$T_BOTH" --keys "$X0" "$X1"
  row R1-control 0 "" --keys "$REC0" "$REC1"
  printf '%s\n%s\n' "$REC0" "$X1" >"$work/keys.txt"
  row R2 1 "$T_R1" --keys-file "$work/keys.txt"
  row R3 1 "$T_R3" --keys "$REC0" "$P1"
  row R5 1 "$T_R5" --keys "$OFF0" "$OFF1"
  # R1's printed-check leg: the control's seat-key line for seat @1, run as printed.
  line=$(grep -m1 "seat key: seat @1 (letter P)" "$work/R1-control.out" | sed 's/^ *//')
  z=$(printf 'zebra %.0s' $(seq 24)); z=${z% }
  if [ -n "$line" ] && "$MR" verify --network signet --seeds "$z" --seat-lines "$line" >"$work/v.out" 2>&1 \
     && grep -q "verify: passed for the seeds these lines name" "$work/v.out"; then
    ok "R1-printed-check"
  else
    bad "R1-printed-check: $(tail -n 1 "$work/v.out" 2>/dev/null | cut -c1-160)"
  fi
  rm -rf "$work"
fi

# ---------------------------------------------------------------- named rows
if has rows; then
  echo "== rows"
  re=$(echo "$ROWS" | tr ' ' '|')
  log=$(mktemp "${TMPDIR:-/tmp}/ckk-rows.XXXXXX")
  nice -n 19 cargo nextest run --locked -j 4 -p mr-cli --test cli_tests --no-fail-fast \
    -E "test(/(^|::)($re)\$/)" >"$log" 2>&1
  summ=$(grep -E "Summary" "$log" | tail -n 1)
  echo "$summ"
  case "$summ" in *" 9 tests run: 9 passed"*) ok "9 rows" ;; *) bad "rows: want 9 run, 9 passed" ;; esac
  rm -f "$log"
fi

# ---------------------------------------------------------------- trace
if has trace; then
  echo "== trace"
  python3 scripts/trace-quote-check.py >/dev/null 2>&1 && ok "trace-quote-check" || bad "trace-quote-check"
  python3 scripts/trace-runs-check.py >/dev/null 2>&1 && ok "trace-runs-check" || bad "trace-runs-check"
fi

echo "gate: $([ $fail = 0 ] && echo PASS || echo FAIL)"
exit $fail
