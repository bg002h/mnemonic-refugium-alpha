r2-fold: 5 unique I folded (6 reported: build I-3 = moves I-3); 10 M / 8 N deferred; no STOP

# mr-codec API spec: the r2 fold, and its replay

Author: the fold agent (Opus, medium), 2026-10-19. Spec branch
`spec/mr-codec-api`, from `507c232f`; fold commit `534e0599`. Inputs:
`design/agent-reports/mr-codec-api-spec-r2-{api,build,moves,tests}.md`
(api 0 I, tests 0 I, build 3 I, moves 3 I). Rulings MD-1 to MD-13 (a)
unchanged; no `mr` flag, printed text, card or exit-code change; no change
to `SPEC_refugium_mr1.md` or TRACE; no randomness.

## STOPs

None. Every fix used the reviewer's text or a stated small deviation below;
none needs a ruling.

## Per finding

| Id | Folded how | Deviation and why |
|---|---|---|
| build I-1 | §5 *Finding a site*: the reviewer's sentence (a quote is matched with all whitespace, line breaks included, removed from both it and the source) | none. Checked that the looser match makes no quote ambiguous: every backticked quote of 18+ characters in §4–§5, counted literally and whitespace-stripped over `crates/mr-cli/src` at the base and at B1, differs only for B2 step 3's rootrun statement (0 literal, 1 stripped). The redone B2 found it by that rule from the spec's own quote (`replay-tools/b2r2.py`, `rsedit.once_ws`) |
| build I-2 | §5.8: the regtest rows on CI's pinned Core, the reviewer's command; §11: 31/31 at C1 and P6 | wrapped in `bash -c '…'`: the command assigns `bin=$(…)`, which a fish login shell (this machine's) does not run as printed. The printed command was run exactly so, twice (below) |
| build I-3 = moves I-3 | `lib_stub.rs` `Report::printed`'s doc is build I-3's text (keeps "whatever order they were added in" and "review M11 r2 N-n-2"); §4.3 `ReportWrite::write`'s doc gains build I-3's sentence "The seed prints go to the seed-print channel; every other line is the verb's own text, printed as it is (`crate::out`; review M13a r5)." `api-stub-check.sh` passed | the first sentence's clause ", the seed prints through the seed-print channel" is dropped, since the added sentence says it. Took build I-3's two-place text over moves I-3's one-place text: M13a r5 is about printing, which `ReportWrite::write` does and which stays in `mr`. All four base refs (M11 r2 N-n-2, n-5, E45, M13a r5) are in the redone B4 (diff below) |
| moves I-1 | `api-move-check.py`: the reviewer's `fold_uses` (`buf = l`), `both_sides` (top-level `use` only, on the raw line), `flatten`, `use_paths`, the two `use`-path checks and the two self-test cases; §6.3 R-USE text and self-test list; §11 count | **added** a third check the reviewer's text lacked, because the brief requires a FAIL on a deleted top-level `use` and the reviewer's checks pass one: every path of a top-level `use` of a changed mr-cli file must still be a path of a top-level `use` of that file or its `app/<f>`. Sound because the origin compiles with no unused import, so each path has a user on one side; measured at the real C1: 0 paths dropped from both (every split and whole file). Its blind spot (which side a path may leave) is the compiler's part and is stated in §6.3. Self-test gains "a deleted use line": 1 pass / 15 fail. §5.5's count is now 23686 (function-local `use` lines are now compared lines, +35; B4's longer doc, +1) |
| moves I-2 | `api-provenance.py`: the reviewer's two regexes (`git diff A B`; "base `A`" in the first 15 lines with another commit B there); the generated column text says so; regenerated; §9 | none. Rows naming no report: 39 -> 0; rows gaining a report: 215; rows listing a fold I final review (`whole-diff-mr-fold-I-final-A.md`/`-B.md`/`-r2.md`): 72 (A and B 71 each, r2 2). `--check`: `provenance: ok` |

Minors and Nits: not fixed; FOLLOWUPS `mr-codec-api-spec-r2-deferred-minors`
(`deferred-minor`, owning phase "API build plan"), one line per id. Two are
marked touched: moves N1 (re-measured with the new range forms: dropping the
endpoint-A credit changes 0 rows) and tests M-2 (the r2 replay's P5/P6 gate
logs are kept, below).

## The replay

Worktree `/scratch/code/shibboleth/mr-api-r1fold-replay` (kept). New local
branch `replay/mr-codec-api-r2fold` from B1 `907ca9b0`; the r1 branch
`replay/mr-codec-api-r1fold` is untouched (old shas below stay reachable).
P0, P1, P2 and B1 kept. Pinned toolchain checked: `cargo 1.85.0`,
`clippy 0.1.85`, `rustfmt 1.8.0-stable`.

| Step | old sha | new sha | how |
|---|---|---|---|
| P3 B2: Io | `fe5e86cd` | `14a593f3` | redone by `replay-tools/b2r2.py` (B2 step 3's statement found by the folded whitespace rule from the spec's quote); tree byte-identical to `fe5e86cd` |
| P3 B3: the values | `582e9b8b` | `c7dc9319` | untouched by the fold: cherry-picked; tree identical to `582e9b8b` |
| P3 B4: the printed order | `992f3fb3` | `a755717d` | redone by `replay-tools/b4.py` from the folded stub and §4.3; differs from `992f3fb3` only in the two doc comments |
| P3 B5: the test hooks | `301d16b3` | `9cde38fd` | untouched text, re-applied (cherry-pick): exactly the four `cfg` lines |
| P4 C1: the move | `c6f5a94a` | `4562e504` | `python3 <spec>/scripts/api-move-apply.py` at the B5 head, exit 0; output `replay-tools/c1-apply-r2.log` = §5.5's list (counts line `moved 231 items … 8 R-VIS, 4 R-DOC, 1 R-LINT`, the same 8/4/1 and 25 R-USE lines; only two line numbers in `app/common.rs` shifted by 1). Differs from `c6f5a94a` only in B4's docs (common.rs both sides) |
| P5: the API | `d12baed7` | `b8c03622` | RED rerun on the new C1 (the tests alone): `error[E0432]: unresolved imports `mr_codec::api`, `mr_codec::api``; then the step re-applied (cherry-pick, message kept) |
| P6: parity | `fd21864f` | `f764dcfe` | re-applied; RED command: `9 tests run: 9 passed, 3064 skipped` |

§5.8 gate on every redone commit (`replay-tools/gate.sh r2-<step> 15525`;
logs in `replay-tools/gate-logs/r2-<step>/`, RED logs beside them). Each:
nextest, doctest, fmt, clippy `-D warnings`, rustdoc `-D warnings`,
vendor-freshness, trace-quote-check (0 new, 189 allowlisted, 0 stale),
test_trace_quote_check and golden all exit 0.

| Step | nextest | doc tests | golden |
|---|---|---|---|
| B2, B3, B4, B5, C1 | 4207 passed, 34 skipped | 1 | 15548 runs, compared 15525, differ 0, not compared 23; digest `3f6a1d7a…b216e` (= golden-P1) |
| P5 | 4219 passed, 34 skipped | 3 | compared 15525, differ 0 |
| P6 | 4228 passed, 34 skipped | 3 | 15557 runs, compared 15534, differ 0 |

Regtest, §5.8's printed command run as printed from the worktree top
(`bash -c 'bin=$(bash ci/regtest/get-core.sh /scratch/code/shibboleth/mr-build-core) && bash scripts/regtest-spend/run.sh "$bin"'`):

- at C1 `4562e504`: tarball `OK` (SHA-256 pin), `Bitcoin Core daemon version v31.1.0`, `Summary [  44.726s] 31 tests run: 31 passed, 0 skipped`
- at P6 `f764dcfe`: tarball `OK`, `Summary [  44.886s] 31 tests run: 31 passed, 0 skipped`

(`/scratch/code/shibboleth/mr-build-core`, 625 MB, was removed afterwards.)

B4's diff against the old B4 (the whole change):

```
-    /// B4: every line `Report::write` prints, in its fixed order: the seed
-    /// prints, the notes, the warnings (each `warning: …`), the stdout
-    /// lines, the trailer.
+    /// B4: every line `Report::write` prints, in its fixed order whatever
+    /// order they were added in: the seed prints (so the "seed n read as"
+    /// lines always come first, review M11 r2 N-n-2), the notes, the
+    /// warnings (each `warning: …`), the stdout lines, the trailer.
...
-    /// Prints the report: every line of `Report::printed`, in its order, the
-    /// seed prints through the seed-print channel. A closed pipe is not an
-    /// error: printing to it stops, with no panic (n-5); any other stdout
-    /// write error fails the run ([`crate::out::WRITE_ERROR`]; E45).
+    /// Prints the report: every line of `Report::printed`, in its order. A
+    /// closed pipe is not an error: printing to it stops, with no panic
+    /// (n-5); any other stdout write error fails the run
+    /// ([`crate::out::WRITE_ERROR`]; E45). The seed prints go to the
+    /// seed-print channel; every other line is the verb's own text, printed
+    /// as it is (`crate::out`; review M13a r5).
```

## Scripts can fail (outputs)

`replay-tools/move-check-mutations-r2.py 4562e504` (each mutation an amended
copy of C1 on a detached HEAD, never on the branch; output also in
`replay-tools/move-check-mutations-r2.txt`):

```
### the real C1 (4562e504)
api-move-check: ok (23686 lines moved, in order)
exit 0
### top-level use edited (app/create/kitrun.rs BTreeSet -> HashSet as BTreeSet) (mutated C1 a1633a49)
use path not in the origin: crates/mr-codec/src/app/create/kitrun.rs: std::collections::HashSet as BTreeSet
use path dropped from both crates/mr-cli/src/create/kitrun.rs and crates/mr-codec/src/app/create/kitrun.rs: std::collections::BTreeSet
api-move-check: FAIL (2 problems)
exit 1
### top-level use added (app/create/kitrun.rs use std::collections::HashSet;) (mutated C1 708196ee)
use path not in the origin: crates/mr-codec/src/app/create/kitrun.rs: std::collections::HashSet
api-move-check: FAIL (1 problems)
exit 1
### top-level use deleted (app/create/kitrun.rs use std::collections::BTreeSet;) (mutated C1 8840fff5)
use path dropped from both crates/mr-cli/src/create/kitrun.rs and crates/mr-codec/src/app/create/kitrun.rs: std::collections::BTreeSet
api-move-check: FAIL (1 problems)
exit 1
### top-level use added in mr-cli (main.rs use std::fmt::Write as _;) (mutated C1 0ef9a0ca)
use path added in mr-cli: crates/mr-cli/src/main.rs: std::fmt::Write as _
api-move-check: FAIL (1 problems)
exit 1
### function-local use deleted (app/verify.rs read_capped's use std::io::Read;) (mutated C1 10bbb754)
removed from crates/mr-cli/src/verify.rs, not added in order to crates/mr-codec/src/app/verify.rs: use std::io::Read;
api-move-check: FAIL (1 problems)
exit 1
### function-local use edited (app/verify.rs use std::io::BufRead as Read;) (mutated C1 fa6d8de4)
removed from crates/mr-cli/src/verify.rs, not added in order to crates/mr-codec/src/app/verify.rs: use std::io::Read;
added to crates/mr-codec/src/app/verify.rs, not removed in order from crates/mr-cli/src/verify.rs: use std::io::BufRead as Read;
api-move-check: FAIL (2 problems)
exit 1
### function-local use added (app/verify.rs use std::io::Write; after read_capped's use) (mutated C1 eda22b97)
added to crates/mr-codec/src/app/verify.rs, not removed in order from crates/mr-cli/src/verify.rs: use std::io::Write;
api-move-check: FAIL (1 problems)
exit 1
### r1: a swapped line pair (app/create.rs, the md1 card and template lines) (mutated C1 d42364e5)
removed from crates/mr-cli/src/create.rs, not added in order to crates/mr-codec/src/app/create.rs: r.line(format!("md1 card, in the stored numbering: {stored_text}"));
added to crates/mr-codec/src/app/create.rs, not removed in order from crates/mr-cli/src/create.rs: r.line(format!("template, in the stored numbering: {stored_text}"));
removed from crates/mr-cli/src/create.rs, not added in order to crates/mr-codec/src/app/create.rs: r.line(format!("template, in the stored numbering: {stored_text}"));
added to crates/mr-codec/src/app/create.rs, not removed in order from crates/mr-cli/src/create.rs: r.line(format!("md1 card, in the stored numbering: {stored_text}"));
api-move-check: FAIL (4 problems)
exit 1
### r1: an edited //! line (app/create/shapes.rs line 1, section 7 -> 8) (mutated C1 207ab37b)
removed from crates/mr-cli/src/create/shapes.rs, not added in order to crates/mr-codec/src/app/create/shapes.rs: //! `create --shapes <file>` (spec §7 `create` *Shapes and root mode*, §3
added to crates/mr-codec/src/app/create/shapes.rs, not removed in order from crates/mr-cli/src/create/shapes.rs: //! `create --shapes <file>` (spec §8 `create` *Shapes and root mode*, §3
api-move-check: FAIL (2 problems)
exit 1
### r1: a deleted line in lib.rs (pub use network::Network;) (mutated C1 f7d101be)
removed from lib.rs: pub use network::Network;
api-move-check: FAIL (1 problems)
exit 1
### r1: an added line (app/keys.rs, after its first fn) (mutated C1 5bda0470)
added to crates/mr-codec/src/app/keys.rs, not removed in order from crates/mr-cli/src/keys.rs: const ADDED: u8 = 0;
api-move-check: FAIL (1 problems)
exit 1
every mutation FAILS and the real C1 passes
```

Self-test: `api-move-check self-test: ok (1 pass case, 15 fail cases)`.

Provenance (`api-provenance.py --base f8f8b786`, regenerated and `--check`
ok): rows listing no report 39 before, 0 after; 215 rows gain at least one
report; the 72 rows of fold I build code list `whole-diff-mr-fold-I-final-A.md`
or `-B.md` (71 each) or `-final-r2.md` (2; its scope `git diff 33c4f4c8
bc9270b3` holds only those).

## Machine checks on the fold commit

`api-moves.py --check`: `moves.tsv: ok`; `api-provenance.py --check`:
`provenance: ok`; `api-move-check.py --self-test`: ok (1 pass, 15 fail);
`api-stub-check.sh`: `api stub: cargo check, clippy -D warnings and doc -D
warnings (1.85.0) passed`; `api-spec-check.py --base f8f8b786 --tests <nextest
list at the base>`: 78 line citations, 14 tests at the base, 21 new names, 0
misses; `trace-quote-check.py`: 0 new / 189 allowlisted / 0 stale;
`test_trace_quote_check.py`: OK.

## Not covered

- The added "dropped from both" check cannot see a path dropped from one
  side while the other keeps it (R-USE's compiler part); a deleted
  top-level `use` that the other side still holds passes it. The gate's
  compile, tests and golden run are what catch such a drop if it matters.
- The replay's stand-in commit (`4e2d948f`) still holds the r1 copies of
  `design/` and `scripts/`; every script run here used the spec branch's
  folded copies (`api-move-apply.py`, `api-move-check.py`, the stub via
  `b4.py`), as in r1.
- B3, B5, P5 and P6 were re-applied by cherry-pick (their text is untouched
  by the fold); B5's change was checked to be exactly the four `cfg` lines,
  and P5's RED was rerun on the new C1.
- CI on the replay head (the Windows `test` leg included): not pushed.
- The spec's §5.8 build-machine Core path (`/scratch/code/shibboleth/mr-build-core`)
  is a fetch cache; the replay removed it after use, so the build fetches
  again (about 625 MB with both runs' extracts).
