# Section M: plan-owned spec, TRACE and FOLLOWUPS text

For the lead's plan-owned commit. Written as a `part_m()` for
`/scratch/code/shibboleth/mr-j3-parts/planowned.py` (it uses that file's
`rep`, `rep_in_entry`, `SPEC`, `TRACE`, `FU`; add `"m": [part_m]` to
`PARTS`, after parts q and f, whose (13) text and RV fixture it anchors
on). Measured by section M: applied to its worktree's design files
(skeleton `2abac883`, parts q and f in place), every anchor found once;
`python3 scripts/trace-quote-check.py` → `4077 rows with a Quote column:
3456 quote spec text, 621 cite none; 192 rows with a quote the spec does
not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries;
0 unparsed` (4064 before: 13 rows added, all quotes found); the suite
unchanged.

What it does:

1. **SPEC**, the status-block entry "Fold J, slice J3": **Build impact
   (14)**, after (13) (anchor: (13)'s last line, "option A+); row
   `fj3_member_renumbered_shape_paths`. **Wire change: no.**"), naming every
   reader *The audit* (M-green) fixes and its rows.
2. **TRACE**, section "Fold J, slice J3": the fixture bullet for SK, RVR and
   OL (after RV's bullet); in *Rows J3 changes*, the J1 guard row
   `fj1_first_card_outputs_gain_only_j1_lines` (its `j3/decode` and
   `j3/export` runs, four lines re-pinned); 13 new rows after
   `fj3_member_renumbered_shape_paths` (Kind O 11, P 2; Phase FJ3). Two
   quote (13) ("and every seat these lines print is a card seat"), eleven
   quote (14) ("every seat a verb prints from the shape's paths, key sets
   or counts is its card seat"). Line column `L10279` (not checked).
3. **FOLLOWUPS**: `mr-fold-j3-build` gains the line **(14)** before
   "Freeze (r4)" (so after the (13) line part f adds); the audit entry
   `mr-fold-j3-cross-verb-local-seat-audit` gets its Disposition and status
   `owed-to-build` (Build impact (14), closed by GREEN M); a new entry
   `mr-fold-j3-audit-unreached-readers` (`deferred-minor`, candidate
   question M-Q3 option A) before `mr-fold-j3-spec-r4-deferred-minors`.

The rows for the lead's `rows.md` (file `fj3_member.rs`, home M, author M):
`fj3_member_renumbered_recipe_lines`, `fj3_member_renumbered_single_key_line`,
`fj3_member_renumbered_cost_lines`, `fj3_member_renumbered_guard_texts`,
`fj3_member_renumbered_member_lines`, `fj3_address_renumbered_single_key_line`,
`fj3_address_renumbered_guard_texts`, `fj3_address_renumbered_member_lines`,
`fj3_decode_renumbered_shape_lines`, `fj3_decode_addendum_seat_lines`,
`fj3_current_renumbered_lines`, `fj3_export_renumbered_member_labels`,
`fj3_create_addendum_shape0_lines`.

```python
def part_m():
    """Section M: Build impact (14) (the cross-verb audit), its TRACE rows and
    fixtures, the re-pinned J1 guard row, and the FOLLOWUPS lines."""
    # ---- SPEC: Build impact (14), after (13)
    rep(SPEC,
        "> option A+); row `fj3_member_renumbered_shape_paths`. **Wire change: no.**\n",
        "> option A+); row `fj3_member_renumbered_shape_paths`;\n"
        "> (14) the same mapping in every other verb that prints or compares a\n"
        "> shape's seats (FOLLOWUPS `mr-fold-j3-cross-verb-local-seat-audit`,\n"
        "> the J3 plan's audit): on a shape k ≥ 1, and on an addendum's shape 0,\n"
        "> whose mapping the addendum writes (§5d), every seat a verb prints\n"
        "> from the shape's paths, key sets or counts is its card seat, by the\n"
        "> shape's mapping (§3 *Shapes*), as `create` already prints a later\n"
        "> shape's lines: `member`'s `drops:`, deadline, cost, guardrail,\n"
        "> far-lock (\"<keys> path opens\") and \"unlocked here\" lines; `address`'s\n"
        "> guardrail, migrating, far-lock, \"unlocked here\" and \"key @i alone\n"
        "> spends\" lines; `decode`'s slot-table and deadline lines and, on an\n"
        "> addendum, its seat fingerprints and origin paths; `current`'s path,\n"
        "> lead-warning and migrating lines; `export`'s member labels\n"
        "> (`export::member_unlocks`); and `create`'s guardrail lines, role\n"
        "> table and cost lines of an addendum's shape 0; `member`'s `script:`\n"
        "> line is unchanged, as (13) says; rows\n"
        "> `fj3_member_renumbered_recipe_lines`,\n"
        "> `fj3_member_renumbered_single_key_line`,\n"
        "> `fj3_member_renumbered_cost_lines`,\n"
        "> `fj3_member_renumbered_guard_texts`,\n"
        "> `fj3_member_renumbered_member_lines`,\n"
        "> `fj3_address_renumbered_single_key_line`,\n"
        "> `fj3_address_renumbered_guard_texts`,\n"
        "> `fj3_address_renumbered_member_lines`,\n"
        "> `fj3_decode_renumbered_shape_lines`,\n"
        "> `fj3_decode_addendum_seat_lines`, `fj3_current_renumbered_lines`,\n"
        "> `fj3_export_renumbered_member_labels`,\n"
        "> `fj3_create_addendum_shape0_lines`. **Wire change: no.**\n")

    # ---- TRACE: fixtures SK, RVR(<rows>, <extra>, <flags>), OL
    fx = (
        "- SK, RVR and OL (the J3 plan's cross-verb audit, FOLLOWUPS\n"
        "  `mr-fold-j3-cross-verb-local-seat-audit`): RV's command with RV's\n"
        "  first block and another shape 1. SK's shape 1 is `template\n"
        "  wsh(or_d(pk(@2),and_v(v:pkh(@0),after(999000))))`, `slots none`,\n"
        "  `delta-blocks 52560` (its own `@0` is card seat @2, which alone\n"
        "  spends now); the fixture asserts `create` prints a line starting\n"
        "  \"shape 1:   the @2 path: \". RVR(<rows>, <extra>, <flags>)'s shape 1\n"
        "  is `template wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),after(999000))))`\n"
        "  (RV's), `slots <file>` with <file> a rows file holding the one line\n"
        "  <rows> (slot 0's row and slot 1's), the lines <extra>, then\n"
        "  `delta-blocks 52560`, and the command ends with <flags>: RVR(off\n"
        "  keep, , --reorder-slot --lockup-slot), RVR(keep shift:-30, ,\n"
        "  --accept-deadline), RVR(add-deadline-height:0 keep, ,\n"
        "  --lockup-slot --lockup-no-window --reorder-slot),\n"
        "  RVR(add-deadline-height:0 open, , the same three), RVR(keep shift:+1,\n"
        "  , ), RVR(keep open, , ) and RVR(keep open, own-wallet 1,\n"
        "  --open-slot). OL's shape 1 is `template\n"
        "  wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),older(52560))))`, `slots\n"
        "  none`. <X's strings> is each one's strings; \"Alice's run\" of X is\n"
        "  `--seeds \"<seed B's words>\" --keys <X's @1 plate> <X's @2 plate>`\n"
        "  with kit alice's `--seat-check` values; \"the three seeds\" is\n"
        "  `--seeds \"<seed B's words>\" \"<seed C's words>\" \"<seed F's\n"
        "  words>\"`.\n")
    rep(TRACE,
        "  plate for seat @0\", \"@1\" and \"@2\" lines print.\n\n**Rows J3 changes**",
        "  plate for seat @0\", \"@1\" and \"@2\" lines print.\n" + fx
        + "\n**Rows J3 changes**")
    # ---- TRACE: the J1 guard row the audit re-pins
    rep(TRACE,
        "`jf6_create_compromised_not_given_names_sibling`.\n\n| Spec §",
        "`jf6_create_compromised_not_given_names_sibling`; and the J1 guard row\n"
        "`fj1_first_card_outputs_gain_only_j1_lines`, whose runs `j3/decode` and\n"
        "`j3/export` name fixture J3's later shapes' seats by their card seats\n"
        "(Build impact (14)): two lines each, re-pinned by the J3 plan's step M\n"
        "(the base line beside the head line it becomes).\n\n| Spec §")
    # ---- TRACE: the rows
    q13 = "\"and every seat these lines print is a card seat\""
    q14 = "\"every seat a verb prints from the shape's paths, key sets or counts is its card seat\""
    st = "| status, \"Fold J, slice J3\" | L10279 | "
    rows = [
        (q13, "(Build impact (13), the spend recipe's per-path lines) RV, the two `--compromised` runs of `fj3_member_renumbered_shape_paths` with seed B and seed C: B's stderr holds, in this order, \"  the @0, @2 path: no lock: the defaults work (your seeds give 1 of the 2 signatures it needs; the rest: @2; build its PSBT here and have the other signers sign it in step (4))\" and \"  the @1 path: `locktime` 999000 (final at the next block once the tip's height is at least it), every input's `sequence` below 0xffffffff (nothing you gave signs it: it needs @1; skip it, or add the keys it needs)\"; C's, in this order, \"  the @1 path: `locktime` 999000 (final at the next block once the tip's height is at least it), every input's `sequence` below 0xffffffff (your seeds sign it)\" and \"  the @0, @2 path: no lock: the defaults work (nothing you gave signs it: it needs @0, @2; skip it, or add the keys it needs)\"", "O", "fj3_member_renumbered_recipe_lines"),
        (q13, "(Build impact (13), `single_key_lines_of` without `--for-spend`) SK, `mr member <SK's strings> --network testnet --shape 1 --epoch 1 --slot 0` with Alice's run of SK and the tip: exit 0; stderr has the line \"warning: key @2 alone spends now\"; no line holds \"key @0 alone spends\"", "O", "fj3_member_renumbered_single_key_line"),
        (q14, "(`member`'s cost lines) RV, `mr member <RV's strings> --network testnet --shape 1 --epoch 1 --slot 0` with Alice's run of RV and the tip: exit 0; stdout has the lines \"shape 1: the @0, @2 path: 104.25 vB; fee at 5 / 20 / 100 sat/vB: 522 / 2,085 / 10,425 sat; sweep of 1 / 5 / 20 UTXOs: 157.75 / 574.75 / 2,138.5 vB\" and \"shape 1: the @1 path: 95.0 vB; fee at 5 / 20 / 100 sat/vB: 475 / 1,900 / 9,500 sat; sweep of 1 / 5 / 20 UTXOs: 148.5 / 528.5 / 1,953.5 vB\" (`create`'s for RV's shape 1); nothing holds \"the @0, @1 path\"", "O", "fj3_member_renumbered_cost_lines"),
        (q14, "(`member`'s hand-out guardrail texts) `mr member <X's strings> --network testnet --shape 1 --epoch 1 --slot 1` with the three seeds and the tip: (1) X = RVR(off keep, , --reorder-slot --lockup-slot): exit 1; stderr holds \"the row removes every path opening before the @1 path at slot 0 (the @0, @2 path): epoch 1, deposit-to-deadline gaps 4,320 to 51,560 blocks\" and \"the @1 path opens at height 1,051,560 (≈ 2031-02-02)\", and nothing holds \"the @0, @1 path\"; (2) the same with `--lockup-slot --reorder-slot`: exit 0; stderr has the lines \"warning: the order of paths is already inverted for a deposit now: the @1 path opens before the @0, @2 path\" and \"warning: the @1 path opens at height 1,051,560 (≈ 2031-02-02)\"; (3) X = RVR(keep shift:-30, , --accept-deadline): exit 1; stderr holds \"slot 1, epoch 1: the @1 path has a lock clamped at its minimum\"; (4) X = RVR(add-deadline-height:0 keep, , --lockup-slot --lockup-no-window --reorder-slot): exit 1; stderr holds \"slot 1, epoch 1: the @0, @2 path does not open --min-lead before the @1 path for a deposit at the tip\" and \"the @0, @2 path opens at height 1,051,560 (≈ 2031-02-02)\"; (5) X = RVR(keep open, , ): exit 1; stderr holds \"the @1 path opens within the short-delay threshold of the deposit, ≈ 2030-03-17: epoch 1\"; (6) X = RVR(keep open, own-wallet 1, --open-slot): exit 0; stderr has the line \"warning: the @1 path opens within the short-delay threshold of the deposit, ≈ 2030-03-17: epoch 1\"", "P", "fj3_member_renumbered_guard_texts"),
        (q14, "(`member`'s member, deadline, far-lock and unlocked-here lines; (13)'s `script:` line unchanged) `mr member <X's strings> --network testnet --shape 1 --epoch E --slot S` with the three seeds and the tip: (1) X = RVR(off keep, , --reorder-slot --lockup-slot), E 1, S 1, with `--lockup-slot --reorder-slot`: exit 0; stdout has the lines \"shape 1: drops: @0, @2\" and \"shape 1: script: wsh(and_v(v:pkh(@2),after(1051560)))\"; (2) X = OL, E 0, S 0: exit 0; stdout has the line \"shape 1: slot 0 at epoch 0: the @1 path: deadline = each UTXO's confirmation + 52,560 blocks (≈ 328 days)\"; (3) X = RVR(keep shift:+1, , ), E 1, S 1: exit 0; stdout has the line \"shape 1: @1 path opens 2031-12-28 (1.8 years)\"; (4) X = RVR(add-deadline-height:0 keep, , --lockup-slot --lockup-no-window --reorder-slot), E 1, S 0: exit 0; stdout has the line \"shape 1: unlocked here: @0, @2; locked at slot 1\"", "O", "fj3_member_renumbered_member_lines"),
        (q14, "(`address`'s single-key line) SK, `mr address <SK's strings> --network testnet --shape 1 --epoch 1 --slot 0 --index 0` with Alice's run of SK and the tip: exit 0; stderr has the line \"warning: key @2 alone spends now\"; no line holds \"key @0 alone spends\"", "O", "fj3_address_renumbered_single_key_line"),
        (q14, "(`address`'s guardrail texts and migrating lines) `mr address <X's strings> --network testnet --shape 1 --epoch 1 --slot 1 --index 0` with the three seeds and the tip: (1) X = RVR(add-deadline-height:0 open, , --lockup-slot --lockup-no-window --reorder-slot): exit 1; stderr holds \"the @1 path opens before the @0, @2 path, which opens first at slot 0: epoch 1, deposit-to-deadline gaps 4,320 to 51,560 blocks\" and \"if you are migrating: this row locked or switched off the path of @0, @2; at slot 0 that path spends: keep these funds off slot 0 by moving them to a row that is not open and keeps the path of @0, @2 locked or `off`\", and nothing holds \"path of @0, @1\"; (2) X = RVR(keep open, own-wallet 1, --open-slot): exit 0; stderr has the line \"warning: the @1 path opens within the short-delay threshold of the deposit, ≈ 2030-03-17: epoch 1\"", "P", "fj3_address_renumbered_guard_texts"),
        (q14, "(`address`'s far-lock and unlocked-here lines) `mr address <X's strings> --network testnet --shape 1 --epoch 1 --slot S --index 0` with the three seeds and the tip: (1) X = RVR(keep shift:+1, , ), S 1: exit 0; stdout has the line \"shape 1: @1 path opens 2031-12-28 (1.8 years)\"; (2) X = RVR(add-deadline-height:0 keep, , --lockup-slot --lockup-no-window --reorder-slot), S 0: exit 0; stdout has the line \"shape 1: unlocked here: @0, @2; locked at slot 1\"", "O", "fj3_address_renumbered_member_lines"),
        (q14, "(`decode`'s slot-table and deadline lines) `mr decode <X's strings> --network testnet`: X = RVR(off keep, , --reorder-slot --lockup-slot): exit 0; stdout has the line \"    drops: @0, @2\" and nothing holds \"drops: @0, @1\"; X = OL: exit 0; stdout has the line \"  slot 0 at epoch 0: the @1 path: deadline = each UTXO's confirmation + 52,560 blocks (≈ 328 days)\" and nothing holds \"the @2 path: deadline\"", "O", "fj3_decode_renumbered_shape_lines"),
        (q14, "(`decode` of an addendum, whose shape 0 writes its mapping) J1's A and N, `mr decode <A's strings> --network testnet --card <N's strings>`: exit 0; stdout has the lines \"seat fingerprints (the Fingerprints TLV): @0 <fpB>, @1 none, @2 none, @3 <fpG>\" (<fpB>, <fpG> the master fingerprints of seed B at seat 0 and seed G at seat 3) and \"seat origin paths: @0 m/270028'/1'/0', @1 m/270028'/1'/1', @2 m/270028'/1'/2', @3 m/270028'/1'/3'\"; nothing holds \"@1 <fpG>\"", "O", "fj3_decode_addendum_seat_lines"),
        (q14, "(`current`'s path line, lead warning and migrating lines) `mr current <X's strings> --network testnet --shape 1` with the tip: X = OL, `--lead 30`: exit 0; stdout has the line \"shape 1: path @1 opens about 328 days after each deposit confirms: spend or refresh each UTXO before then (§7a)\"; X = OL, `--lead 400`: exit 0; stderr has the line \"warning: if this is an heir's path: at slot 0, path @1 opens 328 days after each deposit, before your lead of 400 days: use a to-deadline row (§10) or refresh each UTXO within 328 days\"; X = RVR(add-deadline-height:0 open, , --lockup-slot --lockup-no-window --reorder-slot), `--lead 30 --slot 1`: exit 0; stdout holds \"shape 1: if you are migrating: this row locked or switched off the path of @0, @2; at slot 0 that path spends:\" and nothing holds \"path of @0, @1\"", "O", "fj3_current_renumbered_lines"),
        (q14, "(`export`'s member labels, `export::member_unlocks`; the audit's measured finding) RV, `mr export <RV's strings> --network testnet --seeds \"<seed C's words>\" --keys <RV's @0 plate> <RV's @2 plate> --height H --time T`: exit 0; stdout has the line \"member (0, 0) [card <d8>]: chain 2, change chain 3; @0, @2 any time; @1 from height 999,000 (reached); shape 1 (id <idRV1>)\" (<d8> the first 8 digits of RV's digest, <idRV1> its shape 1's display id); nothing holds \"@0, @1 any time\"", "O", "fj3_export_renumbered_member_labels"),
        (q14, "(`create` of an addendum, whose shape 0 writes its mapping) J1's A (`--addendum-to` N, `wsh(multi(2,@0,@3))`): stdout has the line \"slot 0: the @0, @3 path opens at height 1,000,000 (≈ 2030-03-17)\"; the role-table line starting \"  @1 (typed @1): letter C, \" ends \": on no spending path\", the one starting \"  @3 (typed @3): letter G, \" ends \": with @0\", and the one starting \"  @0 (typed @0): letter B, \" ends \": with @3\"; stdout has the line \"  the @0, @3 path: 96.0 vB; fee at 5 / 20 / 100 sat/vB: 480 / 1,920 / 9,600 sat; sweep of 1 / 5 / 20 UTXOs: 149.5 / 533.5 / 1,973.5 vB\"", "O", "fj3_create_addendum_shape0_lines"),
    ]
    text = "".join(f"{st}{q} | {r} | {k} | FJ3 | {n} | |\n" for q, r, k, n in rows)
    rep(TRACE,
        "| O | FJ3 | fj3_member_renumbered_shape_paths | |\n",
        "| O | FJ3 | fj3_member_renumbered_shape_paths | |\n" + text)

    # ---- FOLLOWUPS: (14)'s owed line, the audit's disposition, the minors
    rep_in_entry(
        "mr-fold-j3-build",
        "  - **Freeze (r4):**",
        "  - **(14)** (added by the J3 plan, the cross-verb audit "
        "`mr-fold-j3-cross-verb-local-seat-audit`): every other verb that prints or compares "
        "a shape's seats, in card seats on a shape k ≥ 1 and on an addendum's shape 0 "
        "(`member`'s `drops:`, deadline, cost, guardrail, far-lock and unlocked-here lines; "
        "`address`'s guardrail, migrating, far-lock, unlocked-here and single-key lines; "
        "`decode`'s slot-table and deadline lines, and an addendum's seat fingerprints and "
        "origin paths; `current`'s path, lead-warning and migrating lines; "
        "`export::member_unlocks`; `create`'s guardrail lines, role table and cost lines of an "
        "addendum's shape 0); the J1 guard row `fj1_first_card_outputs_gain_only_j1_lines` "
        "re-pinned (`j3/decode`, `j3/export`); rows `fj3_member_renumbered_*`, "
        "`fj3_address_renumbered_*`, `fj3_decode_renumbered_shape_lines`, "
        "`fj3_decode_addendum_seat_lines`, `fj3_current_renumbered_lines`, "
        "`fj3_export_renumbered_member_labels`, `fj3_create_addendum_shape0_lines`: "
        "`owed-to-build`.\n"
        "  - **Freeze (r4):**")
    rep_in_entry(
        "mr-fold-j3-cross-verb-local-seat-audit",
        "- **Status:** `open`",
        "- **Disposition** (the J3 plan, step M; its audit table, "
        "`design/PLAN_build_fold-j3.md` step M *The audit*, 46 readers): 24 wrong readers, "
        "each measured, fixed in step M through the shape's mapping "
        "(`CardShape::card_seat_map()` for the comparing readers, `CardShape::in_card_seats` "
        "for finished lines, as `create` maps a later shape's) and pinned by a row; 2 wrong "
        "readers no fixture reaches (`create`'s same-seed lines and its `CostUnsignable` text "
        "on an addendum's shape 0), filed as `mr-fold-j3-audit-unreached-readers`; 2 kept "
        "(`member`'s `script:` line, Build impact (13); `create`'s \"template, in the stored "
        "numbering\" line); 18 right; Build impact (14).\n"
        "- **Status:** `owed-to-build` (Build impact (14))")
    rep(FU,
        "### `mr-fold-j3-spec-r4-deferred-minors` ",
        "### `mr-fold-j3-audit-unreached-readers` — fold J J3 plan: two shape-0 readers on an addendum the audit could not reach\n\n"
        "- **Surfaced:** 2026-10-18, the J3 plan's cross-verb audit (step M; FOLLOWUPS "
        "`mr-fold-j3-cross-verb-local-seat-audit`).\n"
        "- **Where:** `crates/mr-cli/src/create.rs`: `same_seed_quorum(&ev, &shape0_keys)` and "
        "`hot::same_seed_guard(&walk, &shape0_keys, …)` (shape 0's same-seed lines), and "
        "`policy::cost_lines(&ev, …)?`'s `Error::CostUnsignable` text, on an addendum's shape 0.\n"
        "- **What:** both name shape 0's own `@j` where the card seat is meant (read from the "
        "code; no fixture reached either: the first needs two seats of an addendum's shape 0 "
        "with one seed, which a chain refuses for a reused letter; the second a path with no "
        "non-malleable satisfaction that passes the template checks). The second is a refusal "
        "(fails closed).\n"
        "- **Why deferred:** no fixture reaches them, so a fix would have no row (the J3 plan's "
        "candidate question M-Q3).\n"
        "- **Owning phase:** after the J3 build (no phase owns it).\n"
        "- **Status:** `deferred-minor`\n"
        "- **Tier:** `v0.1-nice-to-have`\n\n"
        "### `mr-fold-j3-spec-r4-deferred-minors` ")
```
