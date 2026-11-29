# Whole-diff review r1: spec PRs 48 and 49 build (`e56131f..47a39cd`) + toolkit `edf20f0`

Reviewer: independent adversarial execution review (Opus 5.5), 2026-10-05.
Scope: `mnemonic-refugium` `e56131f..47a39cd` (35 files, +2,145/-151) against
`design/SPEC_refugium_mr1.md` §4 status entries "Build readings of PR 44, Q1 to
Q12, the r1 N-4 reading and two texts as built" (L4590, Build impact L4748)
and "Journeys round 5 spec items, errata E55" (L4832, Build impact L4923), the
normative §2 (L5410-5425), §4 (L6619-6624), §5a (L7560-7630, L7710-7725), §5c
(L10705-10725), §6 (L12000-12016), §7 `create` (L13560-13590, L14150-14180),
§7 `current` (L15770-15800), §7 `export` (L16630-16725, L16772-16785,
L16855-16870); the "Spec PR 48/49 build log" in `design/TRACE_mr_v0_1.md`
(L4950-5148); toolkit `mnemonic-toolkit` `edf20f0`
(`docs/manual/src/40-cli-reference/45-mr.md`).

## What was run

- `cargo test --locked --workspace --no-fail-fast` at `47a39cd` (env as
  instructed, no `--release`): **2,744 passed, 0 failed, 31 ignored**.
  (`cargo-nextest` is not installed in this container; plain `cargo test`.)
- Scratch CLI probes (a temporary `crates/mr-cli/tests/zz_review_scratch.rs`,
  deleted afterwards; worktree clean):
  1. `mr create` of `sh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))`,
     `sh(multi(2,@0,@1,@2))`, `sh(wsh(multi(2,@0,@1,@2)))`, `sh(wsh(pk(@0)))`,
     `sh(wsh(or_d(…after(1260000))))` and, as a control, `wsh(multi(2,…))`.
  2. `mr export` of the no-path `tr(NUMS,{…})` card, row `off off`, over
     `--epochs 0..3` and `11..14`.
- Spec-quote check: every TRACE row of the PR 48/49 log was checked by
  script against the spec at `e56131f` (identical at `47a39cd`): every quote
  is on its cited line.
- TRACE counts: each phase row's D+P+W+O+F+V+A equals its Rows, and the
  columns sum to the Total 2,082 (99/531/113/498/221/207/413), recomputed by
  script. The 39 new rows' Kind/Phase deltas match the log's (M3 A+1, M9
  W+1 O+2 A+1, M10a P+1, M11 P+3 W+1 O+2, M12 P+7 W+2 O+8, M13a P+2 W+5 O+1,
  M13b W+1 O+1). The 39 row names equal the 39 `#[test]` fns of the four new
  files plus the 4 in-process rows in `mr-cli/src/main.rs` (`pr48_run` and
  `pr48_export_args` are helpers, not rows). No new name duplicates an
  existing row.
- Regenerated artefacts: `pe__create_height8_out.txt` changes by exactly 8
  lines moved (8 `-`, 8 `+`, identical text; each "slot <s>: the @… path
  opens 6.2 years later than at slot 0 …" moved before that slot's opening
  dates), no address, path, key or height changed; the stderr snapshot is
  untouched. `m10a_refuse_stub_mismatch.json` changes one field, `refusal`,
  "to use them" to "to use it"; nothing else moved.
- Re-pinned rows (`git diff` of the existing test files): every change is the
  stated text ("to use it", the R5-7 and §5c tails with `lacks("stop…")`,
  the typed-letter warning naming seed 1, the footer clause, the mixed head,
  `NoSeating { missing, undecided }`, `stub_advice(verb, n)`, the far line
  first, the `RowScriptSizeP2sh` fixture). No assertion was weakened or
  dropped.

## Funds-safety checks (all pass)

- **P2SH size detection.** `eval.rs` `size_error_kind` maps
  `ScriptContextError::MaxRedeemScriptSizeExceeded` to `ScriptSize::P2sh`;
  checked in `vendor/miniscript/src/miniscript/context.rs:401-405` (Legacy
  `check_global_consensus_validity`, `ms.ext.pk_cost >
  MAX_SCRIPT_ELEMENT_SIZE`), the only raise site; no other legacy size error
  exists. `MaxWitnessScriptSizeExceeded` is also raised for Tap at
  `context.rs:626` (block weight), mapped to `P2wsh`: unreachable in
  practice. `check_member_tree` (`guard.rs:424-428`) returns the size before
  the type error, so the cause is never "not well-typed". The threshold
  search is unchanged (any cause), so slot 1 of the fixture is skipped from
  epoch 3, never 0 (`pr48_p2sh_skip_from_threshold_epoch`).
- **Skip logic.** `count_members` (`export.rs:1898-1918`) now leaves out a
  `no_path_slot`; probe 2 shows those members were already kept out of
  every call by `render_member`'s failure ("skipped: member (e, 1): … a
  key-path-only tr() with an unspendable internal key: it has no spending
  path"), so the change only corrects the "seatings: … descriptors" count
  (now 8 for 4 slot-0 members) and never removes a member that a call held.
  `no_path_member` (`guard.rs:775-788`) is true only when `tree_paths` is
  empty, i.e. a NUMS key-path-only `tr()` (a real internal key is a path);
  the leaf set is structural (row `off` ops), so reading it at epoch 0
  (build reading 5) is sound. `member_descs` (`export.rs:2666-2673`) still
  skips exactly slot refusals, member skips, invalid members and the row
  check's threshold, as before.
- **Q10 line and keep clause.** `range_keep` (`export.rs:1336-1360`) is set
  by a written-form slot refusal, a member-level written-form skip or a
  row-check skip; only no-path rows (a `NoSpendingPath` slot refusal or a
  `no_path_slot`) leave it false, so "keep this card" drops only when every
  skip is a no-path row's, as §7 L16646-16649 requires. The `--next`
  written-form cause carries "(an internal error; keep this card)"
  (`export.rs:1313-1316`). `skipped_kind` is gated on `narrowed`
  (`export.rs:1325`), so a range run never takes the targets' line.
- **Exit codes.** A Q10 empty run returns `Failure::fail` (exit 1) with the
  Q10 head when no seat of any card is missing (`export.rs:1581-1585`), the
  mixed head otherwise (`:1586-1600`); the `--history` and heir-file
  additions follow both (`:1604-1615`). Beside a card with descriptors the
  Q10 card is named on stdout, as a warning and at the heir file's head,
  exit 0 (`pr48_export_q10_range_beside_other_card_named`).
- **Secrets.** No new output, error or `Debug` derive carries seed words,
  xprvs or passphrases: `RowScriptSizeP2sh` holds slot and epoch; the R5-7
  and §5c tails name seed positions only; `MemberAnalysis`/`ScriptSize`
  carry rust-miniscript error text of a synthetic-key script.

## Findings

### Critical

None.

### Important

**I-1 (pre-existing, not introduced by this diff; for the spec thread).**
`create` refuses every bare `sh()` and every `sh(wsh())` template at the
spending-cost self-check, so no card of this release can hold either shape,
and `member` / `member --for-spend` / `address` cannot cost a member of such a
card made elsewhere.
- Evidence: `crates/mr-codec/src/cost.rs:236-244` (`witness_script_wu` adds
  the script only for `Wsh | ShWsh` and nothing for a bare `sh()`'s
  scriptSig), `cost.rs:183-197` (the exact self-check), `cost.rs:400-411`
  (`self_check`, 1-WU tolerance). Probe 1 (this review): `create` of
  `sh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))` exits 1 "mr: spending
  cost self-check: the largest path weighs 596 WU, max_weight_to_satisfy
  gives 708 WU"; `sh(multi(2,@0,@1,@2))` 752 / 1,024; `sh(wsh(pk(@0)))`
  410 / 249; `sh(wsh(multi(2,@0,@1,@2)))` 554 / 393;
  `sh(wsh(or_d(…)))` 478 / 317; the control `wsh(multi(2,@0,@1,@2))` exits 0.
  The build log's own gap (`pr48_member_address_p2sh_refusal`'s positive
  control, `crates/mr-cli/tests/pr48_build.rs:201-221`: `address` at epoch 2
  stops at "the largest path weighs 600 WU, max_weight_to_satisfy gives
  2,536 WU") is the same defect seen from the recovery side.
- Spec: §2 L5573-5574 names `sh(wsh(…))` among the shapes mr cards carry;
  §5a L7489 and L7510 admit `sortedmulti` "as the whole of a `wsh()` or
  `sh()` body"; §5a L7601-7611 and this PR's whole item (2) specify the bare
  `sh()` size rule; §7 *Spending cost* (L14432-14466) describes only the
  P2WSH (witness script) case and says "a mismatch is a bug, never printed
  as a figure".
- Failure scenario: (a) an owner whose md1 wallet is `sh(wsh(…))` (a
  standard nested-segwit multisig) cannot `create` or, by the same path,
  presumably `upgrade` it; the refusal reads as an internal bug. (b) An heir
  holding a bare-`sh()` or `sh(wsh())` mr card from another release or port
  cannot get `member --for-spend`'s recipe or `address` for any member, the
  very members PR 48 (2) teaches `member`/`address` to name. `export` is
  unaffected (it does not cost), so funds remain findable: fail-closed, no
  loss, hence Important rather than Critical. Within this release, PR 48 (2)'s
  P2SH texts are reachable only on a card `create` itself could never mint.
- Fix: a spec ruling first. Either (i) cost bare `sh()` inputs as P2SH (the
  redeem script and its satisfaction in the scriptSig, ×4 WU, the input base
  changing with the scriptSig length) and `sh(wsh())` with its 35-byte
  scriptSig (×4) beside the witness script, then compare in
  `max_weight_to_satisfy()`'s convention, with rows for `sh(multi)`,
  `sh(or_d(…))`, `sh(wsh(pk))` and `sh(wsh(multi))`; or (ii) refuse the
  `sh`-family templates up front at `create`/`upgrade` with a named text and
  say in §7 *Spending cost* that `member`/`address` on such a card print no
  cost. Record it in `design/FOLLOWUPS.md`. Not a gate on this diff.

### Minor

**M-1. `current`'s clamp is keyed on "valid past e_hi", the spec on "at or
past".** `crates/mr-codec/src/current.rs:315` (`if !q.beyond_horizon && last >
hi`). Spec: Build impact L4908-4910 "`current.rs` clamps in its no-epoch branch
only when the slot's last valid epoch is at or past e_hi"; normative §7 L15785
and L15792-15793 "on a slot still valid at e_hi". Build reading 9 (the caller's
"reading 1") reads "ends before e_hi" as "not valid past e_hi".
- Failure scenario: a slot whose last valid epoch equals e_hi (every slot of a
  time card whose horizon reaches the 2038 end of its axis, e_hi being capped
  at the set's last valid epoch by `guard.rs:2235`) refuses `--lead 9999y`
  with "no epoch of slot 0 meets lead 9999y; a lead of at most … still reaches
  epoch 12" where the spec's text answers e_hi with the cap line. Fails safe
  (the refusal is true and names the longest lead; no wrong epoch), and the
  build's reading arguably matches the spec's own rationale ("where the cap
  line would be false"), which is why `m11_current_lead_unmet_longest_lead`
  (`crates/mr-cli/tests/m11_current.rs:315`) keeps its refusal.
- Test naming: `pr49_current_slot_ending_before_ehi_refuses`
  (`crates/mr-cli/tests/pr49_build.rs:342`) tests a slot ending **at** e_hi;
  no new row tests a slot whose last valid epoch is strictly below e_hi.
- Fix: a spec-thread ruling (amend the Build impact and L15785 to "valid
  past e_hi", or change `>` to `>=` and re-pin the m11 row); rename the row
  `…_ending_at_ehi_…` and add one for `last < e_hi` (a card whose slot 1 ends
  before slot 0, as `pr48_export_q10_head_over_invalid_target`'s `shift:+30`
  card).

**M-2. §4 warnings carried in `card.warnings` are neither tagged nor printed
once per card in a multi-card `export`.** `crates/mr-cli/src/export.rs:947-949`
(`for w in &card.warnings { r.warn(w.to_string()); }`, before `card_tag` is
built at `:952-962`) with `Report::warn`'s cross-card dedupe
(`crates/mr-cli/src/common.rs:327-332`). `card.warnings` holds
`Warning::HashFragment` (`crates/mr-codec/src/card.rs:703-704`, 1004), which
is a §4 **P** rule's recovery warning (spec L6756-6764: "A recovery verb reads
such a card and prints 'this card's template has a hash fragment: …'"), and
`Warning::SharedOriginPath` (card.rs:699-701).
- Spec: §4 L6619-6624 "In `export`, which alone reads several cards, each such
  warning in a run of several cards starts 'card <c> [<d8>]: ' … and the same
  text for two cards prints once per card"; Build impact L4795-4797
  "`Report::warn` stops dropping a repeat across cards, dropping one only
  within one card". Build reading 8 ("`Report::warn` is unchanged; the tag
  makes the same text of two cards two texts") holds only for the warnings
  that get the tag (`guard::policy_warnings`), not these.
- Failure scenario: `mr export` of two cards whose templates both carry a
  `sha256` fragment prints the hash-fragment warning once, naming no card;
  the owner cannot tell which card it concerns.
- Fix: route `card.warnings` (at least `HashFragment`; `SharedOriginPath` too,
  whose text is card-specific) through `card_tag` in a run of several cards
  (move the `card_tag` binding above the loop); add a row with two
  hash-fragment cards.

**M-3. Manual lockstep misses PR 48 (12).** Spec Build impact L4823-4824: "the
toolkit manual `45-mr.md` in lockstep for (1), (2), (3), (7) and (9) to (15)".
Toolkit `edf20f0` adds (2), (9), (10), (11) and the PR 49 items, but the
`mr units` section (`45-mr.md` L1066-1125) says nothing of the row-check marks,
neither the P2WSH "its P2WSH script would be over 3,600 bytes, which is not
standard" nor the new "its P2SH script would be over 520 bytes, the most a
spend may push" (grep: no "would be over" in the chapter). Fix: one sentence
in the `mr units` section (and its mention under `decode`).

**M-4. The unneeded `--accept-typed-letter` warning still has a silent case.**
`crates/mr-codec/src/seating.rs:4222-4238` warns only when a given seed checks
the seat (`by_seed`) or the card carries fingerprints; a consent made
unneeded by `--word1` (`word1[i]`, `:4208-4212` takes no consent) or by a
record (`by_record[i]`, `:4166`) on a fingerprint-less card is taken in
silence. Spec §7 `create` L13575-13576: "A consent that nothing in the run
needs is warned of, never taken in silence, and changes nothing", followed by
only the two texts. Pre-existing in kind, but PR 49 (7) rewrote this loop and
its two-text rule leaves the third reason unworded. Fix: a spec-thread text
for "checked by `--word1`" / "by the device record" (or a generic one), and a
row.

**M-5. Build reading 4 names a card "Q10" where its range may hold no valid
member.** `crates/mr-cli/src/export.rs:1339-1343`: a slot with its own refusal
counts as skipped "at each epoch of the range" with no
`ev.member_valid(e, s)` test (the `no_path_slot` arm at `:1344-1346` does test
it). A range whose only members are invalid plus a slot whose row is refused
is then named "no member in epochs … is scanned: each valid one is skipped"
(with no keep clause for a `NoSpendingPath` row), where §7 L16638-16641 keys
the line on "a card whose range holds valid members". Direction is safe (exit
1 either way; a written-form refusal keeps "keep this card"), the text is
not. Fix: test validity for refused slots too where the evaluator can say it,
or record the reading in the spec thread.

### Nit

**N-1.** `pr48_policy_warning_untagged_one_card`'s doc comment
(`crates/mr-cli/tests/pr48_build.rs:629-630`) says it covers `member
--for-spend`; the body runs `export`, `decode` and `verify` only (the TRACE
row correctly says three). Fix the comment or add the `member` call.

**N-2.** `crates/mr-codec/tests/pr48_build.rs:43-53` counts the fixture's
bytes in the `Segwitv0` context; the identical key sizes make the counts
equal, but `Miniscript::<String, Legacy>` would pin the guard row to the
context that raises `MaxRedeemScriptSizeExceeded`.

**N-3.** Rows `pr48_export_p2sh_skip_line_and_heads` (§7 export) and
`pr48_p2sh_no_descriptor_reason` cite L4623, a §4 status-entry line, where the
normative §7 texts are at L16750 and L16766.

**N-4.** RED caveat (as logged): `pr48_export_p2sh_skip_line_and_heads`,
`pr48_member_address_p2sh_refusal`, `pr48_create_p2sh_refusal`,
`pr48_units_decode_size_marks` and the 4 in-process rows were written after
their GREEN, their RED inferred from the library rows. Each asserts the
specific new text and `lacks("well-typed")`/the old head, so they would fail
on the base; acceptable, but a reverted-GREEN run would make the RED
evidence first-hand.

**N-5.** The build log lists 13 readings (the brief speaks of 9); the
caller's "reading 1" (`current`) is the log's reading 9 and "reading 5"
(missing-seat lines choosing the head) is the log's reading 7. Judged: reading
7 is sound, since a Q10 range card has `members + writable = 0`, so
`seatings` returns no choice (`export.rs:2274-2276`) and the fallback
(`unscanned_lines(…, true)`, `:1754-1763`) names exactly the seats nothing
fills, i.e. missing from every seating (§7 L16668-16670), and the set-aside
line alone is filtered out (`seat_lines`, `:1294-1302`); reading 5 is sound
(above); reading 9 is M-1.

## Spec-text conformance (word for word, all match)

P2SH row-check text (`error.rs` `RowScriptSizeP2sh`), cause, §4 warning
ending, no-descriptor <reason> (`guard.rs:851-857`), the mark
(`describe.rs:236-238`); the undecided heads (`export.rs` crate
`mr-codec/src/export.rs:555-567`: "(seats @0, @2 undecided)", "(seat @1
undecided)", "(seat @0 missing; seats @1, @2 undecided)"); the Q10 line and
both empty-run heads; the written-form `--next` cause; the footer clause
(`mr-codec/src/export.rs:649`, = L16863-16867); the card tag on §4's warning
and after "note: " (multi-card only, `runs.len() > 1`); the R5-7 warning
(`sibling.rs:1448`, = L14160-14167, both proof forms) and the §5c line
(`hotrun.rs:967`, = L10715-10719), exit 0, no "stop"; the far path's line
first (`guard.rs:2082-2111`, L12012-12015); "to use it"/"to use them"
(`plates.rs:896-911`, L5418-5420), `upgrade`'s with its funded witness; the
typed-letter warnings (L13575-13580) and the "read as @<j>" note (L13568-13570,
needed consents only, `create` and `upgrade`); the unneeded row-consent
warnings with "at `create`"/"at `upgrade`" (L13581-13587); the `current` cap
line text. Manual `edf20f0` mirrors each of these as built (M-3 aside).

## Tally

C / I / M / N = **0 / 1 / 5 / 5** (I-1 is pre-existing, outside this diff,
routed to the spec thread).

**GREEN** for the diff `e56131f..47a39cd` and toolkit `edf20f0`: no Critical
or Important finding is introduced by it; the Minors are spec-thread readings,
a manual sentence and small text/test fixes. I-1 should be recorded in
FOLLOWUPS and ruled on before any release that advertises `sh()`/`sh(wsh())`
support.
