# Section M audit: shape-local `@j` printed or compared as card seats (base 2abac883)

Scope: every printer/comparer that reads a shape's evaluator on a shape k >= 1, or on an
addendum's shape 0 (written `shape0_mapping`). Source read from `git archive 2abac883`
(the worktree `/scratch/code/shibboleth/mr-j3-sec-M` is being edited; nothing in it was
touched). Every measurement used the base binary
`/tmp/claude-1000/-scratch-code-shibboleth-mnemonic-refugium/7e228add-f330-4d36-b02d-b54028dbeab1/scratchpad/audit/bin/mr`.

Fixtures, shapes and rows files, create outputs and every measured output are copied to
`/scratch/code/shibboleth/mr-j3-parts/M-audit-fixtures/` (`<NAME>.card` = card strings,
`<NAME>.shapes`, `<NAME>-create.txt`, `out-*.txt`, `dec-*.txt`). The shapes files there
reference the rows files in that same folder.

Counts: 20 RIGHT rows, 20 WRONG rows measured, 2 WRONG rows static only (not measured).
The known WRONG sites in the brief were not re-measured. They are listed in section 4
only where an addendum case extends them.

## 1. Table

Line numbers are at 2abac883. "k>=1" means a shape k >= 1. "add0" means an addendum's
shape 0 with a non-identity `shape0_mapping`.

| # | site (file, function, line) | verbs reaching it with k>=1 / add0 | names or compares a seat? | verdict | evidence |
|---|---|---|---|---|---|
| W1 | `mr-codec/src/describe.rs` `member_lines`, its `drops:` line (L713-722, via `dropped_keys` L531) | `member` (member.rs L177), plain and `--for-spend`; k>=1 and add0 | prints the keys the row drops, in local `@j` | **WRONG** | R-offkeep: `shape 1: drops: @0, @1` (card: `@0, @2`). R-keepoff: `shape 1: drops: @2` (card `@1`). AD (add0): `drops: @2` (card `@1`). `create` prints `drops: @0, @2` for R-offkeep. |
| W2 | `describe.rs` `member_lines`, its `script:` line (L669) | `member`, k>=1, when the row drops a key | prints `m.script` in the shape's local `@j`. That is neither card seats nor the member's own numbering, which is what the `member @j = card @i` lines explain | **WRONG** (the spec thread should confirm this reading) | R-offkeep slot 1: `shape 1: script: wsh(and_v(v:pkh(@2),after(1051560)))`, followed by `shape 1: member @0 = card @1`. In member numbering it would read `pkh(@0)`. When no key is dropped, local numbering equals member numbering (RV slot 0). |
| W3 | `describe.rs` `slot_lines`, its `drops:` line (L488-500) | `decode` (decode.rs L253) on k>=1 and add0. `create` (policy.rs L280) maps it for k>=1 but not for add0 (W18) | prints the dropped keys in local `@j` | **WRONG** | R-offkeep `decode`: `    drops: @0, @1` under shape 1, slot 1 (card `@0, @2`). AD `decode`: `    drops: @2` (card `@1`). |
| W4 | `describe.rs` `deadline_lines`, its relative-lock line (L586-597) | `member` (L196), `decode` (L291); k>=1 and add0 | `the {keys} path: deadline = …` in local `@j` | **WRONG** | OL `member --shape 1`: `shape 1: slot 0 at epoch 0: the @2 path: deadline = each UTXO's confirmation + 52,560 blocks (≈ 328 days)` (card `@1`). OL `decode`: the same line, `the @2 path`. AD `member` and `decode`: `the @2 path` (card `@1`). |
| W5 | `mr-codec/src/guard.rs` `clamped_verdict` (L1351) | `member` and `address`, through `handout::checks` (L104) | refusal and override lines `the {keys} path has a lock clamped` and `spendable immediately by {keys}` | **WRONG** | R-shiftm30 `member --shape 1 --slot 1`: `slot 1, epoch 1: the @2 path has a lock clamped at its minimum`. With `--accept-clamped`: `warning: spendable immediately by @2`. Card seat is `@1` in both. |
| W6 | `guard.rs` `reorder_at` (L1492), `reorder_handout` (L1738), `inversion_lines` (L3836), `at_tip_line` (L1788) | `member` and `address` at s>0, through `checks` (L109) | path keys in the refusal, the warning and the override-first line | **WRONG** | R-offkeep `member`: `the row removes every path opening before the @2 path at slot 0 (the @0, @1 path): epoch 1, deposit-to-deadline gaps 4,320 to 51,560 blocks` (`create` prints `before the @1 path at slot 0 (the @0, @2 path)`). With `--reorder-slot`: `warning: the order of paths is already inverted for a deposit now: the @2 path opens before the @0, @1 path`. R-addopen `address`: `the @2 path opens before the @0, @1 path, which opens first at slot 0: epoch 1, …` |
| W7 | `guard.rs` `opening_lines` (L1817) | `member` and `address`, through the lock-up verdict in `checks` (L114) | `the {keys} path opens at …` | **WRONG** | R-add0 `member --slot 1`: `the @0, @1 path opens at height 1,051,560 (≈ 2031-02-02)` and `the @2 path opens at height 1,051,560 (≈ 2031-02-02)` (card `@0, @2` / `@1`). R-offkeep: `the @2 path opens at height 1,051,560 (≈ 2031-02-02)`. |
| W8 | `guard.rs` `lockup_window` (L1901) and the window line `handout.rs` `checks` L126-134 | `member` and `address` | `the {earliest} path does not open --min-lead before the {other} path` | **WRONG** | R-add0 `member`: `slot 1, epoch 1: the @0, @1 path does not open --min-lead before the @2 path for a deposit at the tip` (card: `the @0, @2 path … before the @1 path`). |
| W9 | `guard.rs` `open_test` (L3678) and `open_lines` (L3788), via `open_handout` (L1315) | `member` and `address` | `the {keys} path opens within the short-delay threshold …` | **WRONG** | R-open `member --shape 1 --slot 1`: `the @2 path opens within the short-delay threshold of the deposit, ≈ 2030-03-17: epoch 1`. R-open-create prints `the @1 path opens within …` for the same card. Also seen in R-addopen `address` and R-shiftm30 `member`. |
| W10 | `guard.rs` `early_lines` (L3740), on a marked row with consent | `member` and `address` | the same path text | **WRONG** | R-openw `member --shape 1 --slot 1`: `warning: the @2 path opens within the short-delay threshold of the deposit, ≈ 2030-03-17: epoch 1` (card `@1`). |
| W11 | `guard.rs` `unlocked_here_lines` (L2733), via `unlocked_paths` (L3426) | `member` (L270), `address` (L239), at slot 0 | `unlocked here: {keys}` | **WRONG** | R-add0 `member` and `address`, `--shape 1 --slot 0`: `shape 1: unlocked here: @0, @1; locked at slot 1` (card `@0, @2`; `create` warns `the @0, @2 path has no lock at slot 0 …`). |
| W12 | `handout.rs` `path_opens_lines` (L428) | `member` (L263), `address` (L232) | `{keys} path opens <date>` | **WRONG** | R-shift1 `member` and `address`, `--shape 1 --slot 1`: `shape 1: @2 path opens 2031-12-28 (1.8 years)` (card `@1`). |
| W13 | `handout.rs` `single_key_lines` (L364), as `address` calls it (L244) | `address`, k>=1 | `key @x alone spends …`, and on `tr()` also `(seat @x of the card; …)` | **WRONG** | KA `address --shape 1 --epoch 1 --slot 0 --index 0`: `warning: key @0 alone spends now` (card `@2`). TR `address --shape 1`: `warning: key @0 alone spends now (seat @0 of the card; the policy's key numbers differ: `mr member --as policy` prints the map of policy keys)` (card `@2`). The `member` call site is known. |
| W14 | `handout.rs` `locked_here` (L1640) and `migrating_lines` (L1718) | `address` (L205, on the open refusal); `current` (current.rs L264, open row) | `the path of {k}` and `none of {k} fills a seat` | **WRONG** | R-addopen `address --shape 1 --epoch 1 --slot 1`: `if you are migrating: this row locked or switched off the path of @0, @1; at slot 0 that path spends: … or to a card on which none of @0, @1 fills a seat; …` (card `@0, @2`). `current --shape 1 --slot 1` prints the same, with the prefix `shape 1: `. |
| W15 | `mr-codec/src/current.rs` `older_lines` (L496) | `current`, k>=1 and add0 | `path {keys} opens about N …` and the lead warning | **WRONG** | OL `current --shape 1 --lead 30`: `shape 1: path @2 opens about 328 days after each deposit confirms: spend or refresh each UTXO before then (§7a)`. With `--lead 400`: `warning: if this is an heir's path: at slot 0, path @2 opens 328 days after each deposit, before your lead of 400 days: …`. AD `current`: `path @2 opens about 328 days …`. Card seat is `@1` in each. |
| W16 | `mr-codec/src/cost.rs` `cost_lines` (L514), via `create.rs` `policy::cost_lines(&ev, …)` (L2840), shape 0 | `create` on an addendum (add0) | cost lines `the {keys} path:` | **WRONG** | A-create: `  the @0, @1 path: 96.0 vB; …` (card `@0, @3`). AD-create: `  the @0, @1 path: 104.25 vB; …` and `  the @2 path: 95.0 vB; …` (card `@0, @3` and `@1`). For k>=1, `create` maps these lines (L2849-2858), so that case is RIGHT. |
| W17 | `mr-cli/src/create.rs` `role_table` (L1041); shape 0 gets the map `None` (L1053) | `create` on an addendum | compares each card seat `i` with shape 0's local keys, then names the other keys | **WRONG** | A-create: `  @1 (typed @1): letter C, …: with @0` and `  @3 (typed @3): letter G, …: on no spending path`. The card is `wsh(multi(2,@0,@3))`, so C should read "on no spending path" and G "with @0". AD-create: `  @2 (typed @2): letter F, fingerprint c022b94b, …: alone after `older(52560)``. F is in no shape of AD; C (`@1`) should hold that entry, and `@3` should read "with @0". |
| W18 | `create.rs` `policy::guards(&ev, …)` (L2802) for shape 0: every line and refusal it returns is unmapped | `create` on an addendum | opening lines, op lines, `drops:`, and every verdict text that names keys | **WRONG** | AD-create: `slot 0: the @0, @1 path opens at height 1,000,000 (≈ 2030-03-17)` (card `@0, @3`); `slot 0: the @2 path opens at height 1,052,560 …` (card `@1`); `slot 1: off: unit 1 = `and_v(v:pkh(@2),older(52560))`` (card `pkh(@1)`); `  drops: @2` (card `@1`). A-create: `slot 0: the @0, @1 path opens at height 1,000,000 (≈ 2030-03-17)` (card `@0, @3`). |
| W19 | `mr-cli/src/decode.rs` `fingerprints_line` (L202, called L151) and the origin-path line (L154-170) on a one-shape card | `decode` on a one-shape addendum | reads shape 0's TLVs, which are indexed by local `@j`, and prints them as `@i` | **WRONG** | AD `decode --card N`: `seat fingerprints (the Fingerprints TLV): @0 8d8cd58a, @1 2a3ed0c9, @2 b5120337, @3 none`. 2a3ed0c9 is G (card `@3`) and b5120337 is C (card `@1`). Also `seat origin paths: @0 m/270028'/1'/0', @1 m/270028'/1'/3', @2 m/270028'/1'/1'`, where card `@1`'s path is `/1'`. The `shape_count() > 1` branch (L141-150, `card_seats()`) is the card-seat form. |
| W20 | `create.rs` L2129 `template, in the stored numbering: …` | `create` on an addendum | prints the stored (local) template with no `stored @i = typed @j` map | **WRONG** (the label says "stored numbering"; the spec thread should confirm) | A-create: `template, in the stored numbering: wsh(multi(2,@0,@1))`. The kit notes print `template wsh(multi(2,@0,@3))`. AD-create: `… wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),older(52560))))`. |
| U1 | `create.rs` `same_seed_quorum(&ev, &shape0_keys)` (L3592, fn L1154) and `hot::same_seed_guard(&walk, &shape0_keys, …)` (L3591, hot.rs L551) | `create` on an addendum | `seats @a and @b hold one seed …` uses shape 0's local `@j`; k>=1 is mapped (L3602-3622), add0 is not | **WRONG** (static only) | No line maps these lines for shape 0, although `shape0_keys` is in local order (L3587-3590). Not measured: see section 3. |
| U2 | `create.rs` `policy::cost_lines(mev, …)?` (L2849) and `(&ev, …)?` (L2840), their error path | `create`, k>=1 and add0 | `Error::CostUnsignable { path: path_text(p) }` (cost.rs L146, L456) names the path in local `@j` | **WRONG** (static only) | The `?` returns the error before the `in_card_seats` map (L2853-2856) applies. The message mapping at L2829 covers `policy::guards` only. Not measured: see section 3. |
| R1 | `guard.rs` `deadline_verdict` (L2201) | `member`, `address`, `create` | names no seat (heights and times only) | RIGHT | L2223-2262 format `deadline: height …` with no keys. |
| R2 | `guard.rs` `safe_gap_days` (L1943) | create (window verdict) | names no seat (day count) | RIGHT | L1952-1961 |
| R3 | `guard.rs` `far_delays` (L2081) and `far_lock_verdict` (L2152) | only `create` (policy.rs L155) and `upgrade` (md1, one identity shape) | keys local | RIGHT | `create` maps the k>=1 lines (L2829-2834). add0 is covered by W18. |
| R4 | `guard.rs` `open_verdict` (L1259), `reorder_verdict`, `lockup_verdict`, `lockup_window_verdict` (L1964), `unlocked_path_warning` (L2711) | only `create` | keys local | RIGHT for k>=1 (add0 is W18) | R-add0-create: `slot 1, epochs 1-23: the @0, @2 path opens 0 blocks before the @1 path, less than --min-lead`. R-offkeep-create refusal: `before the @1 path at slot 0 (the @0, @2 path)`. |
| R5 | `guard.rs` `hot_cold_guard_card` (L3902) | `create` | compares card seats | RIGHT | `card(x)` maps every seat (L3940, L3960). `create` passes `shape0_seats` for an addendum (L3674). |
| R6 | `guard.rs` `policy_warnings` (L699), `row_check` (L460), `is_lockup` (L1806), `unneeded_consent_warning` (L1379), `bare_sh_slot` | decode, verify, export, member, address | names no seat (slot numbers, error kinds, typing-text errors) | RIGHT | L713-747, L1381-1406 |
| R7 | `handout.rs` `row_paths_line` (L1326), `shape_summary_line` (L1367) | `address` (`--compromised`, summary) | names letters, which `address.rs` `shape_letters` (L331) supplies in local order | RIGHT (known) | RV `address --shape 1`: `B, F` / `C`. KA: `spending paths at (1, 0): F now; B after height 1,051,560`. |
| R8 | `handout.rs` `deadline_current_line` (L226), `window_closes` (L316) | member, address | names no seat | RIGHT | |
| R9 | `current.rs` `member_locks` (L176), `has_moving_lock` (L206), `migration_line` (L576) | `current` | names no seat (locks only) | RIGHT | |
| R10 | `hot.rs` `hot_cold_guard` (L716) | `create`, one-shape card only | identity | RIGHT | Guarded by create.rs L3671: `more.is_empty() && shape0_seats.len() == seat_keys.len()`. |
| R11 | `hot.rs` `hot_open_slot_warnings` (L822) and `create.rs` `hot_slot_lines` (L3690) | `create` | compares the hot seat with path keys; its lines name no seat | RIGHT | k>=1 passes local `j` (L3692). `h < n0` means shape 0 on a non-addendum card. An addendum has no hot seat (chainrun.rs L836, L874). |
| R12 | `kits.rs` `survivable` (L1614), `spends_today` (L1747), `spending_seats` (L1783), `slot0_opening` (L2654), `run_lines` (L4357), `hot_parent_warnings` (L4716), `no_cold_owner_key` (L4766) | `create` kits | map through `View::local` (L631), `View::card` (L644) and `in_card`; `views()` (L1157) gives shape 0 its `shape0_map` | RIGHT (known) | AD kit: `member (0, 0), the first receivable at this run's tip: @0, @3 any time; @1 each UTXO's confirmation + 52,560 blocks`. TR kit: `@2 any time`. |
| R13 | `mr-codec/src/upgrade.rs` `sweep_00` (L757) | `upgrade` (md1, one identity shape) | names no seat | RIGHT | |
| R14 | `mr-codec/src/corpus_m9.rs` L327, L399, L413 | none (corpus) | evaluators built from bare templates, never from a shape | RIGHT | |
| R15 | `mr-codec/src/export.rs` `seats_text` (L530); `mr-cli/src/export.rs` per-shape block (L3078-3122) | `export` | seating's missing seats are card seats; row notes name no seat; `filled_shape_descriptor(…, &shape.seats())` | RIGHT (`member_unlocks` is known WRONG) | AD `export`: `seat @2 (letter F, …) is missing`, a card seat. |
| R16 | `mr-cli/src/address.rs` `--compromised` branch (L117-151) | `address --compromised` | maps the hot seat to local `j` (L124-130) and uses local-order letters | RIGHT | |
| R17 | `mr-cli/src/create/rootrun.rs` (L746-790) | `create --root` | passes `local` (L756-762) to `min_signers_within` and prints `sh.mapping` card seats (L771-774) | RIGHT | k>=1 is right. Shape 0 gets `mapping: (0..n0)` (create.rs L4640), which would be wrong on an addendum, but `--root` with `--addendum-to` is refused (AT21, rootrun.rs L114-118). |
| R18 | `create.rs` k>=1: `role_table` map (L1055-1066), `same_seed_quorum(mev, &local)` (L3622), `policy::guards(mev)` map (L2829-2834), cost map (L2849-2858), `hot_open_slot_warnings` map (L3692-3695) | `create` | mapped | RIGHT (known) | RV-create: `shape 1:   the @0, @2 path`. R-offkeep-create: `drops: @0, @2`. |
| R19 | `verify.rs` `shapes_using` (L1045), `at11_lines` (L1092); `chain.rs` L598, L871; `common.rs` L749, L2402; `history.rs` L335-346; `seating.rs` `not_in_member` (L1385) | verify, chain checks, member | compare card seats with `shape.seats()`, or run the hot-seat test at the local `j` | RIGHT | AD `verify`: `seat @3 (letter G): sits in shape 0`. |
| R20 | `member.rs` key map (L184-195) and `--as policy` notes (L413-490); `decode.rs`/`units.rs` template and unit lines (`in_card_seats`) | member, decode, units | mapped (`shape_seats`, `p.card`, `in_card_seats`) | RIGHT | R-offkeep: `shape 1: member @0 = card @1`. AD `decode`: `template: wsh(or_d(multi(2,@0,@3),and_v(v:pkh(@1),older(52560))))`. |

## 2. WRONG sites: fixtures, commands, measured and card-seat lines

### Base create command (every fixture except AD)

Each fixture is created with:

```
printf "Alice's phone\n" | mr create --network testnet --shapes <NAME>.shapes --seat-map B,C,F \
  --keys "@0=[8d8cd58a/270028'/1'/0']tpubDCSyV8fcd1oNEcJw79V5UU7W7FfDM23aWhfGsthryftxeZ2A8eqwpNAAzqSHhNr83JRh68uHnK9tDyz478dHvFyznU8LLcqV7DfAWZAVws1" \
         "@1=[b5120337/270028'/1'/1']tpubDDKMwTpNqYzfHV271noH82yY8fkqz983LgMDiPKaj5h8j27Cp4FWMqUB9jVjiazmfQPDpkeCqwwKmVULYyCt8tgVHXVtHuhUp4Zv6cR22fZ" \
         "@2=[c022b94b/270028'/1'/2']tpubDD9J1vgS3pD7T2YYbEG4FFR5SmQQCCuTVPrV95S6qo1YNzoURb6FqnLq9CNHf3TgBXwEBcX7VsvHJXwAA7ug12QmeKyxsC489BVYnaKJmX2" \
  --role alice=creator:B --role bob=heir:C --role carol=heir:F --hot-cold-seed \
  --no-other-cards-on-these-paths --height 1000000 --time 1900000000 [EXTRA]
```

Every fixture's block 0 is RV's shape 0:
`template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))` / `slots none` / `delta-blocks 52560`.

The table below gives block 1. `R` stands for `wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),after(999000))))`, RV's shape 1. Its local `@0, @1, @2` are card `@0, @2, @1`.

| fixture | block 1 | rows file | EXTRA |
|---|---|---|---|
| KA | `template wsh(or_d(pk(@2),and_v(v:pkh(@0),after(999000))))`, `slots none`, `delta-blocks 52560` (local @0 = card @2) | none | the roles are replaced by `--role alice=creator:B,F --role bob=heir:C` |
| OL | `template wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),older(52560))))`, `slots none`, no delta | none | none |
| R-offkeep | `R`, `slots rows-offkeep.txt`, `delta-blocks 52560` | `off keep` | `--reorder-slot --lockup-slot` |
| R-keepoff | `R`, `slots rows-keepoff.txt` | `keep off` | none |
| R-add0 | `R`, `slots rows-add0.txt` | `add-deadline-height:0 keep` | `--lockup-slot --lockup-no-window --reorder-slot` |
| R-addopen | `R`, `slots rows-addopen.txt` | `add-deadline-height:0 open` | `--lockup-slot --lockup-no-window --reorder-slot` |
| R-shift1 | `R`, `slots rows-shift1.txt` | `keep shift:+1` | none |
| R-shiftm30 | `R`, `slots rows-shiftm30.txt` | `keep shift:-30` | `--accept-deadline` |
| R-open | `R`, `slots rows-open.txt` | `keep open` | none |
| R-openw | `R`, `slots rows-open.txt`, `own-wallet 1` | `keep open` | `--open-slot` |
| TR | `template tr(@2,and_v(v:multi_a(2,@0,@1),after(999000)))`, `slots none`, `delta-blocks 52560` (local @0 = card @2) | none | the roles are replaced by `--role alice=creator:B,F --role bob=heir:C` |

**AD** (an addendum of N; its shape 0 mapping is local `@0, @1, @2` = card `@0, @3, @1`):

```
printf "Alice's phone\n" | mr create --network testnet --addendum-to "<N strings>" --no-other-addenda \
  --shapes AD.shapes --word1 @3=have --keys "@0=[8d8cd58a/…]…" "@1=[b5120337/…]…" \
  "@3=[2a3ed0c9/270028'/1'/3']tpubDDph5qffE6cweGfhTzhVbQiUtvgniirkXjEQcF1Yb2iEGnxhR1k4tguXpDxJj5mcC6AUHco8C1G6TGZ99hHoUVvycDGpDG8QJ11Mp8Kgpwu" \
  --role alice=creator:B --role bob=heir:C --role carol=cosigner:F --role dan=cosigner:G \
  --no-other-cards-on-these-paths --height 1000000 --time 1900000000
```

`AD.shapes` contains `template wsh(or_d(multi(2,@0,@3),and_v(v:pkh(@1),older(52560))))` and `slots rows-keepoff.txt`. The N strings are in `fixtures-addenda.txt`. The `@0` and `@1` records are the ones above. The AD card and the A card come from that file and from `AD.card`.

### Card strings

- KA `mr1ld5qmqsqzs3rz7g65xyqghj9u34gvgqpzqzzf040veqpqggqpsfs2ye5hdsqre7g3vdqvdn65uv5y mr1ld5qmqstq9uy3kxdtzk63yqehyppqqxpxpgnxjakqq08evqhsnqz9w2tcmrx43gqd3ggmpf884jz9`
- OL `mr1lzg6yqsqzs3rz7g65xyqghsyyqpqpq3pyh6hkvspqggqpsfs2ye5hdsqre7tq9uy3kyvjea7awyty8sv mr1lzg6yqsv6k9d4zgpnwgyzqqvzvpsgg5e5h8qqqrx4qzlxyd3n2c5uqg4efwk5fqxdcquyxnmhe4v83hm`
- R-offkeep `mr1l0y67qsqzs39z7g65xyqghjpu34gvgxqyqyzyyjl27ejqpqggqpsfs2ye5hdsqre7tq9uy8hca7f9rq26de mr1l0y67qs2xce4v2m2ysrxusgyqqcycrqs3fnfwdsqre7tq97vgmrx43fcq3tjjadgjqvmspgnt0h9g3kcls`
- R-keepoff `mr1lzdjqqsqzs39z7g65xyqghjpu34gvg9qyqyzyyjl27ejqpqggqpsfs2ye5hdsqre7tq9uy3wc5xy8c7x25r mr1lzdjqqs2xce4v2m2ysrxusgyqqcycrqs3fnfwdsqre7tq97vgmrx43fcq3tjjadgjqvmsd80vfzdkwsgm0`
- R-add0 `mr1lchlaqsqzs39z7g65xyqghjpu34gvgxsqgqgygf974anypqggqpsfs2ye5hdsqre7tq9uy0tfvj702gs5nj mr1lchlaqs2xce4v2m2ysrxusgyqqcycrqs3fnfwdsqre7tq97vgmrx43fcq3tjjadgjqvmsep0ds32ymklve`
- R-addopen `mr1lgwz7qsqzs39z7g65xyqghjpu34gvg8spgsqsgsjtatmxgpqggqpsfs2ye5hdsqre7tq9ue3dd7j059jna0 mr1lgwz7qsgjxce4v2m2ysrxusgyqqcycrqs3fnfwdsqre7tq97vgmrx43fcq3tjjadgjqvmstkal7m4tq2eng`
- R-shift1 `mr1la2t8qsqzs39z7g65xyqghjpu34gvg9g2zqzpzzf040veqpqggqpsfs2ye5hdsqre7tq9upl46xmhzq0m7p mr1la2t8qsgjxce4v2m2ysrxusgyqqcycrqs3fnfwdsqre7tq97vgmrx43fcq3tjjadgjqvms8pc3l3jf27xdk`
- R-shiftm30 `mr1lcycdqsqzs39z7g65xyqghjpu34gvg9gmkyqyzyyjl27ejqpqggqpsfs2ye5hdsqre7tq9uqt5k54ht4sa4tx mr1lcycdqsv3kxdtzk63yqehyzpqqxpxqcyy2v6tnvqq70jcp0nzxce4v2wqy2u5ht2ysrxuqkhmv7mf702g5l`
- R-open `mr1lm5ydqsqzs39z7g65xyqghjpu34gvg92yqyzyyjl27ejqpqggqpsfs2ye5hdsqre7tq9uy79ruf7xm9es0z mr1lm5ydqs2xce4v2m2ysrxusgyqqcycrqs3fnfwdsqre7tq97vgmrx43fcq3tjjadgjqvmstk6elp5lp3859`
- R-openw `mr1lvl7fqsqzs39z7g65xyqghjru34gvg9t3qpq3pyh6hkvspqggqpsfs2ye5hdsqre7tq9uyr4mtl8p2mltwh mr1lvl7fqs2xce4v2m2ysrxusgyqqcycrqs3fnfwdsqre7tq97vgmrx43fcq3tjjadgjqvms0jllj2wdycnyr`
- TR `mr1lznqvqsqzs3rz7g65xyqghj9u34gvyqzzqpzzf040veqpqggqpsfs2ye5hdsqre7tq9uq03nksdjta7nkl mr1lznqvqs2gmrx43tdgjqvmjpqsqrqg5e5szzekqq08evqhe3spzh99kxce4v244zgpnwqqer0a5app8fe7l`
- AD `mr1lswuzqsqxjgwevttwzsm7xgzpqgsqs2qgqvyvf9datmxgpqsgqqfdck45wvcysts mr1lswuzqstqnqvzz9xd9ecqqqe4gqhe3rvv6k9y4ra5xf44zgpnwqhysll6tp3dmge` (needs `--card "<N strings>"`, one quoted value)

### Measured commands

The tip and network flags are always `--network testnet --height 1000000 --time 1900000000`. `decode` takes neither the height nor the time. `$B`, `$C`, `$F` and `$G` are the seed words in `fixtures.txt` and `fixtures-addenda.txt`. Each item gives the command, the line as measured, and the line in card seats.

- **W1** `mr member <R-offkeep> --shape 1 --epoch 1 --slot 1 --seeds "$B" "$C" "$F" --lockup-slot --reorder-slot`
  - measured: `shape 1: drops: @0, @1`
  - card seats: `shape 1: drops: @0, @2`

  `mr member <AD> --card "<N>" --epoch 0 --slot 1 --seeds "$B" "$C" "$G" --kits-updated 870fbe087a817732`
  - measured: `drops: @2`
  - card seats: `drops: @1`

  Fix: map `dropped_keys` through the shape's `CardSeatMap::to_card`.
- **W2** same R-offkeep run.
  - measured: `shape 1: script: wsh(and_v(v:pkh(@2),after(1051560)))`, beside `shape 1: member @0 = card @1`
  - member numbering: `shape 1: script: wsh(and_v(v:pkh(@0),after(1051560)))`

  Fix: write the script in the member's own numbering (`render::renumber_member`'s order) or in card seats.
- **W3** `mr decode <R-offkeep>`
  - measured: `    drops: @0, @1` (shape 1, slot 1)
  - card seats: `    drops: @0, @2`

  `mr decode <AD> --card "<N>"`
  - measured: `    drops: @2`
  - card seats: `    drops: @1`

  Fix: in `decode`'s `shape_lines`, map the `slot_lines` output, or map `dropped_keys`.
- **W4** `mr member <OL> --shape 1 --epoch 0 --slot 0 --seeds "$B" "$C" "$F"`
  - measured: `shape 1: slot 0 at epoch 0: the @2 path: deadline = each UTXO's confirmation + 52,560 blocks (≈ 328 days)`
  - card seats: `… the @1 path: …`

  `mr decode <OL>`
  - measured: `  slot 0 at epoch 0: the @2 path: deadline = each UTXO's confirmation + 52,560 blocks (≈ 328 days)`
  - card seats: `the @1 path`

  AD's `member` and `decode` give the same measured line; card seats there are `@1`.

  Fix: map `p.keys` before `keys_text` in `deadline_lines`.
- **W5** `mr member <R-shiftm30> --shape 1 --epoch 1 --slot 1 --seeds "$B" "$C" "$F"`
  - measured: `slot 1, epoch 1: the @2 path has a lock clamped at its minimum`
  - card seats: `… the @1 path …`

  With `--accept-clamped --open-slot --accept-deadline`:
  - measured: `warning: spendable immediately by @2`
  - card seats: `… by @1`
- **W6** `mr member <R-offkeep> --shape 1 --epoch 1 --slot 1 --seeds "$B" "$C" "$F"`
  - measured: `the row removes every path opening before the @2 path at slot 0 (the @0, @1 path): epoch 1, deposit-to-deadline gaps 4,320 to 51,560 blocks`
  - card seats: `… before the @1 path at slot 0 (the @0, @2 path): …`

  With `--lockup-slot --reorder-slot`:
  - measured: `warning: the order of paths is already inverted for a deposit now: the @2 path opens before the @0, @1 path`
  - card seats: `… the @1 path opens before the @0, @2 path`

  `mr address <R-addopen> --shape 1 --epoch 1 --slot 1 --index 0 --seeds "$B" "$C" "$F"`
  - measured: `the @2 path opens before the @0, @1 path, which opens first at slot 0: epoch 1, deposit-to-deadline gaps 4,320 to 51,560 blocks`
  - card seats: `the @1 path opens before the @0, @2 path, …`
- **W7** `mr member <R-add0> --shape 1 --epoch 1 --slot 1 --seeds "$B" "$C" "$F"`
  - measured: `the @0, @1 path opens at height 1,051,560 (≈ 2031-02-02)` and `the @2 path opens at height 1,051,560 (≈ 2031-02-02)`
  - card seats: `the @0, @2 path …` and `the @1 path …`
- **W8** same R-add0 run.
  - measured: `slot 1, epoch 1: the @0, @1 path does not open --min-lead before the @2 path for a deposit at the tip`
  - card seats: `slot 1, epoch 1: the @0, @2 path does not open --min-lead before the @1 path for a deposit at the tip`
- **W9** `mr member <R-open> --shape 1 --epoch 1 --slot 1 --seeds "$B" "$C" "$F"`
  - measured: `the @2 path opens within the short-delay threshold of the deposit, ≈ 2030-03-17: epoch 1`
  - card seats: `the @1 path opens within …`, which is what R-open-create prints.
- **W10** `mr member <R-openw> --shape 1 --epoch 1 --slot 1 --seeds "$B" "$C" "$F"`
  - measured: `warning: the @2 path opens within the short-delay threshold of the deposit, ≈ 2030-03-17: epoch 1`
  - card seats: `warning: the @1 path …`
- **W11** `mr member <R-add0> --shape 1 --epoch 1 --slot 0 --seeds "$B" "$C" "$F"` and `mr address <R-add0> --shape 1 --epoch 1 --slot 0 --index 0 --seeds "$B" "$C" "$F"`
  - measured: `shape 1: unlocked here: @0, @1; locked at slot 1`
  - card seats: `shape 1: unlocked here: @0, @2; locked at slot 1`
- **W12** `mr member <R-shift1> --shape 1 --epoch 1 --slot 1 --seeds "$B" "$C" "$F"` and `mr address <R-shift1> --shape 1 --epoch 1 --slot 1 --index 0 --seeds "$B" "$C" "$F"`
  - measured: `shape 1: @2 path opens 2031-12-28 (1.8 years)`
  - card seats: `shape 1: @1 path opens 2031-12-28 (1.8 years)`
- **W13** `mr address <KA> --shape 1 --epoch 1 --slot 0 --index 0 --seeds "$B" "$C" "$F"`
  - measured: `warning: key @0 alone spends now`
  - card seats: `warning: key @2 alone spends now`

  `mr address <TR> --shape 1 --epoch 1 --slot 0 --index 0 --seeds "$B" "$C" "$F"`
  - measured: `warning: key @0 alone spends now (seat @0 of the card; the policy's key numbers differ: `mr member --as policy` prints the map of policy keys)`
  - card seats: `key @2 … (seat @2 of the card; …)`

  Fix: pass `shape.card_seat_map()` at address.rs L244. The lead's in-progress edit already does this.
- **W14** `mr address <R-addopen> --shape 1 --epoch 1 --slot 1 --index 0 --seeds "$B" "$C" "$F"`
  - measured: `if you are migrating: this row locked or switched off the path of @0, @1; at slot 0 that path spends: keep these funds off slot 0 by moving them to a row that is not open and keeps the path of @0, @1 locked or `off` (a marked row qualifies only if it does), or to a card on which none of @0, @1 fills a seat; take that row's epoch from `mr current …``
  - card seats: `@0, @2` in all three places.

  `mr current <R-addopen> --shape 1 --lead 30 --slot 1` prints the same line, prefixed `shape 1: `.
- **W15** `mr current <OL> --shape 1 --lead 30`
  - measured: `shape 1: path @2 opens about 328 days after each deposit confirms: spend or refresh each UTXO before then (§7a)`
  - card seats: `path @1 …`

  With `--lead 400`:
  - measured: `warning: if this is an heir's path: at slot 0, path @2 opens 328 days after each deposit, before your lead of 400 days: use a to-deadline row (§10) or refresh each UTXO within 328 days`
  - card seats: `path @1`

  `mr current <AD> --card "<N>" --lead 30`
  - measured: `path @2 opens about 328 days after each deposit confirms: …`
  - card seats: `path @1`
- **W16** the AD create above (and A-create in the audit fixtures)
  - measured: `  the @0, @1 path: 104.25 vB; fee at 5 / 20 / 100 sat/vB: 522 / 2,085 / 10,425 sat; …` and `  the @2 path: 95.0 vB; …`
  - card seats: `the @0, @3 path` and `the @1 path`

  Fix: map shape 0's cost lines by `shape0_mapping` when it is `Some`.
- **W17** the AD create.
  - measured:
    - `  @0 (typed @0): letter B, fingerprint 8d8cd58a, pubkey 02e96105cfc2…, path m/270028'/1'/0': with @1`
    - `  @1 (typed @1): letter C, fingerprint b5120337, pubkey 037a4f9a7220…, path m/270028'/1'/1': with @0`
    - `  @2 (typed @2): letter F, fingerprint c022b94b, pubkey 03745aa0bb9a…, path m/270028'/1'/2': alone after `older(52560)``
    - `  @3 (typed @3): letter G, fingerprint 2a3ed0c9, pubkey 025a870739a5…, path m/270028'/1'/3': on no spending path`
  - card seats: `@0 … with @3`, `@1 … alone after `older(52560)``, `@2 … on no spending path`, `@3 … with @0`

  Fix: pass `Some(shape0_mapping)` for shape 0 in `role_table` (L1053) on an addendum.
- **W18** the AD create.
  - measured: `slot 0: the @0, @1 path opens at height 1,000,000 (≈ 2030-03-17)`, `slot 0: the @2 path opens at height 1,052,560 (≈ 2031-02-09) for a deposit at the tip: each UTXO's confirmation + 52,560 blocks`, `slot 1: off: unit 1 = `and_v(v:pkh(@2),older(52560))`` and `  drops: @2`
  - card seats: `@0, @3`, `@1`, `pkh(@1)` and `@1`

  Fix: apply `in_card_seats(…, shape0_mapping)` to shape 0's `policy::guards` lines, warnings and refusal on an addendum, as L2829-2834 does for k>=1.
- **W19** `mr decode <AD> --card "<N>"`
  - measured: `seat fingerprints (the Fingerprints TLV): @0 8d8cd58a, @1 2a3ed0c9, @2 b5120337, @3 none` and `seat origin paths: @0 m/270028'/1'/0', @1 m/270028'/1'/3', @2 m/270028'/1'/1'`
  - card seats: `@0 8d8cd58a, @1 b5120337, @3 2a3ed0c9` (seat @2, F, is not on this card) and `@0 …/0', @1 …/1', @3 …/3'`

  Fix: use the `card_seats()` branch (decode.rs L141-150) whenever shape 0 has a `shape0_mapping`, not only when `shape_count() > 1`.
- **W20** the AD create (and A-create).
  - measured: `template, in the stored numbering: wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),older(52560))))`
  - card seats: `wsh(or_d(multi(2,@0,@3),and_v(v:pkh(@1),older(52560))))`, or the stored text followed by `stored @1 = card @3`-style map lines

  Whether the label excuses this is for the spec thread to decide.
- **U1, U2**: no measurement (section 3). Fix for U1: map shape 0's same-seed lines by `shape0_mapping`. Fix for U2: map the error message before the `?` at L2840 and L2849.

## 3. Not reached or not measured

- **U1** (same-seed lines on an addendum's shape 0): this needs two seats of the addendum's shape 0 to hold one seed. Reusing a letter inside a chain is refused (chain_text.rs L365). The only route I could see is a base card that already has one seed at two seats under `--same-seed`, with an addendum whose shape 0 uses both. I did not build it, so the verdict is from the code only.
- **U2** (`CostUnsignable` on k>=1 or add0): this needs a path with no non-malleable satisfaction that still passes the template checks. I found no such template, so the verdict is from the code only.
- W2's reading on a one-shape card was not checked: shape 0's script is in card seats there. My fixture attempt failed on stored/typed renumbering.
- `--for-spend` runs: the `--for-spend skips the X guardrail, which would refuse here: …` warnings repeat W5-W8's lines (`handout.rs` `take` L288), so I did not measure them separately. `address` reaches W5, W7 and W8 through the same `handout::checks`. I measured those three on `member` only, and W6, W9 and W14 on `address`.
- Not seat-mapping, out of scope, noted in passing:
  - On an addendum, the role table's pubkey column shows one prefix, `03745aa0bb9a…`, for seats with different keys. A: @1 and @2; AY: @0 and @2; AD: @2.
  - AD `member --slot 0` prints `card @2 is dropped by this row` for F, a seat that is in no shape of the card.
