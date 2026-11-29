scoped: 0C/2I/2M/1N

# W-14 stage 2 spec (mr PR #119): the ONE scoped review after fold r3 (rule L)

Reviewer: Opus xhigh, independent. Read-only on `/scratch/code/shibboleth/mr-spec-w14-stage2`
(`spec/w14-stage2`, head `d678db49`; fold `2cafc4da`). Brief: coordinator
`briefs/w14-stage2-spec-scoped-review.md`. Scope: `git diff f87ecc6d..d678db49`, plus every
sentence it touches, plus run-what-you-print. Binary: the installed `mr 0.1.0-dev (dd7cf5c7)`
(`git diff --stat dd7cf5c7 d678db49 -- crates/` is empty) and `mk 0.13.0`. Fixtures: TRACE's Q,
seeds A and H, keys K0 and K1. A stdlib BIP-32 script reproduced K0 byte for byte, then derived
A at `m/270028'/1'/1'` for the `--same-seed` card. All scratch files are in the session scratchpad.
No worktree or target dir was made, and nothing tracked was edited.

## The one question: answer

- **H1 (preset Δ line): closed.** G3's condition is right in every case its text reaches.
  `--delta-blocks` is refused with `--shapes` (clap, exit 2), so a block's own `delta-blocks`
  line is the only other way a preset block gets its Δ. G20's measured values reproduce.
- **H2 (one-seed `--seeds ""`): closed in §5c and §7's list, but not everywhere.** The new form
  passes on every one-seed card I could build: one seat, a hot seat, `--same-seed`, `--root`.
  Two defects remain:
  - §6 *Unengraved sets*, the normative home of the same checklist line, still prints the old
    form for every card (I-2).
  - Probe r3 measured a different condition from the one G1 writes. On a reachable addendum
    that condition prints a command that exits 1, and no row would catch it (I-1).
- **MD-2: as decided.** The list holds 182 distinct entries in 53 files, files and names in order,
  recounted by my own script (tags b 95, c2 24, d 23, k 42, p 7, r3 1, t2 28). All six MD-2 tests
  and the r3 test exist in the files named. G14's quoted refusal matches §5c's creator-and-another-token
  text exactly.

Fold accounting: of 2 I / 2 M / 1 N, the 2 I and 2 M come from fold r3 (`2cafc4da`, Opus xhigh,
transcribing architect w14s2-r3's G-list and P3). N-1 is pre-existing.
Re-grade of deferred Minors in touched text: none rises. r1 S3 N5's preamble sentence and r2 S3 M-2's
`m10a_kits` line are unchanged by G18 and G13-G17.

## Run what you print (each run once, outputs captured)

| # | Case the text reaches | Command (filled) | Result |
|---|---|---|---|
| 1 | G19: one seed, one seat (QSG's card) | G19's `create` | exit 0, set id 5842e27a293e9313. Today it prints `--seeds ""` (kit line) and `--seeds "EVERY_SEED_BUT_A"` (checklist), as the row says |
| 2 | G19 run-what-you-print | `mr verify <card> --network regtest --keys "<plate @0>"` | exit 0; "plate 1 → seat @0, sc:ee76-5188-c145-ada8-951a-8b77-b6a0-af01"; last line "verify: passed, but seat @0 is only filled…" |
| 3 | today's form | the same plus `--seeds ""` | exit 1, "mr: seed 1 is empty: a stray comma? remove it, or give the seed's words" |
| 4 | one cold seed plus a hot seat (`--hot-child A:12 --hot @1 --first-hot-child A`) | `create`, then `mr verify <card> --keys "<P@0>" "<P@1>"` | create exit 0 (set 394742b23b17dbfc, seat map `A,K`, 2 extra plates, today `--seeds ""`); verify exit 0, plates 1 and 2 → @0 and @1 |
| 5 | one seed, two seats (`--same-seed --seat-map A,A`) | `create`, then verify with both plates; then with one plate | create exit 0 (set 096e44855d018038); both plates: exit 0; one plate: exit 1, "seat @1, letter A: no seed and no plate given" (as §5c says) |
| 6 | `--root`, one seed (fixture root FX5, letter B) | `create --root - --root-first-card`, then verify with the plate | create exit 0 (set b170778f28e8adb6); the checklist prints the words prefix right before the extras item (M-1); verify exit 0 |
| 7 | one-seed card whose creator lists a bundle seed (`--role alice=creator:A,B --bundle-account B:84:0`) | kit line `--seeds "SEED_B"` filled with a letter-B seed; and without `--seeds` | both exit 0 (verify warns that B fills no seat). No finding |
| 8 | two-seed addendum, new shape uses old seat @0 (I-1) | see I-1 | spec's form exit 0; P3's form exit 1 |
| 9 | two-seed addendum, new shape on new seat @1 only | addendum of #1 with `wsh(and_v(v:pk(@1),after(1260000)))`, `--role alice=creator:A,H` | set 73254c2c98416e7d; both forms exit 0 (seat @0 is in no shape) |
| 10 | G20 | G20's `create --shapes` | exit 0, set id a618a346a564a519, line 4 "delta: 26,280 blocks", line 6 "Δ = 65,536 blocks ≈ 409.6 days at 9 minutes per block, from the preset" (today), as the row says |
| 11 | block 0 `preset owner-heir` without `delta-blocks` | `create --shapes` | exit 0; "delta: 65,536 blocks" and the Δ line (kept by G3) |
| 12 | `--shapes` plus `--delta-blocks` | `create --shapes p0.txt … --delta-blocks 26280` | exit 2, clap's conflict |
| 13 | block 0 template with `delta-blocks 26280`, block 1 `preset owner-heir` without | `create --shapes` | exit 0; shape 1 "delta: 65,536 blocks", no Δ line, today and under G3 (N-1) |

"Δ = " begins only the preset's line in code and spec (site 20's new text keeps it), so G20's
"no line beginning "Δ = "" can hold. No ignored (`#[ignore]`) test names these lines, so probe r3
running without `--run-ignored` missed nothing there.

## Important

### I-1 [fold-r3], class R: probe r3's condition is not the spec's, and no row tells them apart

**What.** G1 and Build impact (15) say the extra-plate check leaves `--seeds` out "on a card whose
only seed is L". Probe r3 used a different condition for the checklist item: `guard.rs` drops it
"when `extra_plate_seeds` holds one seed". The architect's P3 says "(one extra plate per seat, so
that is a one-seed card)", and the fold record says the same. That equivalence is false.

**Measured.**
- An addendum mints extra plates for its new seats only (`kits.rs` `build_kits`; §5d).
- Addendum ffb140c066effe1e (row below) carries seeds A and H, and its only extra plate is seat @1's
  (seed H). So `extra_plate_seeds` is `['H']`.
- Its checklist item filled without `--seeds` (P3's form) exits 1: "mr: seat @0, letter A: no seed
  and no plate given: …".
- Filled with `--seeds` A (the spec's form, and today's) it exits 0.
- The fold record's "Not covered" asked this review to check exactly this divergence.

**Why it blocks.**
1. The spec's condition cannot be read from `guard::Unengraved`. No field holds the card's seeds
   (`passphrase_seeds` and `non_english` are subsets).
2. A build of the spec's condition must therefore change a type that five full `Unengraved { … }`
   literals construct. The struct has no `Default` and no literal uses `..`. Only `jf4_items` is
   listed; `fi8_checklist`, `m9_guard`, mr-codec `pr41_build` and mr-codec `jf_items` are not.
3. P3's condition needs no type change and matches §11.2's 182/53 exactly.
4. So the list, by MD-2's own logic, steers the builder to P3's condition. A build with it passes
   G19, G20 and every listed test. On such an addendum it then prints a command that fails as
   printed. That is a gate that cannot fail on a failing printed command.
5. The likelihood test does not lower this. The path is any addendum whose creator lists every seed
   and whose new shape reuses an old seat.
6. Unmeasured: an `upgrade` of a partly keyed md1 is the other card where the two conditions differ.

Fix text (plan must-decide, R; the plan PR applies (a) and (c) before the build):

**(a) TRACE** `design/TRACE_mr_v0_1.md`, a new row right after the row `w14s2_extra_plate_check_one_seed_runs`:
~~~
| §5c *Extra plates* | L16880 | "on a card whose only seed is L" | `create --addendum-to <QSG's card, made by row w14s2_extra_plate_check_one_seed_runs' command> --shapes <block: template wsh(or_d(pk(@0),and_v(v:pk(@1),after(1260000)))), slots none, delta-blocks 52560>` with Q less `--preset none`, `--keys "<K0>" "<K1>"`, `--seeds "<H>"`, `--accept-12-word 1`, `--role alice=creator:A,H` and `--no-other-addenda` (an addendum: its one extra plate is seat @1's, seed H, on a card of seeds A and H): exit 0, set id ffb140c066effe1e, digest d8fe65aace625050; stdout holds "for seed H: run `mr verify MR1_CARD --network regtest --seeds \"SEED_A\" --keys \"EXTRA_PLATE_1\" \"EXTRA_PLATE_2\"` before storing them (EXTRA_PLATE_1, EXTRA_PLATE_2 and so on: one quoted value for each extra plate), and check each seat it prints against the plate's label" and the closing checklist item "  - run `mr verify MR1_CARD --network regtest --seeds \"EVERY_SEED_BUT_H\" --keys \"EXTRA_PLATE_1\" \"EXTRA_PLATE_2\"` before storing them (EXTRA_PLATE_1, EXTRA_PLATE_2 and so on: one quoted value for each extra plate), and check each seat it prints against the plate's label" (both as today: the card's seeds are A and H, so neither leaves `--seeds` out). Run what you print: the item filled, MR1_CARD the addendum's strings, EVERY_SEED_BUT_H seed A's words, EXTRA_PLATE_1 the plate the line "extra plate for seat @1: `mk encode …`" mints, EXTRA_PLATE_2 left out: exit 0, stdout holds "plate 1 → seat @1, sc:109a-d0cb-1d0b-d98e-e7c1-a82f-54eb-1225" and its last line begins "verify: passed, but seat @1 is only filled"; the same with `--seeds` and its value left out exits 1, stderr's last line beginning "mr: seat @0, letter A: no seed and no plate given" (measured with `mr 0.1.0-dev (dd7cf5c7)`) | O | W14S2 | w14s2_extra_plate_check_addendum_keeps_seeds_runs | |
~~~
- Add `["w14s2_extra_plate_check_addendum_keeps_seeds_runs", "printed"]` to
  `scripts/trace-runs-rows.txt` after `w14s2_extra_plate_check_one_seed_runs`'s line.
- Add its owed `["…", "test not found: …"]` line to `scripts/trace-runs-allowlist.txt`.
- Append the row's name to FOLLOWUPS `w14s2-runs-owed`'s **Rows**.

**(b) Decided for the builder** (binding reading of Build impact (15)):
"A card whose only seed is L" is read from the card's seats. Every seat's seed is L, the hot seat's
being its parent's (`kits::KitCard::seat_seed`, the reading E29's one-seed placement already prints
on such a card). It is never `extra_plate_seeds.len() == 1`, because an addendum's extra plates cover
its new seats only (set ffb140c066effe1e).

`guard::Unengraved` gains the field that carries this, set by `create`. Each of the other four
`Unengraved { … }` literals gains it, with a value that keeps its test's current text; that
compile-only edit is not a test that changes. The four:
- `crates/mr-cli/tests/fi8_checklist.rs` `unengraved`
- `crates/mr-codec/tests/m9_guard.rs` `unengraved` (two seeds where `extra` holds two)
- `crates/mr-codec/tests/pr41_build.rs` `pr41_placeholder_unengraved_cosigner`
- `crates/mr-codec/tests/jf_items.rs` `jf9_unengraved_verify_lines_name_card`

`jf4_items::jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each` gives a one-seed card and
takes the form without `--seeds` (its r3 entry stands). `kits.rs`' line uses the same seat-based
condition.

**(c)** Probe r3 is re-run once with (b)'s condition, against the same control. Any failure beyond
the control other than jf4 joins §11.2's list with tag r3, counts by script; the plan's
tests-that-change list then equals it. By the subset argument (the spec's condition changes a subset
of the cards P3's changes, for `guard.rs`, and the same cards for `kits.rs` except a creator listing a
seed no seat uses, row 7 above) I expect none.

### I-2 [fold-r3], class H: §6 *Unengraved sets* still prints the old form for every card

**What.** G1 amended §5c *Extra plates* and G2 amended §7's closing-checklist list, but §6
*Unengraved sets* was left unamended. It is the section the code cites for this line (`guard.rs`:
"spec §6 Unengraved sets"). L26359-26363 still defines the item as "per seed L, "run `mr verify
MR1_CARD --network <net> --seeds EVERY_SEED_BUT_L --keys …`"", with no exception and no pointer to
§5c. The errata paragraph (G6) also names only §5c and §7.

**Effect.** On a one-seed card, §6's line filled as printed (EVERY_SEED_BUT_L empty) is
`--seeds ""`, which exits 1 (run 3). Under rule L's class H this is "a command that create prints,
as the spec's own sections define it, that … fails as printed", and the likelihood test's condition
(2) fails.

**Grade note.** §5c's specific rule and Build impact (15) do govern the build. The architect may
weigh the r3 S2 M-5 precedent ("the site table governs"), but that was a date, not a printed command.

Fix text (H; the G2 parenthesis, verbatim). `design/SPEC_refugium_mr1.md` L26363 (occurs once at
`d678db49`): replace
~~~
  check each seat it prints against the plate's label" (r31 M-5: the
  creator's own check covers
~~~
with
~~~
  check each seat it prints against the plate's label" (`--seeds
  EVERY_SEED_BUT_L` left out on a card whose only seed is L, §5c *Extra
  plates*; r31 M-5: the
  creator's own check covers
~~~
and in the errata's review-r3 paragraph (`design/SPEC_ERRATA_mr_v0_1.md`), replace "§5c *Extra
plates* and §7's closing checklist leave" with "§5c *Extra plates*, §6 *Unengraved sets* and §7's
closing checklist leave".

## Minor

### M-1 [fold-r3], class H: in a `--root` run the words prefix now precedes an extras line that types no words
- §5c *Root mode* (L15059-15061) prints the prefix "before every closing-checklist line that types
  words (T20's `verify`, the extras lines, the heir plate checks)". §7 (L29563-29565) says the same.
- `guard.rs` prints it whenever `u.root`.
- On a one-seed root card (run 6, set b170778f28e8adb6) the fold's new item types no words, yet
  "…: this line types seeds' words" still precedes it. The definition and the enumeration now
  disagree, and the printed claim is false.
- No wrong data and no failing command (likelihood (1), (2)). It needs a `--root` run and a
  one-seed card (3).
- Fix text: in both places, "the extras lines" becomes "the extras lines that carry `--seeds`"; the
  prefix is left out before one that does not. Or rule that it stays; either way the builder needs
  the ruling to avoid a stop.

### M-2 [fold-r3], class H: "a card whose only seed is L" does not say a hot child's letter is not a second seed
- The hot card of run 4 has seat map `A,K`: the hot child is "child 12/0 of seed A, letter K".
- Read as two seeds, the build keeps `kits.rs`' `--seeds ""`, which exits 1 as run 3 shows.
- The spec's context (the next clause, "the hot seat's plate counted as its parent's", and E29's
  one-seed placement, which this card prints) supports the right reading, and the form without
  `--seeds` exits 0 there.
- §1a warns against this card ("seed A is a single-sig cold key and a BIP-85 root").
- I-1 (b)'s definition resolves it. Without I-1, the fix is to add to G1, after "on a card whose
  only seed is L", the clause "(the hot seat counted as its parent's)".

## Nit

### N-1 [pre-existing]: "the preset wrote the run's Δ" presumes one Δ per run
On a `--shapes` card each block has its own Δ (`create.rs` `block_axis`). A later `preset` block
without `delta-blocks` gets the preset's Δ and prints no Δ line, today and under G3 (run 13).
"The run's Δ" reads as "block 0's" only by the code. No false datum is printed. Suggested: "the
run's Δ" becomes "block 0's Δ (shape 0's)".

## Not covered
- The keyed-seat `upgrade` case of I-1 (two seeds, one seed's seats keyed by the md1) was not built.
- The new behaviour was checked against the spec's grammar and the code's format strings, not
  against a patched build. G19's and G20's post-build strings follow from the format strings plus
  P3's (or I-1 (b)'s) one-clause change.
