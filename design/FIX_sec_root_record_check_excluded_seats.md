# FIX: sec-root-record-check-excluded-seats (the record check skips a root-made seat of an excluded letter)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-23. Class: funds (a card minted at exit 0 with a seat key that is
not the sitting's, claimed root-made). Track: small (no flag, type, command, public API or new text; one spec
sentence changed, one added; one TRACE row added). Base: origin/master 9956e5923; every line number below is at that
base. RED rows: `design/FIX_sec_root_record_check_excluded_seats_rows.rs` (committed with this document).

## 1. Rows this closes

| Row | Grade | What this FIX does |
|---|---|---|
| coordinator `reports/security-sweep/grade/routing.md` `root-record-check-excluded-seats` (r4-w1-k33-record-skip, mr-2) | I | closes it |
| FOLLOWUPS `w1-spec-r3p-m1` (design/FOLLOWUPS.md:8752, deferred-minor; regraded I by the sweep) | I | closes it, with the `--seeds` carve-out of section 3 in place of its fix text |

No FOLLOWUPS line is added in the PR. After the merge a direct push appends the close line of section 9.

## 2. Defect

`crates/mr-codec/src/app/create/rootrun.rs:121-127` `child_key_is`: for a record child (`seed: None`) a key is the
child's when its fingerprint equals the `child` line's (spec `SPEC_mr_sitting.md` §14.4, K33 row: "no xpub
derivation: §14.5 checks the xpub"). `assign_seats` (:538-558) uses it, so such a seat is root-made
(`made`, `made_letters`). `record_check` (:1430) then skips every seat whose letter `excluded` (:563-569) leaves out:
a co-signer's or executor's letter, a letter no role lists, a `--seeds` seed's letter. A root-made seat of an
excluded letter is therefore never compared with the hand-back's record: its path and xpub are never checked.

Reproduced on the base (section 5, leg 1): J1 on signet, roles `alice=creator:B`, `bob=heir:D`, `ed=executor:D`,
`--keys @1=` another seed's path and xpub with D's fingerprint written in. `create --root-record` exits 0, its
stdout says `root 1 makes seats @0 and @1`, its stderr G6's `executor ed's seat @1 (letter D) is grown from root 1`.
The card seats at @1 a key root 1's child D does not derive, and its kits say root 1 made it: regrowing D from the
root plate gives a key that cannot sign for @1. The co-signer class is the same with `--accept-grown-cosigner`
(leg 2; without it G5 refuses). The no-role class is refused later, by `no kit holds seed D` (leg 3; not
mintable, but the refusal names the wrong cause). The `--seeds` class is not reachable: the shipped `--seeds`
check refuses it (`seed 1 (letter D, fp fef1645d) has seat @1's fingerprint, but its key at m/270028'/1'/1' is not
the one given for that seat: ...`, exit 1, run on the base).

## 3. Rule (spec delta, `design/SPEC_mr_sitting.md`)

Decided, not a STOP (the reasons, for the reviewer):

- The check, not the map, changes (routing cell's first option). Requiring the xpub in `child_key_is` (its second
  option) makes the seat not root-made and the card is still minted at exit 0 with a key that is not the sitting's,
  which is the defect's grade reason ("a wrong seat key minted at exit 0 fails open"). It also needs the hand-back
  and the typed seat number inside `child_key_is`.
- A refusal, not a warning: a seat key that the plan's grown seed does not derive is a funds risk (Brian's ruling
  keeps warn-and-proceed for no funds risk only). The refusal is the existing ST-RR-06, exit 1, the same one the
  same key gets on a seat of a non-excluded letter today; no new text.
- A `--seeds` seed's letter stays left out. The FOLLOWUPS fix text ("whatever K33's exclusions say") would flip
  the decided plan leg 2 of `ms_rr_record_check` (PLAN_w1_phase0.md:237-239: a changed hand-back record at a
  `--seeds` letter, the seed given, exits 0 with no ST-RR-06), where the key is held to the seed itself and there is
  no funds risk.
- A seat of an excluded letter that the map does not give to a root (its key carries another fingerprint) stays
  left out, as today: it is no root's seat and the card claims nothing of the root for it (leg 6).

§14.5, first sentence (`SPEC_mr_sitting.md:988-992`), reads:

> Run where K35 runs, on every non-hot seat with a key whose letter `<L>` has a `child <L>` line in some root `<r>`
> of the hand-back, except a seat that K33's exclusions leave out (a co-signer's or executor's letter, a letter no
> role lists, a `--seeds` seed's letter: K59, the shipped expected-seat rule), in ascending seat order (typed
> numbering `@<j>`, as `--keys` and the hand-back give it).

It becomes (two spans added, the rest unchanged, so the coverage quotes of `PLAN_w1_phase0-coverage.tsv:69-71` still
occur):

> Run where K35 runs, on every non-hot seat with a key whose letter `<L>` has a `child <L>` line in some root `<r>`
> of the hand-back, except a seat that K33's exclusions leave out (a co-signer's or executor's letter, a letter no
> role lists, a `--seeds` seed's letter: K59, the shipped expected-seat rule) and that the seat to root map (§14.4)
> does not give to a root, in ascending seat order (typed numbering `@<j>`, as `--keys` and the hand-back give it).
> A seat of a `--seeds` seed's letter is left out even when the map gives it to a root: the shipped `--seeds` checks
> hold that seat's key to the seed given.

§14.4, the K33 row's second cell (`SPEC_mr_sitting.md:964`) gains, after `<L>` the seat's letter: `; when a
`--seeds` seed has letter `<L>`, also that seed's master fingerprint (with its `--passphrase`, if any) equals the
`child <L>` line's, as the `--seeds` warning of the mask-check row compares them`.

§14.8, the line `- §14.5 the record check: `ms_rr_record_check`.` (:1056) becomes
`- §14.5 the record check: `ms_rr_record_check`; a root-made seat of an excluded letter: `ms_rr_record_check_root_made_excluded`.`

§18.2, after the row `ms_rr_record_check` (:1726), and `design/TRACE_mr_sitting.md`, after its row 23 (the same
row), the new row (one line, four cells):

| ms_rr_record_check_root_made_excluded | §14.5 | J1's `--root-record` command, roles `alice=creator:B`, `bob=heir:D`, `ed=executor:D` unless a leg says otherwise; "forged" = `--keys @1=` another seed's path and xpub with D's fingerprint written in (`ms_rr_record_check` (b)'s key): (1) forged; (2) roles `alice=creator:B`, `bob=cosigner:D`, `--accept-grown-cosigner`, forged; (3) roles `alice=creator:B`, forged; (4) J1's own key, the hand-back without key D's `record @1` line; (5) J1's own key; (6) `--keys @1=` another seed's record with its own fingerprint; (7) roles `alice=creator:B`, `bob=heir:D`, `--seeds` the words of another seed (`own_seed('D', 1, "")`), forged | (1)-(3) ST-RR-06 for seat @1 (letter D), root 1, `the fingerprints match, but the path or the xpub differs`, exit 1, no card; (2) no G5 override warning; (3) no `no kit holds seed D`; (4) ST-RR-06, `key D's block in the hand-back has no record for seat @1`, exit 1, no card; (5) exit 0, stdout `root 1 makes seats @0 and @1`, stderr G6 for ed, seat @1, letter D, root 1; (6) exit 0, no ST-RR-06, stdout without `root 1 makes seats @0 and @1`; (7) exit 0, stdout without `root 1 makes seats @0 and @1`, with `seat @1 (letter D): ms1 plate D` |

No other spec sentence changes. §14.4's K33 row ("§14.5 checks the xpub") becomes true for every root-made seat
but a `--seeds` letter's, which the `--seeds` checks hold to the seed. §14.7 (exit codes) is unchanged. No errata
entry: SPEC_mr_sitting.md is the normative text for phase 0 and changes in place, as its folds do.

## 4. Code delta (the builder writes it; described, not given)

- `rootrun.rs:1430` `record_check`: a seat whose letter `excluded` leaves out is skipped only when its letter is a
  `--seeds` seed's (`seeds` holds it) or no root's `made` holds the seat; otherwise it is checked as any other
  seat, in the same loop, so the ascending typed order and the first failing seat are unchanged.
- The doc comment of `record_check` (:1404-1409) says the same as the new §14.5 sentences.
- `rootrun.rs:538` `assign_seats` takes `seeds: Option<&SeedSet>` before `network` (its one caller,
  `create.rs:2314`, passes `seed_set.as_ref()`). A record child (`seed: None`) of root n does not make seat
  `i` of letter `l` when a `--seeds` seed with letter `l` (`child_of().is_none()`, non-empty
  `positions()`, as `seed_letters` counts) has a `master_fingerprint()` other than root n's `child l` line's
  `fp`; otherwise `child_key_is` decides as now.
- Nothing else: `child_key_is`, `excluded`, `expected_seats`, `signer_check` and the `--root -` run
  are unchanged. No text in `error.rs` changes.

(Fold r1: the `assign_seats` bullet is the review's I-1 fix. Built: section 7 gives the build's suite run of all three changes.) A one-condition patch of the first bullet's shape was applied in the author's worktree (not committed) to check sections 5 and 7:
with it the RED row passes and the whole workspace suite passes (section 7 gives the counts).

## 5. RED rows

One new test, `ms_rr_record_check_root_made_excluded` in `crates/mr-cli/tests/w1p0_root_record.rs`, the function in
`design/FIX_sec_root_record_check_excluded_seats_rows.rs` appended unchanged (it uses that file's helpers). Run:

    cargo nextest run --locked -p mr-cli -E 'test(/(^|::)ms_rr_record_check_root_made_excluded$/)'

Expected match count: 1.

| Leg | Input (J1 signet, `--root-record` J1's hand-back) | On the base 9956e5923 (run) | After the fix | Mutant it catches |
|---|---|---|---|---|
| 1 | roles `alice=creator:B`, `bob=heir:D`, `ed=executor:D`; forged @1 | exit 0; stdout `root 1 makes seats @0 and @1`; stderr `warning: executor ed's seat @1 (letter D) is grown from root 1: whoever holds root 1's plate can sign as the executor too`. The test fails at leg 1: `assertion left == right failed` `left: Some(0)` `right: Some(1)` (w1p0_root_record.rs:1600) | ST-RR-06 `seat @1 (letter D) is root 1's child D by the hand-back <path>, but the key given for seat @1 is not the hand-back's: the fingerprints match, but the path or the xpub differs. Give each seat of a root's seed the key of the hand-back's record line for that seat`, exit 1, no `card digest:` | the base (exclusions skip root-made seats); the xpub required in `child_key_is` instead (exit 0) |
| 2 | roles `alice=creator:B`, `bob=cosigner:D`; `--accept-grown-cosigner`; forged @1 | exit 0; stdout `root 1 makes seats @0 and @1`; stderr `warning: co-signer bob's seat @1 is grown from root 1 (--accept-grown-cosigner): whoever holds root 1's plate signs for bob too` (probe run) | the same ST-RR-06, exit 1; stderr without `is grown from root 1 (--accept-grown-cosigner)` | a fix for the executor class only; the check placed after `grown_guards` |
| 3 | roles `alice=creator:B`; forged @1 | exit 1, `mr: no kit holds seed D: add it to the role that keeps it, ...` (probe run) | the same ST-RR-06, exit 1; stderr without `no kit holds seed D` | a fix that leaves the no-role class out |
| 4 | leg 1's roles; J1's own @1; key D's block without `record @1` | exit 0 (run, the leg alone: `left: Some(0)` `right: Some(1)`) | ST-RR-06 with `key D's block in the hand-back has no record for seat @1`, exit 1 | a check that skips a root-made excluded seat with no record |
| 5 | leg 1's roles; J1's own @1 | exit 0, `root 1 makes seats @0 and @1`, G6 (passes on the base: REG) | unchanged | a check that refuses every root-made excluded seat, or compares with the wrong record |
| 6 | leg 1's roles; @1 = `own_seed('D', 1, "")`'s record (its own fingerprint) | exit 0, no ST-RR-06, no `root 1 makes seats @0 and @1` (passes on the base: REG) | unchanged | exclusions dropped altogether (every letter with a `child` line checked: ST-RR-06 (a)) |

| 7 | roles `alice=creator:B`, `bob=heir:D`; `--seeds` the words of another seed (`own_seed('D', 1, "")`, fp 2b8e2efe); forged @1 | base: not reached (the row fails at leg 1); with section 4's `record_check` change alone: exit 0 and the test fails at `lacks "root 1 makes seats @0 and @1"` (reviewer run) | exit 0; stdout without `root 1 makes seats @0 and @1`, with `seat @1 (letter D): ms1 plate D`, as the `--root -` run | the carve-out without the map change (a wrong root-made claim at exit 0) |

Legs 4-6 were run on the base on their own (legs 1-3 removed from a copy) to get their base states. The `--seeds`
carve-out is held by the existing `ms_rr_record_check` leg 2 (exit 0 with a changed record at a `--seeds` letter):
the mutant "a `--seeds` letter checked too" (the FOLLOWUPS fix text) fails it, run: `ms_rr_record_check` panicked at w1p0_root_record.rs:994, `left: Some(1)` `right: Some(0)`, while the new row passes. The mutant "exclusions dropped altogether" fails leg 6, run: panicked at w1p0_root_record.rs:1649, `left: Some(1)` `right: Some(0)`, while `ms_rr_record_check` passes.

## 6. Texts

No new or changed printed text, no flag: no WORDING_REVIEW row, no toolkit manual change, no `ci/toolkit-manual.rev`
bump. The refusal is ST-RR-06 as in §15 (`SPEC_mr_sitting.md`, ST-RR-06 row), its `<why>` (b) or (c).

## 7. Tests that change

None but the new row. The build ran the whole patch (section 4's three changes) against the whole workspace
(`cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast`, as CI's `test` job): `Summary [1856.877s] 5314 tests run: 5314 passed (4 slow), 35 skipped`, `ms_rr_record_check` and `ms_rr_record_check_root_made_excluded` among them. (The pre-fold one-condition patch gave the same 5314 passed, 35 skipped.) `ms_rr_record_check` leg 2 and
the J2 record runs (`root_fixtures::j2`, co-signer Dan at a root-made letter, his key equal to the record) pass
unchanged.

## 8. Scope (what this does NOT close)

- A seat of an excluded letter whose key carries another fingerprint than the `child` line's is left out of the
  record check (leg 6) even though the hand-back may hold a `record @<j>` for key `<L>` at that seat. The card does
  not claim it root-made and the shipped `--root -` run accepts the same seat; whether a hand-back's record should
  bind such a seat too is a product point for the sitting spec, not this FIX (proposed FOLLOWUPS line in the
  author report).
- The `--root -` run is unchanged (`signer_check` derives the key, so a non-derived key is never root-made there).
- The `--seeds` carve-out rests on the shipped `--seeds` checks. Run on the base: `--seeds` with root 1's child D
  and a forged @1 is refused (exit 1, the "has seat @1's fingerprint" refusal quoted in section 2). Not run: a
  `--seeds` seed that is not the child but derives @1's xpub with child D's fingerprint written in. The review
  (r1, I-1) ran it: the key is the seed's but the map claimed the seat root-made at exit 0. Closed by the
  `assign_seats` change of section 4 and leg 7: such a seat is the seed's, not root-made.

## 9. After the merge (direct push, not in the PR)

    - [w1-spec-r3p-m1] status=closed@<merge-sha> grade=I kind=funds owner=none filed=2026-11-15 src=design/agent-reports/review-w1-phase0-r3.md#m-1 :: Record check skipped a root-made seat of a K33-excluded letter (co-signer, executor, no-role), so a same-fingerprint key with another path/xpub was minted as root-made at exit 0 (2026-11-23: closed by FIX_sec_root_record_check_excluded_seats; a `--seeds` seed that is not the child keeps its seat, not root-made).

## 10. Build order (one PR)

1. RED commit: append the rows file's function to `w1p0_root_record.rs`; add the §18.2 row, the TRACE row and the
   §14.8 line; run the row (leg 1 fails as in section 5).
2. GREEN commit: the §14.5 sentences and the `record_check` change; the row passes.
3. Phase close (CLAUDE.md "Process gates"): `cargo nextest run --locked`, `cargo test --locked --doc`,
   `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, the doc job,
   `bash ci/repro/vendor-freshness.sh`, `python3 scripts/trace-quote-check.py`, `bash scripts/spec-gate-mr-sitting.sh`,
   and the row by exact name (count 1).

Gate facts the author ran (spec delta of section 3 applied to a copy of the spec, `SPEC=` the copy):
`bash scripts/spec-gate-mr-sitting.sh <copy>` gives `RESULT: PASS (0 misses)` (as on the base). The frozen phase-0
plan gate `scripts/plan-w1-phase0-gate.sh` (in no CI workflow) already fails on the base with 9 MISS lines
(FILTER counts and OWNED ids of a finished phase); with the delta it adds exactly three:
`spec row ms_rr_record_check_root_made_excluded is not in the plan's rows table`, `... is in no TSV owner cell`,
`expected 32 phase-0 rows in the spec, found 33`. The plan is frozen, so these are expected and the build does not
edit `PLAN_w1_phase0.md` or its TSV.
