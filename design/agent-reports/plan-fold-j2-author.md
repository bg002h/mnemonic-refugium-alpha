# Fold J slice J2 build plan: author's report

**Artifact:** `design/PLAN_build_fold-j2.md` (14,678 lines), branch
`plan/fold-j2`, base master `d7447993`. Authored by the lead and six
section authors (Opus, high effort; steps C, F, P in parallel, then A, N,
K in parallel on the assembled C + F), assembled and machine-checked by
the lead. The sections' region files are kept in
`design/plan-fold-j2-parts/` (with their briefs and the lead's assembly
and replay scripts); the plan is generated from them by `assemble.py`.

**⚠ One deferred minor re-grades to Important (Q2).** r1 M13: the heir
plate check's `--keys \"<NAME>_BAG_MK1_PLATES\"`, filled as glossed with a
later card's bag of several mk1 plates inside the one quoted value, is
refused by `mr verify` (exit 1, "its strings belong to 3 plates: give each
plate as its own quoted value"; measured by step K's author). It fails
closed and names the fix, but a printed command fails as filled in the
typical case, so the likelihood test keeps it Important. Recommendation
B, a spec erratum (one quoted value per plate, J2's and fold I's line
together); the plan builds A (the text as frozen) until Brian rules.

## What the plan covers

- Build impact (1)-(19) and every added line of `mr-fold-j2-build`
  ((1) AT26b, (11) N1, (2) r1, (3) r1, (4) r1, (10) r1, (3) r1-open, (10)
  r1-open, (10) r1-open `@<h>`, (13) r1, (15) r1, (16) r1, (18) r1, (2),
  (8) r3, (3) r3, r3 I3), each mapped to its step and closing GREEN
  commit (§2; its check prints `19 True`).
- One RED commit (step 1: fixtures `fj2_common`, the six row files, all
  70 rows as complete edit blocks, the eight existing tests J2 rewrites,
  the guard row's base capture, the TRACE row-text fixes, the FJ2 count
  row), six GREEN steps C, F, A, N, K, P (each complete edit blocks with
  its home rows and a run block whose checker prints `step-ok`), step 8
  bookkeeping (35 B edits) and the full phase-close gate, step 9 the
  toolkit PR (17 T edits), step 10 the draft PRs, FOLLOWUPS (18) closure
  (3 M edits) and the status file set to "ready for review". It scripts
  no review, offer or merge.
- **70 FJ2 rows** (TRACE's 69 and Q1's `fj2_at21_eight_shapes`; counted
  by step 1.4's script from TRACE's Kind column: D 0, P 34, W 0, O 32,
  F 3, V 1, A 0; TRACE Total 3,254 → 3,324). Homes: C 1, F 12, A 10, N 21,
  K 17, P 9; plus 8 rewritten existing tests (C 5, A 2, K 1).
- **Granularity (D2):** unlike J1, every change is an edit block, rows
  included; the implementer writes no test and no function body.

## Item → step map (summary)

C: (4), (4) r1, (9), (12), every §5e text. F: (1), (1) AT26b, (5), (6),
(7), (17) `--root-first-card` in existing tests, root-made seats, step-1
usage order. A: (2), (2) r1, (2),(8) r3, (8). N: (3), (3) r1, (3) r1-open,
(3) r3, AT29 on a room successor, (13) r1's new-root half. K: (10), (10)
r1, (10) r1-open, (10) r1-open `@<h>`, (11), (11) N1, (13), (13) r1, (14).
P: (15), (15) r1, (16), (16) r1, (17)'s guard, (19)'s pages rows. T: (18),
(18) r1. TRACE edit E1: r3 I3.

## Decisions

- **D1: `mr-fold-j2-r4-at21-eight-shapes` is not adopted as written; it is
  Q1.** Measured at `d7447993`: the fix text's RB8 exits 2, "placeholder
  @1 occurs 2 times" (block k names @1 twice), and the fix text itself
  says "if it does not [exit 0], stop and ask". With block k
  `wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),older(<52560+k>))))`, RB8 exits
  0, RB8A's non-root analogue meets AT18's 8-shapes sentence, and the
  successor leg's non-root analogue exits 0 with shape 7 dropped. The
  plan is built for Q1 = A; its spec/TRACE/FOLLOWUPS edits (Q1-Q5, in
  §3.4) are applied by the answers' plan fold, and were checked to apply
  with the quote check at 0 new / 0 stale.
- D2-D12 (§3.1): granularity; one RED + six GREEN; test files; the FJ2
  count row (closes r1 N1); fixture conventions (a root run's stdin ends
  with J1's `DEVICE`; `first_card`; `root_with_letters` self-check); every
  text in `chain_text`, rows pin literals; no J3 item; usage sites in
  `m12_fold_usage_error_closed_list`; every `fj2_*` expectation measured
  against the J1 build (closes r1 M15, r2 M8); the J1 guard taught each
  J2 line in its step; steps' own decisions.

## J2-PLAN-OPEN questions (12; the build waits for all)

| Q | Question | Recommendation |
|---|---|---|
| Q1 | AT21's 8-shapes form: the fix text's RB8 is refused | A: block k `or_d(multi(2,@0,@1),and_v(v:pk(@2),…))`, rest verbatim |
| Q2 ⚠ | heir check's `"<NAME>_BAG_MK1_PLATES"` with several plates (r1 M13, now Important) | B: spec erratum, one quoted value per plate (built: A) |
| Q3 | the `@<h>`-only successor's fixture ((10) r1-open `@<h>`: `create` accepts it, measured) | A: RHB/RHBR and row `fj2_t21_hot_seat_only_kept` |
| Q4 | J2's "Later cards" keeps "Loss and theft are a later version of `mr`'s." | A: keep (J3 removes it) |
| Q5 | rehearsal line's "letter <L>: replaced on this card": `<L>` as written | A: as written |
| Q6 | AT21 *Letters short*'s "joined by "and"" | A: " and " between items |
| Q7 | `--root-letters` whitespace and empty items | A: trim, refuse empty |
| Q8 | AT21/AT18's added-seat letter from `--seeds` at step 7 (r3 M2) | B: read keys/seeds into a dropped report |
| Q9 | an addendum with `--root -` that adds no seat (r3 M3) | A: AT21 as for any run |
| Q10 | an unparsable `--role` read at step 7 or 8 | A: skip it; step 10 refuses |
| Q11 | which card AT22's hot clause reads | A: the predecessor |
| Q12 | heir check with one heir on several seats, or two heirs on a letter | A: one line per distinct heir line |

## Re-graded deferred minors

**Now Important: r1 M13 → Q2.** Closed by the plan: r1 M15, r2 M8 (D10),
r1 N1 (count row), open-deferred F4 (step A). Decided within the spec
(each step's "Deferred minors"): r1 M5, M7, M9; r2 M1, M5, N2; r3 M1, M5,
M8, M9, M10, M11, N2; r4 M2, N2. To questions: r2 M9 (Q3), r3 M2 (Q8),
r3 M3 (Q9). Still Minor/Nit, re-owned (§3.3, FOLLOWUPS dispositions):
the rest. No text this PR writes re-grades any other.

## Author choices (mechanical; for the coordinator)

- Lead: the step split and order; the `fj2_common` API; the row table
  and homes; RED number ranges; the replay; renaming F's calls to C's
  `seat_map_kept_seat` and `at26b(&[u8], &[u8])`; dropping P's R603-R606
  (a duplicate J1-guard re-pin; C14/C15 and F40 do it); two MD038 code
  spans fixed in T17.
- Two row files hold a private helper their rows share (`fj2_t21.rs`
  from C, `fj2_root.rs` from N), against the "rows only" convention:
  harmless, left.
- Rehoming offers not taken: some N-homed rows already pass at F or A
  (a row passing early is allowed); homes stay as the latest step each
  row needs by design.
- The manual writes `--root-letters <letters>` while `--help` shows
  `<L,…>` (WORDING_REVIEW J2-W64).

## Machine checks (commands and numbers)

On a scratch worktree of `d7447993` (`/scratch/code/shibboleth/mr-j2-replay`;
toolchain 1.85.0, clippy 0.1.85; `MR_REQUIRE_TOOLS=1`), every step
applied from the plan file in order:

- Q (5), D (9), R (32), E (8); capture `runs.json` 519,934 B, sha256
  `24db0033…bfee` (= the section author's); count row 3,254 → 3,324, FJ2
  70; RED build/fmt/clippy/rustdoc 0, quote check `0 new … 0 stale`, 71
  `fn fj2_`, `4008 tests run: 3930 passed, 78 failed, 35 skipped` (the 70
  rows and 8 rewritten tests; no row passes at RED).
- GREEN, each `step-ok`, build/fmt/clippy/rustdoc/doctest 0: C (15 edits)
  4008: 3936/72; F (43) 4007: 3953/54; A (2) 4007: 3968/39; N (18) 4007:
  3981/26; K (13) 4007: 3999/8; P (20, pages hashes `7005271a…`,
  `ba73c002…`) `4007 tests run: 4007 passed, 35 skipped` (base 3938/34;
  +70 rows, −1 J1 test F deletes).
- After P: vendor-freshness OK; `test_trace_quote_check` OK;
  `test_plan_edits` OK; both identity scripts match; regtest (Core
  v31.1.0) `31 tests run: 31 passed`; B (35) applies, then M (3).
- Toolkit at `fc420d11`: T (17) apply; no `mr` flag missing; doc-gate
  guard test 0; `make audit` 0 (after the MD038 fix); doc-flag-lint `12
  passed, 0 failed`; PDF 0.
- Every edit block of the committed plan equals the replayed plan's but
  T17 (the MD038 fix, re-run on the toolkit). `cargo clippy` run as
  `PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$PATH cargo clippy --locked --all-targets -- -D warnings`.

## What the gate does NOT cover (plan §7)

- Whether each row checks its rule beyond the authors' mutations; known
  unpinned branches: AT29 inside AT18 line 2 (r1 M12), T10's
  `--sibling-keys`, AT21's *Hot seat not in <seats>* and *Letters short*
  (r2 M4), AT22's hot clause, Q5's and Q6's texts.
- The steps' prose (the blocks are what ran).
- The open questions' non-recommended options.
- CI's macOS job; a base later than `d7447993`; the toolkit after
  `fc420d11`.

## Housekeeping

- Commits: WIP `dcd51c5f`, `cb0f40e5` (checkpoints, owner's instruction),
  then the plan-owned FOLLOWUPS/WORDING_REVIEW commit, the plan commit
  and this report; not squashed.
- Scratch worktrees left registered (removal needs Brian's word):
  `/scratch/code/shibboleth/mr-j2-lead` (branch `j2-plan-scratch`, never
  pushed), `mr-j2-replay`, `mr-j2-sec-{C,F,P,A,N,K}` in the refugium
  clone; `mt-j2-sec-P` and `mt-j2-lead-check` in the toolkit clone.
- The lead could not read its own reasoning-effort label; the
  coordinator should check it (RULES: never below medium).
