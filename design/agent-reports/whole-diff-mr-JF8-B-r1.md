C=0 I=0 M=1 N=5

# Whole-diff review: JF8 Part B (spec PR 63 build), round 1

Range: mnemonic-refugium `0a15ce37..415fd056` (RED `706c8fe2`, GREEN `cacacc48`,
Core re-pin `a79e8a20`, docs `17566d44`, report `415fd056`), and toolkit
`85b96273` (`docs/manual/src/40-cli-reference/45-mr.md`). Reviewed read-only in
`/scratch/code/shibboleth/mnemonic-refugium-review-jf8b`, detached at `415fd056`.
The authority is spec §4 "Journeys round 7: the other spec items" (L6760) and its
Build impact (L6928).

## Critical

None.

## Important

None.

## Minor

**M-1. `address` and plain `member` still print the rerun twice on stderr.**
`crates/mr-cli/src/seat.rs:556-560` (`drop_tail` is gated on `SeatVerb::Verify`).
Probe: the owner-heir fixture with no `--network`, seat @1 by its seed, and seat
@0's plate minted on testnet. `mr address … --epoch 1 --slot 0 --index 0
--accept-tip` and `mr member … --epoch 1 --slot 0 --accept-tip` each print
`warning: these plates are for a test network; rerun with …` and then `mr: seat
@0, letter A: no seed and no plate given; plate 1 at m/270028'/1'/0' is this
seat's path on a test network: rerun with …`. The set-aside line is folded
correctly in both.

Spec §7 `--network` (L16004-16006) reads: "where the run prints 'these plates are
for <network>; rerun with `--network …`' (`export` and `verify`), the seat's note
on the same stream drops its … tail". If the parenthesis describes rather than
restricts, these verbs should drop the tail too, since they print the line on the
same stream. The build takes the restrictive reading. The user sees correct
advice twice, which is not a wrong result.

This is already filed honestly as ST-B2 (E58 Part B, FOLLOWUPS
`mr-jf8-b-spec-pr63-thread-items`). One addition for that entry: ST-B2 cites only
`member --for-spend`, but `address` and plain `member` show the same doubling.
No build change is needed before the spec thread rules.

## Nit

**N-1. A TRACE quote cites the wrong lines.** `design/TRACE_mr_v0_1.md:4844`: the
row `jf8_pr63_2_upgrade_mixed_md1_names_each_form` quotes "when the md1 declares
no fingerprint for the seat" at L11338-11339. A whitespace-normalised search puts
the quote at L11340-11341. The other 24 quotes are found inside their cited
ranges.

**N-2. The new `tried` arm in `hot_on_plan` does nothing.**
`crates/mr-codec/src/history.rs:1383-1389`. Its only record-parent caller,
`plan_record`, already sets `plan.tried = rec.tried.clone()` right after the call
(`history.rs:1133`, which predates this diff). A mutant replacing the arm with
`Vec::new()` passes every jf8, jf6_r6, jf10, jf3_export_wrong and m10b_kitnote
row. Errata E58 Part B (`design/SPEC_ERRATA_mr_v0_1.md:12622`) credits this
change with "`hot_on_plan` now carries a record run's tried children". The
behaviour is right; the credit is not. Drop the arm, or reword the erratum.

**N-3. The creator-kit guard in `jf6_s50_13a` is narrower.**
`crates/mr-cli/tests/jf6_items.rs:2676`: `!alice.contains("mk encode --xpub")`
became `!alice.contains("mk encode --xpub tpub")`, because the bag step now
prints the placeholder command. The fixture is testnet, so the guard still holds
here, but it would miss an `xpub…` on a mainnet fixture. Asserting that none of
the creator's own seat-key xpubs appears in an `mk encode` line would be exact.

**N-4. A silent fallback in `sheet_records` would put an xpub in the bag.**
`crates/mr-codec/src/kits.rs:2802`: `rec.strip_suffix(x.as_str()).unwrap_or(&rec)`.
If `as_record` ever spelled the xpub differently from `Xpub`'s `Display`, the
full record would go into the bag text without any error. Today both use the same
`Display`, and the `xpub` mutant (no strip) fails all three `jf8_pr63_3_*` rows,
so the tests catch it. An `expect` or an `Error` would make it fail loudly. This
is privacy only and never gates.

**N-5. `upgrade`'s "has no key" still asks for a bare xpub.**
`crates/mr-cli/src/create/uprun.rs:203-209`: "… give seat @i's xpub". This is
the text class that spec PR 63 (4)(b) fixed in `create`, where a bare xpub given
as asked is refused for want of its origin. The spec names only `create`
(L16526), so this is not a deviation. It is a candidate for the spec thread.

## Verified

- **Spec fidelity, item by item.** Each item matches the spec text in every verb
  and place it names:
  - (2): PATH quoted, and `--privacy-preserving` for keyed seats the md1 gives no
    fingerprint, from `UpgradeMd1::fingerprint`. A mixed md1 gets one clause per
    form (E58 reading 1).
  - (3): one record per seed-filled cold seat, in stored order. Records are
    spelled by `seatkey::as_record` from the kit's own line text, with XPUB in
    place of the xpub. `<j>` is the typed number on `create` and the stored one
    on `upgrade`. The `00000000` parenthesis prints only when a record carries it.
  - (4)(a): the route command and gloss are verbatim in both card forms. (4)(b):
    the text is verbatim.
  - (6): `within_scan_refusal` is used at both former sites. The unit is chosen
    by M, M is rounded up and N down (so they never print equal, since
    got < min_lead), with "none" and the three "less than" forms, and the
    bracket and "(the default)" follow clap's value source.
    `address` and `member` repeat the refusal through `deadline_current_line`.
    The m14 matches on the prefix are unchanged.
  - (9)(a): the fold applies in every verb. The tail drop applies to `export`
    stderr only (seating warnings and stderr copies) and to `verify`. A probe of
    `verify` with a test-network record (not a plate) also drops the tail.
  - (9)(b): `export::given_seed_name` is reused.
  - (10)(a): every `--compromised` card must be given (`history.rs:684`), so the
    "not among the given" branch of `compromised_no_entry` cannot be reached.
  - (10)(b): no name asked, no words, no load, device or merge line. The note
    appears on screen and in the kit notes, and it names a record run's tried
    children.
  - (10)(c): the letter line prints only without `--hot-on`.
  - Items (1), (5), (7) and (8) need no build, as the Build impact says.
- **Wrong-key and wrong-branch soundness.** No refusal condition changed. The
  diff touches refusal text only (`tail()`, `within_scan_refusal`, "has no key").
  The `seating.rs` change only filters which set-aside lines are retained, and
  `deadline_current_line`'s new arm accepts the same refusals as before (the old
  text also began "this slot ends"). Under `--hot-on`, `finish` skips only the
  name question and its `label_secret` check, which applies to the name alone.
  `--hot-on` still refuses compromised cards (`history.rs:1196`). Probes confirm
  the scan refusal still refuses (exit 1) in `current` and `address`, and the
  verify and member seat refusals still refuse.
- **RED.** I rebuilt `706c8fe2` plus GREEN's added mixed row from `git archive`
  in a separate target dir: 25 run, 0 passed, 25 failed. Each fails at its own
  row's assertion. The five `--hot-on` and record rows fail at the device-name
  refusal, as the report says. `9a_member_refusal_keeps_its_tail` fails on its
  fold assertion, because its tail-kept half was already true at base.
- **Mutation probes** (scratch copy, since removed):
  - The letter line printed under `--hot-on` makes
    `10c_hot_on_record_run_has_no_letter_line` fail.
  - Not stripping the xpub fails all three `3_*` rows.
  - Disabling verify's `drop_tail` fails `9a_verify_reruns_once`,
    `jf6_r6_4` and `jf10`.
  - The `tried` mutant survives (N-2).
- **Re-pins.** Each one tightens or follows a spec text change:
  - `jf10`, `jf6_r6_3`, `jf6_r6_4` and `jf3_export_wrong` now also assert that
    the set-aside line is absent and that "rerun with" is counted once.
    `jf6_r6_3` still checks KEEP_NETWORK on the folded note.
  - The Core row `m14_regtest_hot_device_lost` reads X0's index from S1's line
    and adds the absence and note assertions for S2. Its Core spend logic is
    unchanged.
  - The pinned-constants snapshot now holds the fixed prefix.
  - The only weakened guard is N-3.
- **Vectors.** `mr vectors --out` followed by `diff -rq` against
  `crates/mr-codec/tests/vectors`: identical, 438 files.
- **TRACE.** Every phase row's columns sum to its Rows, and the column sums equal
  the Total (2497 / 99 / 893 / 125 / 524 / 226 / 215 / 415), checked by script.
  The 25 TRACE row names equal the 25 `#[test]` fns of `jf8_pr63.rs`. 24 of 25
  quotes lie inside their cited spec lines (N-1).
- **E58 and FOLLOWUPS.** Both match the code apart from N-2. Readings 5 and 7
  (the `--min-lead 4000` substitution, and no heir file in a one-plate refusal)
  are stated plainly. ST-B1, ST-B2 and ST-B3 are honest.
- **Manual (`85b96273`).** Quoted texts match the binary and tests: "has no
  key", the scan refusal example, the route in both forms, the `--from-md1`
  clause, the sheet records, `GIVEN_SEED_1`, the `--hot-on` and letter texts, and
  `member`/`address` keeping the tail. A CommonMark-aware scan of the whole
  chapter, old against new, found no new double-backtick span ending in a
  backtick and no new bare `<x>` outside code.
- **Full suite** (one run, captured): `cargo nextest run --locked`: 3175 run,
  3175 passed, 31 skipped. `cargo clippy --locked --all-targets -- -D warnings`:
  exit 0. The Core rows were not run here (the implementer's 31/31 is taken as
  settled).
- **Cleanup.** The review target dir, the RED and mutant scratch trees, and the
  logs are removed. The worktree is clean at `415fd056`.
