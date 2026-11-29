#!/usr/bin/env bash
# scripts/kitday-followups-fix-gate.sh -- gate for design/FIX_kitday_followups.md (the kit-day
# FOLLOWUPS burndown: the 22 live owner=sitting-kit-day lines after mr#225/#228).
# Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-24.
#
# Stages (no argument runs docs code rows changed trace kitday; `pre`, `manual` and `mutants` run
# by name):
#   pre      the base state (mr master be89efb3e or later, before the build): every OLD text of
#            design/FIX_kitday_followups_texts.py is present once in its file and its NEW text absent;
#            none of the seven new row names is a `fn` under crates/; no .config/nextest.toml; the
#            code markers of `code` absent; design/FIX_kitday_followups_tests.diff and _code.diff each apply (`git apply --check`).
#   docs     every OLD text gone and every NEW text present once (spec, TRACE, plan, kit-day plan gate);
#            each new K13 row once in the spec and its 4-cell copy once in TRACE_mr_sitting.md.
#   code     the code markers: emulator.rs MAX_CONNECTIONS = 8, no `turns`, the 8,192 test on the
#            empty line's end; kit.rs catch_signals() in kit_write, kit_wipe, erase_sealed and the
#            ST-KIT-14 text, ready() through wipe::ram_dir with an empty value as not set; wipe.rs
#            ram_dir, device_text, st_end_17(.., device); session.rs own_backup_set at both ST-PL-12
#            sites; steel.rs the practice `<left>` and read_nofollow of the plates file; the fake
#            picotool's FAKE_PICOTOOL_SIGNAL; .config/nextest.toml's override.
#   rows     the seven new rows run by exact name with nextest: fails unless 7 run and 7 pass.
#   changed  the tests that change (FIX section 6) run by exact name: fails unless 8 run and 8 pass.
#   trace    python3 scripts/trace-quote-check.py and scripts/trace-runs-check.py.
#   kitday   the kit-day spec gate (default mode, SKIP_PICOTOOL=1) fails only its `tests` check (as at
#            be89efb3e: K13 rows exist after the build); the kit-day plan gate's plan mode prints
#            exactly `plan gate: 19 passed, 17 failed` (10 at be89efb3e; FIX section 8 lists the 7 more).
#   manual   TOOLKIT=<toolkit worktree>: its docs/manual/src/40-cli-reference/46-mr-sitting.md holds
#            FIX section 7's NEW texts once each and no OLD text.
#   mutants  (by name, on the GREEN tree) each of FIX section 5's mutants MU1-MU10 is applied in turn,
#            the row the FIX names for it runs, and the stage fails unless that row fails; each file is
#            restored after each mutant (and on exit), and the stage fails if one differs from its start.
#
# Does NOT cover: the full suite, the doc tests, clippy, fmt, the doc job, vendor freshness, the
# parity, Windows, macOS and regtest CI jobs, the toolkit's own CI; read_nofollow of the practice
# plates file (no API places a link between the write and the read: no row, no mutant); a real
# terminal's Ctrl-C reaching picotool (process-group delivery); a browser against the emulator
# server; whether ST-KIT-14 reads well (WORDING_REVIEW, after merge); the whole-diff review.
#
# Usage: scripts/kitday-followups-fix-gate.sh [pre|docs|code|rows|changed|trace|kitday|manual|mutants ...]

set -u
cd "$(dirname "$0")/.." || exit 2
export PATH="$HOME/.cargo/bin:$PATH"
stages="${*:-docs code rows changed trace kitday}"
for s in $stages; do
  case "$s" in
    pre|docs|code|rows|changed|trace|kitday|manual|mutants) ;;
    *) echo "FAIL: unknown stage '$s' (stages: pre docs code rows changed trace kitday manual mutants)"; echo "GATE: FAIL"; exit 2 ;;
  esac
done
fail=0
has() { case " $stages " in *" $1 "*) return 0;; esac; return 1; }
logdir="${TMPDIR:-/scratch/cache}"

ROWS="ms_kit_pl12_n_to_y_marks_steel ms_kit_practice_emulator_connections ms_kit_practice_emulator_head_trickle ms_kit_practice_none_fill ms_kit_signal_unlinks_device_file ms_kit_foreign_folder_does_not_block ms_kit_empty_runtime_is_not_set"
CHANGED="ms_kit_practice_emulator ms_kit_practice_emulator_file_errors ms_kit_practice_emulator_served ms_kit_practice_emulator_port_busy ms_kit_practice_emulator_head_limits ms_kit_practice_emulator_server_stops ms_kit_practice_emulator_not_served ms_sig_term_stuck_worker_falls_back_device"

texts() { # $1 = pre | post | manual ; $2 = manual file (manual only)
python3 -I - "$@" <<'PY'
import re, runpy, sys
mode = sys.argv[1]
def norm(s): return re.sub(r"\s+", " ", s).strip()
def read(p): return norm(open(p, encoding="utf-8").read())
bad = 0
def want(text, s, n, what):
    global bad
    c = text.count(norm(s))
    if c != n:
        print(f"FAIL: {what}: found {c}, want {n}"); bad = 1
    else:
        print(f"ok: {what} ({n})")
if mode == "manual":
    man = read(sys.argv[2])
    d = runpy.run_path("design/FIX_kitday_followups_texts.py")
    for id_, old, new, n in d["MANUAL"]:
        if old is not None:
            want(man, old, 0, f"{id_} old gone")
        want(man, new, n, f"{id_} new")
    sys.exit(bad)
d = runpy.run_path("design/FIX_kitday_followups_texts.py")
files = {}
for id_, path, old, new in d["EDITS"]:
    t = files.setdefault(path, read(path))
    if old is None:
        for line in new.split("\n"):
            want(t, line, 0 if mode == "pre" else 1, f"{id_} {path} row {line[2:40]}")
        continue
    if mode == "pre":
        want(t, old, 1, f"{id_} {path} old present")
        want(t, new, 0, f"{id_} {path} new absent")
    else:
        want(t, old, norm(new).count(norm(old)), f"{id_} {path} old gone (but inside new)")
        want(t, new, 1, f"{id_} {path} new present")
if mode == "post":
    spec = files["design/SPEC_sitting_kit_day.md"]
    for r in d["NEW_ROWS"]:
        want(spec, d["row5"](r), 1, f"K13 row {r[0]}")
sys.exit(bad)
PY
}

codecheck() { # $1 = pre | post
python3 -I - "$1" <<'PY'
import os, sys
mode = sys.argv[1]
def rd(p): return open(p, encoding="utf-8").read()
M = [
 ("crates/mr-sitting/src/emulator.rs", "const MAX_CONNECTIONS: usize = 8;"),
 ("crates/mr-sitting/src/emulator.rs", "return (p + 4 <= 8192).then_some(buf);"),
 ("crates/mr-sitting/src/emulator.rs", "recv_timeout(std::time::Duration::from_secs(5))"),
 ("crates/mr-sitting/src/kit.rs", "mr-sitting: stopped by a signal before picotool ran: the SeedHammer was not {done}"),
 ("crates/mr-sitting/src/kit.rs", ".filter(|v| !v.is_empty())"),
 ("crates/mr-sitting/src/kit.rs", "crate::wipe::ram_dir(PathBuf::from(v))"),
 ("crates/mr-sitting/src/wipe.rs", "pub fn ram_dir(p: PathBuf) -> Option<PathBuf> {"),
 ("crates/mr-sitting/src/wipe.rs", "fn device_text(device: bool) -> String {"),
 ("crates/mr-sitting/src/wipe.rs", "Some(p) => say(&st_end_17(&p, due, device)),"),
 ("crates/mr-sitting/src/session.rs", "fn own_backup_set(&mut self, i: usize, own: bool) {"),
 ("crates/mr-sitting/src/session/steel.rs", "const ST_SH_19_LEFT_PRACTICE: &str = \"the emulator file was not erased\";"),
 ("crates/mr-sitting/src/session/steel.rs", ".map(|r| read_nofollow(&r.file_path(\"plates\")))"),
 ("crates/mr-sitting/tests/fixtures/fake-picotool/picotool", "case ${FAKE_PICOTOOL_SIGNAL:-} in"),
]
COUNTS = [
 ("crates/mr-sitting/src/kit.rs", "    catch_signals();\n", 3),
 ("crates/mr-sitting/src/session.rs", "self.own_backup_set(i, ", 2),
]
bad = 0
for p, s in M:
    c = rd(p).count(s); w = 0 if mode == "pre" else 1
    print(("ok" if c == w else "FAIL") + f": {p}: {s[:60]!r} found {c}, want {w}"); bad |= c != w
for p, s, n in COUNTS:
    c = rd(p).count(s); w = 0 if mode == "pre" else n
    print(("ok" if c == w else "FAIL") + f": {p}: {s.strip()[:60]!r} found {c}, want {w}"); bad |= c != w
turns = rd("crates/mr-sitting/src/emulator.rs").count("turns")
w = 1 if mode == "pre" else 0
print(("ok" if (turns > 0) == (w == 1) else "FAIL") + f": emulator.rs `turns` found {turns}, want {'some' if w else 0}"); bad |= (turns > 0) != (w == 1)
cfg = os.path.exists(".config/nextest.toml") and "filter = 'test(/ms_kit_practice_/)'" in rd(".config/nextest.toml") and 'slow-timeout = { period = "30s", terminate-after = 2 }' in rd(".config/nextest.toml")
print(("ok" if cfg == (mode == "post") else "FAIL") + f": .config/nextest.toml override present: {cfg}"); bad |= cfg != (mode == "post")
sys.exit(bad)
PY
}

runrows() { # $1 = label, $2 = expected count, $3.. = names
  local label="$1" want="$2"; shift 2
  local alt; alt=$(printf '%s|' "$@"); alt="${alt%|}"
  local log; log=$(mktemp "$logdir/kdf-gate.XXXXXX")
  cargo nextest run --locked -p mr-sitting --no-fail-fast -E "test(/(^|::)($alt)\$/)" >"$log" 2>&1 </dev/null
  local rc=$?
  local summary; summary=$(grep -E '^\s*Summary' "$log" | tail -1)
  echo "$label: $summary"
  local run passed
  run=$(printf '%s' "$summary" | sed -nE 's/.* ([0-9]+) tests? run.*/\1/p')
  passed=$(printf '%s' "$summary" | sed -nE 's/.*: ([0-9]+) passed.*/\1/p')
  if [ "$rc" -ne 0 ] || [ "${run:-0}" != "$want" ] || [ "${passed:-0}" != "$want" ]; then
    grep -E '^\s+FAIL' "$log" | sort -u
    echo "FAIL: $label: want $want run and $want passed (exit $rc; log $log)"; return 1
  fi
  echo "ok: $label: $want run, $want passed"; rm -f "$log"
}

if has pre; then
  echo "== pre"; texts pre || fail=1; codecheck pre || fail=1
  for x in tests code; do
    if git apply --check "design/FIX_kitday_followups_$x.diff"; then echo "ok: pre: the $x sidecar applies"
    else echo "FAIL: pre: design/FIX_kitday_followups_$x.diff does not apply"; fail=1; fi
  done
  for r in $ROWS; do
    if grep -rqE "fn $r\(" crates/; then echo "FAIL: pre: fn $r exists"; fail=1; else echo "ok: pre: no fn $r"; fi
  done
fi
if has docs; then echo "== docs"; texts post || fail=1; fi
if has code; then echo "== code"; codecheck post || fail=1; fi
# shellcheck disable=SC2086
if has rows; then echo "== rows"; runrows rows 7 $ROWS || fail=1; fi
# shellcheck disable=SC2086
if has changed; then echo "== changed"; runrows changed 8 $CHANGED || fail=1; fi

if has trace; then
  echo "== trace"
  python3 -I scripts/trace-quote-check.py || { echo "FAIL: trace-quote-check"; fail=1; }
  python3 -I scripts/trace-runs-check.py || { echo "FAIL: trace-runs-check"; fail=1; }
fi

if has kitday; then
  echo "== kitday"
  log=$(mktemp "$logdir/kdf-spec.XXXXXX")
  SKIP_PICOTOOL=1 bash scripts/spec-gate-sitting-kit-day.sh >"$log" 2>&1
  fails=$(grep -E '^FAIL' "$log" | sed -E 's/^FAIL ([a-z]+):.*/\1/' | tr '\n' ' ')
  if [ "$fails" = "tests " ]; then echo "ok: kit-day spec gate fails only its tests check (post-build, as at be89efb3e)"; rm -f "$log"
  else echo "FAIL: kit-day spec gate: failing checks '$fails', want 'tests ' (log $log)"; fail=1; fi
  log=$(mktemp "$logdir/kdf-plan.XXXXXX")
  SKIP_PICOTOOL=1 bash scripts/plan-gate-sitting-kit-day.sh plan >"$log" 2>&1
  line=$(grep -E '^plan gate:' "$log")
  if [ "$line" = "plan gate: 19 passed, 17 failed" ]; then echo "ok: kit-day plan gate (plan mode, pre-build only): $line"; rm -f "$log"
  else echo "FAIL: kit-day plan gate: '$line', want 'plan gate: 19 passed, 17 failed' (log $log)"; fail=1; fi
fi

if has manual; then
  echo "== manual"
  if [ -z "${TOOLKIT:-}" ]; then
    echo "FAIL: manual: set TOOLKIT to a mnemonic-toolkit worktree"; fail=1
  else
    texts manual "$TOOLKIT/docs/manual/src/40-cli-reference/46-mr-sitting.md" || fail=1
  fi
fi

if has mutants; then
  echo "== mutants"
  FILES="crates/mr-sitting/src/emulator.rs crates/mr-sitting/src/kit.rs crates/mr-sitting/src/wipe.rs crates/mr-sitting/src/session.rs crates/mr-sitting/src/session/steel.rs"
  bk=$(mktemp -d "$logdir/kdf-mut-bk.XXXXXX")
  for f in $FILES; do mkdir -p "$bk/$(dirname "$f")"; cp "$f" "$bk/$f"; done
  restore() { for f in $FILES; do cp "$bk/$f" "$f"; done; }
  trap restore EXIT
  # mutant: name~file~old~new~the row that must fail ("\n" in old/new is a newline)
  while IFS='~' read -r mu file old new row; do
    [ -z "$mu" ] && continue
    if ! python3 -I - "$file" "$old" "$new" <<'PY'
import sys
p, old, new = sys.argv[1], sys.argv[2].replace("\\n", "\n"), sys.argv[3].replace("\\n", "\n")
s = open(p, encoding="utf-8").read()
if s.count(old) != 1:
    print(f"FAIL: mutant text found {s.count(old)} times, want 1: {old!r}"); sys.exit(1)
open(p, "w", encoding="utf-8").write(s.replace(old, new))
PY
    then fail=1; restore; continue; fi
    log=$(mktemp "$logdir/kdf-mut.XXXXXX")
    cargo nextest run --locked -p mr-sitting --no-fail-fast -E "test(/(^|::)$row\$/)" >"$log" 2>&1 </dev/null
    if grep -qE "^\s+FAIL .*(^|::| )$row\$" "$log"; then
      echo "ok: $mu killed by $row"; rm -f "$log"
    else
      echo "FAIL: $mu not killed by $row (log $log)"; fail=1
    fi
    restore
  done <<'MUT'
MU1~crates/mr-sitting/src/emulator.rs~"/" | "/index.html" => Some(0),~p if p == "/index.html" || p.split('?').next() == Some("/") => Some(0),~ms_kit_practice_emulator_served
MU2~crates/mr-sitting/src/emulator.rs~return (p + 4 <= 8192).then_some(buf);~return Some(buf);~ms_kit_practice_emulator_head_limits
MU3~crates/mr-sitting/src/emulator.rs~const MAX_CONNECTIONS: usize = 8;~const MAX_CONNECTIONS: usize = 1000;~ms_kit_practice_emulator_connections
MU4~crates/mr-sitting/src/session/steel.rs~                } else if self.device == Device::May {\n                    ", or type none to cut no more steel plates (mr-sitting then erases the emulator file)"~                } else if self.wrote_any {\n                    ", or type none to cut no more steel plates (mr-sitting then erases the emulator file)"~ms_kit_practice_none_fill
MU5~crates/mr-sitting/src/session/steel.rs~                } else if self.device == Device::May {\n                    ", or type none to cut no more steel plates (mr-sitting then erases the emulator file)"~                } else if false {\n                    ", or type none to cut no more steel plates (mr-sitting then erases the emulator file)"~ms_kit_practice_emulator_file_errors
MU6~crates/mr-sitting/src/session/steel.rs~                ST_SH_19_LEFT_PRACTICE.to_owned()~                ST_SH_19_LEFT.to_owned()~ms_kit_practice_emulator_file_errors
MU7~crates/mr-sitting/src/wipe.rs~turn this computer off before you use it for anything else{clause}{}",\n        path.display(),\n        device_text(device)~turn this computer off before you use it for anything else{}{clause}",\n        path.display(),\n        device_text(device)~ms_sig_term_stuck_worker_falls_back_device
MU8~crates/mr-sitting/src/session.rs~if was && !own && self.plates[i].steel == Steel::Owed {~if false {~ms_kit_pl12_n_to_y_marks_steel
MU9~crates/mr-sitting/src/kit.rs~    if let Some(code) = stopped("erased") {~    if let Some(code) = None::<u8> {~ms_kit_signal_unlinks_device_file
MU10~crates/mr-sitting/src/kit.rs~.and_then(|v| crate::wipe::ram_dir(PathBuf::from(v)))~.and_then(|_| crate::wipe::runtime_dir())~ms_kit_foreign_folder_does_not_block
MUT
  for f in $FILES; do cmp -s "$bk/$f" "$f" || { echo "FAIL: mutants: $f differs from its start"; fail=1; }; done
fi

if [ "$fail" -ne 0 ]; then echo "GATE: FAIL"; exit 1; fi
echo "GATE: PASS"
