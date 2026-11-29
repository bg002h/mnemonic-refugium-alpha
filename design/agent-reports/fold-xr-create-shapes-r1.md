# Fold r1: FIX xr create shapes (mr-6), judgement fold

Worktree `/scratch/cache/wt-mr-fix-create-shapes`, branch `fix/xr-create-shapes`, base head
a697608db8ff6f0f47631e583533edc345a592cf. Input: coordinator
`agent-reports/review-fix-xr-create-shapes-r1.md` (0C/4I/5M/2N) and the brief
`briefs/xr-fix-mr-6-fold-r1.md`. Edited: `design/FIX_xr_create_shapes.md` only (2,008 -> 2,171
lines at the fold commit). The gate script `scripts/xr-create-shapes-fix-gate.sh` is unchanged (no
stage reads a count I changed; it has no plant list). No production code on the branch.
Logs: `/scratch/cache/xr-create-shapes-fold-logs/`.

## Document lines changed, per finding (line numbers at the fold commit)

- **I-1** (carry-over prints no block warning): 3.4 code, the two conditions gain
  `a.shapes.is_some() &&` (L549, L567); section 1 item 4 (L139-140); S4 (L283-284); R4's text and
  the TRACE row (L1396-1400, L1969); R4's third case in the first tests block (S of N, block 1
  `slots classic`, no `--shapes`: exit 0, lacks "`slots classic` repeats rows"; built from
  `crate::fj1_common` helpers, which are `pub`); coverage line L1931; P-1/P-2 bullet in section 12
  names it. Plant 3.4c (guard of the shape k>=1 block off) turns R4 red.
- **I-2** (non-root gloss = T20's head and passphrase clause): section 1 item 7 (a) (L179),
  S7 first pair (L334-340), 3.7 `guard.rs` (L733-737), RX2's 18 `with` blocks (L1592-1745), the
  coverage line (L1936), the TRACE row quote (L1973). RX5's twelve hashes re-derived by a probe
  (`fj3_kits.rs` printing `k_sha(g_unstage1(g_unstage_s3(g_unstage_s2(..))))` per file, edit not
  kept; `rx5-probe.log`) on the fully applied fixed tree; all twelve changed (L1759-1879). §6
  mentions the new probe log.
- **I-3** (first-card refusal and M3 name the `@j` flags): section 1 item 2 (L103), S2 (L243-245),
  3.2 code (L434), R2's `has` string (L1273), M3 (L2025-2038, the review's words, last clause
  also closes M-2). The TRACE row for R2 elides the refusal after "this block reads @1, @0: …", so
  it states nothing to change (departure below).
- **I-4** (two row additions): R3 gains the bag-sheet check (L831-853, before the "create given
  the sheet's file" comment); new tests block for `crates/mr-codec/tests/api.rs` (L1284-1338, real
  `git diff` index line); new RED row R10 (L1491-1506) with its expected lines; TRACE row for it
  (L1975) and the TRACE intro (L1948, L1963); R3's TRACE row extended for the bag sheet; coverage
  line (L1929); section 4 intro "Ten rows, in six existing suite files" (L744-). Gate counts:
  3 tests diff blocks, 10 RED rows. Plants 3.3b and 3.3c each turn a row red (section 10, below).
- **M-1**: section 0 item 1 (L40) and section 1 item 1 (L89): "stdout holds only the run's `root
  values given: …` line, no line of the card". Item 2's "nothing on stdout" is true (probe) and is
  unchanged.
- **M-3**: C-1's text with "in card seats (a first card's shape 0 as `create` printed it \"in the
  stored numbering\")" at section 1 item 1 (L92), S1 (L218-221), 3.1 code (L394, escaped), R1's
  `has` string (L1111, escaped), TRACE row (L1965).
- **M-4**: S2 (L238-239) "as typed (a `sortedmulti`'s keys and the tap branches too)".
- **M-5**: FOLLOWUPS "Owed" line (L2123): items 2, 3, 4, 6, 7, the rw file references.
- **N-1**: S3 (L263-265) and its coverage line (L1926): "after block 0's template is read".
- **N-2**: filed, not folded: one `deferred-minor` entry `xr-create-shapes-r1-n2` in the §11 block
  (L2125-).
- Other consequential edits: P-1/P-2 are marked ruled (header L18-21, section 12, tags removed);
  §6 first-run paragraph re-run (below); section 5/10/11 counts R1-R9 -> R1-R10; TRACE rows' spec
  line numbers recomputed on the spec after section 2 (nine rows moved by 0 to +7); section 13
  gains one bullet (a carry-over of a card with `slots classic` in block 0 is not reached by R4's
  third case).

## Gate

`bash scripts/xr-create-shapes-fix-gate.sh text red green suite self-test heads`, one invocation
(cargo 1.85.0, `--locked`, nextest, no `--release`), log `final2-gate.log`:

```text
extracted: 54 text deltas, 3 tests diff blocks, 7 code diff blocks, 10 RED rows
text: PASS
red: PASS (every row RED for its stated reason)   [R1-R9 "0 passed, 1 failed, 3344 skipped"; R10 "... 1256 skipped"]
green: PASS                                       [R1-R9 "1 passed, 3344 skipped"; R10 "1 passed, 1256 skipped"]
   quote-check: 4469 rows ... 0 new, 0 stale, 0 unparsed; runs-check: 850 ... 0 new, 0 stale, 0 unparsed
     Summary [ 516.016s] 4568 tests run: 4568 passed, 34 skipped
failing: 0; section 6 lists 27, of which passed: 27
suite: PASS    (cargo fmt --check and clippy -D warnings clean)
self-test: PASS (the gate went red on the broken row)
heads: PASS
```

A first full run (`final-gate.log`) stopped at `suite: FAIL (fmt)`: the review's bag-sheet
snippet was not rustfmt-clean (`assert_eq!` on one line). It is folded in rustfmt's form (3 lines);
everything above is the rerun. After the TRACE spec line numbers were corrected, `text red green`
ran again (`final3-gate.log`): PASS, PASS, PASS, same check lines.

The default `HEADS` of the heads stage, `origin/fix/xr-current-chain`, no longer exists (#170 is
merged, origin/master `59584090` in its history), so that stage merged nothing of it (its
`merge ... || true` hides the missing ref). I ran `HEADS=origin/master ... heads`
(`heads-master/`, origin/master `361c4135`, codec FIX `bcb69496`): `heads: PASS`. The §10 numbers
that named old heads are replaced. The gate script is unchanged; making it fail on a missing ref
is not in the rulings.

### RED rows, new or changed

| row | state on the base | failing line |
|---|---|---|
| R1 (C-1 text changed) | RED | `left: Some(0)` / `right: Some(1)`, "template, in the stored numbering: ..." |
| R2 (`has` string changed) | RED | `left: Some(0)` / `right: Some(1)` |
| R3 (bag-sheet check added) | RED | the kit notes' check fails first: "the sheet's shapes file is not the file as given" |
| R4 (third case added) | RED | "missing "warning: `slots classic` repeats rows on this template: slot 16 repeats slot 15;"" (first case) |
| R10 (new) | RED | `left: "template wsh(or_d(pk(@1 (typed @0)),and_v(v:pkh(@0 (typed @1)),after(1260000))))"` / `right: "template wsh(or_d(pk(@1),and_v(v:pkh(@0),after(1260000))))"` |

### Plants (the gate has no plant stage: run in scratch on the applied tree, `plants.out`)

- 3.3b bag arm back to `nb.line(l)`: R3 RED, "the bag sheet's shapes file is not the file as given".
- 3.3c `kit_views` arm off: R10 RED (left is the renumbered line above).
- 3.4c carry-over guard off (shape k>=1 block): R4 RED, `unexpected "`slots classic` repeats rows"`.
- 3.4d carry-over guard off (shape 0 block): R4 stays GREEN (my own finding M-a below).

### Suite count of §6

First run (RX1 only, `suite-rx1-only.log`, after `cargo clean -p mr-cli`, `-j 8`): "4568 tests
run: 4547 passed, 21 failed, 34 skipped". The 21 failing are all in §6's list; the other 6 of its
27 are RX1's five and `fj3_kits` (fails only with RX2 and without RX5). §6's first paragraph is
rewritten with these numbers (version-stamp row passes on the fresh `target/`).

## Departures from a given text, and why

- The TRACE row for R2 (review I-3 lists it) elides the refusal text after "this block reads @1,
  @0: …"; it states nothing about the flags, so I left it as is rather than lengthen it.
- The review's bag-sheet snippet is folded in rustfmt's form (gate's fmt check).
- R4's third case: the review gives its content, not code; I wrote it from the review's probe
  `rv_probe_carry_over_classic` (same helpers), inside R4 in `fi4_shapes.rs`, as ruled. It passes
  on the base (a "lacks" check), so R4's RED comes from its first two cases; plant 3.4c is its
  proof.
- The N-2 entry's heading `xr-create-shapes-r1-n2` is built from the FIX name, the round and the
  finding id (the brief gives no heading); Source cites the review report at coordinator commit
  `3a7cd8cf`.
- Section 6/10 stale numbers (earlier heads, counts, the probe log path) updated; the sentence on
  P-1/P-2 in the header and section 12 reworded to "ruled".

## STOPs

STOPs: none. (The N-2 heading and the TRACE-row point above are noted as departures, not open
choices that change what a holder sees.)

## Findings of my own

- M-a (Minor): R4's third case carries over a card whose block 1 has `slots classic`; a
  carry-over of a card whose block 0 has `slots classic` is not reached, so plant 3.4d survives.
  Recorded in section 13 and section 10; a fourth case would be an addition beyond the rulings.
- M-b (Minor): the gate's heads stage skips a missing `HEADS` ref silently (see above).

C / I / M / N: 0 / 0 / 2 / 0

## r2 fold

Input: `agent-reports/review-fix-xr-create-shapes-r2-scoped.md` (0C/2I/2M/0N), applied as given.
Fold commit 48f4893a551a7caf694c44966cf078ad72ff2389; `design/FIX_xr_create_shapes.md` +25/-22,
`scripts/xr-create-shapes-fix-gate.sh` +3/-2.

- I-1: `--round` added in the order `--keys`, `--round`, `--word1`, `--hot`, `--accept-typed-letter`
  at L103, L243-244 (re-wrapped), L434, L1273, L2142, and in the TRACE row (the only other place
  with the list); the refusal string of block 3.2 and R2's `has` string are the same literal.
- I-2: R4's carry-over case is the two-pass form (`for which in 0..2`, `x0`, `x1`) in the
  `fi4_shapes.rs` diff block (hunk count 165 to 173 added lines); R4's description, the RED
  sentence "(plants 3.4c and 3.4d)", section 10's 3.4d plant line, the deleted "leaves R4 green"
  sentence and the deleted section 13 bullet.
- M-1: gate `HEADS` default `origin/master`, the `rev-parse --verify` guard before the merge in
  `stage_heads`, header comment to match.
- M-2: R2's TRACE row quotes the refusal through "the same number for the same seat" with the five flags.
- Gate (`/scratch/cache/xr-create-shapes-fold2-logs/`): text PASS (54 text deltas, 3 tests diff
  blocks, 7 code diff blocks, 10 RED rows); red PASS; green PASS; suite PASS (4568 tests run: 4568
  passed, 34 skipped); self-test PASS; heads PASS.
- Plants (applied tree, R4 only): 3.4d (`a.shapes.is_some() &&` off at create.rs:4190): "1 test run:
  0 passed, 1 failed", unexpected "`slots classic` repeats rows" at fi4_shapes.rs:1642; 3.4c
  (same guard off at create.rs:4237): same line, same failure.

STOPs: one. The report's code for the `which == 0` template (`format!("...")` with no argument)
fails `cargo clippy -D warnings` (`useless_format`, first suite run). I applied clippy's own
suggestion, `"...".to_string()` (3 lines to 1, hunk count 175 to 173), and nothing else; the
coordinator may prefer `.to_owned()`.
