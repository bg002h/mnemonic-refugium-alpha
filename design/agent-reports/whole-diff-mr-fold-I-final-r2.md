# Whole-diff re-review r2: the fold of the final review (WA-C1, WA-I1, sibling sweep)

- **Scope:** `git diff 33c4f4c8 bc9270b3` on `claude/fold-i-build`: code, tests, TRACE and FOLLOWUPS.
- **Question:** are WA-C1 and WA-I1 resolved on every K ≥ 2 card? Is K = 1 output byte-identical? Did the sweep miss a guardrail? Is each changed behaviour correct per spec §6 *Per shape* and §3 *Shapes*?
- **Reviewer:** independent, adversarial. Read-only, apart from this file.
- **How the runs were made:** I used two scratch worktrees outside the reviewed one, now removed. One was at `bc9270b3` plus a dump-only test that wrote out each case's `create` argv and stdin through the repo's own `root_fixtures`, `m13a_common::Cr` and `m13b_common::Up`. The other was at `33c4f4c8`, built for the old binary. I ran every case through the old and the new `mr` and compared stdout, stderr and the exit code.
- **Tests run:** `cargo nextest run -E 'test(/fi_final|fi_shapes_create_sorts|m10a_|m13a_create_kits|fi7_kits/)'` gave 330 run, 330 passed.

## Finding → resolved?

| Finding | Resolved? | Evidence |
|---|---|---|
| WA-C1: the heir spend-today test and the `hot` rerun checked shape 0 only | **Yes** | All runs below are on mainnet, both plain and `--root -`. Under 33c4f4c8 each of them exited 0 and issued the card; at HEAD each refuses with exit 1. Heir seat only in shape 2 of K = 3 (`wsh(or_d(pk(@0),pk(@2)))`, `bob=heir:C`). Only in shape 1 as `multi(1,@0,@2)`. Only in shape 1 behind `older(1000)`, which is within the threshold. As a `tr(@2,pk(@0))` internal key in shape 1. A `multi(2,@1,@2)` in shape 2 with `bob=heir:C,D`. Each of these is refused "heir bob's kit spends today: … (@2)" or "(@1 + @2)", naming card seats. A control whose shape 2 heir branch waits 52,560 blocks is issued at HEAD. The hot path in shape 2 of K = 3 (J4_SHAPE_1 last) is refused at HEAD with `HeirHotPath`, where the old binary issued the card. `--heir-holds-hot-path` admits it. The hot path in shape 0 (the swapped order) is refused in both binaries. With the flag, the spurious "`--heir-holds-hot-path` is not needed here" warning is gone, and "hands the hot path to heir bob" is printed. |
| WA-I1: the role table and the first-receivable line showed only shape 0's facts | **Yes** | J4, a 3-shape heir card and the fixture-shaped card (shape 2 mapping `[1,0,2]`): no seat used by some shape is "on no spending path". Each entry is `shape k: …` in card seats. Each kit's first-receivable line is one per shape, `shape k: member (e, 0), …`, in card seats and with that shape's own timing. |

## K = 1 byte-identity

I ran 22 one-shape runs, comparing 33c4f4c8 with HEAD. They were J1, J1d, J4_SHAPE_1 as a one-shape hot card (with the flag, refused, and without `hot`), and an heir-spends-today card, each plain and `--root`. There were also `Cr` OLDER, `Cr` 2of3-heir, `Cr` OH classic (a refusal) and an `upgrade` (`oh_at(900000)` with an heir, which prints the sweep warning). In every run stdout, stderr and the exit code are **identical**. `upgrade` has no `--shapes` flag in this build (a clap error), so the per-view loop over the upgrade sweep warning and over `first_epochs`' epoch 0 cannot be reached with K ≥ 2.

## The changed behaviours

- **The fixture change (`fi_shapes_create_sorts_keys_branches_and_units`) is correct.** I reran its three shapes with `bob=heir:D`. At HEAD it is refused: shape 2's internal key `@1` (D) spends at once. At 33c4f4c8 it exited 0. Moving D's key out of the internal key (`tr(@0,{pk(@2),and_v(v:pk(@1),older(52560))})`) is issued by both binaries. The test is about sorting, so dropping the heir is sound.
- **`survivable` ("every shape keeps a path") is correct.** Each shape holds its own funds (§3 *Shapes*, "a complete wallet set"), so a loss that strands one shape is not survivable. Its only callers are the corpus and the new library test (no CLI caller).
- **The other sweep items also follow §6 *Per shape* and the one-hot-shape rule (§3).** `hot_slots` and `hot_phrase` use the shape that holds the hot seat. `heir_no_hot_suggestion` now drops the "list the hot child" suggestion when a later shape's rerun fires (`c_hot_s1_nohot`), as §7 L6286 requires. `hot_parent_warnings` covers any shape. `no_cold_owner_key` covers the hot shape. `handout_consents`, `other_rows` and MIGRATE_ON_SPEND cover any shape's axis.
- **My grep found no other guardrail or refusal reading shape 0 only.** The only `card.ev` uses left in `kits.rs` are the re-mint `have` list, each gated by `!shapes`. In `create.rs`, the shape-0-only prints are the TR key-path notice and the horizon line, both filed in `mr-final-sweep-shape0-notices`. `classic_repeat_warning` needs `--preset classic`, which a shapes file does not take. Everything else was per shape before this fold.

## New findings: 0 Critical, 0 Important, 2 Minor, 0 Nit

### WR2-M1 (Minor): on K ≥ 2 the two heir refusals do not say which shape fired

- **Where:** `crates/mr-codec/src/kits.rs:2327` (`HeirSpendsToday`) and `kits.rs:2370` (`HeirHotPath`). The texts are in `error.rs:2670` and `error.rs:2727`.
- **Repro:** shapes `[J1_TEMPLATE, OLD_2, wsh(or_d(pk(@0),pk(@2)))]`, `--seat-map B,D,C`, `--role alice=creator:B,C,D --role bob=heir:C`, mainnet.
  - Observed: "heir bob's kit spends today: its seeds satisfy a path of slot 0 that is open … at epoch 0 (@2) …". Shape 0 has no `@2` at all. The hot refusal on J4-in-shape-2 likewise says only "at slot 0".
  - Expected: the shape is named, since the convention for texts the spec does not word is D9 (b)'s `shape k: `.
  - The refusal is right and names the seat, so this is Minor. The TRACE row pins the K = 1 text deliberately.
- **Fix:** on a card with `more_shapes`, prefix `shape {v.k}: ` (or say "of shape k's slot 0"). Add an `Option<usize>` to both variants.

### WR2-M2 (Minor, spec question): the heir every-seat rule stays card-wide

- **Where:** `kits.rs` `heir_tests` (`card.covered(r).len() == n`) and the `with.len() == card.n()` clause of `heir_no_hot_suggestion`.
- **Repro:** shapes `[J1_TEMPLATE, wsh(and_v(v:pk(@2),older(52560)))]`, `--seat-map B,D,C`, `bob=heir:C`. Exit 0 in both binaries.
  - Bob holds every seat of shape 1, and the owner has no path there.
  - A one-shape card of that shape would be refused `HeirEverySeat` ("the heir never holds every seed").
- **Spec:** §6 says "every guardrail below runs per shape", and §3 says each shape is "a complete wallet set as a one-shape card is". But the every-seat rule (§5c L14457–14458) is seed-based, not slot-0-based, and the spec does not say whether it is per shape.
- **Why only Minor:** there is no spend-today exposure, since the spend-today test still runs per shape and the heir waits.
- **Fix:** ask the owner for a ruling. If it is per shape, count the seats each shape uses.
