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
| 2, P2 | §5.3 | S | @@COUNT S@@ | `P2: source scans read the app tree` | 4207 / 1 / 15525 / 31 |
| 3, B1 | §5.4 B1 | R | @@COUNT R@@ | `P3 B1: request types` | 4207 / 1 / 15525 / 31 |
| 4, B2 | §5.4 B2 | I | @@COUNT I@@ | `P3 B2: Io` | 4207 / 1 / 15525 / 31 |
| 5, B3 | §5.4 B3 | V | @@COUNT V@@ | `P3 B3: the values` | 4207 / 1 / 15525 / 31 |
| 6, B4 | §5.4 B4 | O | @@COUNT O@@ | `P3 B4: the printed order` | 4207 / 1 / 15525 / 31 |
| 7, B5 | §5.4 B5 | H | @@COUNT H@@ | `P3 B5: the test hooks` | 4207 / 1 / 15525 / 31 |
| 8, C1 | §5.5 | none (script) | 0 | `P4 C1: the move` | 4207 / 1 / 15525 / 31 |
| 9, P5 | §5.6 | T, then A | @@COUNT T@@ + @@COUNT A@@ | `P5: the API` | 4219 / 3 / 15525 / 31 |
| 10, P6 | §5.7 | Y | @@COUNT Y@@ | `P6: parity` | 4228 / 3 / 15534 / 31 |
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
`plan-edits: all @@COUNT S@@ edit(s) of step S apply (--check: nothing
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
@@TOUCH S@@
$EDIT --step S | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
```

Expected: `plan-edits: applied @@COUNT S@@ edit(s) of step S to 3 file(s)`;
`fmt exit 0`; then exactly:

```
@@STATUS S@@
```

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=P2
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=P2
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=P2 N=4207 D=1 C=15525 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=P2 'M=P2: source scans read the app tree'
```

Expected: §5.3 with these values, `step-ok`; §5.4.

#### The edits of step 2 (letter S)

@@BLOCKS S@@

### Step 3 (P3 B1): request types (letter R)

Spec §5.4 B1, steps 1 to 7: `request.rs` (the stub's `app::request`, its
three `use` lines and two `//!` lines as B1 step 1 gives them; `main.rs`'s
`#[allow(dead_code)]` and `mod request;`), the twins' `impl` blocks with
their `use` lines (§4.1), the renames of B1 step 3 (30, 4, 1, 1 and the
`impl` self types), the five doc links, the two shortened lines, `member.rs`
and `upgrade.rs`, and the wrappers.
`python3 design/mr-codec-api/plan/run-block.py B1-1`:

```sh B1-1
@@TOUCH R@@
$EDIT --step R | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
```

Expected: `plan-edits: applied @@COUNT R@@ edit(s) of step R to @@FILES R@@ file(s)`;
`fmt exit 0`; then exactly:

```
@@STATUS R@@
```

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=B1
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=B1
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=B1 N=4207 D=1 C=15525 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=B1 'M=P3 B1: request types'
```

Expected: §5.3 with these values, `step-ok`; §5.4.

#### The edits of step 3 (letter R)

@@BLOCKS R@@

### Step 4 (P3 B2): `Io` (letter I)

Spec §5.4 B2, steps 1 to 5: `io.rs` (the stub's `app::io` less B3's and
P5's items), the `io` parameter on the twelve functions and their twelve
calls, `on_terminal`, every call site of spec §3.3 through `io`, the `use`
lines the compiler asks for, `ask_root_passphrase`'s stub body and its
three callers, `terminal.rs` (§4.2), `run_args` in its pre-P5 form, the
four arms of `main.rs`, `upgrade.rs`'s `TerminalIo` and the four
`pub(crate)`. `python3 design/mr-codec-api/plan/run-block.py B2-1`:

```sh B2-1
@@TOUCH I@@
$EDIT --step I | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
```

Expected: `plan-edits: applied @@COUNT I@@ edit(s) of step I to @@FILES I@@ file(s)`;
`fmt exit 0`; then exactly:

```
@@STATUS I@@
```

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=B2
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=B2
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=B2 N=4207 D=1 C=15525 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=B2 'M=P3 B2: Io'
```

Expected: §5.3 with these values, `step-ok`; §5.4.

#### The edits of step 4 (letter I)

@@BLOCKS I@@

### Step 5 (P3 B3): the values (letter V)

Spec §5.4 B3: `MintedCard`, `WatchDescriptor` and the three `record_*`
methods in `io.rs`; `address.rs`'s `io` parameter and `run_args`; the
three calls and the two `use` lines.
`python3 design/mr-codec-api/plan/run-block.py B3-1`:

```sh B3-1
@@TOUCH V@@
$EDIT --step V | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
```

Expected: `plan-edits: applied @@COUNT V@@ edit(s) of step V to @@FILES V@@ file(s)`;
`fmt exit 0`; then exactly:

```
@@STATUS V@@
```

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=B3
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=B3
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=B3 N=4207 D=1 C=15525 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=B3 'M=P3 B3: the values'
```

Expected: §5.3 with these values, `step-ok`; §5.4.

#### The edits of step 5 (letter V)

@@BLOCKS V@@

### Step 6 (P3 B4): the printed order (letter O)

Spec §5.4 B4: `Stream`, `Printed` and `Report::printed` (stub text) after
`impl Report`; `Report::write` removed; `ReportWrite` (§4.3) after
`impl std::fmt::Debug for Report`; `main.rs`'s `use` line.
`python3 design/mr-codec-api/plan/run-block.py B4-1`:

```sh B4-1
@@TOUCH O@@
$EDIT --step O | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
```

Expected: `plan-edits: applied @@COUNT O@@ edit(s) of step O to @@FILES O@@ file(s)`;
`fmt exit 0`; then exactly:

```
@@STATUS O@@
```

```
python3 design/mr-codec-api/plan/run-block.py GATE-1 L=B4
python3 design/mr-codec-api/plan/run-block.py GATE-2 L=B4
python3 design/mr-codec-api/plan/run-block.py GATE-3 L=B4 N=4207 D=1 C=15525 R=yes
python3 design/mr-codec-api/plan/run-block.py COMMIT L=B4 'M=P3 B4: the printed order'
```

Expected: §5.3 with these values, `step-ok`; §5.4.

#### The edits of step 6 (letter O)

@@BLOCKS O@@

### Step 7 (P3 B5): the test hooks (letter H)

Spec §5.4 B5: exactly four `#[cfg(test)]` lines become
`#[cfg(any(test, debug_assertions))]`.
`python3 design/mr-codec-api/plan/run-block.py B5-1`:

```sh B5-1
@@TOUCH H@@
$EDIT --step H | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
git diff | grep -E '^[-+]' | grep -vE '^(\+\+\+|---) ' | LC_ALL=C sort | uniq -c
```

Expected: `plan-edits: applied @@COUNT H@@ edit(s) of step H to @@FILES H@@ file(s)`;
`fmt exit 0`; then exactly:

```
@@STATUS H@@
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

@@BLOCKS H@@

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
@@TOUCH T@@
$EDIT --step T | tail -1
cargo fmt --all; echo "fmt exit $?"
git status --short | LC_ALL=C sort
cargo nextest run --locked -p mr-codec --no-run > "$G/red-P5.log" 2>&1; echo "red build exit $?"
grep -m1 -E '^error\[E0432\]' "$G/red-P5.log"
```

Expected: `plan-edits: applied @@COUNT T@@ edit(s) of step T to 2 file(s)`;
`fmt exit 0`; exactly:

```
@@STATUS T@@
```

then `red build exit 101` and
``error[E0432]: unresolved imports `mr_codec::api`, `mr_codec::api` ``.

`python3 design/mr-codec-api/plan/run-block.py P5-2` (steps 2 to 4):

```sh P5-2
@@TOUCH A@@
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

Expected: `plan-edits: applied @@COUNT A@@ edit(s) of step A to @@FILES A@@ file(s)`;
`fmt exit 0`; exactly:

```
@@STATUS A@@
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

@@BLOCKS T@@

#### The edits of step 9, GREEN (letter A)

@@BLOCKS A@@

### Step 10 (P6): parity (letter Y)

Spec §5.7, with D2's two assertions. `python3
design/mr-codec-api/plan/run-block.py P6-1`:

```sh P6-1
@@TOUCH Y@@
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

Expected: `plan-edits: applied @@COUNT Y@@ edit(s) of step Y to 2 file(s)`;
`fmt exit 0`; exactly:

```
@@STATUS Y@@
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

@@BLOCKS Y@@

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
