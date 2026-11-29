**⚠ One Important (STOP S17: `current` has no roles, so it cannot find the heir paths S6/S7 use); 8 STOPs S10-S17 left unruled.**

# W14S2 S2 spec fold 1 (architect rulings S1-S9 into §16)

Brief: coordinator `briefs/w14s2-s2-spec-fold1.md`. Worktree
`/scratch/cache/w14s2-s2-spec`, branch `spec/w14s2-s2` at 79ff961b. Inputs:
`design/agent-reports/architect-w14s2-s2-stops.md` (rulings S1-S9),
`design/agent-reports/w14s2-s2-spec-author.md`. `mr` = `target/debug/mr`
built at afac5572 (no Rust change since: `git diff afac5572 HEAD -- crates` is empty).

## Findings as I go

- Probed today's `mr` on every vector the rulings print (runner: scratchpad
  `run.py`, §16's fixture expansion). All `create` runs exit 0 with
  "earliest epoch the tool will hand out (≥ 30 days): 0":
  Carol `after(373000)` (block 373,000), `and_v(v:after(375560),older(60000))`
  and `and_v(v:after(375560),older(65535))` (block 375,560).
- Arithmetic (python, not by hand): 373000−56940+1 = 316061; 373000−56940 =
  316060; 428120−56940 = 371180; 428120+52560−56940 = 423740; 428120−323000
  = 105120; 375560−323000 = 52560; 373000−323000 = 50000; 375560−56940 = 318620.
- **S9's 316,061 vs 316,060.** Both are right, for two different quantities.
  Item 2's h is A_j(E) − O_i + 1 (the deposit at A_j − O_i ties, and a tie
  is not "before"), so unclamped h = 373,000 − 56,940 + 1 = 316,061, which is
  what the architect wrote; clamped to the tip it prints 323,000. The plain
  subtraction 316,060 is S6's boundary B(0) = A_j(0) − O_i for the same
  template (the tie block, where "no earlier" already holds). So the report's
  value is correct, and the fold prints 323,000 (h) and keeps 316,060 only as B(0).
- `current` on V's card (`create V TIP INPUTS`), `--lead 30d`, time =
  1793000000 + (h − 323000)·600 (no tip-disagreement warning): at 371,179 and
  371,180 today both answer "slot 0: epoch 0"; S7 moves 371,180 to epoch 1.
  With the TIP time unchanged at 371,180, `mr` warns that tip and time
  disagree (331 days), so the rows use the matched time 1,821,908,000.
- Band of block 371,180 from the tip 323,000: "between 2027-09-09 and
  2027-10-12" (`create` with Carol `after(371180)`, its spending-path line).
- `address --epoch 0 --slot 0 --index 0 [--change]` on V's card at 371,180
  exits 0 (receive tb1qvzwe…ks43yvtx, change tb1q6h3k…dftce2), stderr
  "warning: key @0 alone spends now" only, no boundary text.
- `create` prints each refuge's spending-path lines once per kit (3 kits on
  V); `upgrade` prints the same kit refuge blocks.
- Time-lock vectors: `--delta-seconds 31536000` and Carol `after(1823000000)`
  exits 0, E = 0, "spending path 4: @3 (carol) alone, from 2027-10-08 (time
  lock)"; a template with no `after()` needs `--delta-blocks` dropped (else
  "`--delta-blocks` needs `--anchor-height`").
- Toolkit `origin/master` is still bb1f924a; `45-mr.md` `## mr current` at L2625.
- `mr decode` of CARD_V lists the seat map's letters, fingerprints and origin
  paths, and no role; `current`'s `Query` (`current.rs` L122-145) has no role
  or seed. So S6/S7's "j is an S2 (heir) path" cannot be computed by
  `current` as specified: STOP S17 (Important).
- `current.rs::answer` (L306-480) has four answer branches (lead met within
  e_hi; met only past e_hi: e_hi with the cap line; met by none: e_hi with
  the cap line or a refusal "no epoch of slot <s> meets lead …"). S7's
  "smallest epoch that meets the lead rule and tip < B" leaves the two
  cap branches undecided: STOP S14.
- B(E) is below the tip at `create` on three of the rulings' own vectors
  (VS9 316,060; VC60 and VC65 318,620; tip 323,000); `mr`'s date for a
  height the tip has reached is one "≈ date", so S6's "(estimated between
  <d1> and <d2>)" cannot be filled: STOP S15.

## What the fold did

- §16 rewritten from *Status* on (header, protocol facts and opening model
  kept): item 2 with S9 (clause dropped, h = max(A_j − O_i + 1, tip)), S5
  (one line per j, largest O_i then smallest i; order k then j; at the
  reorder test's point), S3 (heights only; the note's text and condition),
  S4 (create/upgrade only), S8 (no role-order check); item 3 with S1/S2
  (heir paths by the alone table; height and time conditions incl. the O_j
  clause; both texts; create only); item 4 with S6 (definition, `create`
  line, typed field); item 5 with S7 (the default, its line, the
  `address --epoch` override). The S1-S9 STOP list is removed; new STOPs
  S10-S17 replace it.
- `SPEC_mr_codec_api.md` §3.9 (new): `current::Answer::boundary:
  Option<Boundary>`, `Boundary { height: i64, path_i: usize, path_j: usize }`.
  The field types, 1-based path numbers and `Copy` are my code judgement
  (heights are `i64` in `Tip`; paths numbered as printed).
- Errata E68 rewritten: the four behaviours, and "U9 and U12 now read the
  tip" citing `architect-w14s2-s2-stops.md@79ff961b` (Prior rulings changed 1, 2).
- FOLLOWUPS `w14s2-s2-build-impact`: items (1)-(9), the manual lockstep
  list extended (U9 warnings, note, boundary line, `current` line; sections
  L3597, L4487, L2625 of `45-mr.md@bb1f924a`), item (7) names the API field.
- Gate script: `stdout-lacks-part` check; header's "does NOT cover" updated
  (typed row, STOP points, order, red-for-the-right-reason); third self-test
  plant (a green `stdout-lacks-part`). One trace-quote-check regression found
  and fixed in my text: the word "evaluator" made the allowlist entry
  `jf3_r2_evaluator_debug_does_not_show_the_memo` stale; reworded.

## Readings taken (not STOPs; the controller may reject)

- S6's `create` line is for e = E (the refuge block's epoch: the spending-path
  lines it follows are at E) and prints in every kit's refuge block (the
  6-space indent is the kit-notes refuge block's; `create` prints that block
  once per kit).
- S7's "<e>" is the answer minus 1 (the text's "<e+1>" is the answer).
- S2's "heir-role person": `mr` refuses a creator holding another role
  ("the creator holds no other role"), so no person is both.
- U9's and B's numbers print with thousands separators, as item 2's h and b.

## Gate results (run once each; files in the scratchpad)

- Default: `gate: 22 rows, 34 fixtures, 0 not as expected (mode today)`, rc 0
  (9 RED rows fail as expected, 13 GREEN pass).
- `--built`: `gate: 22 rows, 34 fixtures, 9 not as expected (mode built)`,
  rc 1: the 9 RED rows, RED shown on the real input.
- `--self-test`: 3 of 3 plants caught, rc 0.
- Light CI jobs on the fold: trace-quote-check rc 0 (0 new, 0 stale),
  test_trace_quote_check OK, trace-runs-check rc 0 (0 new), test_trace_runs_check
  OK, code-docs-check ok (455 files), its test 41 passed, run-decision-test 52
  passed, pr-merge-check test 23 passed, shared-ci sha256 OK, vendor-freshness
  OK. No Rust changed (cargo jobs: the PR's CI).
- Not covered by the gate: the typed row (a mr-codec test), line order and
  position, `member`/`export`, the STOP points.

## STOPs (undecided points the rulings leave; not decided)

- **S10.** stderr order/position of U9's warning (S1 places none) and of S3's
  note (S3 places none) against item 2's warnings (S5 places those at the
  reorder test's point), and among several U9 lines.
- **S11.** The S6 boundary line in `upgrade`'s kit notes: S6 names `create`;
  `upgrade` prints the same refuge blocks; S1 says "create only" for U9, S6 is silent.
- **S12.** Which (i, j) the texts and `Boundary` name when two pairs tie for the least A_j(e) − O_i.
- **S13.** The place of S7's line among `Answer.lines` (deadline line, cap
  line, branch-only note, older() lines, migration line).
- **S14.** S7 when the smallest epoch past the boundary is above e_hi (no
  `--beyond-horizon`) or past the slot's last valid epoch.
- **S15.** The `create` line when B(E) ≤ tip (VS9, VC60, VC65): no date pair
  exists for a reached height, and `create`'s "earliest epoch the tool will
  hand out: 0" then disagrees with `current`'s answer 1.
- **S16.** U9 with n ≤ 0 (only a shape with no receivable epoch, E = 0;
  with a receivable E, A_j(E) ≥ anchor(E) ≥ tip + lead by `try_first_receivable_epoch`).
- **S17 (Important).** `current` cannot find S2's heir paths: roles are not on
  the card and `current` takes no `--role`/`--seeds`. Options seen (not
  chosen): j over every height-`after()` path in `current`; `current` gains
  role input (a flag change); something else. V's values hold under each.

## Severity

- **Important:** S17 (above): items 4-5 in `current` and `Answer.boundary`
  are not buildable as ruled.

Fold commit: e9e5e1a6.

Counts: §16 sentences (script over prose, fences excluded) old 110 → new 222, added 169, removed/changed 57; rows RED 9 + typed RED 1, GREEN 13 (gate: default 0 not as expected, `--built` 9 RED, self-test 3/3); STOPs 8 (S10-S17, 1 Important).
