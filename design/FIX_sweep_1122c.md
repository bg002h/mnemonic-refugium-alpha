# FIX: mr sweep-1122c, retired cards count for the heir tests

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-22. Brief: the coordinator's dispatch of 2026-11-22 (small-fix track,
`briefs/author-brief-template.md`). Base: mr `origin/master` 2941f216 (FIX_sweep_1122b, mr#221, landed; Rust 1.85.0).
Toolkit manual: `origin/master` 7145d3a0. Line numbers are as they stand there. Texts are matched ignoring line
breaks and runs of white space.

Finding (secret list, Critical): `sw1122c-heir-spends-retired-card-coins` (coordinator `status/secret-criticals.md`;
architect `agent-reports/architect-sweep-1122b-texts.md`, open question 1). Ruling (binding, Brian 2026-11-22, typed,
coordinator `memory/heir-rule-could-have-held-key-2026-11-22.md`): "if you can or could have held a key to spend a
coin, it counts." The memory's "how to apply": the "spends today" and "holds every seat" tests run over live and
retired cards of the chain alike; the retired-card skip of FIX_sweep_1122b S1-1 (its line 88, spec L15946-15947) is
overruled. Grade C (settled by the ruling memory; not re-graded here).

Small-fix track: no flag, verb, command, printed text, exit code or public type changes. The change is the order and
scope of one loop in `create.rs`, two code comments, one doc comment, three spec sentences, one erratum and one
CHANGELOG line.

Erratum number: E100, the next free number at 2941f216 (`design/SPEC_ERRATA_mr_v0_1.md` ends at E99; open mr PRs
#190 and #203 add none). If master takes E100 first, renumber upward.

## 0. What changes for the holder

`mr create --addendum-to` and `mr create --supersedes`, on a chain whose live base card is a successor (the only runs
that take a retired card: step 4b requires `--no-other-retired-cards`, and AT90 refuses a run that leaves a
predecessor out), run the two no-override heir tests ("would hold every seat", "spends today") over every shape of
each retired card given with `--card` too, after the new card's own shapes and after every live card given. An heir
whose kit would hold every seat of a retired card's shape, or whose seeds satisfy a path of slot 0 of one that is open
for a deposit at the tip, is refused, exit 1, with the existing texts:

- "heir <name>'s kit would hold every seat: the heir never holds every seed"
- "heir <name>'s kit spends today: its seeds satisfy a path of slot 0 that is open for a deposit at the tip at epoch
  <e> (<path>): the heir never holds a path that spends today"

On master the same runs exit 0. Measured (section 5): an addendum of successor S of base card J, J given as retired,
with `--role bob=heir:B` (seed B alone spends J's `or_d(pk(@0),…)` today) exits 0, and kit bob (heir) lists "if
this kit is new to this set: copies of cards 7f5847b6639368b0 (set a5073bfd6dd101b0), 02ff3bd7d4d9f0bb (set
03fb7045c31539d2)" (the second is retired J) and "if this kit is new to this set: ms1 plates: seed B".

A retired card counts whether or not its funds have been swept: `mr` reads no sweep state, and a late deposit can
still reach a retired card (spec L21976-21980, "late deposits can reach each of them"). So a seed whose key alone
spends a retired card of the chain cannot be an heir's on any later card of that chain. An heir takes another seed,
for example the new seed a successor's seed replacement gives that seat. No override is added.

## 1. Cause (code read at 2941f216)

`crates/mr-codec/src/app/create.rs` L3985-3991: the block that fills `kc.chain_shapes` for the heir tests skips
`run.chain.is_retired(idx)`. `heir_tests` (`crates/mr-codec/src/kits.rs` L2817) reads `chain_views()` (L1343-1355),
which holds `chain_shapes` only, in both tests (every seat L2828-2832; spends today L2864-2885). So a retired card given
with `--card` is never read. `run.cards` (chainrun.rs L490-493) is the `--addendum-to` or `--supersedes` card, then
the `--card` cards in the order given; `Chain::is_retired` (chain.rs L415) is §5d *Live and retired*'s definition (a
base card a given successor names, and each addendum whose parent is retired).

Every other reader is as FIX_sweep_1122b 1.2 left it: `chain_held` (kits.rs L1357-1374) and `chain_views` read any
entry of `chain_shapes` alike, so a retired card's shapes get the same seat reading (its own seat letters; its hot seat
held by a role listing its hot child's parent, or, in the every-seat test only, `hot` when the new card's hot child
has that parent), the same first receivable epoch at the tip, the same skip of a shape with no receivable epoch, and
the same texts. The other-rows note and `upgrade` are unchanged (they read the new card's own shapes; `upgrade` makes
no chain run).

## 2. Decisions (each from the ruling or settled text; no product choice left open but STOP-1)

| # | Point | Decided | From |
|---|---|---|---|
| D1 | Which tests | both: every seat and spends today | ruling memory ("tests run over every card … live and retired alike") |
| D2 | Which retired cards | every retired card given (`Chain::is_retired`), base cards and addenda; a second copy is read once, at its first copy (`dup_of`, unchanged) | §5d *Live and retired*; FIX 1122b S1-1 |
| D3 | Swept or not | counted either way; `mr` has no sweep record and cannot have one offline | ruling ("could have held"); spec L21976-21980 (late deposits) |
| D4 | A retired addendum left out | not read: it cannot be seen, and `--no-other-retired-cards` attests every retired card is given (spec step 4b, unchanged) | spec L22809-22811 |
| D5 | Order | the new card's own shapes, then every live card given (as E96), then each retired card given, in the order given, each card's in shape order. Decides which refusal prints when two cards fire (row 6) | author, as 1122b decided E96's order; the live cards hold the funds a deposit reaches now |
| D6 | Texts, exit, override | unchanged: the two texts above, exit 1, no override | ruling (the no-override tests); Brian 2026-11-22 "same texts" for chain cards (E96) — see STOP-1 |
| D7 | Seat letters, hot seat, epoch | as for a live card given (E96 S1-1), unchanged | ruling ("alike") |
| D8 | No-receivable-epoch shape | left out of the spend-today test, as for a live card (E96) | ruling ("alike"); E96 |
| D9 | Toolkit manual | no change (section 7) | measured |

## 3. Spec delta

- **S1-1, `design/SPEC_refugium_mr1.md` §5c, the heir role (L15946-15948).** Old: "refuse exactly like base cards and
  addenda; errata E96). A retired card or a second copy of a card given is not read. A shape of those cards". New:
  "refuse exactly like base cards and addenda; errata E96). The same two tests then also run over every shape of each
  retired card given with `--card` (§5d *Live and retired*: each card the live base card replaced, directly or
  through other successors, and each addendum of those), in the order given, each card's in shape order, after every
  live card given, read as those are, with the same texts and no override: a retired card counts whether or not its
  funds have been swept, which `mr` cannot see, and a late deposit can still reach it (owner ruling 2026-11-22, "if
  you can or could have held a key to spend a coin, it counts"; errata E100). A second copy of a card given is not
  read. A shape of those cards".
  (The quotes of the seven sweep-1122b TRACE rows on this paragraph are untouched.)
- **S1-2, §5d `--role` (L21421).** Old: "on an addendum or a successor the heir tests also read every shape of each
  live card given, errata E96); a role naming". New: "on an addendum or a successor the heir tests also read every
  shape of each live card given, errata E96, and of each retired card given, errata E100); a role naming".
- **S1-3, §5d *What `create` checks*, step 4b (L22797-22798).** Old: "and each addendum of those are retired, and
  *Fresh letters* and *Changed seats and rounds* read them)". New: "and each addendum of those are retired, and *Fresh
  letters*, *Changed seats and rounds* and §5c's heir tests (errata E100) read them)". (Spec prose only; the printed
  usage text of step 4b, `chain_text::retired_cards_answer_needed`, is unchanged.)
- **S1-4, `design/SPEC_ERRATA_mr_v0_1.md`: new entry after E99** (a blank line, then the heading, a blank line, the
  body as one paragraph, wrapped as the file wraps).
  Heading: "## E100 (erratum): a chain card's heir tests also read every retired card given (owner ruling
  2026-11-22)".
  Body: "§5c, the heir tests on a chain card (errata E96). E96 read every shape of each live card given and left out
  a retired card given with `--card`. An addendum or a successor made after a successor, before the retired card's
  funds were swept, so admitted at exit 0 an heir whose seed alone spends the retired card today, its kit listing that
  seed's ms1 plate and a copy of the retired card (sweep 1122c, FIX run 2026-11-22, signet, master 2941f216). Owner
  ruling 2026-11-22: "if you can or could have held a key to spend a coin, it counts." Both tests now also read every
  shape of each retired card given, after every live card given, in the order given, as the live cards are read,
  whether or not its funds have been swept: `mr` cannot see a sweep, and a late deposit can still reach a retired
  card. The texts and the exit code are unchanged, with no override."

## 4. Code delta

- **F1, `crates/mr-codec/src/app/create.rs` L3986-3991.** The comment becomes "The heir tests also read every shape
  of each card given, on every chain run: the live cards, then the retired ones, each in the order given (spec §5c,
  errata E96, E100); a second copy is left out." The loop `for (idx, cc) in run.cards.iter().enumerate()` with its
  skip `if run.chain.is_retired(idx) || run.chain.dup_of(idx).is_some()` becomes a loop over the indices of
  `run.cards` in the order D5 decides: first each `i` in `0..n` with `!run.chain.is_retired(i)`, then each `i` in
  `0..n` with `run.chain.is_retired(i)` (`n = run.cards.len()`), with `cc = &run.cards[idx]`, skipping only
  `run.chain.dup_of(idx).is_some()`. The body is unchanged.
- **F2, `crates/mr-codec/src/kits.rs` L933-938, the `chain_shapes` doc.** Old: "every shape of each live card given
  (the `--addendum-to` or `--supersedes` card, then each live `--card` addendum, in the order given; retired cards and
  second copies left out), with its card's seat letters and hot seat: the heir tests run over them after the card's
  own shapes (spec §5c, errata E96). Empty on a first card." New: "every shape of each live card given (the
  `--addendum-to` or `--supersedes` card, then each live `--card` addendum, in the order given), then of each retired
  `--card` card, in the order given (second copies left out), with its card's seat letters and hot seat: the heir
  tests run over them after the card's own shapes (spec §5c, errata E96, E100). Empty on a first card."
- **F3, `kits.rs` L2864-2866, the comment in `heir_tests`.** Old: "The live cards given (spec §5c, errata E96): each
  shape read through its own card's seats". New: "The cards given, live then retired (spec §5c, errata E96, E100):
  each shape read through its own card's seats". The rest of the comment is unchanged.

The exact code: F1-F3 are the three hunks below, applied with `git apply` (they apply cleanly to 2941f216 and
a6272724); the gate's `code` stage checks these texts. The patch is the author's
`/scratch/cache/sw1122c-scratch-code.patch`, sha256 `0931ead6e4101858f78fd9eee011d727bf30ae442593d97e1e74128b4998d2f8`,
pasted verbatim (create.rs hunk `@@ -3983,10 +3983,16 @@`, kits.rs hunks `@@ -932,10 +932,10 @@` and
`@@ -2861,9 +2861,9 @@`). Save the block to a file and run `git apply <file>`.

```diff
diff --git i/crates/mr-codec/src/app/create.rs w/crates/mr-codec/src/app/create.rs
index b66bbf1a0..0a9561d9d 100644
--- i/crates/mr-codec/src/app/create.rs
+++ w/crates/mr-codec/src/app/create.rs
@@ -3983,10 +3983,16 @@ fn run_numbered(
         }
     }
     if let Some(run) = chain.as_ref() {
-        // The heir tests also read every shape of each live card given, on every
-        // chain run (spec §5c, errata E96); a retired card and a second copy are left out.
-        for (idx, cc) in run.cards.iter().enumerate() {
-            if run.chain.is_retired(idx) || run.chain.dup_of(idx).is_some() {
+        // The heir tests also read every shape of each card given, on every chain
+        // run: the live cards, then the retired ones, each in the order given
+        // (spec §5c, errata E96, E100); a second copy is left out.
+        let n = run.cards.len();
+        let order = (0..n)
+            .filter(|&i| !run.chain.is_retired(i))
+            .chain((0..n).filter(|&i| run.chain.is_retired(i)));
+        for idx in order {
+            let cc = &run.cards[idx];
+            if run.chain.dup_of(idx).is_some() {
                 continue;
             }
             let hc =
diff --git i/crates/mr-codec/src/kits.rs w/crates/mr-codec/src/kits.rs
index bd94901c3..db5ca4364 100644
--- i/crates/mr-codec/src/kits.rs
+++ w/crates/mr-codec/src/kits.rs
@@ -932,10 +932,10 @@ pub struct KitCard<'a> {
     pub chain_hot: Option<KitHot>,
     /// On a chain card: every shape of each live card given (the
     /// `--addendum-to` or `--supersedes` card, then each live `--card`
-    /// addendum, in the order given; retired cards and second copies left
-    /// out), with its card's seat letters and hot seat: the heir tests run
-    /// over them after the card's own shapes (spec §5c, errata E96). Empty on
-    /// a first card.
+    /// addendum, in the order given), then of each retired `--card` card, in
+    /// the order given (second copies left out), with its card's seat letters
+    /// and hot seat: the heir tests run over them after the card's own shapes
+    /// (spec §5c, errata E96, E100). Empty on a first card.
     pub(crate) chain_shapes: Vec<ChainShape<'a>>,
     /// On an addendum (fold J, slice J1): its new seats (`ChainRun.changed`,
     /// `LaterKits.main_seats` on an addendum), the only seats that get extra
@@ -2861,9 +2861,9 @@ fn heir_tests(card: &KitCard, roles: &[RoleDecl]) -> Result<HeirNotes, Error> {
                 }
             }
         }
-        // The live cards given (spec §5c, errata E96): each shape read through
-        // its own card's seats, at its own first receivable epoch; an heir who
-        // holds no seat on the new card is read too.
+        // The cards given, live then retired (spec §5c, errata E96, E100): each
+        // shape read through its own card's seats, at its own first receivable
+        // epoch; an heir who holds no seat on the new card is read too.
         for (e, v) in card.chain_views().iter().enumerate() {
             let held = card.chain_held(e, r, false);
             if held.is_empty() {
```

- **F4, `CHANGELOG.md`, a new `## Unreleased` section.** A new `## Unreleased` section directly after the
  `# Changelog` line and its blank line: `## Unreleased`, a blank line, the bullet below, a blank line, so that
  `## mr [0.1.0-alpha.2] — 2026-11-22` follows (master a6272724 has no `## Unreleased`; alpha.2 moved the E96 bullet
  under its release heading). If master has a `## Unreleased` again when the build starts, the bullet goes first
  under it. The bullet: "- `mr create --addendum-to` and `--supersedes` also run the two no-override heir tests over
  every shape of each retired card given with `--card`, after the live cards, whether or not its funds have been
  swept: a seed that alone spends a retired card is refused as an heir's, with the same texts (erratum E100)."

The gate's `code` stage passes on the patch above.

## 5. Rows (new file `crates/mr-cli/tests/sw1122c_items.rs`, a `#[path]` line in `tests/all.rs` after `sw1122b_items`)

The file is committed with this FIX as the sidecar `design/FIX_sweep_1122c_rows.rs`, sha256
`674772e0d3863e1a006e67a7c34fbd31cff65fb31c1097ef48532d3cc48d82ed`. The build copies it byte for byte to `crates/mr-cli/tests/sw1122c_items.rs` (the
gate's `rows` stage checks the copy with `cmp`) and adds `#[path = "sw1122c_items.rs"] mod sw1122c_items;` to
`tests/all.rs` after `mod sw1122b_items;`. TRACE rows: the Rule cell and the row text here are binding.

Fixtures, all on **signet** (`--network signet`, the fj1 tip `fj1_common::create_output` appends; the fj1 key records
serve signet unchanged):

- **J**: `--shapes <J1_TEMPLATE> --seat-map B,D --seeds <D> --keys <B@0 r0> <D@1 r0> --role alice=creator:B,D`
  (J1_TEMPLATE `wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))`: seed B alone spends @0 today; D only after the
  delay).
- **A1**: addendum of J, `--no-other-addenda --shapes wsh(or_d(pk(@2),and_v(v:pkh(@1),older(52560)))) --word1 @2=<F>
  --keys <D@1 r0> <F@2 r0> --role alice=creator:B,D,F` (seed F alone spends @2 today).
- **S**: room successor of J, `--supersedes J --no-other-addenda --room 16 --shapes wsh(and_v(v:pk(@0),multi(2,@1,@2)))
  --word1 @2=<F> --keys <B@0 r1> <D@1 r1> <F@2 r0> --role alice=creator:B,D,F` (B never spends alone; B,D never hold
  every seat). **S'**: the same given `--card A1` in place of `--no-other-addenda` and without `--word1`, F at r1.
- **ADD(S; cards; F round)**: `--addendum-to S --no-other-addenda --card <each> --no-other-retired-cards --shapes
  wsh(multi(2,@2,@3)) --word1 @3=<G> --keys <F@2 r(round)> <G@3 r0>`.
- **SS**: room successor of S, `--supersedes S --no-other-addenda --card J --no-other-retired-cards --room 16 --shapes
  wsh(and_v(v:pk(@0),multi(2,@1,@2))) --keys <B@0 r2> <D@1 r2> <F@2 r1>`.
- **AL**: live addendum of S, `--addendum-to S --no-other-addenda --card J --no-other-retired-cards --shapes
  wsh(or_d(pk(@3),and_v(v:pkh(@2),older(52560)))) --word1 @3=<G> --keys <F@2 r0> <G@3 r0> --role
  alice=creator:B,D,F,G` (seed G alone spends @3 today).

Rows (the exact lines are `mr: ` + the text; SPENDS<i> is the spends-today text at epoch 0 with path `(@<i>)`):

1. **`sw1122c_addendum_heir_spends_retired_today`** (P, RED). ADD(S; J; 0) with `--role alice=creator:B,D,F,G`
   exits 0 (control). With `bob=heir:B` added: exit 1, stderr's last line exactly "mr: heir bob's kit spends today:
   its seeds satisfy a path of slot 0 that is open for a deposit at the tip at epoch 0 (@0): the heir never holds a
   path that spends today". At RED: exit 0 (kit bob: retired J's copy and "ms1 plates: seed B"). Mutant caught: the
   master skip kept.
2. **`sw1122c_addendum_heir_every_seat_of_retired`** (P, RED). ADD(S; J; 0) with `alice=creator:B,D,F,G` and
   `bob=heir:B,D`: exit 1, stderr's last line exactly "mr: heir bob's kit would hold every seat: the heir never holds
   every seed". At RED: exit 0. Mutant caught: retired cards read in the spend-today test only (the run then prints
   SPENDS0, and the exact line fails).
3. **`sw1122c_successor_heir_spends_retired_today`** (P, RED). SS with `alice=creator:B,D,F` exits 0 (control); with
   `bob=heir:B` added: exit 1, last line exactly SPENDS0. At RED: exit 0. Mutant caught: retired cards read on an
   addendum run only.
4. **`sw1122c_retired_addendum_heir_spends_today`** (P, RED). ADD(S'; J, A1; 1) with `alice=creator:B,D,F,G` exits 0
   (control); with `bob=heir:F` added: exit 1, last line exactly SPENDS2 ("… at epoch 0 (@2): …"). At RED: exit 0.
   Mutant caught: retired base cards read, retired addenda skipped (measured: this row alone fails, `left: Some(0)`).
5. **`sw1122c_retired_card_delay_path_admitted`** (P, not RED). ADD(S; J; 0) with `alice=creator:B,D,F,G` and
   `bob=heir:D`: exit 0 (D spends J only after its delay). Master exits 0. Mutant caught: a retired card read with
   every path open (its timelocks ignored).
6. **`sw1122c_live_cards_read_before_retired`** (P, not RED). `--addendum-to S --card J --card AL
   --no-other-retired-cards --shapes wsh(multi(2,@2,@4)) --word1 @4=<H> --keys <F@2 r0> <H@4 r0> --role
   alice=creator:B,D,F,G,H --role bob=heir:B,G` (retired J given before live AL; B alone spends J, G alone spends
   AL): exit 1, last line exactly SPENDS3 ("… at epoch 0 (@3): …", AL's). Master prints the same (it reads no retired
   card). Mutant caught: the cards read in the order given (measured: this row alone fails, `left` SPENDS0).

Not "printed" rows: `create`'s arguments are the test's; `scripts/trace-runs-rows.txt` gains no line.

## 6. RED rows run on master 2941f216, and the tests that change (measured)

RED: the six rows (this sidecar's content, copied into the tree and listed in `all.rs`, not committed there), master
code, `cargo nextest run --locked --build-jobs 6 -j 6 --no-fail-fast -E 'test(/sw1122c_/)'` (log
`/scratch/cache/sw1122c-red6.log`): `6 tests run: 2 passed, 4 failed, 5285 skipped`. Rows 1-4 fail, each with `left:
Some(0)`, `right: Some(1)` (4 of each in the log: exit 0 where 1 is decided), every control in them passing first.
Rows 5 and 6 pass (not RED, as stated: master reads no retired card). Dump (log `/scratch/cache/sw1122c-red-dump.log`):
row 1's run exits 0 and kit bob (heir) lists retired J's copy and "if this kit is new to this set: ms1 plates: seed B".

GREEN (scratch F1-F3, all six rows plus the seventeen sw1122/sw1122b rows, `-E 'test(/sw1122/)'`, log
`/scratch/cache/sw1122c-green-live-first.log`): `23 tests run: 23 passed`. Mutants (log
`/scratch/cache/sw1122c-mutant-order.log`, `…-mutant-addenda.log`): given order fails row 6 only; retired addenda
skipped fails row 4 only.

Tests that change: none. Full suite with F1 (given order) and the five rows, `cargo nextest run --locked --build-jobs 6
-j 6 --workspace --no-fail-fast` (log `/scratch/cache/sw1122c-full-fixed.log`): `5255 tests run: 5255 passed, 35
skipped`. With F1 as decided (live cards first) and the six rows (log `/scratch/cache/sw1122c-full-livefirst.log`): `5256
tests run: 5256 passed, 35 skipped`. `cargo clippy --locked --all-targets -- -D warnings` on F1-F3 with the rows:
clean (log `/scratch/cache/sw1122c-clippy.log`); `cargo fmt --check`: clean. No
existing test or golden pins the retired-card skip; the TRACE quote allowlist gains no entry.

## 7. Toolkit manual

None. `docs/manual/src/40-cli-reference/45-mr.md` at toolkit 7145d3a0 quotes neither refusal text (`grep -c` of
"spends today", "would hold every" and "heir never": 0 each) and does not describe the heir tests' chain reading (E96
changed it neither). No flag, verb or printed text changes, so `ci/toolkit-manual.rev` is not bumped.

## 8. Gate (for the build)

The repo's phase-close list (CLAUDE.md "Process gates"): `cargo nextest run --locked`, `cargo test --locked --doc`,
`cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, the doc job, `bash
ci/repro/vendor-freshness.sh`, `python3 scripts/trace-quote-check.py`. Then `bash scripts/sweep-1122c-fix-gate.sh`
(committed with this FIX; sha256 `dff5ee7f89f8dd129a06f773bfd85a256b7b0c73d586dddb778631b721112dd8`). Stages: `pre` (master: every OLD text
once, no NEW text, no E100), `spec` (S1-1..S1-4 and F4 applied, OLD gone, E100 once, the TRACE section with the six
row names), `code` (F1-F3, OLD gone), `rows` (the sidecar copied byte for byte; the six rows by exact name, 6 run and
6 pass), `trace` (the quote and runs checks). Its header states what it does not cover. Measured: section 10.

Mutants the builder runs, each against its row (the row must fail): the master skip (rows 1-4), retired cards in the
spend-today test only (row 2), retired cards on addenda only (row 3), retired addenda skipped (row 4), every path of a
retired card open (row 5), the given order (row 6).

TRACE: a new section "## FIX sweep-1122c (errata E100)" after the sweep-1122b section (L14735-14751), before "## Phase
close notes" (L14753), given verbatim in section 10 (the gate's `spec` stage checks each row's name and Quote, and
each Quote in the spec).

## 9. Spec-sentence to row coverage

| Spec sentence (after the delta) | Row |
|---|---|
| S1-1, retired cards read by the spend-today test | rows 1, 3 |
| S1-1, retired cards read by the every-seat test | row 2 |
| S1-1, each addendum of those (retired addenda) | row 4 |
| S1-1, read as those are (seat letters, epoch, timelocks) | row 5 |
| S1-1, after every live card given, in the order given | row 6 |
| S1-1, whether or not swept | no row: `mr` takes no sweep input, so no run can mark a card swept; F1 reads every retired card given (gate `code`) |
| S1-1, same texts, no override | rows 1-4 (exact lines); no override flag exists (no row) |
| S1-1, a second copy not read | unchanged code (`dup_of`); no row, as in 1122b |
| S1-2, S1-3 (pointers) | covered by the S1-1 rows |
| S1-4 (E100) | gate `spec` |

## 10. Gate measured at 2941f216

All on the author's worktree, logs under `/scratch/cache/`:

- `pre` on master 2941f216 (log `sw1122c-gate-pre.log`, and again on the committed head, `sw1122c-gate-pre2.log`):
  PASS, 21 ok lines.
- `spec code` on master (log `sw1122c-gate-red.log`): FAIL, 21 FAIL lines (the gate shown RED).
- On F1-F3 applied from `/scratch/cache/sw1122c-scratch-code.patch`, the spec delta S1-1..S1-4, F4 and the TRACE
  section applied by script, and the sidecar copied in: `spec code rows trace` (log `sw1122c-gate-green.log`) PASS, 38
  ok lines, rows `6 tests run: 6 passed`; after the TRACE Rule cells were final (below), `spec code trace` (log
  `sw1122c-gate-green2.log`) PASS, 35 ok lines, the trace quote and runs checks included.

The TRACE section, verbatim (the build inserts it as given, a blank line after it, and may set each Line cell to the
spec line that holds the Quote's first word after it wraps S1-1; the measured value, unwrapped, is L15946):

## FIX sweep-1122c (errata E100)

Spec §5c (errata E100). Rows in `crates/mr-cli/tests/sw1122c_items.rs`.

| Spec § | Line | Quote | Rule (short) | Kind | Phase | Test-row prefix | Gate |
|---|---|---|---|---|---|---|---|
| §5c | L15946 | "also run over every shape of each retired card given with `--card`" | ADD(S; J; 0) with `bob=heir:B`: exit 1, stderr's last line exactly "mr: heir bob's kit spends today: its seeds satisfy a path of slot 0 that is open for a deposit at the tip at epoch 0 (@0): the heir never holds a path that spends today" (seed B alone spends retired J today) | P | E100 | sw1122c_addendum_heir_spends_retired_today | GREEN |
| §5c | L15946 | "also run over every shape of each retired card given with `--card`" | ADD(S; J; 0) with `alice=creator:B,D,F,G` and `bob=heir:B,D`: exit 1, stderr's last line exactly "mr: heir bob's kit would hold every seat: the heir never holds every seed" | P | E100 | sw1122c_addendum_heir_every_seat_of_retired | GREEN |
| §5c | L15946 | "also run over every shape of each retired card given with `--card`" | SS (J retired) with `bob=heir:B`: exit 1, stderr's last line exactly the spends-today text with (@0) | P | E100 | sw1122c_successor_heir_spends_retired_today | GREEN |
| §5c | L15946 | "each card the live base card replaced, directly or through other successors, and each addendum of those" | ADD(S'; J, A1; 1) with `bob=heir:F`: exit 1, stderr's last line exactly the spends-today text with (@2) (seed F alone spends retired A1 today) | P | E100 | sw1122c_retired_addendum_heir_spends_today | GREEN |
| §5c | L15946 | "read as those are, with the same texts and no override" | ADD(S; J; 0) with `alice=creator:B,D,F,G` and `bob=heir:D`: exit 0 (D spends J only after its delay) | P | E100 | sw1122c_retired_card_delay_path_admitted | GREEN |
| §5c | L15946 | "after every live card given" | Retired J given before live AL, `bob=heir:B,G` (B alone spends J, G alone spends AL): exit 1, stderr's last line exactly the spends-today text with (@3), AL's path, not J's (@0) | P | E100 | sw1122c_live_cards_read_before_retired | GREEN |

## 11. STOPs

- **STOP-1 (wording; recommended (a)).** A refusal that a retired card's shape fires prints the existing text, whose
  path `(@<i>)` names a seat of that retired card. The holder sees no path of the new card that the heir spends, and
  sweeping the retired card does not lift the refusal (D3). Options: (a) the texts unchanged (D6, as Brian ruled
  "same texts" for the live cards given, E96; this FIX is written for (a)); (b) PROPOSED: when the shape that fires is
  a retired card's, append to either text " (retired card <d>, whose coins a late deposit can still reach: sweeping
  it does not lift this; give this heir another seed)", <d> the card digest (16 hex), which adds a printed text, a
  manual lockstep and a `ci/toolkit-manual.rev` bump. Recommended (a) now (the Critical closes on the decided
  texts), with (b) as a wording-review item (proposed FOLLOWUPS line in the author's report). The architect's open
  question 2 (the `(@0)` of a predecessor on a successor) is the same point for live cards.

## 12. FOLLOWUPS

This PR appends no FOLLOWUPS line. Proposed lines (to be direct-pushed after the build merges) are in the author's
report, coordinator `agent-reports/fix-doc-mr-sweep-1122c.md`.
