# Build plan: the `mr-codec` library API

**What this is.** The plan for building `design/SPEC_mr_codec_api.md`
(merged in mr #102, master `94757414`), with its parts in other files:
Appendix P (`design/SPEC_mr_codec_api_provenance.md`), the move table
`design/mr-codec-api/moves.tsv`, the stubs `scripts/api-stub/lib_stub.rs`
and `cli_stub.rs`, and the scripts the spec's section 11 names. The
implementer (Sonnet or Haiku, high effort) follows it with **no judgement
of its own**. The spec is normative: where this plan and the spec
disagree, this plan is wrong, and the implementer stops and asks (§7).

**Status.** Draft for an Opus review. §9's one must-decide, MD-P1 (entropy
in argv in PAR-5 and PAR-6), is ruled (a) (Brian, 2026-10-19); nothing is
open. Written against `94757414`. Every
run block and edit block below was replayed from this file, verbatim, in
the kept worktree `/scratch/code/shibboleth/mr-api-plan-replay` (author's
report: `design/agent-reports/mr-codec-api-plan-author.md`).

**How to read it.** §1 scope and base; §2 the steps against the spec;
§3 the decisions this plan made; §4 the FOLLOWUPS this plan owns; §5 how
to run a block, and the gate; §6 the steps, each with its run blocks,
expected output and edit blocks; §7 stop and ask; §8 what the gate does
not cover; §9 must-decide. **Every file change is an edit block** (a
heading `#### Edit <ID>: \`<path>\` (<op>)` and four-backtick blocks),
applied by `scripts/plan-edits.py` with the step's letter; a new file is
created by its step's `touch` line first. The one change no block makes,
C1, is made by `scripts/api-move-apply.py` (spec §5.5), as the spec
requires. There is no change in prose.

**Reading this plan as its implementer.** Do exactly what each step says,
in order, and nothing else. Every command is given whole, in a run block
you start with one command (§5.1); every expected output is given. When
an output differs from the plan's, or a step is silent on what to do,
**stop and ask** (§7); never choose, never fix.

## 1. Scope, base and inputs

- **Builds:** the whole of `design/SPEC_mr_codec_api.md` section 5, steps
  P0 to P6 (spec §5.1 to §5.7), each commit green on the gate of spec
  §5.8 (this plan's §5.3). Nothing else.
- **Base:** `origin/master` once this plan's PR has merged (it changes
  only `design/`). Written and replayed at `94757414` plus this plan's
  commit. The spec's line numbers are at `f8f8b786`; no commit after it
  touches `crates/` or TRACE (step 0 checks).
- **Branch:** `build/mr-codec-api`. **Worktree:**
  `/scratch/code/shibboleth/mr-build-codec-api` (spec §5; never under
  `/tmp`; `target/` stays in it).
- **Baseline binary:** `/scratch/code/shibboleth/mr-api-baseline/target/debug/mr`,
  built from `f8f8b786` in the worktree of that path (spec §5.1 step 3).
- **Toolchain:** the pinned 1.85.0, first on `PATH` (block ENV does it):
  `cargo 1.85.0 (d73d2caf9 2024-12-31)`, `clippy 0.1.85 (4d91de4e48
  2025-02-17)`, `rustfmt 1.8.0-stable (4d91de4e48 2025-02-17)`.
- **No:** `mr` flag, help, printed text, exit code, card byte or written
  file change; change to `design/SPEC_refugium_mr1.md`, TRACE or a vector;
  dependency, `Cargo.lock` or `vendor/` change; `.github/` change; cargo
  feature or environment read in `crates/*/src`; RNG, salt or nonce. The
  toolkit manual does not change (no flag changes).
- **Secrets:** every secret field of a request is the twin's heap-held type
  (`Vec<String>`, `Option<String>`), scrubbed by the request's `Drop`
  (spec §3.6); the R and A blocks hold exactly the stub's text.
- **Test seeds:** only the signet test wallets bacon and zebra, typed in.

## 2. The steps against the spec

| Step | Spec | Letter | Edits | Commit message (first line) | Gate counts (nextest passed / doc tests / golden compared / regtest) |
|---|---|---|---|---|---|
| 0, P0 | §5.1 | none | 0 | `P0: baseline` (empty) | 4207 / 1 / none / 31 |
| 1, P1 | §5.2 | none | 0 (generated file) | `P1: golden corpus baseline` | 4207 / 1 / 15525 / none |
| 2, P2 | §5.3 | S | 6 | `P2: source scans read the app tree` | 4207 / 1 / 15525 / 31 |
| 3, B1 | §5.4 B1 | R | 89 | `P3 B1: request types` | 4207 / 1 / 15525 / 31 |
| 4, B2 | §5.4 B2 | I | 76 | `P3 B2: Io` | 4207 / 1 / 15525 / 31 |
| 5, B3 | §5.4 B3 | V | 10 | `P3 B3: the values` | 4207 / 1 / 15525 / 31 |
| 6, B4 | §5.4 B4 | O | 11 | `P3 B4: the printed order` | 4207 / 1 / 15525 / 31 |
| 7, B5 | §5.4 B5 | H | 4 | `P3 B5: the test hooks` | 4207 / 1 / 15525 / 31 |
| 8, C1 | §5.5 | none (script) | 0 | `P4 C1: the move` | 4207 / 1 / 15525 / 31 |
| 9, P5 | §5.6 | T, then A | 2 + 20 | `P5: the API` | 4219 / 3 / 15525 / 31 |
| 10, P6 | §5.7 | Y | 2 | `P6: parity` | 4228 / 3 / 15534 / 31 |
| 11 | §5.8 last paragraph, §6.4 | none | 0 | (no commit) phase close, push, draft PR, hand-off | |

Every nextest count is `N tests run: N passed, 34 skipped`; the regtest
count is `31 tests run: 31 passed`. Spec §5.8 quotes the same counts.

## 3. Decisions this plan made

- **D1 The edit blocks are the replay's text.** Every edit block is
  generated (`design/mr-codec-api/plan/gen-blocks.py`) from the spec's
  proven replay (`/scratch/code/shibboleth/mr-api-r1fold-replay`, branch
  `replay/mr-codec-api-r2fold`: P2 `9d8321b7`, B1 `907ca9b0`, B2
  `14a593f3`, B3 `c7dc9319`, B4 `a755717d`, B5 `9cde38fd`, P5 `b8c03622`,
  P6 `f764dcfe`), one `replace` per changed run of lines, each FIND grown
  until it occurs exactly once. The plan author checked that text against
  the spec: the stub's `request`, `io`, `api` and `root` modules (equal
  but for rustfmt's wrapping and the moved `ask_root_passphrase`'s own
  doc comment, which spec §3 leaves to the move), every `cli_stub.rs`
  `impl` block (equal but for rustfmt's trailing commas and section 4.1's
  wrappers), `TerminalIo`, the wrappers, `ReportWrite`, both `run_args`
  forms, the P2 helpers and the B5 lines (spec §4, §5.3, §5.4). B1's
  rename counts (30, 4, 1, 1, spec §5.4 B1 step 3) are carried by the R
  blocks, which are the text those counts were measured on.
- **D2 Where the replay is stale, the spec wins** (two places, both in P6's
  `api_parity.rs`, `gen-blocks.py`'s `SPEC_FIXES`): PAR-3 now asserts T9's
  five checks (spec §8.2 "the descriptors of T9"; the replay checked two
  counts and the first descriptor's two ends), and PAR-5 asserts that
  `io.stderr()` is the prompt alone (spec §8.2; the replay checked only
  that `mr`'s stderr starts with it). The plan author ran PAR-5's argv on
  the baseline binary: its stderr is the prompt, then the report's seed
  lines, so the stronger assertion holds. Nothing else differs.
- **D3 Blocks run through one runner, in bash.** `python3
  design/mr-codec-api/plan/run-block.py <ID> [KEY=VALUE…]` runs block ENV
  then block `<ID>` with bash (§5.1), from any shell (this machine's login
  shell is fish).
- **D4 The gate runs in CI's environment** (`RUSTFLAGS="-D warnings"`,
  `MR_REQUIRE_SHELLS=fish,zsh`: `.github/workflows/ci.yml`, FOLLOWUPS r2
  build M-1), every command of spec §5.8 as printed. Two commands run
  without `RUSTFLAGS`, as the spec's replay ran them: `scripts/api-items`'
  build and `scripts/api-move-apply.py` (the script reads the compiler's
  unused-import warnings, which `-D warnings` makes errors).
- **D5 Regtest at every commit that changes `crates/`** (and at P0, so a
  machine fault shows before any change), not only at P4 and P6 (r1 build
  M-2): spec §5.8's command as printed, its count grepped as a substring
  (r3 build N-2), each run's Core extract removed after it and the cache
  folder at the end (r3 build N-1).
- **D6 Every count is exact.** nextest, doc tests, golden `compared` and
  regtest must equal the plan's value; any other value, larger included,
  is a STOP (spec §5.8 asks "at least" for golden; the plan pins the
  replay's value so a change shows).
- **D7 C1 is checked three more ways** (r2 moves M1, r3 moves M1, r1 moves
  M2): the apply output equals spec §5.5's list exactly (line numbers
  aside); C1 adds exactly the 13 remnant re-exports as `pub use` lines and
  exactly 13 `#[allow(unused_imports)]` lines, and `lib.rs` gains exactly
  spec §5.5's lines.
- **D8 The baseline worktree is reused** when it exists, clean, at
  `f8f8b786`; otherwise step 0 makes it (spec §5.1 step 3).
- **D9 Commit messages** are fixed text from the plan, the gate's summary
  lines and the attribution lines of the implementer's session, which step
  0 has it write to `target/gate/trailer.txt`.
- **D10 `golden-P1.txt`** is two comment lines, `## run 1`, run 1's output,
  `## run 2`, run 2's output (stdout and stderr of `scripts/golden/run.sh`,
  as the replay's file).
- **D11 The phase close adds** (spec §12, r1 tests M-2, r2 tests M-4): the
  five moved unit tests and the 21 new tests run by exact name (26); no
  change to `Cargo.lock`, `vendor/`, a manifest, `.github/`,
  `SPEC_refugium_mr1.md` or TRACE; no RNG word in a non-move commit; the
  new tests' seeds are bacon and zebra.
- **D12 The plan ends at a draft PR** (§6 step 11). It scripts no review,
  no CI wait and no merge; its closing text says what the build's
  reviewers must get (Appendix P among it).

## 4. FOLLOWUPS this plan owns

The three entries `mr-codec-api-spec-r1-deferred-minors`, `-r2-` and
`-r3-` (owning phase "API build plan"). Each item is fixed by this plan (a
step, its edit block or check) or re-parked with a named later owner.
The owners: **API r2 spec** (the next `mr-codec` API round, hand-out and
M0c, spec §1.2 OUT; it reuses `api-moves.py`, `api-provenance.py` and the
stub); **GUI lane M** (`refugium-wallet` plan lane M, the API's call
sites); **build review** (the build's whole-diff review, §6 step 11).

| Item | Disposition |
|---|---|
| r1 api M-1 (`min_lead_given()` false under the API) | → API r2 spec: needs MD-4 (b), a behaviour change this build may not make |
| r1 api M-2 (a panic unwinds into the caller) | → GUI lane M: the worker thread that runs each call (spec §2.5) owns it |
| r1 api M-3 (§3.5's example on the calling thread) | → API r2 spec: spec text only; the built `api.rs` doc and every test run on a `STACK_BYTES` thread |
| r1 api N-1 (`try_seatings`' `default_missing_value`) | → API r2 spec: spec text only |
| r1 api N-2, build M-4 (parentage's `min_lead` 0 to 30) | fixed: spec §5.4 B1 step 3 states it; R blocks carry it; gate and golden show no change |
| r1 build M-1 (golden is a second full nextest run) | → API r2 spec: cost only (MD-7 (a) ruled it); no correctness gap |
| r1 build M-2 (regtest only at P4 and P6) | fixed: D5, regtest at every `crates/` commit (GATE-3 `R=yes`) |
| r1 build M-3 (B2's unused `use` lines) | fixed: the I blocks carry them; clippy `-D warnings` checks |
| r1 build M-5 (moved submodules' visibility) | fixed: C1-1's checker pins `pub mod uprun;` in the R-VIS list |
| r1 build N-1 (`main.rs` edited first at B1) | fixed: the R blocks edit `main.rs` exactly |
| r1 moves M1 (R-PATH and R-DOC overlap) | fixed: spec §6.3 R-PATH covers comments; C1-1 pins the 4 R-DOC lines |
| r1 moves M2 (R-VIS not machine-checked) | fixed: C1-1 compares the printed R-VIS list exactly (D7) and C1-2 pins C1's `crates/` tree to the replay's (an unprinted `pub` or a `use` path on the wrong side changes it) |
| r1 moves M3 (`CARGO_PKG_VERSION` becomes mr-codec's) | → API r2 spec: the two crates share `version.workspace`, so no output changes today |
| r1 moves M4, r2 moves M2 (self-test needs `target/`) | fixed: step 0's P0-2 runs it after block ENV made `target/gate` |
| r1 moves M5 (Appendix P.1 `--follow` counts of split files) | → build review: step 11's hand-off names `git blame -C -C` as their route |
| r1 moves M6 (7-digit decimals read as commit prefixes) | → API r2 spec: provenance tooling; over-credits a report at worst (r3 found every pair real) |
| r1 moves N1 (blame sample should skip R-PATH/R-VIS/R-DOC lines) | fixed: step 11's hand-off text says so |
| r1 tests M-1 (`ScriptedIo::stderr_line`, `terminal_out` untested) | → API r2 spec: a test beyond spec §8.1's list changes its counts |
| r1 tests M-2, r2 tests M-4 (no STOP for a non-test-wallet seed or a dependency change) | fixed: §7 STOPs and step 11's checks (D11) |
| r1 tests M-3 (T6/T7's seed print text) | fixed: the T blocks name it (`"s"` through `take_seed_prints`) |
| r1 tests N-1 (`Stdio::null()`) | fixed: the Y blocks' `mr` helper uses it |
| r1 tests N-2 (T8's `Vec<&str>`) | fixed: the T blocks write `vec![CARD.to_owned()]` |
| r1 tests N-3 (PLATE strings' group spaces) | fixed: the T and Y blocks hold the exact strings |
| r2 api M-1, tests M-1 (T13 pins only `digest`) | → API r2 spec: the code lower-cases all three (stub text); a further test changes spec §8.1 |
| r2 api M-2 (§12's "inline secret" wording) | fixed: §7's STOP names the allowed types |
| r2 api N-1 (stub stand-ins list) | → API r2 spec: spec text only |
| r2 api N-2 (`MintedCard` doc: "lower case") | → API r2 spec: stub text is normative, so the build copies it |
| r2 api N-3 ("beginning `mr1`") | → API r2 spec: spec text only |
| r2 build M-1 (gate lacks CI's env) | fixed: D4 |
| r2 build M-2 (B5 leaves a stale "`cfg(test)` only" comment) | → API r2 spec: spec §5.4 B5 is exactly four lines; a comment fix is a later change |
| r2 build N-1 (stub doc step labels) | → API r2 spec: stub text is normative |
| r2 moves M1 (`#[allow(unused_imports)]`, `#[doc(hidden)]` admitted anywhere) | fixed: C1-2 counts them (D7) |
| r2 moves N1 (range endpoint A credited) | → API r2 spec: measured 0 rows change |
| r2 moves N2 (`seat.rs`'s `for_card` link unlinked by R-DOC) | → API r2 spec: the spec's own R-DOC list has it; C1-1 pins it; text only |
| r2 tests M-2 (no persisted log of the MD-13 re-replay) | fixed: the plan replay keeps every gate log (`target/gate/` of the replay worktree) |
| r2 tests M-3 (PAR-3's checks) | fixed: D2 |
| r2 tests N-1 ("20" vs 21 new names) | → API r2 spec: spec text only (step 11 counts 21) |
| r2 tests N-2 (§7 omits the `/dev/`, `/proc/` heir skips) | → API r2 spec: spec text only |
| r3 moves M1 (`pub use` admitted by the move check) | fixed: C1-2 pins the added `pub use` lines (D7) |
| r3 moves M2 (`git diff A B -- <path>` scope) | → API r2 spec: provenance tooling |
| r3 moves N1 (no self-test for a `use` added in mr-cli) | → API r2 spec: the r2 replay ran that mutation (it fails) |
| r3 moves N2 (`api-provenance.py` docstring) | → API r2 spec: text only |
| r3 build N-1 (remove the Core cache) | fixed: D5 |
| r3 build N-2 (regtest count as a substring) | fixed: D5 |

This PR's FOLLOWUPS edit records the same table's owners in each entry.

## 5. How to run

### 5.1 The runner

Every run block is fenced as `` ```sh <ID> ``. Run it, from the build
worktree, with

```
python3 design/mr-codec-api/plan/run-block.py <ID> [KEY=VALUE ...]
```

(any shell; it writes block ENV, the `KEY=VALUE` exports and the block to
`target/gate/block-<ID>.sh` and runs that with `bash`). A step names each
command exactly. Never run a block's lines by hand, and never edit a
block. Long blocks take up to ten minutes; run each in the foreground and
wait for it.

```sh ENV
set -u
cd "$(git rev-parse --show-toplevel)"
export PATH="$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH"
export RUSTFLAGS="-D warnings" MR_REQUIRE_SHELLS=fish,zsh
PLAN=design/PLAN_build_mr-codec-api.md
EDIT="python3 scripts/plan-edits.py $PLAN"
BASE_MR=/scratch/code/shibboleth/mr-api-baseline/target/debug/mr
CORE=/scratch/code/shibboleth/mr-build-core
export G=target/gate
mkdir -p "$G"
step() { local n=$1; shift; "$@" > "$G/$L-$n.log" 2>&1; local s=$?; echo "$n exit $s" | tee -a "$G/$L-exits.txt"; }
```

### 5.2 Applying a step's edits

Each change step's first block `touch`es its new files, runs
`$EDIT --step <letter>` (every edit of that letter, in plan order; nothing
is written unless all apply), runs `cargo fmt --all` (spec §5: every change
commit ends with it) and prints `git status --short`, sorted. Expected:
`plan-edits: applied <n> edit(s) of step <letter> to <f> file(s)` and the
status lines the step gives.

### 5.3 The gate (spec §5.8; every commit)

Three blocks, run in order after each step's edits, with the step's
values: `L` its label, `N` the nextest passed count, `D` the doc tests
passed, `C` the golden `compared` count (`0`: no golden run, P0 only) and
`R` `yes` or `no` for the regtest rows.

```sh GATE-1
: "${L:?}"
rm -f "$G/$L"-*.log "$G/$L-exits.txt" "$G/$L-verdict.txt" "$G/$L-summary.txt"
step nextest cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast
step doctest cargo test --locked --workspace --doc --all-features
grep -E '^ +Summary' "$G/$L-nextest.log" | sed -E 's/\[ *[0-9.]+s\] //'
```

Expected: `nextest exit 0`, `doctest exit 0`, `Summary <N> tests run: <N>
passed, 34 skipped` (a `(k slow)` after `passed` is allowed).

```sh GATE-2
: "${L:?}"
step fmt cargo fmt --all --check
step clippy cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
step rustdoc env RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features
step vendor bash ci/repro/vendor-freshness.sh
step trace python3 scripts/trace-quote-check.py
step tracetest python3 scripts/test_trace_quote_check.py
```

Expected: six lines, `fmt exit 0` to `tracetest exit 0`.

```sh GATE-3
: "${L:?}" "${N:?}" "${D:?}" "${C:?}" "${R:?}"
if [ "$C" != 0 ]; then
  P1C=$(grep -m1 -oE '; compared: [0-9]+' design/mr-codec-api/golden-P1.txt | grep -oE '[0-9]+')
  step golden bash scripts/golden/run.sh "$BASE_MR" 'all()' "$P1C"
fi
if [ "$R" = yes ]; then
  step regtest bash -c 'bin=$(bash ci/regtest/get-core.sh /scratch/code/shibboleth/mr-build-core) && bash scripts/regtest-spend/run.sh "$bin"'
  find "$CORE" -mindepth 1 -maxdepth 1 -name 'run.*' -exec rm -r -- {} +
fi
python3 - <<'PY'
import os, re
L, N, D, C, R, G = (os.environ[k] for k in ("L", "N", "D", "C", "R", "G"))
rd = lambda n: open(f"{G}/{L}-{n}.log", encoding="utf-8", errors="replace").read()
want = ["nextest", "doctest", "fmt", "clippy", "rustdoc", "vendor", "trace", "tracetest"]
want += ["golden"] if C != "0" else []
want += ["regtest"] if R == "yes" else []
exits = dict(l.rsplit(" exit ", 1) for l in open(f"{G}/{L}-exits.txt").read().split("\n") if l)
bad = [n for n in want if exits.get(n) != "0"]
summary = []
m = re.search(r"Summary \[ *[0-9.]+s\] (\d+) tests run: (\d+) passed(?: \([^)]*\))?, (\d+) skipped", rd("nextest"))
ok_n = bool(m) and m.group(1) == m.group(2) == N and m.group(3) == "34"
summary.append(f"nextest: {m.group(1)} tests run: {m.group(2)} passed, {m.group(3)} skipped" if m else "nextest: no summary")
res = re.findall(r"test result: (\w+)\. (\d+) passed; (\d+) failed", rd("doctest"))
passed, failed = sum(int(p) for _, p, _ in res), sum(int(f) for _, _, f in res)
ok_d = passed == int(D) and failed == 0 and all(r == "ok" for r, _, _ in res)
summary.append(f"doc tests: {passed} passed, {failed} failed")
t = rd("trace")
ok_t = " 0 new, " in t and "; 0 stale allowlist entries;" in t
summary.append("trace-quote-check: " + (re.search(r"\(\d+ pieces: [^)]*\); \d+ stale allowlist entries", t) or re.search("$", t)).group(0))
ok_g = True
if C != "0":
    g = re.search(r"mr runs: (\d+); compared: (\d+); differ: (\d+); not compared: (\d+)", rd("golden"))
    ok_g = bool(g) and g.group(2) == C and g.group(3) == "0"
    summary.append("golden: " + (g.group(0) if g else "no count line"))
ok_r = True
if R == "yes":
    ok_r = "31 tests run: 31 passed" in rd("regtest")
    summary.append("regtest (Core 31.1): " + ("31 tests run: 31 passed" if ok_r else "NOT 31/31"))
summary.append("fmt, clippy -D warnings, rustdoc -D warnings, vendor-freshness, test_trace_quote_check: exit 0" if not bad else "exits not 0: " + ", ".join(bad))
open(f"{G}/{L}-summary.txt", "w").write("".join(s + "\n" for s in summary))
print("".join(s + "\n" for s in summary), end="")
v = "step-ok" if not bad and ok_n and ok_d and ok_t and ok_g and ok_r else "step-FAIL"
open(f"{G}/{L}-verdict.txt", "w").write(v + "\n")
print(v)
PY
```

Expected: `golden exit 0` (when `C` is not 0), `regtest exit 0` (when `R`
is `yes`), then the summary lines (`nextest: <N> tests run: <N> passed, 34
skipped`; `doc tests: <D> passed, 0 failed`; `trace-quote-check: (189
pieces: 0 new, 189 allowlisted); 0 stale allowlist entries`; `golden: mr
runs: <runs>; compared: <C>; differ: 0; not compared: 23` when `C` is not
0; `regtest (Core 31.1): 31 tests run: 31 passed` when `R` is `yes`; the
exits line), and last `step-ok`. `step-FAIL`, or any other line: stop and
ask (§7).

### 5.4 Committing a change step

```sh COMMIT
: "${L:?}" "${M:?}"
grep -qx step-ok "$G/$L-verdict.txt" || { echo "COMMIT: no step-ok for $L"; exit 1; }
test -s "$G/trailer.txt" || { echo "COMMIT: no $G/trailer.txt"; exit 1; }
{
  printf '%s\n\n' "$M"
  if [ -f "$G/$L-body.txt" ]; then cat "$G/$L-body.txt"; echo; fi
  echo "Gate (design/SPEC_mr_codec_api.md section 5.8; design/PLAN_build_mr-codec-api.md section 5.3):"
  cat "$G/$L-summary.txt"
  echo
  cat "$G/trailer.txt"
} > "$G/$L-msg.txt"
case "$L" in
  P0) git commit -q --allow-empty -F "$G/$L-msg.txt" ;;
  P1) git add design/mr-codec-api/golden-P1.txt && git commit -q -F "$G/$L-msg.txt" ;;
  *) git add -A crates && git commit -q -F "$G/$L-msg.txt" ;;
esac
echo "commit exit $?"
git status --porcelain | wc -l
git log -1 --format='%h %s'
```

Expected: `commit exit 0`, `0` (a clean tree), and `<sha> <M>`. Write the
sha down: the report of step 11 lists each.

## 6. Steps

### Step 0 (P0): worktree, inputs, baseline, the gate on the base

In any shell, from anywhere:

```
cd /scratch/code/shibboleth/mnemonic-refugium && git fetch origin && git worktree add -b build/mr-codec-api /scratch/code/shibboleth/mr-build-codec-api origin/master
```

Expected: `HEAD is now at <sha> …`. Every command from here runs in
`/scratch/code/shibboleth/mr-build-codec-api`. Write the attribution lines
your session's system reminder gives for commit messages (the
`Co-Authored-By:` line and the `Claude-Session:` line, nothing else) to
`/scratch/code/shibboleth/mr-build-codec-api/target/gate/trailer.txt`, and
the two lines it gives for a pull request's description to
`/scratch/code/shibboleth/mr-build-codec-api/target/gate/pr-trailer.txt`
(create `target/gate` first if it does not exist: `mkdir -p target/gate`).

`python3 design/mr-codec-api/plan/run-block.py P0-1`:

```sh P0-1
cargo --version
cargo clippy --version
cargo fmt --version
cargo nextest --version | head -1
git log --oneline f8f8b786..HEAD -- crates design/TRACE_mr_v0_1.md | wc -l
git merge-base --is-ancestor 94757414 HEAD && echo spec-merged
for f in "$PLAN" scripts/plan-edits.py scripts/api-move-apply.py scripts/api-move-check.py scripts/api-moves.py scripts/api-provenance.py scripts/golden/run.sh design/mr-codec-api/moves.tsv design/SPEC_mr_codec_api_provenance.md; do test -f "$f" || echo "missing $f"; done; echo inputs-checked
python3 scripts/test_plan_edits.py 2>&1 | tail -1
$EDIT --step S --check | tail -1
test -s "$G/trailer.txt" && test -s "$G/pr-trailer.txt" && echo trailers-present
```

Expected, line by line: `cargo 1.85.0 (d73d2caf9 2024-12-31)`; `clippy
0.1.85 (4d91de4e48 2025-02-17)`; `rustfmt 1.8.0-stable (4d91de4e48
2025-02-17)`; `cargo-nextest 0.9.140 (a9fef2964 2026-07-05)` (another
nextest 0.9.x version: write it down, not a STOP); `0` (no commit after
`f8f8b786` touches `crates/` or TRACE; any other number: STOP, spec §5.1
step 1); `spec-merged`; `inputs-checked` with no `missing` line; `OK`;
`plan-edits: all 6 edit(s) of step S apply (--check: nothing
written)`; `trailers-present`.

`python3 design/mr-codec-api/plan/run-block.py P0-2` (spec §5.1 step 2):

```sh P0-2
env -u RUSTFLAGS cargo build --offline --locked --manifest-path scripts/api-items/Cargo.toml --target-dir scripts/api-items/target > "$G/api-items-build.log" 2>&1; echo "api-items build exit $?"
python3 scripts/api-moves.py --base f8f8b786 --check
python3 scripts/api-provenance.py --base f8f8b786 --check
python3 scripts/api-move-check.py --self-test
```

Expected: `api-items build exit 0` (an error naming a missing crate such
as `syn`: STOP); `moves.tsv: ok`; `provenance: ok`; `api-move-check
self-test: ok (1 pass case, 15 fail cases)`.

`python3 design/mr-codec-api/plan/run-block.py P0-3` (spec §5.1 step 3; D8):

```sh P0-3
B=/scratch/code/shibboleth/mr-api-baseline
if [ ! -d "$B" ]; then git worktree add --detach "$B" f8f8b786 > /dev/null 2>&1; echo "baseline worktree made"; fi
git -C "$B" rev-parse HEAD
git -C "$B" status --porcelain | wc -l
(cd "$B" && cargo build --locked -p mr-cli) > "$G/baseline-build.log" 2>&1; echo "baseline build exit $?"
"$BASE_MR" --version
```

Expected: possibly `baseline worktree made`; `f8f8b786cc1936ea6f323f86917987ea2dfffa91`;
`0`; `baseline build exit 0`; `mr 0.1.0-dev (f8f8b786)`.

Then the gate (spec §5.1 step 4), and the empty commit:

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=P0
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=P0
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=P0 N=4207 D=1 C=0 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=P0 'M=P0: baseline'
```

Expected: §5.3's lines with `N=4207`, `D=1`, no golden line, regtest
31/31, `step-ok`; then §5.4's.

### Step 1 (P1): the golden corpus

`python3 design/mr-codec-api/plan/run-block.py P1-1` (spec §5.2 step 1),
then `python3 design/mr-codec-api/plan/run-block.py P1-2` (step 2):

```sh P1-1
L=golden step P1-run1 bash scripts/golden/run.sh "$BASE_MR"
grep -E '^mr runs|^corpus digest' "$G/golden-P1-run1.log"
```

```sh P1-2
L=golden step P1-run2 bash scripts/golden/run.sh "$BASE_MR"
grep -E '^mr runs|^corpus digest' "$G/golden-P1-run2.log"
```

Expected, each: `P1-run1 exit 0` (`P1-run2 exit 0`); `mr runs: 15548;
compared: 15525; differ: 0; not compared: 23`; `corpus digest: <64 hex>`
(the two digests equal; they differ from the spec's, which was taken in
another checkout).

`python3 design/mr-codec-api/plan/run-block.py P1-3` (step 3; D10):

```sh P1-3
d1=$(grep -m1 '^corpus digest' "$G/golden-P1-run1.log"); d2=$(grep -m1 '^corpus digest' "$G/golden-P1-run2.log")
[ -n "$d1" ] && [ "$d1" = "$d2" ] && echo same-digest
{
  echo "# P1 golden corpus baseline (design/SPEC_mr_codec_api.md section 5.2): two runs of"
  echo "# bash scripts/golden/run.sh /scratch/code/shibboleth/mr-api-baseline/target/debug/mr"
  echo "## run 1"
  cat "$G/golden-P1-run1.log"
  echo "## run 2"
  cat "$G/golden-P1-run2.log"
} > design/mr-codec-api/golden-P1.txt
grep -c '^mr runs: 15548; compared: 15525; differ: 0; not compared: 23$' design/mr-codec-api/golden-P1.txt
printf 'Two runs of scripts/golden/run.sh against the f8f8b786 binary (spec\nsection 5.2), the same corpus digest both times:\n%s\n' "$(grep -m1 '^mr runs' "$G/golden-P1-run1.log")" > "$G/P1-body.txt"
git status --short | LC_ALL=C sort
```

Expected: `same-digest`; `2`; `?? design/mr-codec-api/golden-P1.txt`.
Then:

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=P1
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=P1
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=P1 N=4207 D=1 C=15525 R=no
python3 design/mr-codec-api/plan/run-block.py COMMIT L=P1 'M=P1: golden corpus baseline'
```

Expected: §5.3 (`golden: mr runs: 15548; compared: 15525; differ: 0; not
compared: 23`), `step-ok`; §5.4.

### Step 2 (P2): the source-scan helpers (letter S)

Spec §5.3: the three helpers, exactly its two texts.
`python3 design/mr-codec-api/plan/run-block.py P2-1`:

```sh P2-1
: no new file
$EDIT --step S | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
```

Expected: `plan-edits: applied 6 edit(s) of step S to 3 file(s)`;
`fmt exit 0`; then exactly:

```
 M crates/mr-cli/tests/m12_fold_e45.rs
 M crates/mr-cli/tests/m13a_fold_r4.rs
 M crates/mr-cli/tests/m13a_fold_r5.rs
```

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=P2
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=P2
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=P2 N=4207 D=1 C=15525 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=P2 'M=P2: source scans read the app tree'
```

Expected: §5.3 with these values, `step-ok`; §5.4.

#### The edits of step 2 (letter S)

#### Edit S1: `crates/mr-cli/tests/m12_fold_e45.rs` (replace)

````rust
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let name = p
                    .strip_prefix(dir)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                let text = std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
                out.push((name, text));
            }
````

````rust
    let mut out = Vec::new();
    // design/SPEC_mr_codec_api.md P2: the code moved into `mr-codec`'s `app`
    // tree is scanned as the CLI file it came from.
    for root in [dir.to_path_buf(), dir.join("../../mr-codec/src/app")] {
        if !root.is_dir() {
            continue;
        }
        let mut stack = vec![root.clone()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let name = p
                        .strip_prefix(&root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    let text = std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
                    out.push((name, text));
                }
            }
````

#### Edit S2: `crates/mr-cli/tests/m12_fold_e45.rs` (replace)

````rust
    }
    out.sort();
    out
}
````

````rust
    }
    let mut joined: std::collections::BTreeMap<String, String> = Default::default();
    for (name, text) in out {
        joined.entry(name).or_default().push_str(&text);
    }
    joined.into_iter().collect()
}
````

#### Edit S3: `crates/mr-cli/tests/m13a_fold_r4.rs` (replace)

````rust
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
````

````rust
    }
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out = Vec::new();
````

#### Edit S4: `crates/mr-cli/tests/m13a_fold_r4.rs` (replace)

````rust
    let mut out = Vec::new();
    walk(&root, &root, &mut out);
    out.sort();
    out
}
````

````rust
    let mut out = Vec::new();
    for root in [manifest.join("src"), manifest.join("../mr-codec/src/app")] {
        if root.is_dir() {
            walk(&root, &root, &mut out);
        }
    }
    // design/SPEC_mr_codec_api.md P2: the code moved into `mr-codec`'s `app`
    // tree is scanned as the CLI file it came from.
    let mut joined: std::collections::BTreeMap<String, String> = Default::default();
    for (name, text) in out {
        joined.entry(name).or_default().push_str(&text);
    }
    joined.into_iter().collect()
}
````

#### Edit S5: `crates/mr-cli/tests/m13a_fold_r5.rs` (replace)

````rust
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
````

````rust
    }
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut out = Vec::new();
````

#### Edit S6: `crates/mr-cli/tests/m13a_fold_r5.rs` (replace)

````rust
    let mut out = Vec::new();
    walk(&root, &root, &mut out);
    out.sort();
    out
}
````

````rust
    let mut out = Vec::new();
    for root in [manifest.join("src"), manifest.join("../mr-codec/src/app")] {
        if root.is_dir() {
            walk(&root, &root, &mut out);
        }
    }
    // design/SPEC_mr_codec_api.md P2: the code moved into `mr-codec`'s `app`
    // tree is scanned as the CLI file it came from.
    let mut joined: std::collections::BTreeMap<String, String> = Default::default();
    for (name, text) in out {
        joined.entry(name).or_default().push_str(&text);
    }
    joined.into_iter().collect()
}
````

### Step 3 (P3 B1): request types (letter R)

Spec §5.4 B1, steps 1 to 7: `request.rs` (the stub's `app::request`, its
three `use` lines and two `//!` lines as B1 step 1 gives them; `main.rs`'s
`#[allow(dead_code)]` and `mod request;`), the twins' `impl` blocks with
their `use` lines (§4.1), the renames of B1 step 3 (30, 4, 1, 1 and the
`impl` self types), the five doc links, the two shortened lines, `member.rs`
and `upgrade.rs`, and the wrappers.
`python3 design/mr-codec-api/plan/run-block.py B1-1`:

```sh B1-1
touch crates/mr-cli/src/request.rs
$EDIT --step R | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
```

Expected: `plan-edits: applied 89 edit(s) of step R to 17 file(s)`;
`fmt exit 0`; then exactly:

```
 M crates/mr-cli/src/address.rs
 M crates/mr-cli/src/common.rs
 M crates/mr-cli/src/create.rs
 M crates/mr-cli/src/create/chainrun.rs
 M crates/mr-cli/src/create/hotrun.rs
 M crates/mr-cli/src/create/rootrun.rs
 M crates/mr-cli/src/create/seedrun.rs
 M crates/mr-cli/src/create/sibling.rs
 M crates/mr-cli/src/export.rs
 M crates/mr-cli/src/handout.rs
 M crates/mr-cli/src/main.rs
 M crates/mr-cli/src/member.rs
 M crates/mr-cli/src/seat.rs
 M crates/mr-cli/src/upgrade.rs
 M crates/mr-cli/src/verify.rs
 M crates/mr-cli/src/verify/parentage.rs
?? crates/mr-cli/src/request.rs
```

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=B1
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=B1
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=B1 N=4207 D=1 C=15525 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=B1 'M=P3 B1: request types'
```

Expected: §5.3 with these values, `step-ok`; §5.4.

#### The edits of step 3 (letter R)

#### Edit R1: `crates/mr-cli/src/address.rs` (replace)

````rust
use crate::handout::{GuardArgs, TipArgs};
use crate::seat::{self, KeyArgs, SeatRun, SeedArgs};
````

````rust
use crate::handout::{GuardArgs, TipArgs};
use crate::request::AddressRequest;
use crate::seat::{self, KeyArgs, SeatRun, SeedArgs};
````

#### Edit R2: `crates/mr-cli/src/address.rs` (replace)

````rust
use crate::seat::{self, KeyArgs, SeatRun, SeedArgs};

````

````rust
use crate::seat::{self, KeyArgs, SeatRun, SeedArgs};
use std::mem::take;

````

#### Edit R3: `crates/mr-cli/src/address.rs` (replace)

````rust

/// Runs `address`.
````

````rust

impl crate::address::AddressArgs {
    /// B1-2: moves every field into a `AddressRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> AddressRequest {
        let crate::address::AddressArgs {
            card,
            epoch,
            slot,
            shape,
            index,
            keys,
            seeds,
            tip,
            change,
            guards,
            accept_stub_mismatch,
            accept_unconfirmed_seeds,
            seat_checks,
            min_deposit,
            compromised,
            chain,
            kits_updated,
        } = self;
        AddressRequest {
            card: take(card),
            epoch: take(epoch),
            slot: take(slot),
            shape: take(shape),
            index: take(index),
            keys: keys.take_request(),
            seeds: seeds.take_request(),
            tip: tip.take_request(),
            change: take(change),
            guards: guards.take_request(),
            accept_stub_mismatch: take(accept_stub_mismatch),
            accept_unconfirmed_seeds: take(accept_unconfirmed_seeds),
            seat_checks: seat_checks.take_request(),
            min_deposit: take(min_deposit),
            compromised: take(compromised),
            chain: chain.take_request(),
            kits_updated: take(kits_updated),
        }
    }
}

/// Runs `address`.
````

#### Edit R4: `crates/mr-cli/src/address.rs` (replace)

````rust
/// Runs `address`.
pub fn run(a: &AddressArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    let cards = crate::common::read_chain_cards(&a.card, &a.chain.card, network)?;
````

````rust
/// Runs `address`.
pub fn run(a: &AddressRequest, network: Network, r: &mut Report) -> Result<u8, Failure> {
    let cards = crate::common::read_chain_cards(&a.card, &a.chain.card, network)?;
````

#### Edit R5: `crates/mr-cli/src/address.rs` (replace)

````rust
    // (b)); the card is read first to tell.
    if seat::no_keys(&a.keys, &a.seeds) {
        // Spec §7 `--network` (spec PR 35): before the usage error, as
````

````rust
    // (b)); the card is read first to tell.
    if seat::no_keys(&a.keys, &a.seeds.view()) {
        // Spec §7 `--network` (spec PR 35): before the usage error, as
````

#### Edit R6: `crates/mr-cli/src/common.rs` (replace)

````rust
use crate::out::Sink;

````

````rust
use crate::out::Sink;
use crate::request::ChainRequest;
use std::mem::take;

````

#### Edit R7: `crates/mr-cli/src/common.rs` (replace)

````rust
    pub card: Vec<String>,
}
````

````rust
    pub card: Vec<String>,
}

impl crate::common::ChainArgs {
    /// B1-2: moves every field into a `ChainRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> ChainRequest {
        let crate::common::ChainArgs { card } = self;
        ChainRequest { card: take(card) }
    }
}
````

#### Edit R8: `crates/mr-cli/src/create.rs` (replace)

````rust
use crate::keys::Keys;
use crate::seat::{KeyArgs, SeedArgs};
````

````rust
use crate::keys::Keys;
use crate::request::CreateRequest;
use crate::seat::{KeyArgs, SeedArgs};
````

#### Edit R9: `crates/mr-cli/src/create.rs` (replace)

````rust
use crate::seat::{KeyArgs, SeedArgs};

````

````rust
use crate::seat::{KeyArgs, SeedArgs};
use std::mem::take;

````

#### Edit R10: `crates/mr-cli/src/create.rs` (replace)

````rust

impl CreateArgs {
    fn consents(&self) -> policy::Consents {
````

````rust

impl crate::create::CreateArgs {
    /// B1-2: moves every field into a `CreateRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> CreateRequest {
        let crate::create::CreateArgs {
            template,
            template_preset,
            shapes,
            room,
            addendum_to,
            supersedes,
            replace,
            card,
            no_other_addenda,
            no_other_retired_cards,
            shape_flag_order,
            root,
            root_label_set_id,
            root_first_card,
            root_letters,
            epochs,
            delta_blocks,
            delta_seconds,
            height,
            time,
            keys,
            round,
            sibling,
            sibling_keys,
            no_other_cards_on_these_paths,
            min_lead,
            accept_deadline,
            small_delta,
            accept_stub_mismatch,
            accept_tip,
            slots,
            preset,
            anchor_height,
            anchor_time,
            seat_map,
            word1,
            accept_typed_letter,
            same_seed,
            lockup_slot,
            lockup_no_window,
            reorder_slot,
            far_slot,
            open_slot,
            accept_set_end,
            accept_anchor,
            own_wallet,
            check_all_epochs,
            role,
            heir_card,
            seeds,
            passphrase,
            accept_12_word,
            no_fingerprints,
            horizon,
            min_deposit,
            bundle_card,
            bundle_account,
            hot_child,
            hot,
            hot_on,
            hot_record,
            hot_key,
            hot_parent_passphrase,
            hot_parent_fp,
            retire_child,
            first_hot_child,
            compromised,
            hot_cold_seed,
            heir_holds_hot_path,
            card_order,
            key_owner,
        } = self;
        CreateRequest {
            template: take(template),
            template_preset: take(template_preset),
            shapes: take(shapes),
            room: take(room),
            addendum_to: take(addendum_to),
            supersedes: take(supersedes),
            replace: take(replace),
            card: take(card),
            no_other_addenda: take(no_other_addenda),
            no_other_retired_cards: take(no_other_retired_cards),
            shape_flag_order: take(shape_flag_order),
            root: take(root),
            root_label_set_id: take(root_label_set_id),
            root_first_card: take(root_first_card),
            root_letters: take(root_letters),
            epochs: take(epochs),
            delta_blocks: take(delta_blocks),
            delta_seconds: take(delta_seconds),
            height: take(height),
            time: take(time),
            keys: keys.take_request(),
            round: take(round),
            sibling: take(sibling),
            sibling_keys: take(sibling_keys),
            no_other_cards_on_these_paths: take(no_other_cards_on_these_paths),
            min_lead: take(min_lead),
            accept_deadline: take(accept_deadline),
            small_delta: take(small_delta),
            accept_stub_mismatch: take(accept_stub_mismatch),
            accept_tip: take(accept_tip),
            slots: take(slots),
            preset: take(preset),
            anchor_height: take(anchor_height),
            anchor_time: take(anchor_time),
            seat_map: take(seat_map),
            word1: take(word1),
            accept_typed_letter: take(accept_typed_letter),
            same_seed: take(same_seed),
            lockup_slot: take(lockup_slot),
            lockup_no_window: take(lockup_no_window),
            reorder_slot: take(reorder_slot),
            far_slot: take(far_slot),
            open_slot: take(open_slot),
            accept_set_end: take(accept_set_end),
            accept_anchor: take(accept_anchor),
            own_wallet: take(own_wallet),
            check_all_epochs: take(check_all_epochs),
            role: take(role),
            heir_card: take(heir_card),
            seeds: seeds.take_request(),
            passphrase: take(passphrase),
            accept_12_word: take(accept_12_word),
            no_fingerprints: take(no_fingerprints),
            horizon: take(horizon),
            min_deposit: take(min_deposit),
            bundle_card: take(bundle_card),
            bundle_account: take(bundle_account),
            hot_child: take(hot_child),
            hot: take(hot),
            hot_on: take(hot_on),
            hot_record: take(hot_record),
            hot_key: take(hot_key),
            hot_parent_passphrase: take(hot_parent_passphrase),
            hot_parent_fp: take(hot_parent_fp),
            retire_child: take(retire_child),
            first_hot_child: take(first_hot_child),
            compromised: take(compromised),
            hot_cold_seed: take(hot_cold_seed),
            heir_holds_hot_path: take(heir_holds_hot_path),
            card_order: take(card_order),
            key_owner: take(key_owner),
        }
    }
}

impl CreateRequest {
    fn consents(&self) -> policy::Consents {
````

#### Edit R11: `crates/mr-cli/src/create.rs` (replace)

````rust
/// `--round <r>` or `--round @j=<r>` (repeatable), by stored seat.
fn rounds(a: &CreateArgs, nb: &Numbering) -> Result<BTreeMap<u8, u32>, Failure> {
    let mut all: Option<u32> = None;
````

````rust
/// `--round <r>` or `--round @j=<r>` (repeatable), by stored seat.
fn rounds(a: &CreateRequest, nb: &Numbering) -> Result<BTreeMap<u8, u32>, Failure> {
    let mut all: Option<u32> = None;
````

#### Edit R12: `crates/mr-cli/src/create.rs` (replace)

````rust
fn table_rows(
    a: &CreateArgs,
    walk: &Walk,
````

````rust
fn table_rows(
    a: &CreateRequest,
    walk: &Walk,
````

#### Edit R13: `crates/mr-cli/src/create.rs` (replace)

````rust
/// The template text and whether it came from a preset.
fn template_text(a: &CreateArgs) -> Result<(String, Option<&'static str>), Failure> {
    match (&a.template, &a.template_preset) {
````

````rust
/// The template text and whether it came from a preset.
fn template_text(a: &CreateRequest) -> Result<(String, Option<&'static str>), Failure> {
    match (&a.template, &a.template_preset) {
````

#### Edit R14: `crates/mr-cli/src/create.rs` (replace)

````rust
/// as in every verb's output ([`crate::out`]; review M13a I-3, r4).
pub fn run(a: &CreateArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    // Spec §5d *What `create` checks, in order*, steps 2 to 9: a chain run
````

````rust
/// as in every verb's output ([`crate::out`]; review M13a I-3, r4).
pub fn run(a: &CreateRequest, network: Network, r: &mut Report) -> Result<u8, Failure> {
    // Spec §5d *What `create` checks, in order*, steps 2 to 9: a chain run
````

#### Edit R15: `crates/mr-cli/src/create.rs` (replace)

````rust
pub(crate) fn run_upgrade(
    a: &CreateArgs,
    raw: &uprun::UpgradeRaw,
````

````rust
pub(crate) fn run_upgrade(
    a: &CreateRequest,
    raw: &uprun::UpgradeRaw,
````

#### Edit R16: `crates/mr-cli/src/create.rs` (replace)

````rust
fn run_mapped(
    a: &CreateArgs,
    raw: Option<&uprun::UpgradeRaw>,
````

````rust
fn run_mapped(
    a: &CreateRequest,
    raw: Option<&uprun::UpgradeRaw>,
````

#### Edit R17: `crates/mr-cli/src/create.rs` (replace)

````rust
fn run_numbered(
    a: &CreateArgs,
    raw: Option<&uprun::UpgradeRaw>,
````

````rust
fn run_numbered(
    a: &CreateRequest,
    raw: Option<&uprun::UpgradeRaw>,
````

#### Edit R18: `crates/mr-cli/src/create.rs` (replace)

````rust
fn remint_inputs(
    a: &CreateArgs,
    upgrade: bool,
````

````rust
fn remint_inputs(
    a: &CreateRequest,
    upgrade: bool,
````

#### Edit R19: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
use super::sibling::{self, Given};
use super::{CreateArgs, seedrun};
use crate::common::{Failure, Report};
````

````rust
use super::sibling::{self, Given};
use super::{CreateRequest, seedrun};
use crate::common::{Failure, Report};
````

#### Edit R20: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
fn later_seat_map(
    a: &CreateArgs,
    m: u8,
````

````rust
fn later_seat_map(
    a: &CreateRequest,
    m: u8,
````

#### Edit R21: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    run: &ChainRun,
    a: &CreateArgs,
    hot_seat: Option<u8>,
````

````rust
    run: &ChainRun,
    a: &CreateRequest,
    hot_seat: Option<u8>,
````

#### Edit R22: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
pub(crate) fn prelude(
    a: &CreateArgs,
    network: Network,
````

````rust
pub(crate) fn prelude(
    a: &CreateRequest,
    network: Network,
````

#### Edit R23: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    fn read(
        a: &CreateArgs,
        seed_set: &Option<SeedSet>,
````

````rust
    fn read(
        a: &CreateRequest,
        seed_set: &Option<SeedSet>,
````

#### Edit R24: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
fn addendum(
    a: &CreateArgs,
    network: Network,
````

````rust
fn addendum(
    a: &CreateRequest,
    network: Network,
````

#### Edit R25: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
fn successor(
    a: &CreateArgs,
    network: Network,
````

````rust
fn successor(
    a: &CreateRequest,
    network: Network,
````

#### Edit R26: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    fn read(
        a: &CreateArgs,
        network: Network,
````

````rust
    fn read(
        a: &CreateRequest,
        network: Network,
````

#### Edit R27: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
fn step7_letters(
    a: &CreateArgs,
    m: u8,
````

````rust
fn step7_letters(
    a: &CreateRequest,
    m: u8,
````

#### Edit R28: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
/// reads them (a seat a room successor drops is left out).
fn replace_on_card(a: &CreateArgs, run: &ChainRun) -> BTreeSet<u8> {
    a.replace
````

````rust
/// reads them (a seat a room successor drops is left out).
fn replace_on_card(a: &CreateRequest, run: &ChainRun) -> BTreeSet<u8> {
    a.replace
````

#### Edit R29: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
/// `@<h>` whose letter on `card` (the new card) is not its live letter.
fn seed_replaced(a: &CreateArgs, run: &ChainRun, card: &Card, h: Option<u8>) -> BTreeSet<u8> {
    replace_on_card(a, run)
````

````rust
/// `@<h>` whose letter on `card` (the new card) is not its live letter.
fn seed_replaced(a: &CreateRequest, run: &ChainRun, card: &Card, h: Option<u8>) -> BTreeSet<u8> {
    replace_on_card(a, run)
````

#### Edit R30: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
/// `--addendum-to` or `--supersedes` card.
pub(crate) fn t21_letters(a: &CreateArgs, run: &ChainRun, card: &Card) -> Vec<u8> {
    let Some(letters) = run.root_made.letters.as_ref() else {
````

````rust
/// `--addendum-to` or `--supersedes` card.
pub(crate) fn t21_letters(a: &CreateRequest, run: &ChainRun, card: &Card) -> Vec<u8> {
    let Some(letters) = run.root_made.letters.as_ref() else {
````

#### Edit R31: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
pub(crate) fn rehearsal_letters(
    a: &CreateArgs,
    run: &ChainRun,
````

````rust
pub(crate) fn rehearsal_letters(
    a: &CreateRequest,
    run: &ChainRun,
````

#### Edit R32: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
pub(crate) fn heir_check_lines(
    a: &CreateArgs,
    run: &ChainRun,
````

````rust
pub(crate) fn heir_check_lines(
    a: &CreateRequest,
    run: &ChainRun,
````

#### Edit R33: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
use super::sibling::{self, Given};
use super::{CreateArgs, Numbering};
use crate::common::{Failure, ask, ask_secret};
````

````rust
use super::sibling::{self, Given};
use super::{CreateRequest, Numbering};
use crate::common::{Failure, ask, ask_secret};
````

#### Edit R34: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
pub fn history(
    a: &CreateArgs,
    given: &[Given],
````

````rust
pub fn history(
    a: &CreateRequest,
    given: &[Given],
````

#### Edit R35: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
        &self,
        a: &CreateArgs,
        network: Network,
````

````rust
        &self,
        a: &CreateRequest,
        network: Network,
````

#### Edit R36: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust

use super::CreateArgs;
use super::sibling::Given;
````

````rust

use super::CreateRequest;
use super::sibling::Given;
````

#### Edit R37: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
pub fn step1(
    a: &CreateArgs,
    network: Network,
````

````rust
pub fn step1(
    a: &CreateRequest,
    network: Network,
````

#### Edit R38: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
/// (and T24's warning with `--root-label-set-id`), before any further check.
pub fn read_roots(a: &CreateArgs, network: Network) -> Result<Vec<RootRun>, Failure> {
    let mut out = Vec::with_capacity(a.root.len());
````

````rust
/// (and T24's warning with `--root-label-set-id`), before any further check.
pub fn read_roots(a: &CreateRequest, network: Network) -> Result<Vec<RootRun>, Failure> {
    let mut out = Vec::with_capacity(a.root.len());
````

#### Edit R39: `crates/mr-cli/src/create/seedrun.rs` (replace)

````rust

use super::CreateArgs;
use crate::common::{Failure, Report};
````

````rust

use super::CreateRequest;
use crate::common::{Failure, Report};
````

#### Edit R40: `crates/mr-cli/src/create/seedrun.rs` (replace)

````rust
/// echoed: a malformed one is named by its position among the flags.
fn passphrases(a: &CreateArgs) -> Result<Vec<(PassphraseKey, Zeroizing<String>)>, Failure> {
    parse_passphrases(&a.passphrase)
````

````rust
/// echoed: a malformed one is named by its position among the flags.
fn passphrases(a: &CreateRequest) -> Result<Vec<(PassphraseKey, Zeroizing<String>)>, Failure> {
    parse_passphrases(&a.passphrase)
````

#### Edit R41: `crates/mr-cli/src/create/seedrun.rs` (replace)

````rust
/// report's seed-print channel.
pub fn read(a: &CreateArgs, r: &mut Report) -> Result<Option<SeedSet>, Failure> {
    if a.seeds.seeds.is_empty() {
````

````rust
/// report's seed-print channel.
pub fn read(a: &CreateRequest, r: &mut Report) -> Result<Option<SeedSet>, Failure> {
    if a.seeds.seeds.is_empty() {
````

#### Edit R42: `crates/mr-cli/src/create/sibling.rs` (replace)

````rust

use super::CreateArgs;
use crate::common::{Failure, Report, read_card_any_network};
````

````rust

use super::CreateRequest;
use crate::common::{Failure, Report, read_card_any_network};
````

#### Edit R43: `crates/mr-cli/src/create/sibling.rs` (replace)

````rust
/// Every given card, in command-line order.
pub fn read_all(a: &CreateArgs, network: Network, r: &mut Report) -> Result<Vec<Given>, Failure> {
    if a.key_owner.iter().any(Option::is_none) {
````

````rust
/// Every given card, in command-line order.
pub fn read_all(
    a: &CreateRequest,
    network: Network,
    r: &mut Report,
) -> Result<Vec<Given>, Failure> {
    if a.key_owner.iter().any(Option::is_none) {
````

#### Edit R44: `crates/mr-cli/src/export.rs` (replace)

````rust

use crate::common::{CardString, Failure, Report, read_card};
use crate::keys::Keys;
````

````rust

use crate::common::{CardString, Failure, Report, read_card, seating_card};
use crate::keys::Keys;
````

#### Edit R45: `crates/mr-cli/src/export.rs` (replace)

````rust
use crate::keys::Keys;
use crate::seat::{KeyArgs, SeedArgs};
````

````rust
use crate::keys::Keys;
use crate::request::{ExportRequest, SeedRequest};
use crate::seat::{KeyArgs, SeedArgs};
````

#### Edit R46: `crates/mr-cli/src/export.rs` (replace)

````rust
use crate::seat::{KeyArgs, SeedArgs};

````

````rust
use crate::seat::{KeyArgs, SeedArgs};
use std::mem::take;

````

#### Edit R47: `crates/mr-cli/src/export.rs` (replace)

````rust
    pub seat_checks: crate::seat::SeatCheckArgs,
}
````

````rust
    pub seat_checks: crate::seat::SeatCheckArgs,
}

impl crate::export::ExportArgs {
    /// B1-2: moves every field into a `ExportRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> ExportRequest {
        let crate::export::ExportArgs {
            card,
            more,
            keys,
            seeds,
            height,
            time,
            horizon,
            epochs,
            exhaustive,
            next,
            history,
            child,
            try_seatings,
            heir_file,
            no_child_discovery,
            seat_checks,
        } = self;
        ExportRequest {
            card: take(card),
            more: take(more),
            keys: keys.take_request(),
            seeds: seeds.take_request(),
            height: take(height),
            time: take(time),
            horizon: take(horizon),
            epochs: take(epochs),
            exhaustive: take(exhaustive),
            next: take(next),
            history: take(history),
            child: take(child),
            try_seatings: take(try_seatings),
            heir_file: take(heir_file),
            no_child_discovery: take(no_child_discovery),
            seat_checks: seat_checks.take_request(),
        }
    }
}
````

#### Edit R48: `crates/mr-cli/src/export.rs` (replace)

````rust
/// Runs `export`.
pub fn run(a: &ExportArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    let (k, targets) = next_targets(&a.next)?;
````

````rust
/// Runs `export`.
pub fn run(a: &ExportRequest, network: Network, r: &mut Report) -> Result<u8, Failure> {
    let (k, targets) = next_targets(&a.next)?;
````

#### Edit R49: `crates/mr-cli/src/export.rs` (replace)

````rust
    // (b)); a card with a seat it does not key does.
    if crate::seat::no_keys(&a.keys, &a.seeds)
        && runs
````

````rust
    // (b)); a card with a seat it does not key does.
    if crate::seat::no_keys(&a.keys, &a.seeds.view())
        && runs
````

#### Edit R50: `crates/mr-cli/src/export.rs` (replace)

````rust
        let last = card_last_epoch(&c.card);
        let hot = crate::common::seating_card(&c.card, network).hot.is_some();
        // A card any of whose rows the row check refuses never finds
````

````rust
        let last = card_last_epoch(&c.card);
        let hot = seating_card(&c.card, network).hot.is_some();
        // A card any of whose rows the row check refuses never finds
````

#### Edit R51: `crates/mr-cli/src/export.rs` (replace)

````rust
    seeds: &[usize],
    args: &SeedArgs,
    read_as: &[(usize, mr_codec::seeds::SeedLanguage)],
````

````rust
    seeds: &[usize],
    args: &SeedRequest,
    read_as: &[(usize, mr_codec::seeds::SeedLanguage)],
````

#### Edit R52: `crates/mr-cli/src/export.rs` (replace)

````rust
    keys: &Keys,
    seed_args: &SeedArgs,
    read_as: &[(usize, mr_codec::seeds::SeedLanguage)],
````

````rust
    keys: &Keys,
    seed_args: &SeedRequest,
    read_as: &[(usize, mr_codec::seeds::SeedLanguage)],
````

#### Edit R53: `crates/mr-cli/src/handout.rs` (replace)

````rust
use crate::common::{Failure, Report};

````

````rust
use crate::common::{Failure, Report};
use crate::request::{GuardRequest, TipRequest};
use std::mem::take;

````

#### Edit R54: `crates/mr-cli/src/handout.rs` (replace)

````rust

impl TipArgs {
    /// The tip.
````

````rust

impl crate::handout::TipArgs {
    /// B1-2: moves every field into a `TipRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> TipRequest {
        let crate::handout::TipArgs {
            height,
            time,
            accept_tip,
        } = self;
        TipRequest {
            height: take(height),
            time: take(time),
            accept_tip: take(accept_tip),
        }
    }

    /// B1-3: a copy as a `TipRequest` (public values only).
    pub fn request(&self) -> TipRequest {
        let crate::handout::TipArgs {
            height,
            time,
            accept_tip,
        } = self;
        TipRequest {
            height: *height,
            time: *time,
            accept_tip: *accept_tip,
        }
    }

    /// [`TipRequest::tip`] on this run's values.
    pub fn tip(&self) -> Tip {
        self.request().tip()
    }

    /// [`TipRequest::check`] on this run's values.
    pub fn check(
        &self,
        network: Network,
        refuse: bool,
        info: &mut Vec<String>,
        r: &mut Report,
    ) -> Result<Tip, Failure> {
        self.request().check(network, refuse, info, r)
    }
}

impl TipRequest {
    /// The tip.
````

#### Edit R55: `crates/mr-cli/src/handout.rs` (replace)

````rust

impl GuardArgs {
    /// The consents.
````

````rust

impl crate::handout::GuardArgs {
    /// B1-2: moves every field into a `GuardRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> GuardRequest {
        let crate::handout::GuardArgs {
            open_slot,
            accept_clamped,
            reorder_slot,
            lockup_slot,
            lockup_no_window,
            accept_deadline,
            beyond_horizon,
            min_lead,
        } = self;
        GuardRequest {
            open_slot: take(open_slot),
            accept_clamped: take(accept_clamped),
            reorder_slot: take(reorder_slot),
            lockup_slot: take(lockup_slot),
            lockup_no_window: take(lockup_no_window),
            accept_deadline: take(accept_deadline),
            beyond_horizon: take(beyond_horizon),
            min_lead: take(min_lead),
        }
    }

    /// B1-3: a copy as a `GuardRequest` (public values only).
    pub fn request(&self) -> GuardRequest {
        let crate::handout::GuardArgs {
            open_slot,
            accept_clamped,
            reorder_slot,
            lockup_slot,
            lockup_no_window,
            accept_deadline,
            beyond_horizon,
            min_lead,
        } = self;
        GuardRequest {
            open_slot: *open_slot,
            accept_clamped: *accept_clamped,
            reorder_slot: *reorder_slot,
            lockup_slot: *lockup_slot,
            lockup_no_window: *lockup_no_window,
            accept_deadline: *accept_deadline,
            beyond_horizon: *beyond_horizon,
            min_lead: *min_lead,
        }
    }

    /// [`GuardRequest::consents`] on this run's values.
    pub fn consents(&self) -> Consents {
        self.request().consents()
    }

    /// [`GuardRequest::lead`] on this run's values.
    pub fn lead(&self) -> Lead {
        self.request().lead()
    }
}

impl GuardRequest {
    /// The consents.
````

#### Edit R56: `crates/mr-cli/src/main.rs` (replace)

````rust
mod repair;
mod root;
````

````rust
mod repair;
#[allow(dead_code)]
mod request;
mod root;
````

#### Edit R57: `crates/mr-cli/src/main.rs` (replace)

````rust
    match cli.command {
        Command::Create(a) => create::run(&a, cli.network, r),
        Command::Upgrade(mut a) => upgrade::run(&mut a, cli.network, r),
````

````rust
    match cli.command {
        Command::Create(mut a) => create::run(&a.take_request(), cli.network, r),
        Command::Upgrade(mut a) => upgrade::run(&mut a, cli.network, r),
````

#### Edit R58: `crates/mr-cli/src/main.rs` (replace)

````rust
        ),
        Command::Verify(a) => verify::run(&a, cli.network, r),
        Command::Member(a) => member::run(&a, cli.network, r),
````

````rust
        ),
        Command::Verify(mut a) => verify::run(&a.take_request(), cli.network, r),
        Command::Member(a) => member::run(&a, cli.network, r),
````

#### Edit R59: `crates/mr-cli/src/main.rs` (replace)

````rust
        Command::Member(a) => member::run(&a, cli.network, r),
        Command::Address(a) => address::run(&a, cli.network, r),
        Command::Current(a) => current::run(&a, cli.network, r),
````

````rust
        Command::Member(a) => member::run(&a, cli.network, r),
        Command::Address(mut a) => address::run(&a.take_request(), cli.network, r),
        Command::Current(a) => current::run(&a, cli.network, r),
````

#### Edit R60: `crates/mr-cli/src/main.rs` (replace)

````rust
        Command::Current(a) => current::run(&a, cli.network, r),
        Command::Export(a) => export::run(&a, cli.network, r),
        Command::Root(a) => root::run(&a, cli.network, r),
````

````rust
        Command::Current(a) => current::run(&a, cli.network, r),
        Command::Export(mut a) => export::run(&a.take_request(), cli.network, r),
        Command::Root(a) => root::run(&a, cli.network, r),
````

#### Edit R61: `crates/mr-cli/src/member.rs` (replace)

````rust
    // registration check refuses without.
    if seat::no_keys(&a.keys, &a.seeds) && !seat::fully_keyed(&card, network) {
        return Err(Failure::usage(
````

````rust
    // registration check refuses without.
    if seat::no_keys(&a.keys.request(), &a.seeds.view()) && !seat::fully_keyed(&card, network) {
        return Err(Failure::usage(
````

#### Edit R62: `crates/mr-cli/src/request.rs` (append)

````rust
//! The inputs of `create`, `verify`, `export` and `address`
//! (design/SPEC_mr_codec_api.md section 3.6).

use crate::common::{Failure, Report};
use crate::export::ChildArg;
use mr_codec::seeds::{SeedOptions, SeedSet};

/// `mr create`'s inputs (spec §7 `create`), one field per flag of `CreateArgs`, same
/// names and types. **Secret**: `passphrase`, `word1` and `hot_record` carry seed
/// material, so this has no `Clone` and no `Debug`, and they are scrubbed on drop
/// (the seeds by `SeedRequest`).
pub struct CreateRequest {
    /// The template (BIP 388 form, `@j` placeholders in any order).
    pub template: Option<String>,
    /// A template preset instead of a template: owner-heir, 2of3-heir,
    /// 3of5-2heirs, or any of them with `-tr` (taproot under
    /// `UNSPENDABLE(liana)`).
    pub template_preset: Option<String>,
    /// The card's shapes, one block per shape (`template` in card seats or
    /// `preset`, `slots`, `epochs`, `delta-*`, `anchor-*`, `own-wallet`;
    /// blocks separated by an empty line), in place of the template and
    /// its table flags.
    pub shapes: Option<std::path::PathBuf>,
    /// The slots kept for later shapes (`--room`).
    pub room: Option<u16>,
    /// Make an addendum of the live base card given, its shapes from
    /// `--shapes` (required; spec §5d).
    pub addendum_to: Option<String>,
    /// Make a successor of the live base card given: a carry-over
    /// successor without `--room`, a room successor with it (spec §5d).
    pub supersedes: Option<String>,
    /// A seat the successor replaces, in card seats (repeatable; only with
    /// `--supersedes`).
    pub replace: Vec<String>,
    /// Another card of the chain: each addendum of the live base card and
    /// any retired card (repeatable; one card per value, a chunked card's
    /// strings in one value separated by spaces).
    pub card: Vec<String>,
    /// Attest that the live base card has no addendum (required when no
    /// `--card` is an addendum of it).
    pub no_other_addenda: bool,
    /// Attest that every retired card of the chain is given with `--card`
    /// (required when the live base card is a successor).
    pub no_other_retired_cards: bool,
    /// The flags a carry-over successor refuses, in command-line order
    /// (spec §5d *The shapes a room successor takes*: "the first such flag
    /// on the command line"), recorded by `CreateArgs::record_order`.
    pub shape_flag_order: Vec<String>,
    /// A root, typed at its prompt (fold I, spec §7 `create`): give `-` once
    /// per root; its words or ms1 string go on stdin, never an argument.
    pub root: Vec<String>,
    /// Put the card's set id on every root plate's label (T24; only with
    /// `--root -`).
    pub root_label_set_id: bool,
    /// Confirm that no card was ever made from the roots given (`--root-first-card`).
    pub root_first_card: bool,
    /// The letters of the root-made seats on a later card (`--root-letters`): letters B … P, each once.
    pub root_letters: Option<std::collections::BTreeSet<u8>>,
    /// Admit a delta that no slot uses (anchor-only epochs).
    pub epochs: bool,
    /// The height delta Δ in blocks (a preset's default: 65,536).
    pub delta_blocks: Option<u32>,
    /// The time delta Δ in seconds.
    pub delta_seconds: Option<u32>,
    /// The tip's block height (`blocks` in your node's `bitcoin-cli getblockchaininfo`).
    pub height: Option<u32>,
    /// The tip's median time past, unix seconds (any u32) (`mediantime` in your node's `bitcoin-cli getblockchaininfo`).
    pub time: Option<u32>,
    /// The keys (`--keys`, `--keys-file`).
    pub keys: KeyRequest,
    /// Every seat's key round (`<r>`), or one seat's (`@j=<r>`, typed
    /// numbering); default 0.
    pub round: Vec<String>,
    /// An existing card of the owner's on these origin paths, or a hot-child
    /// history card (a chunked card's strings in one value, separated by
    /// spaces); repeat for each card.
    pub sibling: Vec<String>,
    /// The keys of the `--sibling` or `--bundle-card` before it (mk1 plates
    /// or records), for the collision test.
    pub sibling_keys: Vec<String>,
    /// Attest that no other card of yours is on these origin paths.
    pub no_other_cards_on_these_paths: bool,
    /// The minimum lead, in days (default 30; 0 admitted).
    pub min_lead: u32,
    /// Accept a deadline already past or closer than --min-lead.
    pub accept_deadline: bool,
    /// Accept a delta below 16,384 blocks or 9,830,400 s.
    pub small_delta: bool,
    /// Take a plate whose policy-id stub is not this card's.
    pub accept_stub_mismatch: bool,
    /// Accept a tip whose height and time disagree with this release's
    /// anchor by more than 180 days.
    pub accept_tip: bool,
    /// The slot table as a rows file: one row per line, one operation per
    /// unit in `mr units` order.
    pub slots: Option<std::path::PathBuf>,
    /// The slot table as a preset: none or classic.
    pub preset: Option<String>,
    /// The height anchor (a height delta with no template height after()).
    pub anchor_height: Option<u32>,
    /// The time anchor (a time delta with no template time after()).
    pub anchor_time: Option<u32>,
    /// One seed letter per stored seat, comma-separated (e.g. A,C,F).
    pub seat_map: Option<String>,
    /// One seat's letter from its seed's first word (`@j=<word>`, typed
    /// numbering).
    pub word1: Vec<String>,
    /// Admit a typed letter nothing confirms on a card without fingerprints
    /// (`@j`, typed numbering).
    pub accept_typed_letter: Vec<String>,
    /// Accept two seats of the template filled by one seed.
    pub same_seed: bool,
    /// Accept a lock-up slot (no path spends without a lock).
    pub lockup_slot: bool,
    /// Accept a lock-up window shorter than --min-lead.
    pub lockup_no_window: bool,
    /// Accept a row whose paths open in another order than at slot 0.
    pub reorder_slot: bool,
    /// Accept a row whose path opens 5 years or more after slot 0's.
    pub far_slot: bool,
    /// Accept an open own-wallet row (sets its open-consent bit).
    pub open_slot: bool,
    /// Accept a slot or time delta that ends before the tip plus the
    /// horizon.
    pub accept_set_end: bool,
    /// Accept an anchor before the tip or beyond the tip plus the horizon.
    pub accept_anchor: bool,
    /// Mark rows as their own wallets (slots, comma-separated).
    pub own_wallet: Vec<usize>,
    /// Run the reorder and lock-up window tests to each row's last valid
    /// epoch, not two horizons past the tip.
    pub check_all_epochs: bool,
    /// A participant: `<name>=creator|heir|cosigner:<seeds>` or
    /// `<name>=helper`; one per participant.
    pub role: Vec<String>,
    /// An heir role's card mode: `<name>=sealed|executor:<helper>|open`
    /// (default `sealed`: the card and the kit's mk1 plates in a
    /// tamper-evident bag in the kit).
    pub heir_card: Vec<String>,
    /// The seeds and their per-seed flags (`--seeds`, `--seed-language`, `--accept-seed-language`).
    pub seeds: SeedRequest,
    /// A seed's BIP-39 passphrase, by input position (`<n>=…`) or by a letter
    /// one given seed has.
    pub passphrase: Vec<String>,
    /// Accept 12-word seed n.
    pub accept_12_word: Vec<usize>,
    /// Leave out the Fingerprints TLV.
    pub no_fingerprints: bool,
    /// The heir's default scan horizon in years (11 … 31; 10 is the default,
    /// written by omitting the field).
    pub horizon: Option<u32>,
    /// The minimum sensible deposit to print, in sat.
    pub min_deposit: Option<u64>,
    /// A bundle card (mr1 or md1): the list names it, and it is a sibling
    /// too; repeat for each.
    pub bundle_card: Vec<String>,
    /// A bundle account `<seed>:<purpose>:<n>` (a letter or `held`).
    pub bundle_account: Vec<String>,
    /// Derive the hot child from the seed with this letter: `<letter>:<12|24>`.
    pub hot_child: Option<String>,
    /// The hot seat (`@j`, typed numbering): the hot child fills it.
    pub hot: Option<String>,
    /// Share the hot device with a given card (its set id or 32-bit
    /// prefix); without `--hot`, name that card's cheap hot wallet on this
    /// card (the sharing form).
    pub hot_on: Vec<String>,
    /// The hot child's public record in place of its parent seed:
    /// `<letter>/<12|24>/<i>=<word>`, the child's word 1 (repeat for each
    /// child tried and not used; the highest index at `--hot-child`'s
    /// length is the hot child).
    pub hot_record: Vec<String>,
    /// The hot child's `[fingerprint/path]xpub` records, one per path: its
    /// BIP 86, 84, 49 and 44 accounts and the hot seat's path.
    pub hot_key: Vec<String>,
    /// Whether seed L had a passphrase when the hot child was made.
    pub hot_parent_passphrase: Option<String>,
    /// Seed L's master fingerprint, with the passphrase the child was made
    /// with, as its signer shows it (eight hex digits).
    pub hot_parent_fp: Option<String>,
    /// A retired child of the parent: `<letter>/<12|24>/<i>`.
    pub retire_child: Vec<String>,
    /// Attest that this is the parent's first hot child.
    pub first_hot_child: Vec<String>,
    /// Declare a given card compromised (its set id or 32-bit prefix).
    pub compromised: Vec<String>,
    /// Accept a seed on a short single-key path and in a quorum of one
    /// template.
    pub hot_cold_seed: bool,
    /// Admit an heir role listing `hot` whose slot-0 spend-today test fires
    /// only with the hot seat.
    pub heir_holds_hot_path: bool,
    /// The given cards in command-line order: (`--bundle-card`?, index in
    /// its flag's list). Filled by `CreateArgs::record_order`.
    pub card_order: Vec<(bool, usize)>,
    /// For each `--sibling-keys` value, the index in `card_order` of the
    /// card flag before it (`None`: before any card flag).
    pub key_owner: Vec<Option<usize>>,
}

impl Default for CreateRequest {
    fn default() -> Self {
        CreateRequest {
            template: Default::default(),
            template_preset: Default::default(),
            shapes: Default::default(),
            room: Default::default(),
            addendum_to: Default::default(),
            supersedes: Default::default(),
            replace: Default::default(),
            card: Default::default(),
            no_other_addenda: Default::default(),
            no_other_retired_cards: Default::default(),
            shape_flag_order: Default::default(),
            root: Default::default(),
            root_label_set_id: Default::default(),
            root_first_card: Default::default(),
            root_letters: Default::default(),
            epochs: Default::default(),
            delta_blocks: Default::default(),
            delta_seconds: Default::default(),
            height: Default::default(),
            time: Default::default(),
            keys: Default::default(),
            round: Default::default(),
            sibling: Default::default(),
            sibling_keys: Default::default(),
            no_other_cards_on_these_paths: Default::default(),
            min_lead: 30,
            accept_deadline: Default::default(),
            small_delta: Default::default(),
            accept_stub_mismatch: Default::default(),
            accept_tip: Default::default(),
            slots: Default::default(),
            preset: Default::default(),
            anchor_height: Default::default(),
            anchor_time: Default::default(),
            seat_map: Default::default(),
            word1: Default::default(),
            accept_typed_letter: Default::default(),
            same_seed: Default::default(),
            lockup_slot: Default::default(),
            lockup_no_window: Default::default(),
            reorder_slot: Default::default(),
            far_slot: Default::default(),
            open_slot: Default::default(),
            accept_set_end: Default::default(),
            accept_anchor: Default::default(),
            own_wallet: Default::default(),
            check_all_epochs: Default::default(),
            role: Default::default(),
            heir_card: Default::default(),
            seeds: Default::default(),
            passphrase: Default::default(),
            accept_12_word: Default::default(),
            no_fingerprints: Default::default(),
            horizon: Default::default(),
            min_deposit: Default::default(),
            bundle_card: Default::default(),
            bundle_account: Default::default(),
            hot_child: Default::default(),
            hot: Default::default(),
            hot_on: Default::default(),
            hot_record: Default::default(),
            hot_key: Default::default(),
            hot_parent_passphrase: Default::default(),
            hot_parent_fp: Default::default(),
            retire_child: Default::default(),
            first_hot_child: Default::default(),
            compromised: Default::default(),
            hot_cold_seed: Default::default(),
            heir_holds_hot_path: Default::default(),
            card_order: Default::default(),
            key_owner: Default::default(),
        }
    }
}

impl Drop for CreateRequest {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.passphrase.zeroize();
        self.word1.zeroize();
        self.hot_record.zeroize();
    }
}

/// `mr verify`'s inputs, one field per flag of `VerifyArgs`. **Secret**: `hot_record`
/// may carry the child's word 1 and `passphrase` is seed L's, so this has no `Clone`
/// and no `Debug`, and both are scrubbed on drop.
#[derive(Default)]
pub struct VerifyRequest {
    /// The card's strings (one, or each chunk of a chunked card).
    pub card: Vec<String>,
    /// Check `--seeds` against the seat-key lines of a sealed or
    /// executor-mode heir's kit, reading no card: a file, or the text
    /// itself; only lines that begin "seat key:" are read.
    pub seat_lines: Option<String>,
    /// Fails unless the card's set id is ID (16 hex digits).
    pub set_id: Option<String>,
    /// Fails unless the card digest is D (16 hex digits, not `export`'s
    /// 8-digit `[card …]` prefix): proves this engraving.
    pub digest: Option<String>,
    /// Checks that member (0, 0) matches this md1 card (its strings in one
    /// value, separated by spaces).
    pub against: Option<String>,
    /// The keys (`--keys`, `--keys-file`).
    pub keys: KeyRequest,
    /// The seeds and their per-seed flags (`--seeds`, `--seed-language`, `--accept-seed-language`).
    pub seeds: SeedRequest,
    /// The `--seat-check` values.
    pub seat_checks: SeatCheckRequest,
    /// The other cards of the chain (`--card`).
    pub chain: ChainRequest,
    /// The parentage form: the hot child's public record this card was
    /// minted from, `<letter>/<12|24>/<i>[=<word>]` (its word 1 optional).
    pub hot_record: Option<String>,
    /// The hot child's `[fingerprint/path]xpub` records, as the mint was
    /// given them.
    pub hot_key: Vec<String>,
    /// Whether seed L had a passphrase when the hot child was made.
    pub hot_parent_passphrase: Option<String>,
    /// Seed L's BIP-39 passphrase, by its input position (`<n>=…`) or its
    /// letter, in place of the prompt (the parentage form only; it stays in
    /// the shell's history).
    pub passphrase: Vec<String>,
    /// Seed L's master fingerprint, as the mint was given it.
    pub hot_parent_fp: Option<String>,
    /// A history card the mint was given with `--sibling` (a chunked
    /// card's strings in one value, separated by spaces).
    pub sibling: Vec<String>,
    /// The keys of the `--sibling` or `--bundle-card` before it.
    pub sibling_keys: Vec<String>,
    /// A history card the mint was given with `--bundle-card`.
    pub bundle_card: Vec<String>,
    /// A retired child of the parent, as the mint was given it.
    pub retire_child: Vec<String>,
    /// A given card declared compromised, as the mint was given it.
    pub compromised: Vec<String>,
    /// `--first-hot-child`, as the mint was given it.
    pub first_hot_child: Vec<String>,
    /// `--hot-on`, as the mint was given it.
    pub hot_on: Vec<String>,
    /// The given cards in command-line order (`create`'s
    /// `crate::create::CreateArgs::card_order`).
    pub card_order: Vec<(bool, usize)>,
    /// For each `--sibling-keys` value, the card flag before it.
    pub key_owner: Vec<Option<usize>>,
}

impl Drop for VerifyRequest {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.hot_record.zeroize();
        self.passphrase.zeroize();
    }
}

/// `mr export`'s inputs, one field per flag of `ExportArgs`. Holds a `SeedRequest`,
/// so no `Clone` and no `Debug`.
#[derive(Default)]
pub struct ExportRequest {
    /// The card's strings (one, or each chunk of a chunked card).
    pub card: Vec<String>,
    /// Another card of the bundle or of this set's chain, scanned with the
    /// same keys or seeds (a chunked card's strings in one value, separated
    /// by spaces); repeat for each card.
    pub more: Vec<String>,
    /// The keys (`--keys`, `--keys-file`).
    pub keys: KeyRequest,
    /// The seeds and their per-seed flags (`--seeds`, `--seed-language`, `--accept-seed-language`).
    pub seeds: SeedRequest,
    /// The tip's block height (with --time; `blocks` in your node's
    /// `bitcoin-cli getblockchaininfo`): the default scan, epochs 0 … e_hi.
    pub height: Option<u32>,
    /// The tip's median time past, unix seconds (with --height; `mediantime`
    /// in your node's `bitcoin-cli getblockchaininfo`).
    pub time: Option<u32>,
    /// The horizon in years (default: the card's horizon field, else 10).
    pub horizon: Option<u32>,
    /// Scan epochs a … b (inclusive) instead of the default range.
    pub epochs: Option<(u64, u64)>,
    /// Scan every valid epoch.
    pub exhaustive: bool,
    /// Emit window k of the run (k ≥ 1, or 0 with a target; at most
    /// 2,147,482), optionally narrowed to targets, repeated with one k:
    /// `[<digest prefix>:]<e>/<s>`, or a bundle entry (`held:84:0`,
    /// `C:84:0`, `A/24/0:86:0`). SAME_ARGUMENTS, in a command `export`
    /// prints, is this run's arguments less its --next, --heir-file and
    /// --history values.
    pub next: Vec<mr_codec::export::Next>,
    /// Check history, spent or not: the gap-20 address-index output and the
    /// Core rescan, instead of the quick scan.
    pub history: bool,
    /// Declare given seed n to be the child `<letter>/<len>/<i>` a bundle
    /// entry names (e.g. `2=A/24/0`), as a `hot` kit's child plate reads.
    pub child: Vec<ChildArg>,
    /// Export every seating of the undecided seats, up to K! of them
    /// (default K = 4, i.e. 24).
    pub try_seatings: Option<u32>,
    /// Also write window 0's calls, headed by the set id, card digest, tip,
    /// horizon and epoch range, to this file: a pre-exported fallback whose
    /// scan calls need no `mr` and whose spend lines run `mr member` (it
    /// holds every descriptor, so every address).
    pub heir_file: Option<std::path::PathBuf>,
    /// Leave out the child discovery scan (account 0 of each given seed's
    /// BIP-85 children 0 … 15, both lengths, four purposes).
    pub no_child_discovery: bool,
    /// The `--seat-check` values.
    pub seat_checks: SeatCheckRequest,
}

/// `mr address`'s inputs, one field per flag of `AddressArgs`. Holds a `SeedRequest`,
/// so no `Clone` and no `Debug`.
#[derive(Default)]
pub struct AddressRequest {
    /// The card's strings (one, or each chunk of a chunked card).
    pub card: Vec<String>,
    /// The epoch E.
    pub epoch: u64,
    /// The slot S.
    pub slot: usize,
    /// The shape k of a card with two or more shapes (0 … K − 1; default
    /// 0).
    pub shape: Option<usize>,
    /// The address index I (unhardened: 0 … 2,147,483,647).
    pub index: u32,
    /// The keys (`--keys`, `--keys-file`).
    pub keys: KeyRequest,
    /// The seeds and their per-seed flags (`--seeds`, `--seed-language`, `--accept-seed-language`).
    pub seeds: SeedRequest,
    /// The tip (`--height`, `--time`, `--accept-tip`).
    pub tip: TipRequest,
    /// The change chain (/c+1/*) instead of the receive chain.
    pub change: bool,
    /// The guardrail consents and `--min-lead`.
    pub guards: GuardRequest,
    /// Seat a plate whose policy-id stub is not this card's.
    pub accept_stub_mismatch: bool,
    /// Use seeds nothing on the card confirms.
    pub accept_unconfirmed_seeds: bool,
    /// The `--seat-check` values.
    pub seat_checks: SeatCheckRequest,
    /// The minimum sensible deposit to print, in sat (replaces the
    /// reference figure).
    pub min_deposit: Option<u64>,
    /// Declare this card's hot device lost or stolen (§7a): refuses at every
    /// row.
    pub compromised: bool,
    /// The other cards of the chain (`--card`).
    pub chain: ChainRequest,
    /// The card's digest (16 hex digits), given only once every holder has
    /// told you that `mr verify --digest` passed at their kit: an address of
    /// an addendum or a successor needs it.
    pub kits_updated: Option<String>,
}

/// `--keys` and `--keys-file` (`KeyArgs`).
#[derive(Debug, Default, Clone)]
pub struct KeyRequest {
    /// Keys: mk1 plates (in groups or not, as `mk encode` prints them; a
    /// chunked plate's strings in one value, separated by spaces, or as
    /// values one after another) or `[fingerprint/path]xpub` records, each
    /// optionally `@i=`-bound.
    pub keys: Vec<String>,
    /// A file of keys: one key per line (a plate or a record, with its
    /// `@i=` binding where it has one), a chunked plate's strings as
    /// consecutive lines.
    pub keys_file: Option<std::path::PathBuf>,
}

/// `--seeds` and its per-seed flags (`SeedArgs`). **Secret**: the seeds are ms1
/// strings or BIP-39 words, so this has no `Clone`, its `Debug` shows only how many
/// seeds were given, and the strings are scrubbed on drop.
#[derive(Default)]
pub struct SeedRequest {
    /// Seeds, seed 1 first: each an ms1 plate or BIP-39 words; a seed's
    /// words separated by spaces, seeds separated by commas.
    pub seeds: Vec<String>,
    /// The wordlist of seed n: `<n>=<lang>` (english, japanese, korean,
    /// spanish, chinese-simplified, chinese-traditional, french, italian,
    /// czech, portuguese).
    pub seed_language: Vec<(usize, mr_codec::seeds::SeedLanguage)>,
    /// Consent to use seed n in a language other than English.
    pub accept_seed_language: Vec<usize>,
}

impl std::fmt::Debug for SeedRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SeedRequest")
            .field("seeds", &format_args!("[{} seeds]", self.seeds.len()))
            .field("seed_language", &self.seed_language)
            .field("accept_seed_language", &self.accept_seed_language)
            .finish()
    }
}

impl Drop for SeedRequest {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        self.seeds.zeroize();
    }
}

/// The seeds of a `SeedArgs` or a `SeedRequest`, borrowed: `seat.rs`'s seed reading
/// (the moved `impl SeedArgs` block, rule B1-4) runs on it, so neither twin copies
/// a seed.
#[derive(Clone, Copy)]
pub struct SeedView<'a> {
    /// The `--seeds` values, as given.
    pub seeds: &'a [String],
    /// The `--seed-language` values.
    pub seed_language: &'a [(usize, mr_codec::seeds::SeedLanguage)],
    /// The `--accept-seed-language` values.
    pub accept_seed_language: &'a [usize],
}

impl std::fmt::Debug for SeedView<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SeedView")
            .field("seeds", &format_args!("[{} seeds]", self.seeds.len()))
            .field("seed_language", &self.seed_language)
            .field("accept_seed_language", &self.accept_seed_language)
            .finish()
    }
}

impl SeedRequest {
    /// The seeds, borrowed.
    pub fn view(&self) -> SeedView<'_> {
        SeedView {
            seeds: &self.seeds,
            seed_language: &self.seed_language,
            accept_seed_language: &self.accept_seed_language,
        }
    }

    /// `SeedView::read`.
    pub fn read(&self, r: &mut Report) -> Result<Option<SeedSet>, Failure> {
        self.view().read(r)
    }

    /// `SeedView::read_mapped`.
    pub fn read_mapped(
        &self,
        r: &mut Report,
        map: impl Fn(mr_codec::Error) -> Failure,
    ) -> Result<Option<SeedSet>, Failure> {
        self.view().read_mapped(r, map)
    }

    /// `SeedView::read_with`.
    pub fn read_with(
        &self,
        r: &mut Report,
        base: SeedOptions,
        map: impl Fn(mr_codec::Error) -> Failure,
    ) -> Result<Option<SeedSet>, Failure> {
        self.view().read_with(r, base, map)
    }
}

/// `--seat-check` (`SeatCheckArgs`).
#[derive(Debug, Default, Clone)]
pub struct SeatCheckRequest {
    /// A seat's seat check as its holder compared it, as the kit notes give
    /// it: the card's set id (or its 8-hex-digit prefix) and a colon
    /// (optional on a run of one card), then `@i=sc:` and the 32 hex
    /// digits; ties a seat nothing on the card ties, and refuses a
    /// different key. Repeatable.
    pub seat_check: Vec<mr_codec::seatcheck::SeatCheckArg>,
}

/// `--card` on `verify` and `address`: the other cards of the chain (`ChainArgs`).
#[derive(Debug, Default, Clone)]
pub struct ChainRequest {
    /// Another card of this set's chain, one card per value (a chunked
    /// card's strings in one value, separated by spaces); repeat for each
    /// card.
    pub card: Vec<String>,
}

/// `--height H --time T [--accept-tip]` (`TipArgs`).
#[derive(Debug, Default, Clone, Copy)]
pub struct TipRequest {
    /// The tip's block height (`blocks` in your node's `bitcoin-cli getblockchaininfo`).
    pub height: u32,
    /// The tip's median time past, unix seconds (any u32) (`mediantime` in your node's `bitcoin-cli getblockchaininfo`).
    pub time: u32,
    /// Accept a tip whose height and time disagree with this release's
    /// anchor by more than 180 days.
    pub accept_tip: bool,
}

/// The guardrail consents and `--min-lead` (`GuardArgs`).
#[derive(Debug, Clone)]
pub struct GuardRequest {
    /// Hand out an open member (some key spends sooner than the template
    /// allows).
    pub open_slot: bool,
    /// Accept a lock clamped at its minimum by a shift, to-deadline or
    /// add-deadline (prints "spendable immediately by").
    pub accept_clamped: bool,
    /// Accept a member whose paths open in another order than at slot 0.
    pub reorder_slot: bool,
    /// Hand out a lock-up slot (no path spends without a lock).
    pub lockup_slot: bool,
    /// Accept a lock-up window shorter than --min-lead.
    pub lockup_no_window: bool,
    /// Accept a deadline already past or closer than --min-lead.
    pub accept_deadline: bool,
    /// Hand out a member beyond the heir's default scan.
    pub beyond_horizon: bool,
    /// The minimum lead, in days (default 30).
    pub min_lead: u32,
}

impl Default for GuardRequest {
    fn default() -> Self {
        GuardRequest {
            open_slot: Default::default(),
            accept_clamped: Default::default(),
            reorder_slot: Default::default(),
            lockup_slot: Default::default(),
            lockup_no_window: Default::default(),
            accept_deadline: Default::default(),
            beyond_horizon: Default::default(),
            min_lead: 30,
        }
    }
}
````

#### Edit R63: `crates/mr-cli/src/seat.rs` (replace)

````rust

use crate::common::{Failure, Report};
use crate::keys::Keys;
````

````rust

use crate::common::{Failure, Report, seat_check_usage};
use crate::keys::Keys;
````

#### Edit R64: `crates/mr-cli/src/seat.rs` (replace)

````rust
use crate::keys::Keys;

````

````rust
use crate::keys::Keys;
use crate::request::{KeyRequest, SeatCheckRequest, SeedRequest, SeedView};
use std::mem::take;

````

#### Edit R65: `crates/mr-cli/src/seat.rs` (replace)

````rust
    pub accept_seed_language: Vec<usize>,
}
````

````rust
    pub accept_seed_language: Vec<usize>,
}

impl crate::seat::SeedArgs {
    /// B1-2: moves every field into a `SeedRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> SeedRequest {
        let crate::seat::SeedArgs {
            seeds,
            seed_language,
            accept_seed_language,
        } = self;
        SeedRequest {
            seeds: take(seeds),
            seed_language: take(seed_language),
            accept_seed_language: take(accept_seed_language),
        }
    }

    /// B1-3: the seeds, borrowed.
    pub fn view(&self) -> SeedView<'_> {
        SeedView {
            seeds: &self.seeds,
            seed_language: &self.seed_language,
            accept_seed_language: &self.accept_seed_language,
        }
    }

    /// [`SeedView::count`] on this run's seeds.
    pub fn count(&self) -> usize {
        self.view().count()
    }

    /// [`SeedView::read`] on this run's seeds.
    pub fn read(&self, r: &mut Report) -> Result<Option<SeedSet>, Failure> {
        self.view().read(r)
    }
}
````

#### Edit R66: `crates/mr-cli/src/seat.rs` (replace)

````rust

/// `--seat-check` (spec §7, journeys r6 R6-1): `member`, `address`,
````

````rust

impl crate::seat::KeyArgs {
    /// B1-2: moves every field into a `KeyRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> KeyRequest {
        let crate::seat::KeyArgs { keys, keys_file } = self;
        KeyRequest {
            keys: take(keys),
            keys_file: take(keys_file),
        }
    }

    /// B1-3: a copy as a `KeyRequest` (public values only).
    pub fn request(&self) -> KeyRequest {
        let crate::seat::KeyArgs { keys, keys_file } = self;
        KeyRequest {
            keys: keys.clone(),
            keys_file: keys_file.clone(),
        }
    }

    /// [`KeyRequest::read_for`] on this run's values.
    pub fn read_for(&self, card: &Card, r: &mut Report) -> Result<Keys, Failure> {
        self.request().read_for(card, r)
    }
}

/// `--seat-check` (spec §7, journeys r6 R6-1): `member`, `address`,
````

#### Edit R67: `crates/mr-cli/src/seat.rs` (replace)

````rust

/// A `--seat-check` value's syntax ([`mr_codec::seatcheck::parse`]).
````

````rust

impl crate::seat::SeatCheckArgs {
    /// B1-2: moves every field into a `SeatCheckRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> SeatCheckRequest {
        let crate::seat::SeatCheckArgs { seat_check } = self;
        SeatCheckRequest {
            seat_check: take(seat_check),
        }
    }

    /// B1-3: a copy as a `SeatCheckRequest` (public values only).
    pub fn request(&self) -> SeatCheckRequest {
        let crate::seat::SeatCheckArgs { seat_check } = self;
        SeatCheckRequest {
            seat_check: seat_check.clone(),
        }
    }

    /// [`SeatCheckRequest::for_chain`] on this run's values.
    pub fn for_chain(
        &self,
        cards: &[(String, usize)],
        leave_out: bool,
        r: &mut Report,
    ) -> Result<Vec<mr_codec::seatcheck::CardChecks>, Failure> {
        self.request().for_chain(cards, leave_out, r)
    }

    /// [`SeatCheckRequest::for_card`] on this run's values.
    pub fn for_card(
        &self,
        card: &Card,
        leave_out: bool,
        r: &mut Report,
    ) -> Result<mr_codec::seatcheck::CardChecks, Failure> {
        self.request().for_card(card, leave_out, r)
    }
}

/// A `--seat-check` value's syntax ([`mr_codec::seatcheck::parse`]).
````

#### Edit R68: `crates/mr-cli/src/seat.rs` (replace)

````rust

impl SeatCheckArgs {
    /// Resolves the values against the run's cards, each its set id and
````

````rust

impl SeatCheckRequest {
    /// Resolves the values against the run's cards, each its set id and
````

#### Edit R69: `crates/mr-cli/src/seat.rs` (replace)

````rust

    /// [`SeatCheckArgs::resolve`] on a chain run (spec §5d *`--seat-check`
    /// in a chain run*): a value without a set id names the positional card
````

````rust

    /// [`SeatCheckRequest::resolve`] on a chain run (spec §5d *`--seat-check`
    /// in a chain run*): a value without a set id names the positional card
````

#### Edit R70: `crates/mr-cli/src/seat.rs` (replace)

````rust
            }
            Err(Refusal::Usage { p, reason }) => Err(crate::common::seat_check_usage(p, reason)),
            Err(Refusal::Error(e)) => Err(e.into()),
````

````rust
            }
            Err(Refusal::Usage { p, reason }) => Err(seat_check_usage(p, reason)),
            Err(Refusal::Error(e)) => Err(e.into()),
````

#### Edit R71: `crates/mr-cli/src/seat.rs` (replace)

````rust

impl KeyArgs {
    /// Reads the keys; their warnings go to `r`.
````

````rust

impl KeyRequest {
    /// Reads the keys; their warnings go to `r`.
````

#### Edit R72: `crates/mr-cli/src/seat.rs` (replace)

````rust

    /// [`KeyArgs::read`] on a run that has read `card`: a seat-key line
    /// given without its fingerprint takes the card's for its seat
````

````rust

    /// [`KeyRequest::read`] on a run that has read `card`: a seat-key line
    /// given without its fingerprint takes the card's for its seat
````

#### Edit R73: `crates/mr-cli/src/seat.rs` (replace)

````rust

    /// [`KeyArgs::read`] on a `--no-fingerprints` run of `create` (`typed`)
    /// or `upgrade`: a seat-key line given without its fingerprint, as such
````

````rust

    /// [`KeyRequest::read`] on a `--no-fingerprints` run of `create` (`typed`)
    /// or `upgrade`: a seat-key line given without its fingerprint, as such
````

#### Edit R74: `crates/mr-cli/src/seat.rs` (replace)

````rust

    /// [`KeyArgs::read`] on a `create` run: a seat-key line given as a key
    /// names its typed number (spec §7, journeys r6 R6-6).
````

````rust

    /// [`KeyRequest::read`] on a `create` run: a seat-key line given as a key
    /// names its typed number (spec §7, journeys r6 R6-6).
````

#### Edit R75: `crates/mr-cli/src/seat.rs` (replace)

````rust

impl SeedArgs {
    /// The seeds as inputs, from 1: each command-line value split at its
````

````rust

impl SeedView<'_> {
    /// The seeds as inputs, from 1: each command-line value split at its
````

#### Edit R76: `crates/mr-cli/src/seat.rs` (replace)

````rust

    /// [`SeedArgs::read_mapped`] with a writer's options (`create`,
    /// `upgrade`): `base` carries the mode, the passphrases and
````

````rust

    /// [`SeedView::read_mapped`] with a writer's options (`create`,
    /// `upgrade`): `base` carries the mode, the passphrases and
````

#### Edit R77: `crates/mr-cli/src/seat.rs` (replace)

````rust
/// Whether neither `--keys`, `--keys-file` nor `--seeds` is given.
pub fn no_keys(keys: &KeyArgs, seeds: &SeedArgs) -> bool {
    keys.keys.is_empty() && keys.keys_file.is_none() && seeds.seeds.is_empty()
````

````rust
/// Whether neither `--keys`, `--keys-file` nor `--seeds` is given.
pub fn no_keys(keys: &KeyRequest, seeds: &SeedView<'_>) -> bool {
    keys.keys.is_empty() && keys.keys_file.is_none() && seeds.seeds.is_empty()
````

#### Edit R78: `crates/mr-cli/src/upgrade.rs` (replace)

````rust
pub fn run(a: &mut UpgradeArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    let (ca, raw) = a.split();
    crate::create::run_upgrade(&ca, &raw, network, r)
}
````

````rust
pub fn run(a: &mut UpgradeArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    let (mut ca, raw) = a.split();
    crate::create::run_upgrade(&ca.take_request(), &raw, network, r)
}
````

#### Edit R79: `crates/mr-cli/src/verify.rs` (replace)

````rust
use crate::common::{CardString, Failure, Report, hex, read_card};
use crate::seat::{self, KeyArgs, SeatRun, SeedArgs};
````

````rust
use crate::common::{CardString, Failure, Report, hex, read_card};
use crate::request::VerifyRequest;
use crate::seat::{self, KeyArgs, SeatRun, SeedArgs};
````

#### Edit R80: `crates/mr-cli/src/verify.rs` (replace)

````rust
use crate::seat::{self, KeyArgs, SeatRun, SeedArgs};

````

````rust
use crate::seat::{self, KeyArgs, SeatRun, SeedArgs};
use std::mem::take;

````

#### Edit R81: `crates/mr-cli/src/verify.rs` (replace)

````rust
    pub key_owner: Vec<Option<usize>>,
}
````

````rust
    pub key_owner: Vec<Option<usize>>,
}

impl crate::verify::VerifyArgs {
    /// B1-2: moves every field into a `VerifyRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> VerifyRequest {
        let crate::verify::VerifyArgs {
            card,
            seat_lines,
            set_id,
            digest,
            against,
            keys,
            seeds,
            seat_checks,
            chain,
            hot_record,
            hot_key,
            hot_parent_passphrase,
            passphrase,
            hot_parent_fp,
            sibling,
            sibling_keys,
            bundle_card,
            retire_child,
            compromised,
            first_hot_child,
            hot_on,
            card_order,
            key_owner,
        } = self;
        VerifyRequest {
            card: take(card),
            seat_lines: take(seat_lines),
            set_id: take(set_id),
            digest: take(digest),
            against: take(against),
            keys: keys.take_request(),
            seeds: seeds.take_request(),
            seat_checks: seat_checks.take_request(),
            chain: chain.take_request(),
            hot_record: take(hot_record),
            hot_key: take(hot_key),
            hot_parent_passphrase: take(hot_parent_passphrase),
            passphrase: take(passphrase),
            hot_parent_fp: take(hot_parent_fp),
            sibling: take(sibling),
            sibling_keys: take(sibling_keys),
            bundle_card: take(bundle_card),
            retire_child: take(retire_child),
            compromised: take(compromised),
            first_hot_child: take(first_hot_child),
            hot_on: take(hot_on),
            card_order: take(card_order),
            key_owner: take(key_owner),
        }
    }
}
````

#### Edit R82: `crates/mr-cli/src/verify.rs` (replace)

````rust
fn run_seat_lines(
    a: &VerifyArgs,
    lines: &str,
````

````rust
fn run_seat_lines(
    a: &VerifyRequest,
    lines: &str,
````

#### Edit R83: `crates/mr-cli/src/verify.rs` (replace)

````rust
fn run_parentage(
    a: &VerifyArgs,
    card: &mr_codec::card::Card,
````

````rust
fn run_parentage(
    a: &VerifyRequest,
    card: &mr_codec::card::Card,
````

#### Edit R84: `crates/mr-cli/src/verify.rs` (replace)

````rust
/// Runs `verify`.
pub fn run(a: &VerifyArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    if let Some(lines) = &a.seat_lines {
````

````rust
/// Runs `verify`.
pub fn run(a: &VerifyRequest, network: Network, r: &mut Report) -> Result<u8, Failure> {
    if let Some(lines) = &a.seat_lines {
````

#### Edit R85: `crates/mr-cli/src/verify/parentage.rs` (replace)

````rust

use super::VerifyArgs;
use crate::common::{Failure, Report, ask_secret};
````

````rust

use super::VerifyRequest;
use crate::common::{Failure, Report, ask_secret};
````

#### Edit R86: `crates/mr-cli/src/verify/parentage.rs` (replace)

````rust
use crate::common::{Failure, Report, ask_secret};
use crate::create::{CreateArgs, hotrun, sibling};
use crate::keys::Keys;
````

````rust
use crate::common::{Failure, Report, ask_secret};
use crate::create::{hotrun, sibling};
use crate::keys::Keys;
````

#### Edit R87: `crates/mr-cli/src/verify/parentage.rs` (replace)

````rust
use crate::keys::Keys;
use crate::seat;
````

````rust
use crate::keys::Keys;
use crate::request::CreateRequest;
use crate::seat;
````

#### Edit R88: `crates/mr-cli/src/verify/parentage.rs` (replace)

````rust
pub(super) fn run(
    a: &VerifyArgs,
    card: &Card,
````

````rust
pub(super) fn run(
    a: &VerifyRequest,
    card: &Card,
````

#### Edit R89: `crates/mr-cli/src/verify/parentage.rs` (replace)

````rust
    // The history inputs as the mint was given them.
    let mut ca = CreateArgs::default();
    ca.sibling = a.sibling.clone();
````

````rust
    // The history inputs as the mint was given them.
    let mut ca = CreateRequest::default();
    ca.sibling = a.sibling.clone();
````

### Step 4 (P3 B2): `Io` (letter I)

Spec §5.4 B2, steps 1 to 5: `io.rs` (the stub's `app::io` less B3's and
P5's items), the `io` parameter on the twelve functions and their twelve
calls, `on_terminal`, every call site of spec §3.3 through `io`, the `use`
lines the compiler asks for, `ask_root_passphrase`'s stub body and its
three callers, `terminal.rs` (§4.2), `run_args` in its pre-P5 form, the
four arms of `main.rs`, `upgrade.rs`'s `TerminalIo` and the four
`pub(crate)`. `python3 design/mr-codec-api/plan/run-block.py B2-1`:

```sh B2-1
touch crates/mr-cli/src/io.rs crates/mr-cli/src/terminal.rs
$EDIT --step I | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
```

Expected: `plan-edits: applied 76 edit(s) of step I to 13 file(s)`;
`fmt exit 0`; then exactly:

```
 M crates/mr-cli/src/address.rs
 M crates/mr-cli/src/child.rs
 M crates/mr-cli/src/create.rs
 M crates/mr-cli/src/create/hotrun.rs
 M crates/mr-cli/src/create/rootrun.rs
 M crates/mr-cli/src/export.rs
 M crates/mr-cli/src/main.rs
 M crates/mr-cli/src/root.rs
 M crates/mr-cli/src/upgrade.rs
 M crates/mr-cli/src/verify.rs
 M crates/mr-cli/src/verify/parentage.rs
?? crates/mr-cli/src/io.rs
?? crates/mr-cli/src/terminal.rs
```

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=B2
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=B2
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=B2 N=4207 D=1 C=15525 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=B2 'M=P3 B2: Io'
```

Expected: §5.3 with these values, `step-ok`; §5.4.

#### The edits of step 4 (letter I)

#### Edit I1: `crates/mr-cli/src/address.rs` (replace)

````rust
    }
}
````

````rust
    }
}

/// Runs `mr address` on its parsed flags (design/SPEC_mr_codec_api.md section 4.3).
pub fn run_args(a: &mut AddressArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    run(&a.take_request(), network, r)
}
````

#### Edit I2: `crates/mr-cli/src/child.rs` (replace)

````rust
    let pass = ask_root_passphrase(
        1,
````

````rust
    let pass = ask_root_passphrase(
        &mut crate::terminal::TerminalIo::default(),
        1,
````

#### Edit I3: `crates/mr-cli/src/create.rs` (replace)

````rust
use crate::handout::parse_days;
use crate::keys::Keys;
````

````rust
use crate::handout::parse_days;
use crate::io::Io;
use crate::keys::Keys;
````

#### Edit I4: `crates/mr-cli/src/create.rs` (replace)

````rust
            key_owner: take(key_owner),
        }
    }
}

impl CreateRequest {
````

````rust
            key_owner: take(key_owner),
        }
    }
}

/// Runs `mr create` on its parsed flags (design/SPEC_mr_codec_api.md section 4.3).
pub fn run_args(a: &mut CreateArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    run(
        &a.take_request(),
        network,
        r,
        &mut crate::terminal::TerminalIo::default(),
    )
}

impl CreateRequest {
````

#### Edit I5: `crates/mr-cli/src/create.rs` (replace)

````rust
/// as in every verb's output ([`crate::out`]; review M13a I-3, r4).
pub fn run(a: &CreateRequest, network: Network, r: &mut Report) -> Result<u8, Failure> {
    // Spec §5d *What `create` checks, in order*, steps 2 to 9: a chain run
````

````rust
/// as in every verb's output ([`crate::out`]; review M13a I-3, r4).
pub fn run(
    a: &CreateRequest,
    network: Network,
    r: &mut Report,
    io: &mut dyn Io,
) -> Result<u8, Failure> {
    // Spec §5d *What `create` checks, in order*, steps 2 to 9: a chain run
````

#### Edit I6: `crates/mr-cli/src/create.rs` (replace)

````rust
    let chain = chainrun::prelude(a, network, r)?;
    run_mapped(a, None, chain, network, r)
}
````

````rust
    let chain = chainrun::prelude(a, network, r)?;
    run_mapped(a, None, chain, network, r, io)
}
````

#### Edit I7: `crates/mr-cli/src/create.rs` (replace)

````rust
    network: Network,
    r: &mut Report,
) -> Result<u8, Failure> {
    run_mapped(a, Some(raw), None, network, r)
````

````rust
    network: Network,
    r: &mut Report,
    io: &mut dyn Io,
) -> Result<u8, Failure> {
    run_mapped(a, Some(raw), None, network, r)
````

#### Edit I8: `crates/mr-cli/src/create.rs` (replace)

````rust
) -> Result<u8, Failure> {
    run_mapped(a, Some(raw), None, network, r)
}
````

````rust
) -> Result<u8, Failure> {
    run_mapped(a, Some(raw), None, network, r, io)
}
````

#### Edit I9: `crates/mr-cli/src/create.rs` (replace)

````rust
    r: &mut Report,
) -> Result<u8, Failure> {
````

````rust
    r: &mut Report,
    io: &mut dyn Io,
) -> Result<u8, Failure> {
````

#### Edit I10: `crates/mr-cli/src/create.rs` (replace)

````rust
    let mut nbx: Option<Numbering> = None;
    let res = run_numbered(a, raw, chain, network, r, &mut nbx);
    let out = |t: &str| match &nbx {
````

````rust
    let mut nbx: Option<Numbering> = None;
    let res = run_numbered(a, raw, chain, network, r, &mut nbx, io);
    let out = |t: &str| match &nbx {
````

#### Edit I11: `crates/mr-cli/src/create.rs` (replace)

````rust
    nbx: &mut Option<Numbering>,
) -> Result<u8, Failure> {
````

````rust
    nbx: &mut Option<Numbering>,
    io: &mut dyn Io,
) -> Result<u8, Failure> {
````

#### Edit I12: `crates/mr-cli/src/create.rs` (replace)

````rust
        let seat_letters = map.as_deref().unwrap_or_default();
        roots = rootrun::read_roots(a, network)?;
        let key_list: Vec<(u8, &KeyInput)> = cold_inputs
````

````rust
        let seat_letters = map.as_deref().unwrap_or_default();
        roots = rootrun::read_roots(a, network, io)?;
        let key_list: Vec<(u8, &KeyInput)> = cold_inputs
````

#### Edit I13: `crates/mr-cli/src/create.rs` (replace)

````rust
    if rows.len() * walk.units.len() >= 100 {
        crate::out::Sink::stderr().line(format_args!(
            "checking the slot table: {} rows of {} operations ({} in all); a large table can take a while",
````

````rust
    if rows.len() * walk.units.len() >= 100 {
        io.stderr_line(&format!(
            "checking the slot table: {} rows of {} operations ({} in all); a large table can take a while",
````

#### Edit I14: `crates/mr-cli/src/create.rs` (replace)

````rust
            };
            Some(hotrun::plan(&inp, &mut history, &t)?)
        }
````

````rust
            };
            Some(hotrun::plan(&inp, &mut history, &t, io)?)
        }
````

#### Edit I15: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
use super::{CreateRequest, Numbering};
use crate::common::{Failure, ask, ask_secret};

````

````rust
use super::{CreateRequest, Numbering};
use crate::common::Failure;
use crate::io::Io;

````

#### Edit I16: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
    hist: &mut HotHistory,
    t: &mr_codec::template::Template,
) -> Result<HotRun, Failure> {
    if let Some(rec) = &inp.record {
````

````rust
    hist: &mut HotHistory,
    t: &mr_codec::template::Template,
    io: &mut dyn Io,
) -> Result<HotRun, Failure> {
    if let Some(rec) = &inp.record {
````

#### Edit I17: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
    if let Some(rec) = &inp.record {
        return plan_from_record(inp, rec, hist, t);
    }
````

````rust
    if let Some(rec) = &inp.record {
        return plan_from_record(inp, rec, hist, t, io);
    }
````

#### Edit I18: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
        let pc = letter_char(l);
        let typed = ask_secret(&format!(
            "seed {pc}, the hot child's parent, fills no seat, so nothing on the card checks its passphrase: type it again:"
````

````rust
        let pc = letter_char(l);
        let typed = io.ask_secret(&format!(
            "seed {pc}, the hot child's parent, fills no seat, so nothing on the card checks its passphrase: type it again:"
````

#### Edit I19: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
    }
    let prints = own_card_questions(&parent, hist)?;
    let req = HotRequest {
````

````rust
    }
    let prints = own_card_questions(&parent, hist, io)?;
    let req = HotRequest {
````

#### Edit I20: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
        parent.has_passphrase(),
    )
````

````rust
        parent.has_passphrase(),
        io,
    )
````

#### Edit I21: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
/// owner's own, a no is printed. Returns the prints.
pub fn own_card_questions(parent: &Seed, hist: &mut HotHistory) -> Result<Vec<String>, Failure> {
    let l = parent.letter();
````

````rust
/// owner's own, a no is printed. Returns the prints.
pub fn own_card_questions(
    parent: &Seed,
    hist: &mut HotHistory,
    io: &mut dyn Io,
) -> Result<Vec<String>, Failure> {
    let l = parent.letter();
````

#### Edit I22: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
        let pc = letter_char(l);
        let answer = ask(&format!(
            "is set {id} your own card, with child {} of this seed {pc}? Answer yes only if this card's hot child was derived from the seed {pc} you gave here, with this passphrase; yes makes it count as seed {pc}'s history [yes/no]:",
````

````rust
        let pc = letter_char(l);
        let answer = io.ask(&format!(
            "is set {id} your own card, with child {} of this seed {pc}? Answer yes only if this card's hot child was derived from the seed {pc} you gave here, with this passphrase; yes makes it count as seed {pc}'s history [yes/no]:",
````

#### Edit I23: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
/// retired line and the hot device's name.
fn finish(
````

````rust
/// retired line and the hot device's name.
#[allow(clippy::too_many_arguments)]
fn finish(
````

#### Edit I24: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
    parent_passphrase: bool,
) -> Result<HotRun, Failure> {
````

````rust
    parent_passphrase: bool,
    io: &mut dyn Io,
) -> Result<HotRun, Failure> {
````

#### Edit I25: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
    // The device's name (spec §5c "One device, one child").
    let device = ask(&format!(
        "name of the device that will hold child {ct} of seed {pc} (a free label such as \"Alice's phone\", never on the card):"
````

````rust
    // The device's name (spec §5c "One device, one child").
    let device = io.ask(&format!(
        "name of the device that will hold child {ct} of seed {pc} (a free label such as \"Alice's phone\", never on the card):"
````

#### Edit I26: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
    t: &mr_codec::template::Template,
) -> Result<HotRun, Failure> {
````

````rust
    t: &mr_codec::template::Template,
    io: &mut dyn Io,
) -> Result<HotRun, Failure> {
````

#### Edit I27: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
        let id = card.set_id.clone();
        let answer = ask(&format!(
            "is set {id} your own card, with child {} of seed {lc}? Answer yes only if this card's hot child was derived from your seed {lc}, with the passphrase you used for this hot child; yes makes it count as seed {lc}'s history [yes/no]:",
````

````rust
        let id = card.set_id.clone();
        let answer = io.ask(&format!(
            "is set {id} your own card, with child {} of seed {lc}? Answer yes only if this card's hot child was derived from your seed {lc}, with the passphrase you used for this hot child; yes makes it count as seed {lc}'s history [yes/no]:",
````

#### Edit I28: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
    let pp = record.parent_passphrase;
    finish(inp, plan, Some(record), out, warnings, None, pp)
}
````

````rust
    let pp = record.parent_passphrase;
    finish(inp, plan, Some(record), out, warnings, None, pp, io)
}
````

#### Edit I29: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
use super::sibling::Given;
use crate::common::{Failure, ask_until_empty};
use crate::out::Sink;
use crate::root::ask_root_passphrase;
````

````rust
use super::sibling::Given;
use crate::common::Failure;
use crate::io::Io;
use crate::root::ask_root_passphrase;
````

#### Edit I30: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
/// (and T24's warning with `--root-label-set-id`), before any further check.
pub fn read_roots(a: &CreateRequest, network: Network) -> Result<Vec<RootRun>, Failure> {
    let mut out = Vec::with_capacity(a.root.len());
````

````rust
/// (and T24's warning with `--root-label-set-id`), before any further check.
pub fn read_roots(
    a: &CreateRequest,
    network: Network,
    io: &mut dyn Io,
) -> Result<Vec<RootRun>, Failure> {
    let mut out = Vec::with_capacity(a.root.len());
````

#### Edit I31: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
        let n = k + 1;
        let typed = ask_until_empty(&format!(
            "root {n}: type its 24 words or its ms1 string, on one line or several, then an empty line to end:"
````

````rust
        let n = k + 1;
        let typed = io.ask_until_empty(&format!(
            "root {n}: type its 24 words or its ms1 string, on one line or several, then an empty line to end:"
````

#### Edit I32: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
        let pass = ask_root_passphrase(
            n,
````

````rust
        let pass = ask_root_passphrase(
            io,
            n,
````

#### Edit I33: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
        let fp = master.fingerprint(&Secp256k1::new());
        let mut e = Sink::stderr();
        e.line(format_args!(
            "{}",
            text::root_fingerprint_line(
                n,
                &fp.to_string(),
                &network.to_string(),
                base(coin(network))
            )
        ));
````

````rust
        let fp = master.fingerprint(&Secp256k1::new());
        io.stderr_line(&text::root_fingerprint_line(
            n,
            &fp.to_string(),
            &network.to_string(),
            base(coin(network)),
        ));
````

#### Edit I34: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
        if a.root_label_set_id {
            e.line(format_args!("{}", text::t24_label_warning(n)));
        }
````

````rust
        if a.root_label_set_id {
            io.stderr_line(&text::t24_label_warning(n));
        }
````

#### Edit I35: `crates/mr-cli/src/export.rs` (replace)

````rust
use crate::common::{CardString, Failure, Report, read_card, seating_card};
use crate::keys::Keys;
````

````rust
use crate::common::{CardString, Failure, Report, read_card, seating_card};
use crate::io::Io;
use crate::keys::Keys;
````

#### Edit I36: `crates/mr-cli/src/export.rs` (replace)

````rust

/// `--child <n>=<letter>/<len>/<i>`.
````

````rust

/// Runs `mr export` on its parsed flags (design/SPEC_mr_codec_api.md section 4.3).
pub fn run_args(a: &mut ExportArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    run(
        &a.take_request(),
        network,
        r,
        &mut crate::terminal::TerminalIo::default(),
    )
}

/// `--child <n>=<letter>/<len>/<i>`.
````

#### Edit I37: `crates/mr-cli/src/export.rs` (replace)

````rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HeirPlan {
    /// A new file, created mode 0600 (unix) in the same call.
````

````rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HeirPlan {
    /// A new file, created mode 0600 (unix) in the same call.
````

#### Edit I38: `crates/mr-cli/src/export.rs` (replace)

````rust
#[derive(Debug)]
enum HeirWriteError {
    Refused(String),
````

````rust
#[derive(Debug)]
pub(crate) enum HeirWriteError {
    Refused(String),
````

#### Edit I39: `crates/mr-cli/src/export.rs` (replace)

````rust
/// checked for write access without opening them (review r2-M-1).
fn heir_check(path: &std::path::Path) -> Result<HeirPlan, Failure> {
    let cannot = |e: std::io::Error| {
````

````rust
/// checked for write access without opening them (review r2-M-1).
pub(crate) fn heir_check(path: &std::path::Path) -> Result<HeirPlan, Failure> {
    let cannot = |e: std::io::Error| {
````

#### Edit I40: `crates/mr-cli/src/export.rs` (replace)

````rust
/// r2-N-2).
fn write_heir(
    path: &std::path::Path,
````

````rust
/// r2-N-2).
pub(crate) fn write_heir(
    path: &std::path::Path,
````

#### Edit I41: `crates/mr-cli/src/export.rs` (replace)

````rust
/// Runs `export`.
pub fn run(a: &ExportRequest, network: Network, r: &mut Report) -> Result<u8, Failure> {
    let (k, targets) = next_targets(&a.next)?;
````

````rust
/// Runs `export`.
pub fn run(
    a: &ExportRequest,
    network: Network,
    r: &mut Report,
    io: &mut dyn Io,
) -> Result<u8, Failure> {
    let (k, targets) = next_targets(&a.next)?;
````

#### Edit I42: `crates/mr-cli/src/export.rs` (replace)

````rust
    // r1-I-1).
    let heir_target = a.heir_file.as_deref().map(heir_check).transpose()?;
    // The cards, one engraving once (spec §7: "two cards with the same
````

````rust
    // r1-I-1).
    if let Some(p) = a.heir_file.as_deref() {
        io.heir_file_check(p)?;
    }
    // The cards, one engraving once (spec §7: "two cards with the same
````

#### Edit I43: `crates/mr-cli/src/export.rs` (replace)

````rust
            // redirected (review pr44 r1 N-2).
            if remedy_copy_on_stderr(crate::out::stdout_is_terminal()) {
                r.warn(stderr_copy(&rerun_cards, *n, &format!("card {n}: {l}")));
````

````rust
            // redirected (review pr44 r1 N-2).
            if remedy_copy_on_stderr(io.stdout_is_terminal()) {
                r.warn(stderr_copy(&rerun_cards, *n, &format!("card {n}: {l}")));
````

#### Edit I44: `crates/mr-cli/src/export.rs` (replace)

````rust
            // r1 N-2).
            if remedy_copy_on_stderr(crate::out::stdout_is_terminal()) {
                r.warn(stderr_copy(&rerun_cards, *n, &format!("card {n}: {l}")));
````

````rust
            // r1 N-2).
            if remedy_copy_on_stderr(io.stdout_is_terminal()) {
                r.warn(stderr_copy(&rerun_cards, *n, &format!("card {n}: {l}")));
````

#### Edit I45: `crates/mr-cli/src/export.rs` (replace)

````rust
        r.line(l.clone());
        if remedy_copy_on_stderr(crate::out::stdout_is_terminal()) {
            r.warn(stderr_copy(&rerun_cards, *n, &l));
````

````rust
        r.line(l.clone());
        if remedy_copy_on_stderr(io.stdout_is_terminal()) {
            r.warn(stderr_copy(&rerun_cards, *n, &l));
````

#### Edit I46: `crates/mr-cli/src/export.rs` (replace)

````rust
    // are written (errata E52 R2-35).
    if let Some(w) = exhaustive_size_warning(a.exhaustive, &r.out) {
        r.warn(w);
````

````rust
    // are written (errata E52 R2-35).
    if let Some(w) = exhaustive_size_warning(a.exhaustive, &r.out, io.stdout_is_terminal()) {
        r.warn(w);
````

#### Edit I47: `crates/mr-cli/src/export.rs` (replace)

````rust
        // written through untouched (review r1-I-1).
        let plan = heir_target.expect("checked with the path");
        let replaced = write_heir(path, plan, text.as_bytes()).map_err(|e| match e {
            HeirWriteError::Refused(m) => Failure::fail(m),
            HeirWriteError::Io(e) => {
                Failure::fail(format!("cannot write the heir file (`--heir-file`): {e}"))
            }
        })?;
        r.line(if replaced {
````

````rust
        // written through untouched (review r1-I-1).
        let replaced = io.heir_file_write(path, text.as_bytes())?;
        r.line(if replaced {
````

#### Edit I48: `crates/mr-cli/src/export.rs` (replace)

````rust
/// R2-35; the call lines are the ones that start `printf `).
fn exhaustive_size_warning(exhaustive: bool, lines: &[String]) -> Option<String> {
    if !exhaustive {
````

````rust
/// R2-35; the call lines are the ones that start `printf `).
fn exhaustive_size_warning(
    exhaustive: bool,
    lines: &[String],
    on_terminal: bool,
) -> Option<String> {
    if !exhaustive {
````

#### Edit I49: `crates/mr-cli/src/export.rs` (replace)

````rust
    // screen: the hint then says to keep it (errata E53 nit; journey J3 N8).
    let keep = if crate::out::stdout_is_terminal() {
        "): save it with `> FILE` rather than printing it, then `grep '^printf ' FILE > calls.sh` copies the calls"
````

````rust
    // screen: the hint then says to keep it (errata E53 nit; journey J3 N8).
    let keep = if on_terminal {
        "): save it with `> FILE` rather than printing it, then `grep '^printf ' FILE > calls.sh` copies the calls"
````

#### Edit I50: `crates/mr-cli/src/io.rs` (append)

````rust
//! What a run asks of the program around it (design/SPEC_mr_codec_api.md
//! section 3.3).

use crate::common::Failure;
use zeroize::Zeroizing;

/// What a run asks of the program around it: answers to its questions, lines it
/// prints at once (before its report), whether stdout is a terminal, the
/// `--heir-file` path, and the values the API returns. `mr`'s implementation is
/// `TerminalIo` (mr-cli); the library's is `ScriptedIo`.
pub trait Io {
    /// One question, one answer line (`common::ask`); `None` at the end of input.
    fn ask(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure>;
    /// One question, lines up to the first empty line or the end of input
    /// (`common::ask_until_empty`); `None` at the end of input before any line.
    fn ask_until_empty(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure>;
    /// `ask` for a passphrase (`common::ask_secret`): never echoed.
    fn ask_secret(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure>;
    /// A stderr line printed at once, not through the report.
    fn stderr_line(&mut self, line: &str);
    /// Whether stdout is a terminal (`out::stdout_is_terminal`).
    fn stdout_is_terminal(&self) -> bool;
    /// `export --heir-file`: checks the path before anything is printed.
    fn heir_file_check(&mut self, path: &std::path::Path) -> Result<(), Failure>;
    /// `export --heir-file`: writes the file; `Ok(true)` when it replaced a
    /// regular file that was there.
    fn heir_file_write(&mut self, path: &std::path::Path, bytes: &[u8]) -> Result<bool, Failure>;
}
````

#### Edit I51: `crates/mr-cli/src/main.rs` (replace)

````rust
mod handout;
mod keys;
````

````rust
mod handout;
#[allow(dead_code)]
mod io;
mod keys;
````

#### Edit I52: `crates/mr-cli/src/main.rs` (replace)

````rust
mod seat;
mod units;
````

````rust
mod seat;
mod terminal;
mod units;
````

#### Edit I53: `crates/mr-cli/src/main.rs` (replace)

````rust
    match cli.command {
        Command::Create(mut a) => create::run(&a.take_request(), cli.network, r),
        Command::Upgrade(mut a) => upgrade::run(&mut a, cli.network, r),
````

````rust
    match cli.command {
        Command::Create(mut a) => create::run_args(&mut a, cli.network, r),
        Command::Upgrade(mut a) => upgrade::run(&mut a, cli.network, r),
````

#### Edit I54: `crates/mr-cli/src/main.rs` (replace)

````rust
        ),
        Command::Verify(mut a) => verify::run(&a.take_request(), cli.network, r),
        Command::Member(a) => member::run(&a, cli.network, r),
````

````rust
        ),
        Command::Verify(mut a) => verify::run_args(&mut a, cli.network, r),
        Command::Member(a) => member::run(&a, cli.network, r),
````

#### Edit I55: `crates/mr-cli/src/main.rs` (replace)

````rust
        Command::Member(a) => member::run(&a, cli.network, r),
        Command::Address(mut a) => address::run(&a.take_request(), cli.network, r),
        Command::Current(a) => current::run(&a, cli.network, r),
````

````rust
        Command::Member(a) => member::run(&a, cli.network, r),
        Command::Address(mut a) => address::run_args(&mut a, cli.network, r),
        Command::Current(a) => current::run(&a, cli.network, r),
````

#### Edit I56: `crates/mr-cli/src/main.rs` (replace)

````rust
        Command::Current(a) => current::run(&a, cli.network, r),
        Command::Export(mut a) => export::run(&a.take_request(), cli.network, r),
        Command::Root(a) => root::run(&a, cli.network, r),
````

````rust
        Command::Current(a) => current::run(&a, cli.network, r),
        Command::Export(mut a) => export::run_args(&mut a, cli.network, r),
        Command::Root(a) => root::run(&a, cli.network, r),
````

#### Edit I57: `crates/mr-cli/src/root.rs` (replace)

````rust

use crate::common::{Failure, Report, ask_secret, ask_until_empty, public_text};
use crate::exit_codes;
````

````rust

use crate::common::{Failure, Report, ask_until_empty, public_text};
use crate::exit_codes;
````

#### Edit I58: `crates/mr-cli/src/root.rs` (replace)

````rust
use crate::exit_codes;
use crate::out::Sink;
````

````rust
use crate::exit_codes;
use crate::io::Io;
use crate::out::Sink;
````

#### Edit I59: `crates/mr-cli/src/root.rs` (replace)

````rust
pub fn ask_root_passphrase(
    root: usize,
````

````rust
pub fn ask_root_passphrase(
    io: &mut dyn Io,
    root: usize,
````

#### Edit I60: `crates/mr-cli/src/root.rs` (replace)

````rust
    let empty = || Zeroizing::new(String::new());
    let p = ask_secret(first)?.unwrap_or_else(empty);
    let q = ask_secret(again)?.unwrap_or_else(empty);
    if *p != *q {
````

````rust
    let empty = || Zeroizing::new(String::new());
    let p = io.ask_secret(first)?.unwrap_or_else(empty);
    let q = io.ask_secret(again)?.unwrap_or_else(empty);
    if *p != *q {
````

#### Edit I61: `crates/mr-cli/src/root.rs` (replace)

````rust
    if !p.is_empty() {
        Sink::stderr().line(format_args!("{T22_ROOT_FORM}"));
    }
````

````rust
    if !p.is_empty() {
        io.stderr_line(T22_ROOT_FORM);
    }
````

#### Edit I62: `crates/mr-cli/src/root.rs` (replace)

````rust
    let pass = ask_root_passphrase(
        1,
````

````rust
    let pass = ask_root_passphrase(
        &mut crate::terminal::TerminalIo::default(),
        1,
````

#### Edit I63: `crates/mr-cli/src/terminal.rs` (append)

````rust
//! `mr`'s `Io` (design/SPEC_mr_codec_api.md section 4.2): the terminal
//! prompts of `common.rs` and the writer of `out.rs`, unchanged.

use zeroize::Zeroizing;

use crate::common::Failure;
use crate::io::Io;

/// `mr`'s `Io`: the terminal prompts of `common.rs` and the writer of
/// `out.rs`, unchanged.
#[derive(Default)]
pub struct TerminalIo {
    /// The `--heir-file` plan `heir_file_check` made, which
    /// `heir_file_write` takes.
    heir: Option<crate::export::HeirPlan>,
}

impl Io for TerminalIo {
    fn ask(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        crate::common::ask(question)
    }

    fn ask_until_empty(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        crate::common::ask_until_empty(question)
    }

    fn ask_secret(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        crate::common::ask_secret(question)
    }

    fn stderr_line(&mut self, line: &str) {
        crate::out::Sink::stderr().line(format_args!("{line}"));
    }

    fn stdout_is_terminal(&self) -> bool {
        crate::out::stdout_is_terminal()
    }

    fn heir_file_check(&mut self, path: &std::path::Path) -> Result<(), Failure> {
        self.heir = Some(crate::export::heir_check(path)?);
        Ok(())
    }

    fn heir_file_write(&mut self, path: &std::path::Path, bytes: &[u8]) -> Result<bool, Failure> {
        let plan = self.heir.take().expect("checked with the path");
        crate::export::write_heir(path, plan, bytes).map_err(|e| match e {
            crate::export::HeirWriteError::Refused(m) => Failure::fail(m),
            crate::export::HeirWriteError::Io(e) => {
                Failure::fail(format!("cannot write the heir file (`--heir-file`): {e}"))
            }
        })
    }
}
````

#### Edit I64: `crates/mr-cli/src/upgrade.rs` (replace)

````rust
    let (mut ca, raw) = a.split();
    crate::create::run_upgrade(&ca.take_request(), &raw, network, r)
}
````

````rust
    let (mut ca, raw) = a.split();
    crate::create::run_upgrade(
        &ca.take_request(),
        &raw,
        network,
        r,
        &mut crate::terminal::TerminalIo::default(),
    )
}
````

#### Edit I65: `crates/mr-cli/src/verify.rs` (replace)

````rust
use crate::common::{CardString, Failure, Report, hex, read_card};
use crate::request::VerifyRequest;
````

````rust
use crate::common::{CardString, Failure, Report, hex, read_card};
use crate::io::Io;
use crate::request::VerifyRequest;
````

#### Edit I66: `crates/mr-cli/src/verify.rs` (replace)

````rust
        }
    }
}

````

````rust
        }
    }
}

/// Runs `mr verify` on its parsed flags (design/SPEC_mr_codec_api.md section 4.3).
pub fn run_args(a: &mut VerifyArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    run(
        &a.take_request(),
        network,
        r,
        &mut crate::terminal::TerminalIo::default(),
    )
}

````

#### Edit I67: `crates/mr-cli/src/verify.rs` (replace)

````rust
    network: Network,
    r: &mut Report,
) -> Result<u8, Failure> {
    for w in &card.warnings {
````

````rust
    network: Network,
    r: &mut Report,
    io: &mut dyn Io,
) -> Result<u8, Failure> {
    for w in &card.warnings {
````

#### Edit I68: `crates/mr-cli/src/verify.rs` (replace)

````rust
    };
    parentage::run(a, card, md1.as_ref(), network, r)
}
````

````rust
    };
    parentage::run(a, card, md1.as_ref(), network, r, io)
}
````

#### Edit I69: `crates/mr-cli/src/verify.rs` (replace)

````rust
/// Runs `verify`.
pub fn run(a: &VerifyRequest, network: Network, r: &mut Report) -> Result<u8, Failure> {
    if let Some(lines) = &a.seat_lines {
````

````rust
/// Runs `verify`.
pub fn run(
    a: &VerifyRequest,
    network: Network,
    r: &mut Report,
    io: &mut dyn Io,
) -> Result<u8, Failure> {
    if let Some(lines) = &a.seat_lines {
````

#### Edit I70: `crates/mr-cli/src/verify.rs` (replace)

````rust
        let card = read_card(&a.card, network)?;
        return run_parentage(a, &card, network, r);
    }
````

````rust
        let card = read_card(&a.card, network)?;
        return run_parentage(a, &card, network, r, io);
    }
````

#### Edit I71: `crates/mr-cli/src/verify/parentage.rs` (replace)

````rust
use super::VerifyRequest;
use crate::common::{Failure, Report, ask_secret};
use crate::create::{hotrun, sibling};
````

````rust
use super::VerifyRequest;
use crate::common::{Failure, Report};
use crate::create::{hotrun, sibling};
````

#### Edit I72: `crates/mr-cli/src/verify/parentage.rs` (replace)

````rust
use crate::create::{hotrun, sibling};
use crate::keys::Keys;
````

````rust
use crate::create::{hotrun, sibling};
use crate::io::Io;
use crate::keys::Keys;
````

#### Edit I73: `crates/mr-cli/src/verify/parentage.rs` (replace)

````rust
    r: &mut Report,
) -> Result<u8, Failure> {
````

````rust
    r: &mut Report,
    io: &mut dyn Io,
) -> Result<u8, Failure> {
````

#### Edit I74: `crates/mr-cli/src/verify/parentage.rs` (replace)

````rust
        [] if said_yes => {
            let first = ask_secret(&format!(
                "seed {lc}'s passphrase, the hot child's parent's:"
            ))?
            .ok_or_else(|| none_given(lc))?;
            let second = ask_secret(&format!("seed {lc}'s passphrase, typed a second time:"))?
                .ok_or_else(|| none_given(lc))?;
````

````rust
        [] if said_yes => {
            let first = io
                .ask_secret(&format!(
                    "seed {lc}'s passphrase, the hot child's parent's:"
                ))?
                .ok_or_else(|| none_given(lc))?;
            let second = io
                .ask_secret(&format!("seed {lc}'s passphrase, typed a second time:"))?
                .ok_or_else(|| none_given(lc))?;
````

#### Edit I75: `crates/mr-cli/src/verify/parentage.rs` (replace)

````rust
            if said_yes && parent.has_passphrase() && !fills(&parent) {
                let again = ask_secret(&format!(
                    "seed {lc}, the hot child's parent, fills no seat, so nothing on the card checks its passphrase: type it again:"
````

````rust
            if said_yes && parent.has_passphrase() && !fills(&parent) {
                let again = io.ask_secret(&format!(
                    "seed {lc}, the hot child's parent, fills no seat, so nothing on the card checks its passphrase: type it again:"
````

#### Edit I76: `crates/mr-cli/src/verify/parentage.rs` (replace)

````rust
    let refused = |f: Failure| Failure::fail(mint_refused(lc, &f.message));
    let prints = hotrun::own_card_questions(&parent, &mut hist).map_err(refused)?;
    let mut taken: Vec<(u8, TakenBy)> = (0..n)
````

````rust
    let refused = |f: Failure| Failure::fail(mint_refused(lc, &f.message));
    let prints = hotrun::own_card_questions(&parent, &mut hist, io).map_err(refused)?;
    let mut taken: Vec<(u8, TakenBy)> = (0..n)
````

### Step 5 (P3 B3): the values (letter V)

Spec §5.4 B3: `MintedCard`, `WatchDescriptor` and the three `record_*`
methods in `io.rs`; `address.rs`'s `io` parameter and `run_args`; the
three calls and the two `use` lines.
`python3 design/mr-codec-api/plan/run-block.py B3-1`:

```sh B3-1
: no new file
$EDIT --step V | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
```

Expected: `plan-edits: applied 10 edit(s) of step V to 4 file(s)`;
`fmt exit 0`; then exactly:

```
 M crates/mr-cli/src/address.rs
 M crates/mr-cli/src/create.rs
 M crates/mr-cli/src/export.rs
 M crates/mr-cli/src/io.rs
```

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=B3
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=B3
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=B3 N=4207 D=1 C=15525 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=B3 'M=P3 B3: the values'
```

Expected: §5.3 with these values, `step-ok`; §5.4.

#### The edits of step 5 (letter V)

#### Edit V1: `crates/mr-cli/src/address.rs` (replace)

````rust
use crate::handout::{GuardArgs, TipArgs};
use crate::request::AddressRequest;
````

````rust
use crate::handout::{GuardArgs, TipArgs};
use crate::io::Io;
use crate::request::AddressRequest;
````

#### Edit V2: `crates/mr-cli/src/address.rs` (replace)

````rust
pub fn run_args(a: &mut AddressArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    run(&a.take_request(), network, r)
}
````

````rust
pub fn run_args(a: &mut AddressArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    run(
        &a.take_request(),
        network,
        r,
        &mut crate::terminal::TerminalIo::default(),
    )
}
````

#### Edit V3: `crates/mr-cli/src/address.rs` (replace)

````rust
/// Runs `address`.
pub fn run(a: &AddressRequest, network: Network, r: &mut Report) -> Result<u8, Failure> {
    let cards = crate::common::read_chain_cards(&a.card, &a.chain.card, network)?;
````

````rust
/// Runs `address`.
pub fn run(
    a: &AddressRequest,
    network: Network,
    r: &mut Report,
    io: &mut dyn Io,
) -> Result<u8, Failure> {
    let cards = crate::common::read_chain_cards(&a.card, &a.chain.card, network)?;
````

#### Edit V4: `crates/mr-cli/src/address.rs` (replace)

````rust
    }
    // Plan D9 (c): the display id inside the parenthesis, the address the
````

````rust
    }
    io.record_address(&addr.to_string());
    // Plan D9 (c): the display id inside the parenthesis, the address the
````

#### Edit V5: `crates/mr-cli/src/create.rs` (replace)

````rust
use crate::handout::parse_days;
use crate::io::Io;
use crate::keys::Keys;
````

````rust
use crate::handout::parse_days;
use crate::io::{Io, MintedCard};
use crate::keys::Keys;
````

#### Edit V6: `crates/mr-cli/src/create.rs` (replace)

````rust
    let set_id = c.set_id().to_hex();
    // Spec §5c (journeys r6 R6-1): the seats nothing on the card would tie
````

````rust
    let set_id = c.set_id().to_hex();
    io.record_minted(&MintedCard {
        strings: strings.clone(),
        set_id: set_id.clone(),
        digest: c.digest().to_hex(),
    });
    // Spec §5c (journeys r6 R6-1): the seats nothing on the card would tie
````

#### Edit V7: `crates/mr-cli/src/export.rs` (replace)

````rust
use crate::common::{CardString, Failure, Report, read_card, seating_card};
use crate::io::Io;
use crate::keys::Keys;
````

````rust
use crate::common::{CardString, Failure, Report, read_card, seating_card};
use crate::io::{Io, WatchDescriptor};
use crate::keys::Keys;
````

#### Edit V8: `crates/mr-cli/src/export.rs` (replace)

````rust

    list_descs(&descs, false, r);
````

````rust

    io.record_descriptors(
        &descs
            .iter()
            .map(|d| WatchDescriptor {
                label: d.label.clone(),
                descriptor: d.desc.clone(),
                change: d.change,
                discovery: d.discovery,
            })
            .collect::<Vec<_>>(),
    );
    list_descs(&descs, false, r);
````

#### Edit V9: `crates/mr-cli/src/io.rs` (replace)

````rust
    fn heir_file_write(&mut self, path: &std::path::Path, bytes: &[u8]) -> Result<bool, Failure>;
}
````

````rust
    fn heir_file_write(&mut self, path: &std::path::Path, bytes: &[u8]) -> Result<bool, Failure>;
    /// `create` minted `card` (called once, after its strings are decoded back).
    fn record_minted(&mut self, card: &MintedCard) {
        let _ = card;
    }
    /// `export` listed these descriptors under its `descriptors:` line.
    fn record_descriptors(&mut self, descriptors: &[WatchDescriptor]) {
        let _ = descriptors;
    }
    /// `address` derived this address (its line's last token).
    fn record_address(&mut self, address: &str) {
        let _ = address;
    }
}
````

#### Edit V10: `crates/mr-cli/src/io.rs` (replace)

````rust
    }
}
````

````rust
    }
}

/// The card a `create` run minted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MintedCard {
    /// The card's strings, as `mr` prints them under `card:`.
    pub strings: Vec<String>,
    /// The set id, 16 hex digits.
    pub set_id: String,
    /// The card digest, 16 hex digits.
    pub digest: String,
}

/// One descriptor an `export` run listed: what a watch-only wallet imports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchDescriptor {
    /// The label line printed before it (empty when none).
    pub label: String,
    /// The descriptor, with its checksum, as printed.
    pub descriptor: String,
    /// The change chain (else the receive chain).
    pub change: bool,
    /// A child discovery account.
    pub discovery: bool,
}
````

### Step 6 (P3 B4): the printed order (letter O)

Spec §5.4 B4: `Stream`, `Printed` and `Report::printed` (stub text) after
`impl Report`; `Report::write` removed; `ReportWrite` (§4.3) after
`impl std::fmt::Debug for Report`; `main.rs`'s `use` line.
`python3 design/mr-codec-api/plan/run-block.py B4-1`:

```sh B4-1
: no new file
$EDIT --step O | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
```

Expected: `plan-edits: applied 11 edit(s) of step O to 2 file(s)`;
`fmt exit 0`; then exactly:

```
 M crates/mr-cli/src/common.rs
 M crates/mr-cli/src/main.rs
```

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=B4
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=B4
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=B4 N=4207 D=1 C=15525 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=B4 'M=P3 B4: the printed order'
```

Expected: §5.3 with these values, `step-ok`; §5.4.

#### The edits of step 6 (letter O)

#### Edit O1: `crates/mr-cli/src/common.rs` (replace)

````rust
        self.trailer.retain(|t| !quiet.contains(t));
    }

    /// Prints the report. On stderr, in this fixed order whatever order
````

````rust
        self.trailer.retain(|t| !quiet.contains(t));
    }
}

    /// Prints the report. On stderr, in this fixed order whatever order
````

#### Edit O2: `crates/mr-cli/src/common.rs` (replace)

````rust

    /// Prints the report. On stderr, in this fixed order whatever order
    /// they were added in: the seed prints (so the "seed n read as" lines
    /// always come first, review M11 r2 N-n-2), the notes, the warnings;
    /// then stdout; then the trailer on stderr. A closed pipe is not an
    /// error: printing to it stops, with no panic (n-5); any other stdout
    /// write error fails the run ([`crate::out::WRITE_ERROR`]; E45). The
    /// seed prints go to the seed-print channel; every other line is the
    /// verb's own text, printed as it is ([`crate::out`]; review M13a r5).
    pub fn write(&self) {
        let mut e = Sink::stderr();
        for p in self.seed_prints.iter() {
````

````rust

/// B4: which stream a printed line goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    /// Standard output.
    Stdout,
    /// Standard error.
    Stderr,
}

/// B4: one line `mr` prints for a report, in print order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Printed<'a> {
    /// Its stream.
    pub stream: Stream,
    /// Whether it is a line of the seed-print channel (secret).
    pub seed_print: bool,
    /// Its text, without the line end (a warning with its `warning: `).
    pub text: std::borrow::Cow<'a, str>,
}

impl Report {
    /// B4: every line `Report::write` prints, in its fixed order whatever
    /// order they were added in: the seed prints (so the "seed n read as"
    /// lines always come first, review M11 r2 N-n-2), the notes, the
    /// warnings (each `warning: …`), the stdout lines, the trailer.
    pub fn printed(&self) -> Vec<Printed<'_>> {
        use std::borrow::Cow;
        let mut v = Vec::new();
        for p in self.seed_prints.iter() {
````

#### Edit O3: `crates/mr-cli/src/common.rs` (replace)

````rust
        for p in self.seed_prints.iter() {
            e.secret_line(p);
        }
````

````rust
        for p in self.seed_prints.iter() {
            v.push(Printed {
                stream: Stream::Stderr,
                seed_print: true,
                text: Cow::Borrowed(p.as_str()),
            });
        }
````

#### Edit O4: `crates/mr-cli/src/common.rs` (replace)

````rust
        for n in &self.notes {
            e.line(format_args!("{n}"));
        }
````

````rust
        for n in &self.notes {
            v.push(Printed {
                stream: Stream::Stderr,
                seed_print: false,
                text: Cow::Borrowed(n.as_str()),
            });
        }
````

#### Edit O5: `crates/mr-cli/src/common.rs` (replace)

````rust
        for w in &self.warnings {
            e.line(format_args!("warning: {w}"));
        }
````

````rust
        for w in &self.warnings {
            v.push(Printed {
                stream: Stream::Stderr,
                seed_print: false,
                text: Cow::Owned(format!("warning: {w}")),
            });
        }
````

#### Edit O6: `crates/mr-cli/src/common.rs` (replace)

````rust
        }
        let mut o = Sink::stdout();
        for l in &self.out {
````

````rust
        }
        for l in &self.out {
````

#### Edit O7: `crates/mr-cli/src/common.rs` (replace)

````rust
        for l in &self.out {
            o.line(format_args!("{l}"));
        }
````

````rust
        for l in &self.out {
            v.push(Printed {
                stream: Stream::Stdout,
                seed_print: false,
                text: Cow::Borrowed(l.as_str()),
            });
        }
````

#### Edit O8: `crates/mr-cli/src/common.rs` (replace)

````rust
        for t in &self.trailer {
            e.line(format_args!("{t}"));
        }
````

````rust
        for t in &self.trailer {
            v.push(Printed {
                stream: Stream::Stderr,
                seed_print: false,
                text: Cow::Borrowed(t.as_str()),
            });
        }
````

#### Edit O9: `crates/mr-cli/src/common.rs` (replace)

````rust
            });
        }
    }
}
````

````rust
            });
        }
        v
    }
}
````

#### Edit O10: `crates/mr-cli/src/common.rs` (replace)

````rust
            .finish()
    }
````

````rust
            .finish()
    }
}

/// `Report::write`, which prints through `out.rs` and so stays in `mr`.
pub trait ReportWrite {
    /// Prints the report: every line of `Report::printed`, in its order. A
    /// closed pipe is not an error: printing to it stops, with no panic
    /// (n-5); any other stdout write error fails the run
    /// ([`crate::out::WRITE_ERROR`]; E45). The seed prints go to the
    /// seed-print channel; every other line is the verb's own text, printed
    /// as it is (`crate::out`; review M13a r5).
    fn write(&self);
}

impl ReportWrite for Report {
    fn write(&self) {
        let mut e = Sink::stderr();
        let mut o = Sink::stdout();
        for p in self.printed() {
            match p.stream {
                Stream::Stderr if p.seed_print => e.secret_line(&p.text),
                Stream::Stderr => e.line(format_args!("{}", p.text)),
                Stream::Stdout => o.line(format_args!("{}", p.text)),
            }
        }
    }
````

#### Edit O11: `crates/mr-cli/src/main.rs` (replace)

````rust

use common::{CardString, Failure, Report};

````

````rust

use common::{CardString, Failure, Report, ReportWrite};

````

### Step 7 (P3 B5): the test hooks (letter H)

Spec §5.4 B5: exactly four `#[cfg(test)]` lines become
`#[cfg(any(test, debug_assertions))]`.
`python3 design/mr-codec-api/plan/run-block.py B5-1`:

```sh B5-1
: no new file
$EDIT --step H | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
git diff | grep -E '^[-+]' | grep -vE '^(\+\+\+|---) ' | LC_ALL=C sort | uniq -c
```

Expected: `plan-edits: applied 4 edit(s) of step H to 2 file(s)`;
`fmt exit 0`; then exactly:

```
 M crates/mr-cli/src/common.rs
 M crates/mr-cli/src/export.rs
      2 +    #[cfg(any(test, debug_assertions))]
      2 +#[cfg(any(test, debug_assertions))]
      2 -    #[cfg(test)]
      2 -#[cfg(test)]
```

(the last four lines: the four changed lines, two of them indented, and
nothing else.)

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=B5
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=B5
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=B5 N=4207 D=1 C=15525 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=B5 'M=P3 B5: the test hooks'
```

Expected: §5.3 with these values, `step-ok`; §5.4.

#### The edits of step 7 (letter H)

#### Edit H1: `crates/mr-cli/src/common.rs` (replace)

````rust
    // unit test's thread may be rebuilt with a faulty lowering.
    #[cfg(test)]
    let card = match TEST_LOWERING.with(std::cell::Cell::get) {
````

````rust
    // unit test's thread may be rebuilt with a faulty lowering.
    #[cfg(any(test, debug_assertions))]
    let card = match TEST_LOWERING.with(std::cell::Cell::get) {
````

#### Edit H2: `crates/mr-cli/src/common.rs` (replace)

````rust

#[cfg(test)]
thread_local! {
````

````rust

#[cfg(any(test, debug_assertions))]
thread_local! {
````

#### Edit H3: `crates/mr-cli/src/export.rs` (replace)

````rust
    // test names are skipped as that finding skips them.
    #[cfg(test)]
    TEST_MEMBER_SKIPS.with(|t| {
````

````rust
    // test names are skipped as that finding skips them.
    #[cfg(any(test, debug_assertions))]
    TEST_MEMBER_SKIPS.with(|t| {
````

#### Edit H4: `crates/mr-cli/src/export.rs` (replace)

````rust
// to the card's own, per thread.
#[cfg(test)]
thread_local! {
````

````rust
// to the card's own, per thread.
#[cfg(any(test, debug_assertions))]
thread_local! {
````

### Step 8 (P4 C1): the move (no edit blocks: the script)

Spec §5.5. `python3 design/mr-codec-api/plan/run-block.py C1-1` (step 1;
D4, D7):

```sh C1-1
test -z "$(git status --porcelain)" && echo clean-tree
env -u RUSTFLAGS python3 scripts/api-move-apply.py > "$G/C1-apply.log" 2>&1; echo "api-move-apply exit $?"
python3 - "$G/C1-apply.log" <<'PY'
import re, sys
want = """\
R-DOC crates/mr-codec/src/app/common.rs: [`crate::out`] -> `crate::out`
R-DOC crates/mr-codec/src/app/common.rs: [`crate::out`] -> `crate::out`
R-DOC crates/mr-codec/src/app/create.rs: [`crate::out`] -> `crate::out`
R-DOC crates/mr-codec/src/app/seat.rs: [`SeatCheckArgs::for_card`] -> `SeatCheckArgs::for_card`
R-LINT rustdoc::private_intra_doc_links (6 links)
R-USE crates/mr-codec/src/app/address.rs: dropped `clap::Args`
R-USE crates/mr-codec/src/app/address.rs: dropped `crate::app::common::CardString`
R-USE crates/mr-codec/src/app/address.rs: dropped `crate::app::handout::GuardArgs`
R-USE crates/mr-codec/src/app/address.rs: dropped `crate::app::handout::TipArgs`
R-USE crates/mr-codec/src/app/address.rs: dropped `crate::app::seat::KeyArgs`
R-USE crates/mr-codec/src/app/address.rs: dropped `crate::app::seat::SeedArgs`
R-USE crates/mr-codec/src/app/common.rs: dropped `crate::out::Sink`
R-USE crates/mr-codec/src/app/create.rs: dropped `clap::Args`
R-USE crates/mr-codec/src/app/create.rs: dropped `crate::app::handout::parse_days`
R-USE crates/mr-codec/src/app/create.rs: dropped `crate::app::seat::KeyArgs`
R-USE crates/mr-codec/src/app/create.rs: dropped `crate::app::seat::SeedArgs`
R-USE crates/mr-codec/src/app/export.rs: dropped `clap::Args`
R-USE crates/mr-codec/src/app/export.rs: dropped `crate::app::common::CardString`
R-USE crates/mr-codec/src/app/export.rs: dropped `crate::app::seat::KeyArgs`
R-USE crates/mr-codec/src/app/export.rs: dropped `crate::app::seat::SeedArgs`
R-USE crates/mr-codec/src/app/handout.rs: dropped `clap::Args`
R-USE crates/mr-codec/src/app/root.rs: dropped `clap::Args`
R-USE crates/mr-codec/src/app/root.rs: dropped `clap::builder::TypedValueParser as _`
R-USE crates/mr-codec/src/app/root.rs: dropped `crate::app::common::ask_until_empty`
R-USE crates/mr-codec/src/app/root.rs: dropped `crate::out::Sink`
R-USE crates/mr-codec/src/app/seat.rs: dropped `clap::Args`
R-USE crates/mr-codec/src/app/verify.rs: dropped `clap::Args`
R-USE crates/mr-codec/src/app/verify.rs: dropped `crate::app::common::CardString`
R-USE crates/mr-codec/src/app/verify.rs: dropped `crate::app::seat::KeyArgs`
R-USE crates/mr-codec/src/app/verify.rs: dropped `crate::app::seat::SeedArgs`
R-VIS crates/mr-codec/src/app/common.rs (E0425 starts): pub fn starts(s: &str, prefix: &str) -> bool {
R-VIS crates/mr-codec/src/app/create.rs (E0425 CARRY_OVER_FLAGS): pub const CARRY_OVER_FLAGS: [(&str, Option<&str>); 12] = [
R-VIS crates/mr-codec/src/app/create.rs (E0425 role_why): pub fn role_why(s: &str) -> String {
R-VIS crates/mr-codec/src/app/create.rs (E0425 run_upgrade): pub fn run_upgrade(
R-VIS crates/mr-codec/src/app/create.rs (E0432 crate::create::uprun): pub mod uprun;
R-VIS crates/mr-codec/src/app/export.rs (E0425 TEST_MEMBER_SKIPS): pub static TEST_MEMBER_SKIPS: std::cell::RefCell<Vec<(u64, usize, String)>> =
R-VIS crates/mr-codec/src/app/export.rs (E0425 count_members): pub fn count_members(
R-VIS crates/mr-codec/src/app/export.rs (E0425 skipped_lines): pub fn skipped_lines(
api-move-apply: moved 231 items of the split files and 15 whole files; 8 R-VIS, 4 R-DOC, 1 R-LINT
""".splitlines()
got = [re.sub(r"^(R-(?:VIS|DOC) [^:]+):[0-9]+", r"\1", l) for l in open(sys.argv[1]).read().splitlines() if l]
got = sorted(got)
print("apply-list-ok" if got == sorted(want) else "apply-list-FAIL")
for l in sorted(set(got) ^ set(want)):
    print(("unexpected: " if l in got else "missing: ") + l)
PY
```

Expected: `clean-tree`; `api-move-apply exit 0`; `apply-list-ok` and no
other line (the line numbers of R-VIS and R-DOC are left out of the
comparison: spec §5.5 "in this or another order"; the r2 replay saw two
shift by one).

`python3 design/mr-codec-api/plan/run-block.py C1-2` (steps 2 and 3; D7):

```sh C1-2
git add -A
{
  printf 'P4 C1: the move\n\n'
  echo "Made by python3 scripts/api-move-apply.py at the B5 head (design/SPEC_mr_codec_api.md"
  echo "section 5.5). R-LINT: rustdoc::private_intra_doc_links (6 links). R-VIS (8):"
  echo "app/create.rs mod uprun, CARRY_OVER_FLAGS, run_upgrade, role_why;"
  echo "app/export.rs TEST_MEMBER_SKIPS, skipped_lines, count_members;"
  echo "app/common.rs starts. R-DOC (4): three [\`crate::out\`], one"
  echo "[\`SeatCheckArgs::for_card\`]. The script's own lines:"
  echo
  grep -E '^(R-VIS|R-DOC|R-LINT|api-move-apply:)' "$G/C1-apply.log"
  echo
  cat "$G/trailer.txt"
} > "$G/C1-msg.txt"
git commit -q -F "$G/C1-msg.txt"; echo "commit exit $?"
git status --porcelain | wc -l
python3 scripts/api-move-check.py HEAD
T=$(git rev-parse HEAD:crates); echo "$T"; test "$T" = ee9fc6f2bb24656e88777baeffcacd11b0906b70 && echo crates-tree-ok || echo crates-tree-FAIL
git diff -M HEAD^ HEAD | grep -cE '^\+#\[allow\(unused_imports\)\]$'
git diff -M HEAD^ HEAD | grep -E '^[-+][[:space:]]*pub(\([a-z]+\))? use ' | LC_ALL=C sort
git diff -M HEAD^ HEAD | grep -cE '^\+[[:space:]]*#\[doc\(hidden\)\]'
git diff HEAD^ HEAD -- crates/mr-codec/src/lib.rs | grep -E '^[-+]' | grep -vE '^(\+\+\+|---) '
git log -1 --format='%h %s'
```

Expected: `commit exit 0`; `0`; `api-move-check: ok (23686 lines moved,
in order)`; `ee9fc6f2bb24656e88777baeffcacd11b0906b70` (C1's `crates/` tree, equal to both replays'
C1; any other value is a STOP: §7) and `crates-tree-ok`; `13`; exactly these 13 lines:

```
+pub use mr_codec::app::address::*;
+pub use mr_codec::app::common::*;
+pub use mr_codec::app::create::*;
+pub use mr_codec::app::exit_codes::*;
+pub use mr_codec::app::export::*;
+pub use mr_codec::app::handout::*;
+pub use mr_codec::app::io::*;
+pub use mr_codec::app::keys::*;
+pub use mr_codec::app::request::*;
+pub use mr_codec::app::root::*;
+pub use mr_codec::app::seat::*;
+pub use mr_codec::app::verify::*;
+pub use mr_codec::app::vocab::*;
```

then `1` (the one `#[doc(hidden)]`, `lib.rs`'s); then exactly these lines (`lib.rs`, spec §5.5):

```
+extern crate self as mr_codec;
+
+#[doc(hidden)]
+pub mod app;
```

and `<sha> P4 C1: the move`. Then the gate (step 3):

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=C1
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=C1
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=C1 N=4207 D=1 C=15525 R=yes
```

Expected: §5.3 with these values, `step-ok` (C1 is already committed; a
`step-FAIL` here is a STOP, the commit stays).

### Step 9 (P5): the API (letters T, then A)

Spec §5.6: RED first. `python3 design/mr-codec-api/plan/run-block.py P5-1`
(step 1):

```sh P5-1
touch crates/mr-codec/tests/api.rs
$EDIT --step T | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
cargo nextest run --locked -p mr-codec --no-run > "$G/red-P5.log" 2>&1; echo "red build exit $?"
grep -m1 -E '^error\[E0432\]' "$G/red-P5.log"
```

Expected: `plan-edits: applied 2 edit(s) of step T to 2 file(s)`;
`fmt exit 0`; exactly:

```
 M crates/mr-codec/tests/all.rs
?? crates/mr-codec/tests/api.rs
```

then `red build exit 101` and
``error[E0432]: unresolved imports `mr_codec::api`, `mr_codec::api` ``.

`python3 design/mr-codec-api/plan/run-block.py P5-2` (steps 2 to 4):

```sh P5-2
touch crates/mr-codec/src/api.rs
$EDIT --step A | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
{
  echo "RED (tests T1-T11 and T13 in crates/mr-codec/tests/api.rs, before api.rs;"
  echo "cargo nextest run --locked -p mr-codec --no-run):"
  grep -m1 -E '^error\[E0432\]' "$G/red-P5.log"
  echo
  echo "GREEN: crates/mr-codec/src/api.rs (the stub's api module, stub:: read as"
  echo "crate::; the calls take their request by value, verify and address"
  echo "lower-case set_id, digest and kits_updated: MD-13 (a)), pub mod api; in"
  echo "lib.rs, ScriptedIo and NO_HEIR_FILE in app/io.rs, run_args in its P5 form,"
  echo "main.rs's two #[allow(dead_code)] lines gone, and three moved doc links"
  echo "unlinked (app/common.rs [\`Report::write\`] x2, app/seat.rs [\`SeedArgs::read\`])."
} > "$G/P5-body.txt"
```

Expected: `plan-edits: applied 20 edit(s) of step A to 10 file(s)`;
`fmt exit 0`; exactly:

```
 M crates/mr-cli/src/address.rs
 M crates/mr-cli/src/create.rs
 M crates/mr-cli/src/export.rs
 M crates/mr-cli/src/main.rs
 M crates/mr-cli/src/verify.rs
 M crates/mr-codec/src/app/common.rs
 M crates/mr-codec/src/app/io.rs
 M crates/mr-codec/src/app/seat.rs
 M crates/mr-codec/src/lib.rs
 M crates/mr-codec/tests/all.rs
?? crates/mr-codec/src/api.rs
?? crates/mr-codec/tests/api.rs
```

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=P5
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=P5
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=P5 N=4219 D=3 C=15525 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=P5 'M=P5: the API'
```

Expected: §5.3 with these values (`doc tests: 3 passed`: T12's two and
the one at the base), `step-ok`; §5.4.

#### The edits of step 9, RED (letter T)

#### Edit T1: `crates/mr-codec/tests/all.rs` (replace)

````rust

#[path = "b1_summary.rs"]
````

````rust

#[path = "api.rs"]
mod api;
#[path = "b1_summary.rs"]
````

#### Edit T2: `crates/mr-codec/tests/api.rs` (append)

````rust
//! The library API's tests (design/SPEC_mr_codec_api.md section 8.1, T1 to
//! T11; T12 is the doc tests of `api.rs`'s module doc). Signet test wallets
//! bacon and zebra only.

use mr_codec::api::{
    self, AddressRequest, CreateRequest, ExportRequest, Failure, Io, KeyRequest, MintedCard,
    NO_HEIR_FILE, Network, Outcome, Report, ScriptedIo, SeatCheckRequest, Stream, TipRequest,
    VerifyRequest,
};
use mr_codec::seatcheck;
use zeroize::Zeroizing;

const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";
const CARD: &str = "mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc";
const PLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
const PLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
const SC0: &str = "2137a84b584e5429:@0=sc:c400-b6d1-75c8-f0f0-9bec-abd1-8fe8-c6f5";
const SC1: &str = "2137a84b584e5429:@1=sc:14cb-7623-adb1-8ddd-d0b4-4567-a689-5f7a";
const DESC0: &str = "wsh(or_d(pk([9a6a2580/270028h/1h/0h]tpubDC2Q4xK4XH72JKVBAK3TByTBZaHs6VMAtazc5UGtnz8zz3RfFngGQx7NYUd1Tvu373KsA469TZntaq858s3xiL2VTps6cT78Z8GXaPXYXNR/0/*),and_v(v:pkh([5d388376/270028h/1h/1h]tpubDC2Q4xK4XH72K2DzzKR2Doj973o13cDUp8PDy7iJtmdnHkSERXiYW2SEAhJ3nT3znNqThDPrijiWgEa7G44FXYE5zEpGfuopv4ZYaJfRU4N/0/*),after(1260000))))#pgrskta0";

/// Runs `f` on a thread of `mr_codec::par::STACK_BYTES`, as section 2.5 asks.
fn on_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap()
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}

/// PAR-1's request (`CreateRequest` has a `Drop`, so no `..Default::default()`).
fn create_req() -> CreateRequest {
    let mut a = CreateRequest::default();
    a.template_preset = Some("owner-heir".into());
    a.preset = Some("classic".into());
    a.height = Some(324_700);
    a.time = Some(1_790_985_704);
    a.keys = KeyRequest {
        keys: s(&[REC0, REC1]),
        ..Default::default()
    };
    a.role = s(&["owner=creator:B", "heir=heir:P"]);
    a.seat_map = Some("B,P".into());
    a.no_other_cards_on_these_paths = true;
    a
}

fn restore_keys() -> (KeyRequest, SeatCheckRequest) {
    (
        KeyRequest {
            keys: vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")],
            ..Default::default()
        },
        SeatCheckRequest {
            seat_check: vec![
                seatcheck::parse(SC0).unwrap(),
                seatcheck::parse(SC1).unwrap(),
            ],
        },
    )
}

/// PAR-3's request.
fn export_req() -> ExportRequest {
    let (keys, seat_checks) = restore_keys();
    ExportRequest {
        card: s(&[CARD]),
        keys,
        seat_checks,
        height: Some(324_700),
        time: Some(1_790_985_704),
        ..Default::default()
    }
}

/// PAR-4's request.
fn address_req() -> AddressRequest {
    let (keys, seat_checks) = restore_keys();
    AddressRequest {
        card: s(&[CARD]),
        keys,
        seat_checks,
        epoch: 0,
        slot: 0,
        index: 0,
        tip: TipRequest {
            height: 324_700,
            time: 1_790_985_704,
            accept_tip: false,
        },
        ..Default::default()
    }
}

#[test]
fn api_scripted_ask_reads_one_line() {
    let mut io = ScriptedIo::new("Alice's phone\nrest\n");
    assert_eq!(
        io.ask("name:").unwrap().as_deref().map(String::as_str),
        Some("Alice's phone")
    );
    assert_eq!(io.stderr(), "name: \n");
    assert_eq!(
        io.ask("q:").unwrap().as_deref().map(String::as_str),
        Some("rest")
    );
    assert_eq!(io.ask("q2:").unwrap(), None);
    assert_eq!(io.stderr(), "name: \nq: \nq2: ");
}

#[test]
fn api_scripted_ask_until_empty() {
    let mut io = ScriptedIo::new("a b\nc\n\nnext\n");
    assert_eq!(
        io.ask_until_empty("root 1:")
            .unwrap()
            .as_deref()
            .map(String::as_str),
        Some("a b\nc\n")
    );
    assert_eq!(io.stderr(), "root 1: \n");
    assert_eq!(
        io.ask("x").unwrap().as_deref().map(String::as_str),
        Some("next")
    );
}

#[test]
fn api_scripted_ask_until_empty_at_end() {
    let mut io = ScriptedIo::new("");
    assert_eq!(io.ask_until_empty("r:").unwrap(), None);
    assert_eq!(io.stderr(), "r: \n");
}

#[test]
fn api_scripted_ask_secret_is_ask() {
    let mut io = ScriptedIo::new("pw\n");
    assert_eq!(
        io.ask_secret("p:").unwrap().as_deref().map(String::as_str),
        Some("pw")
    );
    assert_eq!(io.stderr(), "p: \n");
}

#[test]
fn api_scripted_heir_file_refused() {
    let mut io = ScriptedIo::new("");
    let e = io.heir_file_check(std::path::Path::new("x")).unwrap_err();
    assert_eq!((e.code, e.message.as_str()), (1, NO_HEIR_FILE));
    let e = io
        .heir_file_write(std::path::Path::new("x"), b"y")
        .unwrap_err();
    assert_eq!((e.code, e.message.as_str()), (1, NO_HEIR_FILE));
}

fn report() -> Report {
    let mut r = Report::default();
    r.take_seed_prints(Zeroizing::new(vec!["s".to_owned()]));
    r.notes.push("n".into());
    r.warnings.push("w".into());
    r.out.push("o".into());
    r.trailer.push("t".into());
    r
}

#[test]
fn api_report_printed_order() {
    let r = report();
    let p = r.printed();
    let texts: Vec<&str> = p.iter().map(|x| x.text.as_ref()).collect();
    assert_eq!(texts, ["s", "n", "warning: w", "o", "t"]);
    let streams: Vec<Stream> = p.iter().map(|x| x.stream).collect();
    assert_eq!(
        streams,
        [
            Stream::Stderr,
            Stream::Stderr,
            Stream::Stderr,
            Stream::Stdout,
            Stream::Stderr
        ]
    );
    let seed: Vec<bool> = p.iter().map(|x| x.seed_print).collect();
    assert_eq!(seed, [true, false, false, false, false]);
}

#[test]
fn api_outcome_renders_failure() {
    let o: Outcome<()> = Outcome {
        report: report(),
        result: Err(Failure::fail("no")),
    };
    assert_eq!(o.stdout(), "o\n");
    assert_eq!(o.stderr().as_str(), "s\nn\nwarning: w\nt\nmr: no\n");
    assert_eq!(o.code(), 1);
}

#[test]
fn api_create_owner_heir() {
    let (code, v) = on_stack(|| {
        let o = api::create(create_req(), Network::Signet, &mut ScriptedIo::new(""));
        (o.code(), o.result.ok().and_then(|(_, v)| v))
    });
    assert_eq!(code, 0);
    assert_eq!(
        v,
        Some(MintedCard {
            strings: vec![CARD.to_owned()],
            set_id: "2137a84b584e5429".into(),
            digest: "688c769b7ed82cee".into(),
        })
    );
}

#[test]
fn api_export_owner_heir() {
    let d = on_stack(|| {
        let o = api::export(export_req(), Network::Signet, &mut ScriptedIo::new(""));
        assert_eq!(o.code(), 0);
        o.result.unwrap().1
    });
    assert_eq!(d.len(), 34);
    assert_eq!(d.iter().filter(|x| !x.change).count(), 17);
    assert_eq!(d[0].descriptor, DESC0);
    assert_eq!(
        d[0].label,
        "member (0, 0) [card 688c769b]: chain 0, change chain 1; @0 any time; @1 from height 1,260,000 (≈ 2042-10-04); shape 0 (id bba93cf8)"
    );
    assert!(!d[0].change);
    assert_eq!(d[1].label, "");
    assert!(d[1].change);
}

#[test]
fn api_address_owner_heir() {
    let v = on_stack(|| {
        let o = api::address(address_req(), Network::Signet, &mut ScriptedIo::new(""));
        o.result.unwrap().1
    });
    assert_eq!(
        v.as_deref(),
        Some("tb1qpa9tgjmjwlauwrnny0c5g5am9xgxmcznk4pgyx5pav2gavml3tlstfsw2n")
    );
}

#[test]
fn api_export_heir_file_refused() {
    let (code, msg, out) = on_stack(|| {
        let req = ExportRequest {
            heir_file: Some("x".into()),
            ..export_req()
        };
        let o = api::export(req, Network::Signet, &mut ScriptedIo::new(""));
        let msg = o.result.as_ref().err().map(|f| f.message.clone());
        (o.code(), msg, o.stdout())
    });
    assert_eq!(code, 1);
    assert_eq!(msg.as_deref(), Some(NO_HEIR_FILE));
    assert_eq!(out, "");
}

#[test]
fn api_verify_digest_upper_case() {
    let (code, out) = on_stack(|| {
        let (keys, seat_checks) = restore_keys();
        let mut a = VerifyRequest::default();
        a.card = s(&[CARD]);
        a.keys = keys;
        a.seat_checks = seat_checks;
        a.digest = Some("688C769B7ED82CEE".into());
        let o = api::verify(a, Network::Signet, &mut ScriptedIo::new(""));
        (o.code(), o.stdout())
    });
    assert_eq!(code, 0);
    assert_eq!(out.lines().last(), Some("verify: passed"));
}
````

#### The edits of step 9, GREEN (letter A)

#### Edit A1: `crates/mr-cli/src/address.rs` (replace)

````rust
pub fn run_args(a: &mut AddressArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    run(
        &a.take_request(),
        network,
````

````rust
pub fn run_args(a: &mut AddressArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    let o = mr_codec::api::address(
        a.take_request(),
        network,
````

#### Edit A2: `crates/mr-cli/src/address.rs` (replace)

````rust
        network,
        r,
        &mut crate::terminal::TerminalIo::default(),
````

````rust
        network,
        &mut crate::terminal::TerminalIo::default(),
````

#### Edit A3: `crates/mr-cli/src/address.rs` (replace)

````rust
        &mut crate::terminal::TerminalIo::default(),
    )
}
````

````rust
        &mut crate::terminal::TerminalIo::default(),
    );
    *r = o.report;
    o.result.map(|(code, _)| code)
}
````

#### Edit A4: `crates/mr-cli/src/create.rs` (replace)

````rust
pub fn run_args(a: &mut CreateArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    run(
        &a.take_request(),
        network,
````

````rust
pub fn run_args(a: &mut CreateArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    let o = mr_codec::api::create(
        a.take_request(),
        network,
````

#### Edit A5: `crates/mr-cli/src/create.rs` (replace)

````rust
        network,
        r,
        &mut crate::terminal::TerminalIo::default(),
````

````rust
        network,
        &mut crate::terminal::TerminalIo::default(),
````

#### Edit A6: `crates/mr-cli/src/create.rs` (replace)

````rust
        &mut crate::terminal::TerminalIo::default(),
    )
}
````

````rust
        &mut crate::terminal::TerminalIo::default(),
    );
    *r = o.report;
    o.result.map(|(code, _)| code)
}
````

#### Edit A7: `crates/mr-cli/src/export.rs` (replace)

````rust
pub fn run_args(a: &mut ExportArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    run(
        &a.take_request(),
        network,
````

````rust
pub fn run_args(a: &mut ExportArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    let o = mr_codec::api::export(
        a.take_request(),
        network,
````

#### Edit A8: `crates/mr-cli/src/export.rs` (replace)

````rust
        network,
        r,
        &mut crate::terminal::TerminalIo::default(),
````

````rust
        network,
        &mut crate::terminal::TerminalIo::default(),
````

#### Edit A9: `crates/mr-cli/src/export.rs` (replace)

````rust
        &mut crate::terminal::TerminalIo::default(),
    )
}
````

````rust
        &mut crate::terminal::TerminalIo::default(),
    );
    *r = o.report;
    o.result.map(|(code, _)| code)
}
````

#### Edit A10: `crates/mr-cli/src/main.rs` (replace)

````rust
mod handout;
#[allow(dead_code)]
mod io;
````

````rust
mod handout;
mod io;
````

#### Edit A11: `crates/mr-cli/src/main.rs` (replace)

````rust
mod repair;
#[allow(dead_code)]
mod request;
````

````rust
mod repair;
mod request;
````

#### Edit A12: `crates/mr-cli/src/verify.rs` (replace)

````rust
pub fn run_args(a: &mut VerifyArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    run(
        &a.take_request(),
        network,
````

````rust
pub fn run_args(a: &mut VerifyArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    let o = mr_codec::api::verify(
        a.take_request(),
        network,
````

#### Edit A13: `crates/mr-cli/src/verify.rs` (replace)

````rust
        network,
        r,
        &mut crate::terminal::TerminalIo::default(),
````

````rust
        network,
        &mut crate::terminal::TerminalIo::default(),
````

#### Edit A14: `crates/mr-cli/src/verify.rs` (replace)

````rust
        &mut crate::terminal::TerminalIo::default(),
    )
}
````

````rust
        &mut crate::terminal::TerminalIo::default(),
    );
    *r = o.report;
    o.result.map(|(code, _)| code)
}
````

#### Edit A15: `crates/mr-codec/src/api.rs` (append)

````rust
//! The library API for creating a wallet and restoring it from its backup
//! (`design/SPEC_mr_codec_api.md`): `create`, `verify`, `export` and
//! `address`, each `mr`'s verb of that name. Each takes the verb's inputs as a
//! request (by value), a network (required: there is no network-less call) and an `Io`,
//! and returns what `mr` prints with its result. **Stack**: call each on a
//! thread with at least `mr_codec::par::STACK_BYTES` of stack, as `mr` does.
//!
//! A call names its network; this compiles:
//!
//! ```no_run
//! use mr_codec::api::{self, CreateRequest, Network, ScriptedIo};
//! let req = CreateRequest::default();
//! let mut io = ScriptedIo::new("");
//! let _ = api::create(req, Network::Signet, &mut io);
//! ```
//!
//! and the same call without it does not (there is no network-less call):
//!
//! ```compile_fail
//! use mr_codec::api::{self, CreateRequest, Network, ScriptedIo};
//! let req = CreateRequest::default();
//! let mut io = ScriptedIo::new("");
//! let _ = api::create(req, &mut io);
//! ```

pub use crate::app::common::{Failure, Printed, Report, Stream};
pub use crate::app::export::ChildArg;
pub use crate::app::io::{Io, MintedCard, NO_HEIR_FILE, ScriptedIo, WatchDescriptor};
pub use crate::app::request::{
    AddressRequest, ChainRequest, CreateRequest, ExportRequest, GuardRequest, KeyRequest,
    SeatCheckRequest, SeedRequest, SeedView, TipRequest, VerifyRequest,
};
pub use mr_codec::Network;

use zeroize::Zeroizing;

/// What a call returns: the report `mr` prints, and its result.
#[derive(Debug)]
pub struct Outcome<T> {
    /// The lines `mr` prints at the end of the run (`Report::printed`).
    pub report: Report,
    /// `Ok((exit code, value))`, or the failure `mr` prints as `mr: <message>`.
    pub result: Result<(u8, T), Failure>,
}

impl<T> Outcome<T> {
    /// The exit code `mr` exits with.
    pub fn code(&self) -> u8 {
        match &self.result {
            Ok((c, _)) => *c,
            Err(f) => f.code,
        }
    }

    /// Every byte `mr` prints on stdout.
    pub fn stdout(&self) -> String {
        let mut s = String::new();
        for p in self.report.printed() {
            if p.stream == Stream::Stdout {
                s.push_str(&p.text);
                s.push('\n');
            }
        }
        s
    }

    /// Every byte `mr` prints on stderr after the lines its `Io` printed at
    /// once: the report's stderr lines, then `mr: <message>` on a failure.
    /// Holds the seed-print channel's lines (secret): `Zeroizing`.
    pub fn stderr(&self) -> Zeroizing<String> {
        let mut s = Zeroizing::new(String::new());
        for p in self.report.printed() {
            if p.stream == Stream::Stderr {
                s.push_str(&p.text);
                s.push('\n');
            }
        }
        if let Err(f) = &self.result {
            s.push_str("mr: ");
            s.push_str(&f.message);
            s.push('\n');
        }
        s
    }
}

/// The `Io` each call passes down: `inner`'s answers and prints, and the values
/// the call returns.
struct Capture<'a> {
    inner: &'a mut dyn Io,
    minted: Option<MintedCard>,
    descriptors: Vec<WatchDescriptor>,
    address: Option<String>,
}

impl Io for Capture<'_> {
    fn ask(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        self.inner.ask(question)
    }
    fn ask_until_empty(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        self.inner.ask_until_empty(question)
    }
    fn ask_secret(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        self.inner.ask_secret(question)
    }
    fn stderr_line(&mut self, line: &str) {
        self.inner.stderr_line(line);
    }
    fn stdout_is_terminal(&self) -> bool {
        self.inner.stdout_is_terminal()
    }
    fn heir_file_check(&mut self, path: &std::path::Path) -> Result<(), Failure> {
        self.inner.heir_file_check(path)
    }
    fn heir_file_write(&mut self, path: &std::path::Path, bytes: &[u8]) -> Result<bool, Failure> {
        self.inner.heir_file_write(path, bytes)
    }
    fn record_minted(&mut self, card: &MintedCard) {
        self.minted = Some(card.clone());
        self.inner.record_minted(card);
    }
    fn record_descriptors(&mut self, descriptors: &[WatchDescriptor]) {
        self.descriptors = descriptors.to_vec();
        self.inner.record_descriptors(descriptors);
    }
    fn record_address(&mut self, address: &str) {
        self.address = Some(address.to_owned());
        self.inner.record_address(address);
    }
}

fn capture(io: &mut dyn Io) -> Capture<'_> {
    Capture {
        inner: io,
        minted: None,
        descriptors: Vec::new(),
        address: None,
    }
}

/// MD-13: a hex value in the lower case `mr`'s parsers give it.
fn lower(v: &mut Option<String>) {
    if let Some(s) = v.as_mut() {
        s.make_ascii_lowercase();
    }
}

/// As `mr`'s `main`: a usage failure drops the usage-quiet trailer lines.
fn finish<T>(mut report: Report, result: Result<u8, Failure>, value: T) -> Outcome<T> {
    if matches!(&result, Err(f) if f.code == crate::app::exit_codes::USAGE) {
        report.drop_usage_quiet();
    }
    Outcome {
        report,
        result: result.map(|c| (c, value)),
    }
}

/// `mr create`: the card a run mints (`None` when it fails before the mint).
pub fn create(
    req: CreateRequest,
    network: Network,
    io: &mut dyn Io,
) -> Outcome<Option<MintedCard>> {
    let mut cap = capture(io);
    let mut report = Report::default();
    let result = crate::app::create::run(&req, network, &mut report, &mut cap);
    let minted = cap.minted.take();
    finish(report, result, minted)
}

/// `mr verify`: exit code 0 when every check passed, 1 when one failed.
/// `set_id` and `digest` are lower-cased first, as `mr`'s parser does (MD-13).
pub fn verify(mut req: VerifyRequest, network: Network, io: &mut dyn Io) -> Outcome<()> {
    lower(&mut req.set_id);
    lower(&mut req.digest);
    let mut cap = capture(io);
    let mut report = Report::default();
    let result = crate::app::verify::run(&req, network, &mut report, &mut cap);
    finish(report, result, ())
}

/// `mr export`: the descriptors it listed (empty when it listed none).
pub fn export(
    req: ExportRequest,
    network: Network,
    io: &mut dyn Io,
) -> Outcome<Vec<WatchDescriptor>> {
    let mut cap = capture(io);
    let mut report = Report::default();
    let result = crate::app::export::run(&req, network, &mut report, &mut cap);
    let descriptors = std::mem::take(&mut cap.descriptors);
    finish(report, result, descriptors)
}

/// `mr address`: the address it derived (`None` when it refused).
/// `kits_updated` is lower-cased first, as `mr`'s parser does (MD-13).
pub fn address(
    mut req: AddressRequest,
    network: Network,
    io: &mut dyn Io,
) -> Outcome<Option<String>> {
    lower(&mut req.kits_updated);
    let mut cap = capture(io);
    let mut report = Report::default();
    let result = crate::app::address::run(&req, network, &mut report, &mut cap);
    let address = cap.address.take();
    finish(report, result, address)
}
````

#### Edit A16: `crates/mr-codec/src/app/common.rs` (replace)

````rust
    /// `current`'s later-card line right after it). Only the seed prints,
    /// which [`Report::write`] always prints first, come before them.
    pub fn first_notes(&mut self, lines: Vec<String>) {
````

````rust
    /// `current`'s later-card line right after it). Only the seed prints,
    /// which `Report::write` always prints first, come before them.
    pub fn first_notes(&mut self, lines: Vec<String>) {
````

#### Edit A17: `crates/mr-codec/src/app/common.rs` (replace)

````rust
    /// Drops the [`Report::trailer_unless_usage`] lines; `main` calls it
    /// when the run fails with a usage error, before [`Report::write`].
    pub fn drop_usage_quiet(&mut self) {
````

````rust
    /// Drops the [`Report::trailer_unless_usage`] lines; `main` calls it
    /// when the run fails with a usage error, before `Report::write`.
    pub fn drop_usage_quiet(&mut self) {
````

#### Edit A18: `crates/mr-codec/src/app/io.rs` (replace)

````rust
    pub discovery: bool,
}
````

````rust
    pub discovery: bool,
}

/// The refusal `ScriptedIo` gives an `export` run with `heir_file` set.
pub const NO_HEIR_FILE: &str =
    "`--heir-file` is not available through the library: leave `heir_file` unset";

/// The library's `Io`: answers come from a text that stands for a stdin that is
/// not a terminal, read line by line exactly as `mr` reads a pipe, and every
/// byte `mr` would print at once on stderr (questions, their line ends, lines
/// printed at once) is kept, in order, in `stderr()`.
pub struct ScriptedIo {
    stdin: Zeroizing<String>,
    at: usize,
    said: String,
    /// What `stdout_is_terminal` answers (`false`, as under a pipe).
    pub terminal_out: bool,
}

impl ScriptedIo {
    /// An `Io` whose stdin holds `stdin` (each answer a line ending `\n`).
    pub fn new(stdin: &str) -> ScriptedIo {
        ScriptedIo {
            stdin: Zeroizing::new(stdin.to_owned()),
            at: 0,
            said: String::new(),
            terminal_out: false,
        }
    }

    /// Every byte printed at once on stderr so far.
    pub fn stderr(&self) -> &str {
        &self.said
    }

    /// `BufRead::read_line` on the stdin text: up to and including the next
    /// `\n`, or the rest; the number of bytes read (0 at the end).
    fn read_line(&mut self, buf: &mut String) -> usize {
        let rest = &self.stdin[self.at..];
        let n = rest.find('\n').map_or(rest.len(), |i| i + 1);
        buf.push_str(&rest[..n]);
        self.at += n;
        n
    }
}

impl Io for ScriptedIo {
    fn ask(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        self.said.push_str(question);
        self.said.push(' ');
        let mut line = Zeroizing::new(String::new());
        if self.read_line(&mut line) == 0 {
            return Ok(None);
        }
        self.said.push('\n');
        let t = line.trim_end_matches(['\n', '\r']).to_owned();
        Ok(Some(Zeroizing::new(t)))
    }

    fn ask_until_empty(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        self.said.push_str(question);
        self.said.push(' ');
        let mut text = Zeroizing::new(String::new());
        let mut any = false;
        loop {
            let mut line = Zeroizing::new(String::new());
            if self.read_line(&mut line) == 0 {
                break;
            }
            any = true;
            let t = line.trim_end_matches(['\n', '\r']);
            if t.trim().is_empty() {
                break;
            }
            text.push_str(t);
            text.push('\n');
        }
        self.said.push('\n');
        Ok(any.then_some(text))
    }

    fn ask_secret(&mut self, question: &str) -> Result<Option<Zeroizing<String>>, Failure> {
        // `common::ask_secret` on a stdin that is not a terminal: no warning,
        // no echo change, no extra line end.
        self.ask(question)
    }

    fn stderr_line(&mut self, line: &str) {
        self.said.push_str(line);
        self.said.push('\n');
    }

    fn stdout_is_terminal(&self) -> bool {
        self.terminal_out
    }

    fn heir_file_check(&mut self, path: &std::path::Path) -> Result<(), Failure> {
        let _ = path;
        Err(Failure::fail(NO_HEIR_FILE))
    }

    fn heir_file_write(&mut self, path: &std::path::Path, bytes: &[u8]) -> Result<bool, Failure> {
        let _ = (path, bytes);
        Err(Failure::fail(NO_HEIR_FILE))
    }
}
````

#### Edit A19: `crates/mr-codec/src/app/seat.rs` (replace)

````rust

    /// [`SeedArgs::read`], with the library's refusals mapped by `map` (a
    /// verb's own text for one of them).
````

````rust

    /// `SeedArgs::read`, with the library's refusals mapped by `map` (a
    /// verb's own text for one of them).
````

#### Edit A20: `crates/mr-codec/src/lib.rs` (replace)

````rust

#[doc(hidden)]
````

````rust

pub mod api;
#[doc(hidden)]
````

### Step 10 (P6): parity (letter Y)

Spec §5.7, with D2's two assertions. `python3
design/mr-codec-api/plan/run-block.py P6-1`:

```sh P6-1
touch crates/mr-cli/tests/api_parity.rs
$EDIT --step Y | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
cargo nextest run --locked -p mr-cli -E 'test(/^api_parity::/)' > "$G/red-P6.log" 2>&1; echo "red run exit $?"
grep -E '^ +Summary' "$G/red-P6.log" | sed -E 's/\[ *[0-9.]+s\] //'
{
  echo "RED run (cargo nextest run --locked -p mr-cli -E 'test(/^api_parity::/)'),"
  echo "before any change: every PAR test passes, as section 5.7 expects."
  grep -E '^ +Summary' "$G/red-P6.log" | sed -E 's/^ +//; s/\[ *[0-9.]+s\] //'
  echo
  echo "PAR-3 asserts T9's five checks and PAR-5 that io.stderr() is the prompt"
  echo "alone (spec 8.2; design/PLAN_build_mr-codec-api.md D2)."
} > "$G/P6-body.txt"
```

Expected: `plan-edits: applied 2 edit(s) of step Y to 2 file(s)`;
`fmt exit 0`; exactly:

```
 M crates/mr-cli/tests/all.rs
?? crates/mr-cli/tests/api_parity.rs
```

then `red run exit 0` and `Summary 9 tests run: 9 passed, 3064
skipped`. A PAR test that fails is a finding: stop and ask (spec §5.7).

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=P6
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=P6
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=P6 N=4228 D=3 C=15534 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=P6 'M=P6: parity'
```

Expected: §5.3 with these values (`golden: mr runs: 15557; compared:
15534; differ: 0; not compared: 23`), `step-ok`; §5.4.

#### The edits of step 10 (letter Y)

#### Edit Y1: `crates/mr-cli/tests/all.rs` (replace)

````rust

#[path = "b1_items.rs"]
````

````rust

#[path = "api_parity.rs"]
mod api_parity;
#[path = "b1_items.rs"]
````

#### Edit Y2: `crates/mr-cli/tests/api_parity.rs` (append)

````rust
//! Parity of the library API with `mr` (design/SPEC_mr_codec_api.md section
//! 8.2, PAR-1 to PAR-9): the same inputs give the same exit code and the same
//! stdout and stderr bytes. Signet test wallets bacon and zebra only.

use std::io::Write;
use std::process::{Command, Stdio};

use mr_codec::api::{
    self, AddressRequest, CreateRequest, ExportRequest, KeyRequest, MintedCard, Network, Outcome,
    ScriptedIo, SeatCheckRequest, TipRequest, VerifyRequest,
};
use mr_codec::seatcheck;

const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";
const CARD: &str = "mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc";
const PLATE0: &str = "mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
const PLATE1: &str = "mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
const SC0: &str = "2137a84b584e5429:@0=sc:c400-b6d1-75c8-f0f0-9bec-abd1-8fe8-c6f5";
const SC1: &str = "2137a84b584e5429:@1=sc:14cb-7623-adb1-8ddd-d0b4-4567-a689-5f7a";
const ADDR: &str = "tb1qpa9tgjmjwlauwrnny0c5g5am9xgxmcznk4pgyx5pav2gavml3tlstfsw2n";
const DESC0: &str = "wsh(or_d(pk([9a6a2580/270028h/1h/0h]tpubDC2Q4xK4XH72JKVBAK3TByTBZaHs6VMAtazc5UGtnz8zz3RfFngGQx7NYUd1Tvu373KsA469TZntaq858s3xiL2VTps6cT78Z8GXaPXYXNR/0/*),and_v(v:pkh([5d388376/270028h/1h/1h]tpubDC2Q4xK4XH72K2DzzKR2Doj973o13cDUp8PDy7iJtmdnHkSERXiYW2SEAhJ3nT3znNqThDPrijiWgEa7G44FXYE5zEpGfuopv4ZYaJfRU4N/0/*),after(1260000))))#pgrskta0";

fn words(w: &str) -> String {
    vec![w; 24].join(" ")
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}

fn plates() -> Vec<String> {
    vec![format!("@0={PLATE0}"), format!("@1={PLATE1}")]
}

fn checks() -> SeatCheckRequest {
    SeatCheckRequest {
        seat_check: vec![
            seatcheck::parse(SC0).unwrap(),
            seatcheck::parse(SC1).unwrap(),
        ],
    }
}

/// `mr` with `argv` and `stdin` (none: `Stdio::null()`): its exit code, stdout, stderr.
fn mr(argv: &[String], stdin: Option<&str>) -> (u8, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_mr"));
    c.args(argv).stdout(Stdio::piped()).stderr(Stdio::piped());
    c.stdin(if stdin.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    });
    let mut child = c.spawn().unwrap();
    if let Some(text) = stdin {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
    }
    let o = child.wait_with_output().unwrap();
    (
        o.status.code().unwrap() as u8,
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

/// Runs `call` on a thread of `STACK_BYTES` with `ScriptedIo::new(stdin)`, runs
/// `mr` with `argv` and the same stdin, asserts parity, and gives the outcome
/// and `mr`'s stderr.
fn parity<T: Send + 'static>(
    argv: &[String],
    stdin: Option<&str>,
    call: impl FnOnce(&mut ScriptedIo) -> Outcome<T> + Send + 'static,
) -> (Outcome<T>, String) {
    let text = stdin.unwrap_or("").to_owned();
    let (o, said) = std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let mut io = ScriptedIo::new(&text);
            let o = call(&mut io);
            (o, io.stderr().to_owned())
        })
        .unwrap()
        .join()
        .unwrap();
    let (code, out, err) = mr(argv, stdin);
    assert_eq!(code, o.code(), "exit code");
    assert_eq!(out, o.stdout(), "stdout");
    assert_eq!(err, format!("{said}{}", o.stderr().as_str()), "stderr");
    (o, err)
}

fn argv(v: &[&str]) -> Vec<String> {
    s(v)
}

const TIP: [&str; 4] = ["--height", "324700", "--time", "1790985704"];

fn create_owner_heir() -> CreateRequest {
    let mut a = CreateRequest::default();
    a.template_preset = Some("owner-heir".into());
    a.preset = Some("classic".into());
    a.height = Some(324_700);
    a.time = Some(1_790_985_704);
    a.keys = KeyRequest {
        keys: s(&[REC0, REC1]),
        ..Default::default()
    };
    a.role = s(&["owner=creator:B", "heir=heir:P"]);
    a.seat_map = Some("B,P".into());
    a.no_other_cards_on_these_paths = true;
    a
}

#[test]
fn api_parity_create_owner_heir() {
    let mut v = argv(&[
        "--network",
        "signet",
        "create",
        "--template-preset",
        "owner-heir",
        "--preset",
        "classic",
    ]);
    v.extend(argv(&TIP));
    v.extend(argv(&[
        "--keys",
        REC0,
        REC1,
        "--role",
        "owner=creator:B",
        "--role",
        "heir=heir:P",
        "--seat-map",
        "B,P",
        "--no-other-cards-on-these-paths",
    ]));
    let (o, _) = parity(&v, None, |io| {
        api::create(create_owner_heir(), Network::Signet, io)
    });
    assert_eq!(o.code(), 0);
    assert_eq!(
        o.result.unwrap().1,
        Some(MintedCard {
            strings: vec![CARD.to_owned()],
            set_id: "2137a84b584e5429".into(),
            digest: "688c769b7ed82cee".into()
        })
    );
}

fn verify_card() -> VerifyRequest {
    let mut a = VerifyRequest::default();
    a.card = s(&[CARD]);
    a
}

#[test]
fn api_parity_verify_restore() {
    let mut v = argv(&["--network", "signet", "verify", CARD, "--keys"]);
    v.extend(plates());
    v.extend(argv(&["--seat-check", SC0, "--seat-check", SC1]));
    let (o, _) = parity(&v, None, |io| {
        let mut a = verify_card();
        a.keys = KeyRequest {
            keys: plates(),
            ..Default::default()
        };
        a.seat_checks = checks();
        api::verify(a, Network::Signet, io)
    });
    assert_eq!(o.code(), 0);
    assert_eq!(o.stdout().lines().last(), Some("verify: passed"));
}

fn export_restore() -> ExportRequest {
    ExportRequest {
        card: s(&[CARD]),
        keys: KeyRequest {
            keys: plates(),
            ..Default::default()
        },
        seat_checks: checks(),
        height: Some(324_700),
        time: Some(1_790_985_704),
        ..Default::default()
    }
}

#[test]
fn api_parity_export_restore() {
    let mut v = argv(&["--network", "signet", "export", CARD, "--keys"]);
    v.extend(plates());
    v.extend(argv(&["--seat-check", SC0, "--seat-check", SC1]));
    v.extend(argv(&TIP));
    let (o, _) = parity(&v, None, |io| {
        api::export(export_restore(), Network::Signet, io)
    });
    assert_eq!(o.code(), 0);
    let d = o.result.unwrap().1;
    assert_eq!(d.len(), 34);
    assert_eq!(d.iter().filter(|x| !x.change).count(), 17);
    assert_eq!(d[0].descriptor, DESC0);
    assert_eq!(
        d[0].label,
        "member (0, 0) [card 688c769b]: chain 0, change chain 1; @0 any time; @1 from height 1,260,000 (≈ 2042-10-04); shape 0 (id bba93cf8)"
    );
    assert!(!d[0].change);
    assert_eq!(d[1].label, "");
    assert!(d[1].change);
}

#[test]
fn api_parity_address_restore() {
    let mut v = argv(&["--network", "signet", "address", CARD, "--keys"]);
    v.extend(plates());
    v.extend(argv(&[
        "--seat-check",
        SC0,
        "--seat-check",
        SC1,
        "--epoch",
        "0",
        "--slot",
        "0",
        "--index",
        "0",
    ]));
    v.extend(argv(&TIP));
    let (o, _) = parity(&v, None, |io| {
        let a = AddressRequest {
            card: s(&[CARD]),
            keys: KeyRequest {
                keys: plates(),
                ..Default::default()
            },
            seat_checks: checks(),
            tip: TipRequest {
                height: 324_700,
                time: 1_790_985_704,
                accept_tip: false,
            },
            ..Default::default()
        };
        api::address(a, Network::Signet, io)
    });
    assert_eq!(o.code(), 0);
    assert!(o.stdout().contains(&format!(
        "address (receive, index 0, shape 0 (id bba93cf8)): {ADDR}\n"
    )));
    assert_eq!(o.result.unwrap().1.as_deref(), Some(ADDR));
}

#[test]
fn api_parity_create_hot_child() {
    let seeds = format!("{},{}", words("bacon"), words("zebra"));
    let mut v = argv(&[
        "create",
        "--template-preset",
        "owner-heir",
        "--network",
        "signet",
    ]);
    v.extend(argv(&TIP));
    v.extend(argv(&[
        "--keys",
        REC1,
        "--preset",
        "none",
        "--no-other-cards-on-these-paths",
        "--role",
        "alice=creator:B",
        "--role",
        "bob=heir:P",
        "--hot",
        "@0",
        "--hot-child",
        "B:24",
        "--first-hot-child",
        "B",
        "--seeds",
        &seeds,
    ]));
    let (o, err) = parity(&v, Some("Alice's phone\n"), move |io| {
        let mut a = CreateRequest::default();
        a.template_preset = Some("owner-heir".into());
        a.height = Some(324_700);
        a.time = Some(1_790_985_704);
        a.keys = KeyRequest {
            keys: s(&[REC1]),
            ..Default::default()
        };
        a.preset = Some("none".into());
        a.no_other_cards_on_these_paths = true;
        a.role = s(&["alice=creator:B", "bob=heir:P"]);
        a.hot = Some("@0".into());
        a.hot_child = Some("B:24".into());
        a.first_hot_child = s(&["B"]);
        a.seeds.seeds = vec![seeds];
        api::create(a, Network::Signet, io)
    });
    assert_eq!(o.code(), 0);
    // `parity` asserted that `mr`'s stderr is `io.stderr()` then
    // `outcome.stderr()`: this pins `io.stderr()` as the prompt alone.
    assert_eq!(
        err,
        format!(
            "name of the device that will hold child 24/0 of seed B (a free label such as \"Alice's phone\", never on the card): \n{}",
            o.stderr().as_str()
        )
    );
    let m = o.result.unwrap().1.unwrap();
    assert_eq!(
        (m.set_id.as_str(), m.digest.as_str()),
        ("530887a2d19dbcfb", "8540d23559e6ee6a")
    );
}

#[test]
fn api_parity_create_needs_keys() {
    let seeds = format!("{},{}", words("bacon"), words("zebra"));
    let mut v = argv(&[
        "--network",
        "signet",
        "create",
        "--template-preset",
        "owner-heir",
        "--preset",
        "classic",
    ]);
    v.extend(argv(&TIP));
    v.extend(argv(&[
        "--seeds",
        &seeds,
        "--role",
        "owner=creator:B",
        "--role",
        "heir=heir:P",
        "--no-other-cards-on-these-paths",
    ]));
    let (o, err) = parity(&v, None, move |io| {
        let mut a = CreateRequest::default();
        a.template_preset = Some("owner-heir".into());
        a.preset = Some("classic".into());
        a.height = Some(324_700);
        a.time = Some(1_790_985_704);
        a.seeds.seeds = vec![seeds];
        a.role = s(&["owner=creator:B", "heir=heir:P"]);
        a.no_other_cards_on_these_paths = true;
        api::create(a, Network::Signet, io)
    });
    assert_eq!(o.code(), 1);
    assert!(
        err.lines()
            .last()
            .unwrap()
            .starts_with("mr: create needs a key for every seat: --keys @j=KEY")
    );
}

#[test]
fn api_parity_verify_against_empty() {
    let v = argv(&["--network", "signet", "verify", CARD, "--against", ""]);
    let (o, err) = parity(&v, None, |io| {
        let mut a = verify_card();
        a.against = Some(String::new());
        api::verify(a, Network::Signet, io)
    });
    assert_eq!(o.code(), 2);
    assert!(err.ends_with("mr: --against needs an md1 card\n"));
}

#[test]
fn api_parity_verify_plates_swapped() {
    let v = argv(&[
        "--network",
        "signet",
        "verify",
        CARD,
        "--keys",
        &format!("@0={PLATE1}"),
        &format!("@1={PLATE0}"),
    ]);
    let (o, err) = parity(&v, None, |io| {
        let mut a = verify_card();
        a.keys = KeyRequest {
            keys: vec![format!("@0={PLATE1}"), format!("@1={PLATE0}")],
            ..Default::default()
        };
        api::verify(a, Network::Signet, io)
    });
    assert_eq!(o.code(), 1);
    assert!(
        err.lines()
            .last()
            .unwrap()
            .starts_with("mr: `@0=`: plate 1 is at m/270028'/1'/1', not at seat @0's path")
    );
}

#[test]
fn api_parity_verify_wrong_digest() {
    let v = argv(&[
        "--network",
        "signet",
        "verify",
        CARD,
        "--digest",
        "0000000000000000",
    ]);
    let (o, err) = parity(&v, None, |io| {
        let mut a = verify_card();
        a.digest = Some("0000000000000000".into());
        api::verify(a, Network::Signet, io)
    });
    assert_eq!(o.code(), 1);
    assert!(err.ends_with("mr: the card digest is 688c769b7ed82cee, not 0000000000000000: this is not that engraving\n"));
}
````

### Step 11: phase close, push, draft PR, hand-off

`python3 design/mr-codec-api/plan/run-block.py F-1` (the phase close:
CLAUDE.md "Phase close", spec §6.5, §12; D11):

```sh F-1
L=F
BASE=$(git log -1 --format=%H --grep='^P0: baseline$')^
git log --format='%s' "$BASE"..HEAD | tac
cargo nextest run --locked --workspace -E 'test(/(^|::)(seats_lines_skip_hot_seat|shapes_canonical_order|jf2_n2_remedy_lines_once_on_terminal|pr51_item9_hot_on_names_other_child_text|pr51_item9_search_passes_over_text|api_scripted_ask_reads_one_line|api_scripted_ask_until_empty|api_scripted_ask_until_empty_at_end|api_scripted_ask_secret_is_ask|api_scripted_heir_file_refused|api_report_printed_order|api_outcome_renders_failure|api_create_owner_heir|api_export_owner_heir|api_address_owner_heir|api_export_heir_file_refused|api_verify_digest_upper_case|api_parity_create_owner_heir|api_parity_verify_restore|api_parity_export_restore|api_parity_address_restore|api_parity_create_hot_child|api_parity_create_needs_keys|api_parity_verify_against_empty|api_parity_verify_plates_swapped|api_parity_verify_wrong_digest)$/)' > "$G/F-names.log" 2>&1; echo "names exit $?"
grep -E '^ +Summary' "$G/F-names.log" | sed -E 's/\[ *[0-9.]+s\] //; s/, [0-9]+ skipped//'
grep -E '^ +PASS ' "$G/F-names.log" | grep -oE ' app::[a-z_:0-9]+$' | sed 's/^ //' | LC_ALL=C sort
git diff --stat "$BASE" HEAD -- Cargo.toml Cargo.lock vendor crates/mr-codec/Cargo.toml crates/mr-cli/Cargo.toml .github design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md | wc -l
for c in $(git rev-list "$BASE"..HEAD); do [ "$(git log -1 --format=%s "$c")" = "P4 C1: the move" ] || git show "$c" --format= -- crates; done | grep -ciE '^\+.*\b(rand|rng|osrng|getrandom|nonce|salt)\b'
grep -ohE 'words\("[a-z]+"\)' crates/mr-cli/tests/api_parity.rs | LC_ALL=C sort -u
grep -c 'mr_codec::par::STACK_BYTES' crates/mr-codec/tests/api.rs crates/mr-cli/tests/api_parity.rs
git status --porcelain | wc -l
if [ -d "$CORE" ]; then rm -r -- "$CORE" && echo core-cache-removed; fi
```

Expected, in order: the eleven commit subjects `P0: baseline`, `P1:
golden corpus baseline`, `P2: source scans read the app tree`, `P3 B1:
request types`, `P3 B2: Io`, `P3 B3: the values`, `P3 B4: the printed
order`, `P3 B5: the test hooks`, `P4 C1: the move`, `P5: the API`, `P6:
parity` (no other); `names exit 0`; `Summary 26 tests run: 26 passed`; the
moved unit tests under their new paths:

```
app::create::rootrun::tests::seats_lines_skip_hot_seat
app::create::shapes::tests::shapes_canonical_order
app::export::remedy_tests::jf2_n2_remedy_lines_once_on_terminal
app::verify::parentage::tests::pr51_item9_hot_on_names_other_child_text
app::verify::parentage::tests::pr51_item9_search_passes_over_text
```

then `0` (no dependency, `vendor/`, manifest, CI, mr1 spec or TRACE
change); `0` (no RNG word added outside the move); `words("bacon")` and
`words("zebra")`; `crates/mr-codec/tests/api.rs:2` (`on_stack` and its doc line) and
`crates/mr-cli/tests/api_parity.rs:1`; `0`; possibly `core-cache-removed`.

Then push and open the draft PR. `python3
design/mr-codec-api/plan/run-block.py F-2`:

```sh F-2
L=F
BASE=$(git log -1 --format=%H --grep='^P0: baseline$')^
{
  echo "Builds design/SPEC_mr_codec_api.md (mr #102) by design/PLAN_build_mr-codec-api.md:"
  echo "\`mr_codec::app\` (the code of \`create\`, \`verify\`, \`export\` and \`address\`, moved"
  echo "from mr-cli in one pure-move commit), \`mr_codec::api\` (four calls, requests, \`Io\`,"
  echo "\`Outcome\`), and \`mr\` rebuilt on it. No \`mr\` flag, help, printed text, exit code,"
  echo "card byte or written file changes; no change to the mr1 spec, TRACE, a vector,"
  echo "a dependency, \`vendor/\` or \`.github/\`."
  echo
  echo "Commits (each green on spec section 5.8's gate, run in CI's environment):"
  git log --reverse --format='- %h %s' "$BASE"..HEAD
  echo
  echo "Gate on the head (P6):"
  sed 's/^/- /' "$G/P6-summary.txt"
  echo
  echo "Not done (this PR stays a draft until each is):"
  echo "- CI green on the head: every job of ci.yml (the PR's checks), and trace.yml started by gh workflow run trace.yml --ref build/mr-codec-api (its paths filter skips this PR), the Windows test leg included."
  echo "- The whole-diff adversarial review (Opus) on the final head,"
  echo "  design/agent-reports/whole-diff-mr-codec-api.md. Its brief MUST include"
  echo "  Appendix P (design/SPEC_mr_codec_api_provenance.md), the moves.tsv row of"
  echo "  each moved item and spec section 6.4; C1 is checked with"
  echo "  python3 scripts/api-move-check.py <C1> and git blame -C -C on a sample of"
  echo "  moved lines that R-PATH, R-VIS and R-DOC did not touch (each must name a"
  echo "  pre-move commit); confirms C1's crates/ tree is ee9fc6f2bb24656e88777baeffcacd11b0906b70."
  echo
  cat "$G/pr-trailer.txt"
} > "$G/pr-body.md"
git push -u origin build/mr-codec-api > "$G/F-push.log" 2>&1; echo "push exit $?"
gh pr create --draft --base master --head build/mr-codec-api --title "build: mr-codec API" --body-file "$G/pr-body.md"
```

Expected: `push exit 0`; the new PR's URL. Write it down.

**The plan ends here.** Report to the coordinator: the eleven commit
shas, each step's summary lines (`target/gate/<L>-summary.txt`), the PR
URL. The build is **not** complete: before it leaves draft (spec §5.8,
§6.4; CLAUDE.md "After each phase"),

1. CI must be green on the head for every job of
   `.github/workflows/ci.yml` and `trace.yml`, the Windows `test` leg
   included (the PR's own checks run `ci.yml`; `trace.yml` does not run
   on this PR, because its `paths:` filter matches no file the build
   changes. Start it with
   `gh workflow run trace.yml --ref build/mr-codec-api`, and wait until
   `gh run list --workflow trace.yml --branch build/mr-codec-api --limit 1`
   shows it completed with success);
2. a mandatory whole-diff adversarial review (Opus) of the final head,
   persisted by its agent as
   `design/agent-reports/whole-diff-mr-codec-api.md`. **Its brief must
   include Appendix P** (`design/SPEC_mr_codec_api_provenance.md`), the
   `design/mr-codec-api/moves.tsv` row of each moved item, and spec §6.4;
   it checks C1 with `python3 scripts/api-move-check.py <C1 sha>` and with
   `git blame -C -C -- crates/mr-codec/src/app/<file>` on a sample of
   moved lines that R-PATH, R-VIS and R-DOC did not touch (each must name
   a pre-move commit; for a split file `git blame -C -C`, not Appendix
   P.1's `--follow` count, is the route back), and confirms C1's `crates/`
   tree is `ee9fc6f2bb24656e88777baeffcacd11b0906b70`.

This plan scripts neither: they are the coordinator's.

## 7. Stop and ask

Stop, change nothing further, and ask, when:

- any output differs from the plan's expected output, a count included
  (larger counts too: D6), or a block exits where the plan expects it to
  go on;
- `plan-edits` reports a block that does not apply (`FAIL: … occurs N
  times, not once`, or `no such file`);
- a gate prints `step-FAIL`, or a test, snapshot or golden run differs;
- `api-move-apply.py` exits non-zero or prints another list than C1-1's
  (spec §5.5), or `api-move-check.py` does not print `ok`;
- a step would change `mr`'s help, a flag or a printed text,
  `SPEC_refugium_mr1.md`, TRACE, a vector, a dependency, `Cargo.lock` or
  `vendor/`;
- a step would give a request a secret field of a type other than the
  twin's (`Vec<String>`, `Option<String>`) or a heap-held `Zeroizing` type
  (r2 api M-2);
- anything seems to need randomness, a seed other than the signet test
  wallets bacon and zebra, a salt or a nonce;
- the toolchain lines of P0-1 differ, or a fetch (Core, a crate) fails;
- a step is silent on what to do next.

## 8. What the gate does not cover

- Whether the API is right beyond the spec's tests (T1 to T13, PAR-1 to
  PAR-9) and the golden run: the build review's part.
- Which side of the move a `use` path may leave, and an unprinted `pub`
  (the compiler's part of R-USE and R-VIS; spec §6.3): both pinned at the
  base by C1-2's tree hash; a later base needs a new value.
- CI's Windows and macOS legs (the PR's checks; step 11).
- The prose of this plan (the blocks are what ran) and a base later than
  `94757414`.
- Step 11's F-2 (push and PR): not replayed.

## 9. Must-decide

Every other point the spec leaves to the build is decided above (§3) or
re-parked with a named owner (§4). One was open, MD-P1, and Brian has
ruled it (below); none is open.

**MD-P1 Test-wallet entropy in `mr`'s argv (PAR-5, PAR-6).** **RULED (a) by Brian 2026-10-19: build as specced; the file rule applies from the next spec round; mandatory follow-up `mr-create-seeds-from-file` (FOLLOWUPS) filed.** Brian's
correction of 2026-10-19 (relayed by the coordinator after this plan's
replay had reached P5): the user supplies entropy from a file, never on the
command line; for `mr`, stdin redirected from a file holding the wallet's
lines, with no new flag. Spec §8.2's PAR-5 and PAR-6 (normative, merged)
give the bacon and zebra words to `mr create` as `--seeds` values in the
argv of the `mr` the test spawns; the API side of each passes them as the
request field `seeds.seeds` (no argv). `mr` has no stdin form for `--seeds`
(`crates/mr-cli/src/seat.rs`: `#[arg(long, num_args = 1.., value_name =
"seeds")]`, no `-` reading), and the one stdin entropy path, `create --root
-`, needs a letter-A root, which none of the seven test wallets is (spec
MD-10). No printed command of this plan, and no other new test, puts
entropy in argv (T1 to T13 call the API; the golden run reuses the existing
suite, whose own argv seeds predate this build).

- (a) Build PAR-5 and PAR-6 as the merged spec prints them: the argv is a
  test's `Command::args`, never a holder's typed line or shell history;
  apply the rule to the next spec round (owner: API r2 spec) and to every
  printed command and example from now on.
- (b) A spec change before the build: PAR-6 without `--seeds` (its refusal
  text re-measured) and PAR-5 replaced by a parity test of the prompt path
  that needs no seed; new values measured on the base binary, a spec PR
  and its review, then this plan's Y blocks regenerated.
- (c) A stdin form for `--seeds`: a flag change, which spec §1.3 and the
  correction's "no new flag" both exclude.

**Recommendation: (a).** The rule's harm (entropy in a holder's history or
process list) does not arise in a test's spawned argv of a public signet
wallet; (b) costs a spec round for no holder-facing change; (c) is
excluded. If Brian rules (b), steps 0 to 9 stand as written and only step
10's Y blocks and counts change.
