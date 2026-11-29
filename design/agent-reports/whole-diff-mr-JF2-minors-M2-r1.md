# Whole-diff review: JF2 Minors batch M2, round 1

Scope: `d4a6d62..5bfb636` (`9f93517` RED, `e1fad82` GREEN, `5bfb636` docs) and
toolkit `c093b37` (`45-mr.md`). Items R2-10, R2-11, R2-12, R2-13, R2-18 ... R2-24
of `FIXLIST-r2.md`, the review r3 leftovers (M-1, N-1, N-2), and E52's batch M2
subsections.

## Gates (one run, captured to `target/tmp/jf2m2-r1.txt`)

- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`: 1,943
  passed, 1 failed, 30 ignored. The one failure is the `mr_codec` doc test, which
  failed only because I had pruned a superseded `libmr_codec-*.rlib` (disk was
  full, "No space left on device" on the first attempt) while the run was in
  flight. Rerun alone: `cargo test --locked -p mr-codec --doc` 1 passed. Net
  1,944 passed, 0 failed, 30 ignored, matching the TRACE batch note.
- `cargo fmt --check`: clean. `cargo clippy --locked --all-targets -- -D warnings`: clean.
- The 16 new rows plus the 3 re-pinned tests (`jf3_export_missing_seat_named`,
  `jf15_member_forspend_partial_signer_named`, `m9_guard_too_many_paths_text`) ran
  and passed by exact name, 19 of 19 (`grep -c '^test <name> ... ok'` = 1 each).
  `jf2_10_row_width_text_singular` is the library row.
- Probes: a temporary test file (removed; `git status` clean) ran the items below.

## Findings

### Critical

None.

### Important

None.

### Minor

**M-1. R2-20 (decision for the owner, not a defect): `export` still seats a
fingerprint-failing seed as a candidate; the only marker is a stderr warning.**
`crates/mr-codec/src/seating.rs` (`fp_candidates` Export branch, warning near
2472-2495) and `Seating::filled_descriptor` (1126-1138).

Verdict on the question asked: leaving `export` to render the candidate under its
own fingerprint is spec-conformant and safe enough, so it is not Critical or
Important.

- Spec §5c L6358-6361 says it in terms: "`export` still tries each seed of that
  letter there as a labelled candidate with a loud warning ... since recovery
  never blocks on a fingerprint". §7's seating count (L1323, E46) counts these
  candidates, and three existing rows pin them. Making `export` refuse would
  remove specified behaviour and the count, and the candidate is the only route
  to a descriptor when a card's declared fingerprint is mistyped. E52 R2-20
  records this as an owner choice with both options.
- The safety defect the journey found (J4 N5: B2's xpub shown under the card's
  `[7e987d63/...]`, a claim about a signer that is not the key's) is fixed.
  Probe (`wsh(multi(2,@0,@1,@2))`, plates for @0 and @1, a wrong seed of letter C):
  exit 0, the third key in every printed descriptor and `importdescriptors` line
  is `[7698a7e5/499h/1h/2h]tpub...` (the candidate seed's own fingerprint), the
  card's `55b5e34b` appears nowhere, and stderr says `warning: seat 2, letter C:
  no given seed has its fingerprint; seed 1 is tried there as a candidate: seed 1
  has fp 7698a7e5, not the card's 55b5e34b: a wrong seed or a wrong passphrase?
  (`export` takes no passphrase)`. `member --for-spend` on the same inputs refuses
  (exit 1), as the journey saw.
- Could it watch the wrong wallet? Yes, in exactly the case the spec accepts: a
  wrong seed or wrong passphrase gives a wallet whose key at @2 is not the real
  one, so a scan finds nothing. That is a false "no funds", not a loss, and the
  warning names both causes. Could it emit a spend recipe that cannot sign?
  `export` emits no spend recipe and no PSBT; it prints watch descriptors and
  `scantxoutset`/`importdescriptors` calls. A signer given a descriptor with the
  candidate's own fingerprint no longer sees a fingerprint that claims another
  master, which is the improvement.
- Residual: the marking is stderr-only. Stdout shows `seat @2: undecided` and the
  member label `2 of @0, @1, @2 any time` with no candidate mark, and the heir
  file carries none. With stderr dropped the user cannot tell a candidate
  descriptor from a confirmed one. Suggest (optional) a stdout note per
  candidate-seated seat. The deviation from the owner's brief (refuse) is
  disclosed in E52 and waits on the owner; I rate it Minor for that reason.

### Nit

**N-1. `m11_golden` snapshots gained a stray `assertion_line:` header** in
`m11_golden__address_open_refused.snap`, `__member_hot_compromised_for_spend.snap`
and `__member_oh_for_spend_slot1.snap` (insta metadata written on re-accept). The
three diffs are otherwise exactly as intended (recipe step (4) text; the open-row
note replacing `override: --accept-deadline`). Harmless; drop the line to keep the
diff to the content.

**N-2. R2-19 prints the missing-seat lines twice on a terminal** (stdout line plus
the `warning:` copy, `export.rs` near 884-890). The fix list asked for it; only
noisy when neither stream is redirected.

**N-3. R2-11 `slot0_path_limit` is silent when `member(0, 0)` is invalid.**
`rows.rs:489-498`: `ev.member(0,0)?.tree()` is `Err` if epoch 0 has an out-of-range
`after()`; the early check then yields to the old late refusal. Structure (so path
count) does not depend on the epoch, so this only means a template with an
invalid epoch 0 and over 4,096 paths keeps the old late behaviour. Not wrong, just
not covered.

**N-4. Recipe step (4) now contains `mr member … --for-spend --as policy`** with a
literal ellipsis; it is prose, not a paste-able command (the runnable-commands gap
is tracked as R2-S5). No heredoc and no `$(...)` anywhere in the new printed text.

## Per-item results

- **R2-11 (hunted hard).** `slot0_path_limit` runs `cost::tree_costs` on
  `Evaluator::member(0,0)` (rows empty) and returns only `TooManyPaths`; every
  other outcome falls through. It is the same call `create` makes later in
  `policy::cost_lines` (`policy.rs:331`) on slot 0 at the first receivable epoch,
  and `member()` shows the tree shape is epoch-independent. Nothing that passed
  before is refused now (`multi(8 of 16)` stays one path and the "8 of @0, ..."
  role-table text; `thresh(8, 15 keys)` under 4,096 sets passes); a `thresh` over
  the limit is refused up front. `jf2_11` and `m9_guard_too_many_paths_text` pass; the
  remedy text names `multi(k, ...)`.
- **R2-24 (hunted hard).** In `handout::checks`, the new branch fires only when the
  deadline refuses, there is no open consent (`--open-slot` or the mark's bit), no
  `--accept-deadline`, not `--for-spend`, and the deadline would NOT refuse with
  open locks excluded. So it is a pure re-labelling of the open lock's own
  refusal. `--accept-deadline` still overrides (falls to `take(...)`), a real
  non-open past lock still refuses with `--accept-deadline` named (the
  excluded-open verdict still refuses), `--for-spend` is unchanged. Spec L8066-8070
  says open locks are excluded where consent was given by `--open-slot`, so
  `--open-slot` alone lifting it is the spec's rule, not a weakening. The
  `m14_regtest` rows that pass `--open-slot --accept-deadline` (lines 1297, 1543,
  1600) still pass through the accept path.
- **R2-21.** The new source needs the card to declare the hot seat's fingerprint,
  the given seed to carry the child letter, and `master_fingerprint() == fp`
  (a declared `00000000` cannot match a real seed). A mis-seat would need a
  32-bit fingerprint collision. Dedup by `same_seed`. The label names the seed
  and the seat. Correct.
- **R2-23.** Both call sites use the same `Quorum::text` the role table uses,
  falling back to `keys_text()`. Probe output: `thresh(2, ...)` of 3 keys gives
  `path 2 of @0, @1, @2` and `2 of @0, @1, @2 any time`; `or_d(multi(2,...), pk(@3))`
  gives `2 of @0, @1, @2 any time; @3 each UTXO's confirmation + 144 blocks`;
  `or_d(pk,pk)` keeps `@0 any time; @1 any time`. The non-uniform "one of A + B or C"
  form exists in `quorum_text` and is the role table's own; I could not build a
  valid miniscript that reaches it in the time available, so that shape is
  checked by reading only.
- **R2-12.** Warning only (`r.warn`), exit 0; spec §5b L5220-5232 keeps the rows.
  Fires only for `--preset classic`; distinct-row templates draw none
  (`jf2_12_classic_distinct_rows_no_warning`). Counts come from the same
  `scan_cost`.
- **R2-10 / R2-13 / R2-18 / R2-22.** Line numbers (not values) and singular/plural
  correct, CRLF counted; R2-13 only for non-`upgrade` and only when the text
  carries the exact remedy suffix; R2-18 text matches the manual; R2-22 matches spec
  §7a L10941-10944.
- **M-1 (`--against` on every seat).** Matrix of 90 runs: templates
  `multi(2,..)`, hot-shaped, owner-heir; `shared_path` off/on; card keyed `[]`/`[0]`
  against md1 keyed `[]`/`[1]`/`[0,1]` (equal pairs skipped); md1 as plain, as
  explicit `OriginPathOverrides` for every seat, and with fingerprints stripped.
  All 60 plain and divergent-override runs exit 0 (no false refusal of the same
  wallet). The 30 refusals are all the fingerprint-stripped form and are the
  pre-existing "cannot be compared" refusals (xpub on one side, no fingerprint on
  the other), not new. The different-path case is refused
  (`jf2_14_against_seat_without_keys_or_fingerprints_compares_path`). Rounds
  fixtures were not separately built (Fx's rounds field needs a construction I
  did not reach); the compare is on `resolved_paths`, which does not read rounds.
- **N-1 (unreachable branch)**: gone; failure there is `md1: <md-codec error>`.
  **N-2 (kids warning)**: kept only for `SeedNotHotParent`/`NoSeedChecked`;
  `jf2_6` passes. One consequence: a hot-parent warning is now also dropped from
  refusals of other kinds; intended.
- **Filled-descriptor change beyond candidates.** `filled_descriptor` now replaces a
  declared fingerprint by the seed's own wherever a `Filler::Seed` seats it,
  including a declared `00000000`. Scripts and addresses do not depend on it, all
  goldens pass, but a `member`/`address` descriptor for such a seat will print the
  real fingerprint instead of zeros. More accurate; noting it as a behaviour change
  that the E52 text describes only for candidates.
- **Hygiene.** No secret echo (new text carries letters, positions, fingerprints,
  origin paths, line numbers; all public under E47). Exit codes unchanged (refusals
  1, usage 2). New tests use no `cfg(unix)`-only helpers and count CRLF.
  `m14_regtest.rs` `#[ignore]`d rows: the changed texts (arity, recipe step 4,
  missing-seat remedy, open-row refusal) are not asserted there; only the accept
  flags, which still work. TRACE rows exist by exact name for all 16, and the
  batch note's counts match the run. The toolkit manual (`45-mr.md`, `c093b37`)
  matches the code for every item above.

## Verdict

**GREEN: 0 Critical / 0 Important / 1 Minor / 4 Nit** (1,944 passed, 0 failed, 30
ignored after one doc-test rerun explained above; 19 of 19 named rows; fmt and
clippy clean). Open for the owner: whether `export` should refuse the R2-20
candidate (Minor M-1).
