# Section M: `member --for-spend` in card seats (Build impact (13)) and the cross-verb audit

Read `briefs/common.md` first; it binds. You write GREEN step **M**
(plan step 2, the first GREEN step; order M, L, V, O, G, S, H, K, P)
and your rows' RED blocks. **Starting commit: `2abac883`** (the lead's
skeleton). Your worktree: `/scratch/code/shibboleth/mr-j3-sec-M`. RED
range: R100-R199, E100-E199. Files: `M-red.md`, `M-green.md`,
`M-planowned.md`, `M-progress.md`, `M-summary.md` in
`/scratch/code/shibboleth/mr-j3-parts/`. Sections L
(`crates/mr-codec/src/lost.rs`) and V (the new verb in mr-cli) author
in parallel from the same commit: never edit their files. Section K
(wave 2) later edits `handout::destination_rule`: keep your FIND blocks
in `handout.rs` off that function.

## Items

1. **Build impact (13)** (the plan-owned spec text, decided: J3 plan
   must-decide `mr-fold-j3-r4-member-renumbered-paths`, option A+; in
   your worktree's spec, `grep -n '(13) mr-cli `member --for-spend`'
   design/SPEC_refugium_mr1.md`): `member --for-spend`'s
   `handout::spend_path_lines`, `share_text`'s shortfall,
   `handout::single_key_lines_of`, the spend recipe's per-path lines,
   and the heir test `handout::heir_shape` / `heir_shape_hot` (step
   (3)'s <destination>, the heir line), all in card seats on a shape
   k ≥ 1, through Q1's one helper `CardShape::card_seat_map()` (the rule:
   compare in card seats, call the evaluator in local seats, print card
   seats); the `script:` line, the `member @<j> = card @<i>` lines, the
   descriptor and the policy unchanged. Row
   `fj3_member_renumbered_shape_paths` (TRACE section "Fold J, slice
   J3", the plan-owned row, with the heir-test cases on plain
   `--for-spend` runs: the `--compromised` runs skip the heir test,
   measured by the Fable architect). Plain `member` (no `--for-spend`)
   reaches `single_key_lines_of` too (`only = None`): name every golden
   output that changes and re-pin it by name in your RED edits.
2. **The cross-verb audit** (FOLLOWUPS
   `mr-fold-j3-cross-verb-local-seat-audit`, in J3 scope by Brian's
   ruling 2026-10-16): every reader of `member_key_sets`,
   `member_paths`, `member_leaf_paths` and the evaluator's seat
   functions (`min_signers_within` and the like) on shapes k ≥ 1 (and on
   an addendum's shape 0, whose mapping is `shape0_mapping`), across
   mr-codec and mr-cli. The lead's grep at `2abac883` (outside
   `paths.rs`): `address.rs` 1, `create/rootrun.rs` 2, `create.rs` 4,
   `corpus_m9.rs` 1, `current.rs` 2, `describe.rs` 4, `export.rs` 1,
   `guard.rs` 10, `handout.rs` 6, `hot.rs` 1, `kits.rs` 2, `upgrade.rs`
   1; also every reader of a shape's evaluator whose output names seats.
   For each call site: does it compare with card seats or print a seat?
   Does it map? Measure each reachable one on RV (the plan's fixture
   `fj3_common::rv()`) and on SUB (the Opus architect's: RV's shape 0
   and shape 1 `template wsh(or_d(pk(@0),and_v(v:pkh(@2),after(999000))))`,
   `slots none`, `delta-blocks 52560`, roles `alice=creator:B`,
   `bob=heir:C`, `carol=heir:F`; a shape that skips a seat, not
   reordered). The known finding: `export::member_unlocks` labels a
   shape k ≥ 1's member lines in local `@j` (measured on RV by the Opus
   architect: "@0, @1 any time; @2 from height 999,000 (reached); shape
   1" where the card reads @0, @2 any time and @1 from height 999,000).
   Unmeasured: `address`'s `single_key_lines` (`address` refused RV's
   past-deadline epoch 0; find a receivable member, or a fixture that
   reaches it). `create`'s per-shape lines already pass a mapping (move
   them onto the helper only if that changes nothing printed; say so).
   **Every wrong reader becomes a decided fix with a row**: the fix
   through `card_seat_map()`, its row in `M-red.md` (file
   `fj3_member.rs`, homed at M) and in `M-planowned.md` as a TRACE row
   (quote: spec text the fix follows, e.g. §3 *Shapes*' mapping
   sentence, or §7's "seats in the card's numbering"), and the spec and
   FOLLOWUPS text for it in `M-planowned.md`: a Build impact item (14)
   in the status-block entry's list after (13) (the lead appends it
   beside (13)), and its `owed-to-build` line for FOLLOWUPS
   `mr-fold-j3-build`, and the audit entry's disposition line. A reader
   that is right (maps, or never sees a shape k ≥ 1, or prints no seat):
   one line each in your green file's "The audit" table, with its
   evidence (a measurement, or the code that makes it right). The audit
   table is the record the lead quotes; write it in full.

## Code at d7447993 (the architects' citations; re-resolve each at your starting commit)

`crates/mr-cli/src/member.rs` L292-313 (the path list), L330-357
(`signers` built in card seats), L332 (`seeds` from
`seating.seed_seats`, card seats), L344/L364/L371
(`single_key_lines_of`), L615 (`hot_own`, a card seat), L633-645 (the
heir test into `SweepTo`), L130 (`shape_seats`), L156
(`chain::set_evaluator(&cards, 0, shape.index())`);
`crates/mr-codec/src/handout.rs` L480 (`path_verdict`), L515-575
(`spend_path_lines`), L591 (`share_text`), L671-726 (`heir_shape`,
`heir_shape_hot`; `is_disjoint(seeds)` at L702-705), L1174 (the
recipe's per-path lines); `crates/mr-codec/src/export.rs` L923-931
(`member_unlocks`); `crates/mr-cli/src/address.rs` L244
(`single_key_lines`), L125-130 (`address`'s own mapping);
`crates/mr-cli/src/create.rs` L1044-1066 (the per-shape closure). The
J2 build changed none of `member.rs`, `handout.rs`, `export.rs`,
`address.rs` (the lead: `git diff --stat d7447993 cea58b14` lists only
`create.rs` and `kits.rs` of these).

## Measured by the architects (reproduce; your rows pin them)

RV `mr member <RV> --network testnet --shape 1 --epoch 0 --slot 0
--for-spend --compromised <tip>`: with `--seeds "<B>" --keys <@1 plate>
<@2 plate>` today "path @0, @1: your seeds give 1 of the 2 signatures
it needs; the rest: @1; open now"; with C, "the rest: @0", "path @2:
nothing you gave signs it"; with F, "path @2: your seeds sign it; open
now", "warning: key @2 alone spends now". Plain `--for-spend` (no
`--compromised`): C gets "DESTINATION is the address `mr address` gave"
and no heir line; F gets the heir's destination and the heir line
(swapped); B the owner's form. With `--compromised`, `member.rs`
L633-645 skips the heir test (`HeirShape::Unknown`) and prints "a place
the destination rule below names". Plates: each seat's from RV's own
"kit mk1 plate for seat @i" line (`Made::plate(i)`).

## Deferred minors assigned to you

`mr-fold-j3-spec-r4-deferred-minors` M-1 (procedure 2 step 2's "key @I
alone spends" inherits I-2; your fix corrects it: re-grade);
`mr-fold-j3-spec-r3-deferred-minors` M-6.
