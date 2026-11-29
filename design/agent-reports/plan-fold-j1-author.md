# Fold J slice J1 build plan: author's report

**Artifact:** `design/PLAN_build_fold-j1.md` (14,390 lines), branch
`plan/fold-j1`, base master `53113fef`. Authored on Opus by the lead and
five forked section authors (steps W+C, A+S, H, V+X, K+P), assembled and
machine-checked by the lead.

**⚠ One deferred minor re-grades to Important (Q14).** r2 M-7: AT85's
remedy "add `--replace @<h>` for a new child" omits H-K's "give every card
of another set that holds a child of <P> as `--sibling`". Followed
literally it can silently give a new hot child an index another set
already uses (the same hot key in two sets); it does not fail closed, so
the likelihood test does not make it Minor. The plan builds AT85 as
written and asks Brian (Q14; recommendation: add H-K's sentence to AT85,
a spec text change).

## What the plan covers

- Build impact (1)-(37) and `mr-fold-j1-build`'s extra lines (O-2, r4
  I-2, r4 I-3, r4 I-4, r5 I-4, X2R O-4), each mapped to the step that
  builds it and the GREEN commit that closes it (§2's table; its check
  prints `37 True`).
- One RED commit (step 1: codec skeleton, every text in
  `mr_codec::chain_text`, the eight decode `Error` variants, fixtures
  `fj1_common`, every row, the identity script and JSON, the guard rows'
  base capture, the TRACE row-text fixes and the FJ1 count row), nine GREEN
  steps W, C, A, S, H, V, X, K, P (each with its home rows and a run block
  whose checker prints `step-ok`), step 11 bookkeeping and the full
  phase-close gate, step 12 the toolkit PR, step 13 draft PRs, FOLLOWUPS
  (17) closure and the status file set to "ready for review". It scripts
  no review, offer or merge.
- 189 FJ1 rows: TRACE's 187, the X2R O-4 row
  `fj1_kit_at53_sheet_values_confirm_without_fingerprints`, and Q1's row
  `fj1_add_hot_parent_seat_unused` (one edit letter per option, U/Y/Z).
  Homes: W 17, C 3, A 20, S 40, H 20, V 31, X 40, K 8, P 10.
- Granularity (D2, open as Q2): steps W, C and P, every codec row, the
  guard and procedure rows, the fixtures and every text are complete edit
  blocks; steps A, S, H, V, X (and K's K.4) give exact names, signatures,
  order, texts and rows in prose, with edit blocks for flags, types and
  small changes; the implementer writes the rows of six CLI files from
  TRACE.

## Item → step map (summary)

W: (1), (24). C: (2), (3) codec, (28) reader. A: (10), (19) sheets,
(20) AT4, (22) codec values, (23), (30), (31). S: (11), (26), (29), r4
I-2. H: (12), (19) hot kit, (25), (27). V: (4), (5), (6), (8), (9), (28)
verbs, r4 I-3. X: (3) verbs/AT10, (7), (21), (22), (32)-(34), (36), O-2,
r4 I-4. K: (13), (18) re-pins, (20) AT53, (35), r5 I-4, X2R O-4. P: (14),
(15), (16), (18) guards, (37). Toolkit (step 12): (17).

## Decisions

- **D1: `mr-fold-j1-r6-at53-hot-record` decided: the fix text adopted as
  written** (commit `a3897a77`: spec AT53 gloss, the co-signer page, Build
  impact (37), FOLLOWUPS (37) and the entry's disposition, TRACE
  `fj1_kit_at53_record_where_sheet_gives_no_value`). Measured at
  `53113fef` on HN: Alice's `mr verify <HN> --seeds B D --keys <B0r0>
  <D1r0> <X0rec>` exits 0 ("seat @2: confirmed by record 3"); with seed
  B's own record at the hot path it exits 1 with "seat @2: seed 1 derives
  its key, but its master fingerprint is 8d8cd58a, not the 4dd82b15
  declared …: re-mint the card …", i.e. the old text also misdirected the
  holder to re-mint. Added as a one-card guard leg of the row. It also
  closes r6 M-1.
- D2-D13 (§3.1): granularity; one RED + nine GREEN commits; test files
  (closes r1 M-5); TRACE FJ1 count row (closes r1 M-6); no J2/J3 item, the
  two J3-owed ignored help tests extended but left ignored; `--supersedes`
  leaves `REMOVED_FLAGS`; `synopses.txt`/`flag_coverage` unchanged (fold I
  precedent); fixture conventions; `mk` legs via `tool_bin` with
  `MR_REQUIRE_TOOLS=1` locally; every text in `chain_text`; new usage
  sites into `m12_fold_usage_error_closed_list`; steps' own decisions.

## J1-PLAN-OPEN questions (14; the build waits for all)

| Q | Question | Options | Recommendation |
|---|---|---|---|
| Q1 | An addendum's parent hot seat (`mr-fold-j1-addendum-hot-parent-seat`, not decided) | A unused parent seat like any other (only `<X0 ms1>` fills it); B the hot parent fills it through the given base card's hot entry; C left out of seating (needs spec text) | A |
| Q2 | Plan granularity | A as written; B every line as an edit block; C three plan/build rounds | A |
| Q3 | Rows `fj1_add_horizon_and_s_total`, `fj1_succ_room_takes_fields`: "N made with `--horizon 20`" is refused today (measured) | A fixture NH (epoch axis); B drop the horizon halves | A |
| Q4 | A later card's kit-note re-mint line names no chain flags (re-mints a first card) | A append the chain flags; B print a "made by `--addendum-to`/`--supersedes`" line instead; C leave it | A |
| Q5 | A `--keys` value at an addendum's unused parent seat in `create` | A check it, confirm the letter, write nothing; B refuse, usage | A |
| Q6 | AT80 seatless form when no letter is fresh (empty AT16 list) | A print the empty list; B AT17's first sentence on that line; C AT17 alone in AT80's place | B |
| Q7 | Hot parent filling two seats (`--same-seed`) | A lowest seat decides; B all seats replaced; C any seat seed-replaced | C |
| Q8 | Room successor keeping its child on a card where `--hot-on`'s confirmation fails (HS) | A refused as today; B the `--supersedes` card confirms its own entry (+ a row) | B |
| Q9 | Two more O-2-class row-text defects (`fj1_read_retired_handout_refused_then_runs`, `fj1_verify_seat_check_in_chain_run`'s address legs) | A add S's seat-check values; B give seeds; C leave (build stops at X) | A |
| Q10 | `fj1_add_member_chain_formula` pins addresses at epoch 1, which A and N do not have (measured) | A check (1,0) on the chain layout only; B give A, N an epoch axis | A |
| Q11 | Chain-wide check 2's "card seats" undefined | A base m + Σ n_new of live addenda; B max m (check never fires) | A (built) |
| Q12 | Check 7's purpose-number case is unbuildable on version 0 | pin the text through `chain_text::repeats`, keep the check | as stated (built) |
| Q13 | The co-signer page's `--seeds THEIR_SEEDS`: quoted (§7 rule, as the kit note) or bare (§5d) | A quoted; B bare | A |
| Q14 | AT85's remedy omits the sibling sentence (re-graded r2 M-7, Important) | A add H-K's sentence (spec change, three rows); B keep (Minor) | A |

## Author choices (mechanical; listed for the coordinator)

- Lead: fixture API `fj1_common` (names binding), `NO_SEAT = 31`,
  `DEVICE = "Alice's phone\n"`, `shell_words`, `plate_of` via mk-codec;
  extra test files `fj1_proc.rs`, `fj1_guard.rs`, codec helper
  `fj1_codec/` with `hand.rs` shared by `#[path]`; edit letters L, D, R,
  E, U/Y/Z, W…P, B, T, M; the Header-literal script; the per-step run
  checker; the toolkit's "Later cards" section layout (spec texts verbatim
  in `text` fences) and the `mr procedure` section; row homes.
- Section W+C: link/AT7/contiguity tie-breaks by "first card given"
  (decides r1 M-15), contiguity skips addenda linked only through
  `pred_set_id`, `ChainError` and helper names.
- Section A+S: D-AS1 to D-AS12 (prelude placement, reading keys once,
  AT30's position, typed letters on new seats only, print positions,
  check order on one key (r2 M-3), the five create flags' help texts,
  under-specified fixtures of r1 M-7/M-11, r3 M-2/M-4).
- Section H: `successor_hot` structure, history-card selection, fixture
  seeds for HS/J/K, `hot_key_records`, `x2`.
- Section V+X: `--card`/`--kits-updated` help texts, `ChainArgs` mr1-only,
  print positions the spec leaves free, hand-out order (chain checks,
  AT1/AT2, AT6, AT3: decides r2 M-11, r4 M-1), AT10 in every seating verb
  (r1 M-13 second half, r4 M-5 stay Minor).
- Section K+P: K-C1 (note placement), P-C1 to P-C6 (generator mode
  `--fold-j`, `procedure_pages`, `ROOM_HELP` attribute, guard card/run
  set, repin-check script), P-D1 (the AT53 pointer's `<i>`/`<L>` printed
  as written), P-D2, P-D3, K-D1 (kit-note `--seeds "THEIR_SEEDS"` quoted
  by §7's rule).
- New printed wordings the build adds (help lines): covered by FOLLOWUPS
  `mr-fold-j1-wordings-fable-review`.

## Re-graded deferred minors

Closed: r6 M-1 (D1), r1 M-5, r1 M-6, r2 M-1. Decided, still Minor: r1
M-4, M-7, M-11, M-15; r2 M-3, M-11; r3 M-2, M-4; r4 M-1. Still Minor/Nit:
r6 N-1, N-2; r1 M-2, M-14, M-16 (with Q6, Q7); r2 M-6, M-12; r4 M-5, M-8,
M-9; r1 M-13 (second half); r3 N-1. **Now Important: r2 M-7 → Q14.**

## Machine checks (commands and numbers)

On a scratch worktree of this branch (`/scratch/code/shibboleth/mr-plan-j1-apply`,
toolchain 1.85.0, clippy 0.1.85; removed after):

- Sequential apply of every edit block: L 1, Header script `total 20`,
  D 31, R 24, E 8, U 1, identity script `(6 cards)`, W 31, C 10, corpus
  command (one vector file), A 12, S 1, H 4, V 16, K 4, P 15, pages
  generator exit 0, B 43, M 2; Y and Z `--check` apply. `cargo build
  --locked --all-targets`: 0 errors after step 1, after step 3, and with
  every block applied.
- RED (`MR_REQUIRE_TOOLS=1 cargo nextest run --no-fail-fast`): `3766
  tests run: 3733 passed, 33 failed, 34 skipped`; non-J1 failures exactly
  the four named in step 1.7; base capture `cards.json` 3,373 B,
  `runs.json` 674,594 B.
- After W and C: `3766 tests run: 3756 passed, 10 failed, 34 skipped`,
  run checker `step-ok`; fmt clean; doc tests ok; `fold-j1-identity.py
  --check` and `fold-i-identity.py --check` match; the script reproduces
  N's measured set id `90ecb16b70a1bf19`, digest `f79525197a3787c2`.
- With all blocks + pages: the nine `fj1_proc.rs` rows pass.
- TRACE: `trace-quote-check` `4044 rows … 0 new, 194 allowlisted; 0
  stale; 0 unparsed`; step 1.6 Total 3,054 → 3,243, FJ1 rows `189`; §2
  check `37 True`; §4.2 filter counts sum to 189.
- Toolkit (`origin/master` `68a4de1e`): step 12's 13 edits apply; every
  verb's `--help` flag is in its section; `make lint MR_BIN=… MK_BIN MS_BIN
  MD_BIN=/scratch/cache/ci-tools/bin/…` → `[lint] OK`;
  `ci/doc-flag-lint.test.sh` → `12 passed, 0 failed`.
- Step 0's 31 citation greps print `1` each at `53113fef`.

## What the gate did NOT cover (plan §7)

- The prose bodies of steps A, S, H, V, X and K.4: never compiled; their
  rows were never run against a GREEN build.
- The six implementer-written CLI test files (`fj1_read`, `fj1_gate`,
  `fj1_add`, `fj1_succ`, `fj1_hot`, `fj1_kits`).
- FINDs of later steps that land on code a prose step rewrites (none
  found in the sequential apply, which applied them over `todo!()` bodies).
- TRACE row outcomes beyond those section authors measured (which found
  Q3, Q9, Q10 and the O-2 class).
- CI's macOS and regtest jobs; CI skips the `mk` legs.
