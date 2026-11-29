# Fold J slice J2 spec, fold of review r2

Fold author: Fable, high effort (the owner chose Fable for this fold).
Branch `spec/fold-j2`, base `10fdadf9` (r2 persisted). Review:
`design/agent-reports/fold-j2-spec-r2.md` (0C/4I/11M/3N). Folded: I1 to
I4, each with the reviewer's fix text and no choice beyond it. Not
fixed: M1 to M11, N1 to N3, the two ungraded design concerns, filed by
reference in FOLLOWUPS `mr-fold-j2-spec-r2-deferred-minors`. STOPs: none;
`J2-OPEN-R2` markers: 0.

Commits: fold `e278e217` (SPEC, TRACE); FOLLOWUPS `61ae4aa1`; this
report (the third). Line numbers are at `e278e217` for SPEC and TRACE
and at `61ae4aa1` for FOLLOWUPS.

## Per finding

### I1 (T16 refuses every `--addendum-to --root -` run before AT21): folded
- SPEC:21822-21826, *Roots on a later card*, first bullet: wording (1).
- SPEC:22491-22494, *What `create` checks: the J2 steps*, step 1:
  wording (2).
- SPEC:21996-21999, *`--seat-map` on a later card*: wording (3).
- SPEC:10003-10005, Build impact (2): wording (4) (a build-impact
  amendment, mirrored in FOLLOWUPS `mr-fold-j2-build` (2), L3378).
- TRACE:6572, `fj2_flag_root_with_later_card`: wording (5) adds the
  no-`--seat-map` case.
- The seven rows the review names, checked at head against the steps:
  RBA (`fj2_at21_text`), RBAc (`fj2_at21_cosigner_seat_ordinary`),
  RBAn (`fj2_at21_without_root_letters`), RS2A
  (`fj2_at21_no_live_root_seat`, `fj2_at21_no_seat_for_new_root`), RH's
  addendum (`fj2_at21_hot_parent_root_made`), LX's addendum
  (`fj2_at21_no_fresh_letter`) and J1's A with `--root -`
  (`fj2_flag_root_with_later_card`). None carries `--seat-map`; with
  wording (2) step 1 fires no usage check on an `--addendum-to` run
  given `--root -`; the `--root-letters` refusal is `--supersedes`
  only; step 6's AT87c passes where `--root-letters` is given (RBA's B
  is on RB; RS2A's B,D are on RN, given as `--card`; RH's B,D are on
  RH; LX's K is on X) and does not run for RBAn and J1's A; AT26b is a
  `--supersedes` line; so each reaches step 7 and prints AT21 (LX's
  addendum: AT17, no letter fresh) as its row pins. §7 `create`'s *Root
  mode: order of the run* is unchanged: its "usage checks (T25, §5e;
  then T14, T16)" cites §5e, which now holds the exemption.

### I2 (four runs pin exit 0 on a card the hot/cold guardrail refuses): folded
- TRACE:6613 `fj2_at18_hot_line`, TRACE:6581
  `fj2_at21_hot_parent_root_made`, TRACE:6578
  `fj2_at21_no_live_root_seat`, TRACE:6612 `fj2_at18_eight_shapes`:
  each run fill gains "and `--hot-cold-seed`, as J1's N needs it"
  (wording (6)); TRACE:6517-6521, N8's command gains `--hot-cold-seed`
  with a parenthesis saying why (wording (7)); N8's stop-and-ask
  sentence dropped (was after its `AN8.shapes` block, before LX).
- Confirmed against J1's fixture note (TRACE "Fold J, slice J1",
  *Fixtures*: N, X, S, SA and R take `--hot-cold-seed` because shape
  1's `pk(@0)` spends alone beside shape 0's quorum, else the card-wide
  test refuses, exit 1) and `crates/mr-cli/tests/root_fixtures/mod.rs`:
  `J1_TEMPLATE` is `wsh(or_d(pk(@0),…))` and `J4_SHAPE_1` is
  `wsh(or_d(pk(@0),or_i(…,pk(@2))))`, so @0 spends alone in HN0's and
  RH's shapes and in RS2's `J1_TEMPLATE`; each of the four successors
  puts a `multi(2,@0,…)` beside that; N8's block k `pk(@0)` sits beside
  block 0's `multi(2,@0,@1)`. The printed commands are unchanged (J1's
  "…" owns the consent flags; design concern filed).

### I3 (`fj2_heir_check_addendum`'s negative half passes on a refused run): folded
- TRACE:6622, last clause replaced by wording (8). S's `--replace @2
  --word1 @2=H1 --keys … @2=H2r1` becomes a privacy replacement of @2
  (seed F kept, round 1) and carol's role names F, so every role letter
  is on the card and the run passes; AT77's privacy form is §5d *What
  `create` prints per replaced seat*; the heir check's rule ("never a
  privacy replacement", SPEC:22335) gives no "before sealing" line.

### I4 (two AT21 bullets both apply to an addendum without `--root-letters`): folded
- SPEC:22092-22094, *No seat for a new root*: wording (9).
- SPEC:22137-22138, *Without `--root-letters`*: wording (10).
- TRACE:6572, `fj2_flag_root_with_later_card`: wording (5) pins the
  *Without `--root-letters`* form. `fj2_at21_no_seat_for_new_root`
  (RS2A with a co-signer role, given `--root-letters B,D`) still
  reaches the *No seat* form; its quoted text (SPEC L22094-22096) is
  unchanged.

### Status block
- SPEC:9980-9989: "**Review r2** (…, 0C/4I) folded (report
  `design/agent-reports/fold-j2-r2-fold.md`): …" after the J2-OPEN-R1
  ruling, before **Build impact**.

## New wordings

1. SPEC:21822-21826 (after "there is no override."): "It is refused
   whether or not `--seat-map` is given: in an `--addendum-to` run,
   `--root -` fires none of *Root mode: order of the run*'s usage checks
   (T25, T14, T16; §7 `create`), since AT21 refuses the run at step 7."
   (The reviewer's text, given its own sentence; "§7 `create`" added as
   the cross-reference.)
2. SPEC:22491-22494: "the usage checks of *Root mode: order of the run*
   (T25 (AT23) when `--root -` is given without `--root-first-card`,
   then T14, T16) when `--root -` is given without `--addendum-to`; with
   `--addendum-to`, none of them" (in place of "T25 (AT23) when `--root
   -` is given without `--root-first-card` and without
   `--addendum-to`").
3. SPEC:21996-21999: "with `--supersedes` and `--root -` it is required
   (T16; an `--addendum-to` run given `--root -` is refused by AT21 with
   or without it)" (in place of "with `--root -` it is required (T16)").
4. SPEC:10003-10005, Build impact (2): ", and no usage check of *Root
   mode: order of the run* (T25, T14, T16) on such a run, with or
   without `--seat-map` (r2 I1); rows `fj2_at21_*`,
   `fj2_flag_root_with_later_card`".
5. TRACE:6572, inserted after "nothing read from stdin": "; its option
   (2) is the *Without `--root-letters`* form, not *No seat for a new
   root*; J1's A command with `--root -` and no `--seat-map`: exit 1,
   AT21, not T16".
6. TRACE:6578, 6581, 6612, 6613: "and `--hot-cold-seed`, as J1's N
   needs it" in each run fill (placed before the fill's closing
   parenthesis or its ": exit 0").
7. TRACE:6517-6521, N8: "`--hot-cold-seed --no-other-cards-on-these-paths`
   (`--hot-cold-seed` as J1's N needs it: block k's `pk(@0)` spends
   alone beside block 0's quorum)".
8. TRACE:6622: "J1's S command with `--replace @2 --word1 @2=F1 --keys
   @2=F2r1` in place of `--word1 @2=H1 --keys @2=H2r1` (a privacy
   replacement of @2) and `--role carol=heir:F` in place of `--role
   carol=cosigner:H`: exit 0, AT77's privacy form for @2 ("seat @2:
   letter F kept, round 1: a new key from the same seed (privacy
   replacement)"), and no line beginning "before sealing"" (the
   reviewer's text, with AT77's form spelled out).
9. SPEC:22092-22094: "In a run given `--root-letters`, when <seats> is
   empty and no added seat is one the new root fills, option (2) is not
   printed".
10. SPEC:22137-22138: "and nothing follows it (this form prints whatever
    the added seats' roles are)".

## FOLLOWUPS (`61ae4aa1`)
- `mr-fold-j2-spec-r2-deferred-minors` (L3505): M1 to M11, N1 to N3 and
  the two ungraded design concerns, by reference, one line each with an
  owning phase (J2 plan: M1, M2, M3, M4, M8, M11, N1, N2, N3; J2 build:
  M5, M9; J3 spec: M6, M7, M10, both design concerns); status
  `deferred-minor`.
- `mr-fold-j2-build` (2) (L3378): the r2 I1 build impact added in
  lockstep with the spec's item (2); still `owed-to-build`.

## Gate (run on the fold's tree; quoted in `e278e217`)
- `python3 scripts/trace-quote-check.py`: 3931 rows with a Quote column:
  3310 quote spec text, 621 cite none; 192 rows with a quote the spec
  does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist
  entries; 0 unparsed
- `git diff --stat scripts/`: empty (allowlist unchanged)
- `cargo build --locked`: Finished `dev` profile [optimized + debuginfo]
  target(s) in 2.21s
- `J2-OPEN-R2` marker count: 0 (SPEC 0, TRACE 0)
- changed lines scanned for model ids, emails, secrets: none
- §5d (SPEC 20111-21755), J1 text and `design/DESIGN_fold_J.md`:
  unchanged (the diff touches only §5e, the status block and TRACE's
  J2 section)

## For the next round
- Every new wording is the reviewer's fix text; the only additions
  beyond it are the "§7 `create`" cross-reference in (1), the AT77
  literal in (8), N8's parenthesis in (7), the status-block sentence and
  Build impact (2)'s clause. Look there first.
- r2's design concern on J1's "…" and consent flags is filed for the J3
  spec; the four I2 fills carry the flag the printed command does not.
