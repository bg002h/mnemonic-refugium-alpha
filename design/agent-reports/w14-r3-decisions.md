# W-14 r3 decision memo: MD35, MD36, builder 4.21

Author: Opus (xhigh brief). Decision memo only: the design is not edited, nothing is
committed, and no other part of the design is audited. Inputs: `design/DESIGN_w14_refugium_roles_seeds.md`
(draft r3), `design/agent-reports/builder-check-design-w14-r3.md` (rows 6.3-6.5, 4.21),
rulings file `refugium-coordinator/coordinator/status/design-q-cold-seat-derivation.md`
L80-L212 ("RF Ln"). Branch `design/w14-roles-seeds`, head 0585f380.

MD33 (a) (`--letters PLATE_LETTERS`) and MD34 (a) (W-14 grows no seed that fills no seat)
are assumed. Each item says whether its answer depends on them.

## Runs (today's grammar)

`mr` built from this branch: `CARGO_TARGET_DIR=/scratch/code/shibboleth/w14-regtest-probe/target
cargo build --locked -p mr-cli` (debug profile) → `mr 0.1.0-dev (0585f380)`. Card j1 (root
FX1, letters B and D) from `crates/mr-cli/tests/fj2_base/runs.json`, through
`bash design/w14-tools/childcheck.sh <mr> j1 FX1 <args…>`:

```
$ mr child --check --network testnet --letters MR1_CARD          # an empty <letters>, as printed
error: invalid value for '--letters <L,…>' at position 6 (not echoed)        (exit 2)
$ mr child --check --network testnet --letters '' MR1_CARD
error: a value is required for '--letters <L,…>' but none was supplied        (exit 2)
$ mr create --network testnet --addendum-to <j1> --root-letters ''
error: invalid value for '--root-letters <L,…>' …: give root letters B to P, comma-separated   (exit 2)
$ mr create --network testnet --addendum-to <j1> --root-letters none
error: invalid value for '--root-letters <L,…>' …: give root letters B to P, comma-separated   (exit 2)
$ mr child --network testnet --letters B --card <j1> MR1_CARD     # --card in a words run
error: the following required arguments were not provided: --check           (exit 2)
$ mr child --network testnet --letters B MR1_CARD                  # one level, words run
this root makes letters B and D
seat @0 letter B: child of this root at index 274147: matches
  stderr: root fingerprint with this passphrase: 6e47ee8e; network testnet, base index 274124
  stderr: (B's words, then) these words carry no passphrase: load them with none, …
(exit 0)
```

Code facts used: `--card` is `requires_all = ["check", "card"]` (`crates/mr-cli/src/child.rs:53`).
A selected seat with no fingerprint on the card still prints its words in a words run,
with the caveat "not checked against this card (no fingerprint): …" (`child.rs:247-256`).

---

## MD35: a root that grows no seat on its card (builder r3 row 6.4)

**The point.** §4.5 makes T11m's no-seat form a warning. So `create --root -` can finish
with a root that fills no seat. T8 and the root rehearsal line print for every root
(`rootrun.rs:933-935`, `kits.rs:3173-3181`). With no letter, each prints
`--letters <empty>`, which exits 2 (runs above). The root index line has no letter. On a
later card, G24 needs `--root-letters`, which cannot be empty (exit 2). G21 and G22 then
have nothing to compare.

When it happens: Guided never makes it, because the creator's own seats grow from the root
(MD7 (a), RF L196) and so do heirs' (R6, RF L159, L177). In Advanced it is a real plan: a
first card whose seats are all independent seeds (MULTI-SHAPE, RF L104), plus a root kept
for heirs added later on addenda (RF L162 "wants adding children later"; L188).

### (a) Refuse: a root given to `create` must grow a seat of that card

1. **mr.** After detection and T20c/T20r, a first-card run refuses, exit 1, no override,
   when root <n> fills no seat (no detected child, no expected seat): (proposed) "mr: root
   <n> grows no seat of this card: a root joins a set only on a card where it grows a seat,
   so nothing here could check its plate or name it on a later card. Grow at least one seat
   of this card from it, or leave its `--root -` out (a later seed can grow from a seat seed
   of this set)". The key-match refusal replaces the no-seat warning. T11m's other form
   (a named letter that no seat takes) stays a warning. Later cards are unchanged: every
   root of a set has at least one letter, so `--root-letters` is never empty. **GUI.** The
   Advanced seed plan refuses the same plan before the sitting, with the same text.
2. **Printed commands.** None change. T8, the rehearsal line, the index line and the
   later-card line always have at least one letter.
3. **Rulings.** C2 (RF L172) made mask-vs-card checks warnings and kept the key match as a
   refusal. This refusal reads only keys, so it fits C2's letter. In effect, though, it
   reverses r3's warning. It also closes the Advanced reserve-root plan, which strains the
   spirit of RF L162 and L188. C1 (L171, mask 0 allowed) is unaffected.
4. **Holder steps.** None in Guided. An Advanced creator with a reserve root must grow a
   seat from it now. The alternative is to grow later heirs from a seat seed (R6 Advanced,
   with G13), which puts every such heir under one signer.

### (b) Omit: allow it; print no check for that root, and give `--root-letters` a `none` value

1. **mr.** Lines for a root <n> that grew no seat of this card:
   - **T8.** Not printed for it.
   - **Root rehearsal line.** Not printed for it. Master already does the same: AT28
     never names a root plate with no letter on the card, so it "never names a run that
     fails as printed" (spec L22626-22630, owner 2026-10-14; also L22636-22639).
   - **No-seat warning.** It gains (proposed) "; nothing on this card checks root <n>'s plate
     or passphrase: the card that first grows a seat from it checks it (AT28)".
   - **Root index line.** It reads (proposed) "root <n>: its plate names letters <list | no
     letter>; it has grown no letter yet".
   - **Later-card line.** When this run's roots grew no letter, <list> becomes `none`.

   Then `create --root-letters none` (proposed) is taken alone, as `mr root --letters none`
   is (C1, §3.3). A letter given with it is a usage error, exit 2: "`--root-letters none`
   names no letter: give it alone".
   - **G24.** `none` satisfies it.
   - **G21.** It has no letter to compare, so the run prints (proposed) "warning:
     `--root-letters none`: no card of this set was grown from root <n>, so this run cannot
     check its plate or passphrase; this card's root check (AT28) is the first".
   - **G22.** It runs unchanged. It still refuses another root's plate whose children sit
     on the chain.
   - **AT26.** It reads "root <n> has made no letter" when the run grows nothing.
   - **AT28.** It counts `none` as "given `--root-letters`", so the run that first grows
     from the root prints its check.

   **GUI.** The Advanced plan may hold such a root, shown as "grows no seat yet". The GUI
   passes `--root-letters none` until the root grows. Guided never makes it.
2. **Printed commands** (new or changed, all proposed):
   - T8 and the rehearsal line for root <n>: not printed. No `mr child` line with an empty
     `--letters` remains.
   - Later-card line: "… give `create` `--root-letters none` on every later card of this set
     until a root grows a letter; then the letters of the line \"root <n>: … it has grown
     letters …\" in the newest card's notes".
   - G24's text adds: "(`none` when the line says it has grown no letter yet)".
   - "The first sitting" step 7 and "Rehearsing the root" step 1 add: "a root whose notes
     say it has grown no letter yet has no T8 line and no rehearsal line: skip it".
   - The AT28 command that the first growing card prints is unchanged, since `--check` with
     `--card` runs today: `mr child --check --network <net> --letters PLATE_LETTERS <new
     card strings> --card <base card strings> …`.
3. **Rulings.** It relies on C1 (RF L171: `none` is already ruled for `mr root --letters`),
   C2 (L172: the no-seat form stays a warning), L188 (a root grows letters at later
   sittings) and L162. It strains none.
4. **Holder steps.** None on day 0. On a later card the creator types `--root-letters none`
   (copied from the later-card line). That card's AT28 run is one the creator makes anyway
   for a grown seat. A passphrase misremembered between day 0 and the first growth is not
   caught, but nothing was grown under the day-0 passphrase, so no seed is lost. From then
   on the rehearsal line tests the passphrase the seeds were grown with.

### (c) Fingerprint: record the root's fingerprint and check it with no seat

1. **mr.** For a root that grew no seat:
   - **Index line.** It adds "root fingerprint with its passphrase: <fp>".
   - **T8 and the rehearsal line.** Each prints a card-less check:
     `mr child --check --network <net> --root-fingerprint <fp>` (proposed). It exits 0 only
     when the plate and the typed passphrase give <fp>.
   - **Later card.** `create` takes `--root-letters none --root-fingerprint <fp>`
     (proposed), and a fingerprint mismatch is refused in G21's place.

   **GUI.** The GUI prints the same lines and passes the flag.
2. **Printed commands.**
   - T8: "run `mr child --check --network <net> --root-fingerprint <fp>` at this sitting,
     typing the plate's ms1 string at its prompt; it exits 0 only when the plate and your
     passphrase give root fingerprint <fp> (it prints no words)".
   - Rehearsal line: the same command, yearly.
   - Later-card line: "`--root-letters none --root-fingerprint <fp>`".
3. **Rulings.** It strains none, but it adds two flags on two verbs for an Advanced-only
   case. The notes then hold a 32-bit passphrase oracle that master keeps out of them
   (spec L26934-26940 keeps only indexes there). That is a secret-handling point, which
   does not gate (operator ruling 2026-08-27), so it would be logged only.
4. **Holder steps.** One check per reserve root on day 0 and one per year. The creator
   copies <fp> into the later card.

**Advice lens.**
- (a) prints no new command.
- (b) prints no command with an empty list, and no check that needs a seat. AT28 at the
  first growth checks the grown seat by key.
- (c)'s check compares a full fingerprint.
- None can pass a miscut seat, because no seat depends on the root until it grows one.

**Dependencies.** None on MD34. Under MD33 (a), AT28 and the successor line already name only
the plates that grew a kept letter (master's wording), so (b) needs no PLATE_LETTERS change.
If MD33 went (c) instead (a per-root `--root-letters`), (b)'s value would be per root
(`<n>:none`).

**Recommendation: (b).** It keeps r3's warning and the Advanced plan of a root kept for later
heirs (RF L162, L188). It adds only the `none` value already ruled for `mr root` (C1), and it
follows master's own rule of printing no check for a plate with no letter. (a) is the
cheaper fallback if Brian would rather not support a root that grows nothing on day 0.

---

## MD36: a grandchild on a later card whose parent seat is on an earlier card (builder r3 row 6.5)

**The point.** Example: root 1 grows bob's D (seat @1, first card). D grows dana's K
(seat @5, an addendum, with fresh letter K). This is allowed by RF L188 and §4.8. On the
addendum, D's seat is a parent seat that no addendum shape uses, so it has no Fingerprints
entry (spec L20483-20516). Dana's regrow line names one card, MR1_CARD (the addendum), and
gives two routes:

- **Route P, plate D:** `mr child --parent - --network <net> --letters K MR1_CARD`
  (proposed `--parent -`). Level 1 is D's children. K's seat has its fingerprint, so this
  route works as designed.
- **Route Q, root 1's plate through D:** the regrow line's "same command and plate <Q>". For
  a root that is the root form, `mr child --network <net> --letters K MR1_CARD` (the
  proposed two-level walk on today's grammar). Level 1 is root 1's children. D's seat has
  no fingerprint here, so it never "matches". Level 2 never starts, and K fails (exit 1).
  This command fails as printed.

The fix that adds the base card hits `--card`, which requires `--check` (exit 2, run
above). MD30 (a) (RF L210) rules that one run walks both levels.

### (a) Walk-through: level 2 also starts from a level-1 letter whose seat has no fingerprint

1. **mr.** §4.4's walk reads (proposed): "level 2: for each level-1 letter whose seat matched,
   or has no fingerprint on the cards given (an addendum's unused parent seat), that
   letter's child's children at the card letters not yet matched; a level-2 seat matches
   only by its own fingerprint". D's line stays "seat @1: no fingerprint on the card (or
   `00000000`): not checked" (printed only when D is in `--letters`). K's line reads
   (proposed) "seat @5 letter K: grown from seed D (this plate's child, seat @1, which has no
   fingerprint on this card) at index <n>: matches". The words heading is unchanged. This
   matches today's handling of a seat with no fingerprint, which is treated as the
   letter's child and printed with a caveat (`child.rs:247-256`).

   Cost: at most one extra walk per such letter, and only while a card letter is still
   unmatched. That is about 15 walks, each well under a second (§4.2).

   **GUI.** The kit sheet prints the same regrow line. Sitting S4 grows from the parent's
   words and is unaffected.
2. **Printed commands.** None change. Route Q stays `mr child --network <net> --letters K
   MR1_CARD`, and G15's grandchild form is unchanged too.

   It also settles the fix for builder row 6.3 (WRONG). AT29's grandchild command drops
   `<chain cards>` and reads `mr child --network <net> --letters <L> <card strings>`. On a
   successor the positional card holds every kept seat (builder 6.3), and on an addendum
   the walk-through covers the unused parent seat.
3. **Rulings.** It keeps MD30 (a)'s single run (RF L210) and L192's "card seat keys + level by
   level walk". It strains none. It changes only the design's own wording, "for each
   level-1 match".
4. **Holder steps.** None added.

### (b) Chain cards: `--card` is allowed in a words run, and the regrow line names the base card

1. **mr.** `--card` becomes `requires = "card"` (proposed: no `--check` needed). The chain's
   fingerprints fill D's seat by master's rule for unused parent seats, "in every verb"
   (spec L20483-20510). A words run should read the chain with `ChainUse::Warn`, not
   `Refuse`, so that a later successor does not make an old regrow line fail. A card that
   is not linked is still refused. **GUI.** The kit sheet prints the two-card line.
2. **Printed commands** (proposed):
   - Route Q for a grandchild whose parent seat has no fingerprint on this card: "… with
     `mr child --network <net> --letters K MR1_CARD --card BASE_CARD`, BASE_CARD the
     strings of card <d> (set <set id>), in this kit as \"a copy of card <d>\"". New kits
     get every chain card's copy (spec L21905-21907).
   - G15's grandchild form: the same.
   - AT29's `<chain cards>` form then runs as printed.
3. **Rulings.** It keeps MD30 (a). It strains no ruling. It reverses §4.4's "`--card` with
   `--check`" (design text). A run that is not refused on chain findings is new for
   `mr child`.
4. **Holder steps.** Find the base card in the kit and enter two cards in place of one.

### (c) Two runs: route Q prints root → D, then D → K

1. **mr.** No walk change. For a grandchild whose parent seat has no fingerprint on this
   card, the regrow line prints two runs for route Q. **GUI.** It prints the same text.
2. **Printed commands:**
   - Run 1: `mr child --network <net> --letters D BASE_CARD`, typing root 1's plate (today's
     grammar, one level; the j1 run above has this form and exits 0). It prints D's words,
     checked by D's fingerprint on the base card.
   - Run 2: `mr child --parent - --network <net> --letters K MR1_CARD` (proposed
     `--parent -`), typing D's words from run 1.
   - G15's grandchild form changes the same way.
3. **Rulings.** It strains MD30 (a) (RF L210: one run walks both levels). It also breaks the
   design's "No printed check needs a child's words typed back" (§4.4). It fits L192's
   earlier "level by level" wording.
4. **Holder steps.** Read 24 words off the screen and type them back. Two runs, and an
   heir's seed words shown to whoever runs it.

**Advice lens.**
- (a): a wrong root plate or passphrase gives a wrong D, and so a K that fails (exit 1).
  A matching K is a full fingerprint match on K's own seat. No printed check names D's
  letter on a card where D has no fingerprint, so none fails as printed.
- (b): fingerprint matches too. It is safe only with `Warn`, since `Refuse` could make a
  years-old line fail after the chain moves.
- (c): each run is checked by fingerprint.
- None can pass a miscut seat.
- Not checked, for all three: a parent seated on a sibling addendum (not the base). Whether
  a later addendum's seat map carries that letter decides whether (a)'s single card
  reaches it. The fold should check this.

**Dependencies.** None on MD33 or MD34. AT28's chain-mode `--check` already gets D's
fingerprint from `--card`.

**Recommendation: (a).** It keeps the one-card regrow line and MD30 (a)'s single run with no
grammar change. It decides 6.3's AT29 fix the same way. Matching stays on the grandchild's
own fingerprint, so a wrong plate or passphrase still fails.

---

## 4.21 (NIT): where "(block <H>)" goes in MD32 (a)'s gift labels

Q18 (RF L150) fixes the path form "estimated to open between <early> and <late> (block N)".
MD32 (a) (RF L210) adds the gift labels. The labels belong to the GUI (picker, ruler, kit
sheet): the design gives `mr` no birthday input (§8.3), so `mr` prints none. Example values
come from `python3 -I design/w14-tools/giftband.py`, re-run: tip 973,352 at 1,793,000,000,
first birthday 2027-10-26, Δ 52,560.

- **(a) Block before the label.** Q18's form stays a literal prefix, then ": <label>".
  - Epoch 0: "estimated to open between <early> and <late> (block <H>): likely after the
    birthday". Example: "estimated to open between 2027-10-26 and 2027-12-03 (block
    1,028,631): likely after the birthday".
  - Later epochs: "estimated to open between <early> and <late> (block <H>): the birthday
    falls in this range". Example: "estimated to open between 2028-10-06 and 2028-12-20
    (block 1,081,191): the birthday falls in this range".
  - The Advanced late-edge single gift: "… (block <H>): likely before the birthday".
- **(b) Block after the label.** Epoch 0: "estimated to open between <early> and <late>:
  likely after the birthday (block <H>)". Later: "estimated to open between <early> and
  <late>: the birthday falls in this range (block <H>)". This reads as if the block belonged
  to the birthday. It also breaks Q18's form as a substring.

**Recommendation: (a).** Every path line keeps Q18's exact form, so one pattern covers them
all, and MD32's label is appended unchanged.

---

## Noticed, outside the three items (not checked further)

G21 compares every letter of `--root-letters` with the given root's children. In a set with
two roots and one `--root-letters` list, giving either root in the own-root form would fail
G21 on the other root's letters. Card j3b is an example: root 2 given with B,C,D,E,F,G,H
fails on B. The create-side twin of MD33 is worth one look in the fold or the panel.

---

## MD37: one `--root-letters` list in a set with two or more roots (the create-side twin of MD33)

Added at the coordinator's request, after commit 1253508a. The earlier sections are
unchanged.

**The point.** Master's `--root-letters` is one list for every root of the set: "the letters
your set's roots made" (spec L22255-22260). A seat is root-made when its letter is in that
list (L22267-22272). W-14's own-root form (§4.8) reads the same list as **the given root's**
letters:

- **G25** (usage, exit 2, before the passphrase). A listed letter that the given plate does
  not name needs `--root-added <L>=<date>`.
- **G21** (exit 1). A listed letter on a chain seat that has a fingerprint is refused when the
  given root's child at that letter differs.
- **AT26.** It prints "root <n> has now made letters <list>", where <list> is
  `--root-letters` plus this run's letters.

Card j3b has root 1 (B,C,D,G,H) and root 2 (E,F). Give root 1 with the union list
B,C,D,E,F,G,H:

- **First, G25.** It asks for `--root-added` dates for E and F, letters root 1 never grew.
- **Then, G21.** It refuses on E.
- **If the holder drops E and F instead**, as G21's "check … the letters of `--root-letters`"
  invites, the run passes. But E and F are then no longer root-made on this card, so T21,
  AT28, AT29, the closure and the alone-spend table leave them out. The only exception is
  when `--grown @i=root` names them. The GUI does that (5.2 (a)); a CLI holder may not. That
  is a wrong printed result, not a clean refusal.

The same one-list limit is MD33's. On a later card, `mr` cannot say which root grew which
letter. So AT28 and the successor's rehearsal line need MD33 (a)'s PLATE_LETTERS, and a later
card cannot split the line "root <n>: … it has grown letters …" (C5, RF L175) by root.

**A weakness of MD33 (a) that this run shows.** A `--letters` list that leaves a letter out
checks fewer seats and still exits 0. Today, on j3b with plate FX3, `--letters B,C,D` exits 0
and never checks G or H:

```
$ mr child --check --network testnet --letters B,C,D,G,H MR1_CARD   # card j3b, plate FX3 (root 1)
… five "matches" lines, "letter B/C/D/G/H: matched"                                   (exit 0)
$ mr child --check --network testnet --letters E,F MR1_CARD         # card j3b, plate FX4 (root 2)
seat @2 letter E: child of this root at index 274128: matches
seat @4 letter F: child of this root at index 274152: matches                         (exit 0)
$ mr child --check --network testnet --letters B,C,D MR1_CARD       # FX3, G and H left out
seat @0 … B … matches / seat @1 … C … matches / seat @3 … D … matches                 (exit 0)
```

Under MD12 (a), a left-out letter that fails is only information. PLATE_LETTERS is filled
by hand: the intersection of two notes lines, plus the grown-from line. So a holder who
under-fills it can pass a miscut seat.

Today's parser takes only one list:

```
$ mr create --network testnet --addendum-to <j3b> … --root - --root-letters 1:B,C,D,G,H
error: invalid value for '--root-letters <L,…>' …: give root letters B to P, comma-separated     (exit 2)
$ mr create --network testnet --addendum-to <j3b> --no-other-addenda --shapes <file> --root - --root-letters B,C,D,E,F,G,H
mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. … (AT21; W-14 deletes it)   (exit 1)
```

### (a) Per root: `--root-letters <n>:<L,…>`, one value per root (MD33 (c))

1. **mr: the flag.** `--root-letters <n>:<L,…>` (proposed) is repeatable, one value per root
   of the set. <n> is the root's number in the notes' line "root <n>: …".
   - The bare `--root-letters <L,…>` stays and means a one-root set. Every Guided set is one
     (R6, MD7 (a)).
   - With MD35 (b), a root that has grown nothing takes `<n>:none`, given only for a root
     this run gives.
   - A letter in two lists is a usage error, exit 2: (proposed) "`--root-letters`: letter <L>
     is in the lists of roots <n> and <m>: one letter is one seed".
   - The union of all the lists is master's list. Root-made seats, T21, AT87c, AT26b, AT29,
     AT22 and the closure read it unchanged. `mr lost-or-stolen` takes the same forms and
     uses the union, as today, so naming `root` stolen still marks every root's letters and
     nothing narrows.

   **mr: the own-root form.** After the passphrase, the given root is identified as the root
   <n> whose listed letters (on chain seats with a fingerprint) its children match.
   - **G21 when no list matches.** (proposed) "the root given made none of the letters of
     `--root-letters` with this passphrase: check its plate and passphrase, and each
     `--root-letters <n>:…` against the lines \"root <n>: … it has grown letters …\" in the
     newest card's notes".
   - **G21 when some letters of list <n> match and others do not.** Today's G21 text, naming
     root <n>.
   - **G22.** It checks the given root's own list only.
   - **G25.** It also reads the given root's own list only, so it moves after the key match
     and stays exit 2.
   - **AT26.** It prints "root <n> has now made letters <its list plus this run's>".

   **GUI.** It passes one `--root-letters <n>:…` per root; it knows each root's letters.
2. **Printed commands** (proposed):
   - **Later-card line** (first card): "give `create` `--root-letters 1:B,C,D,G,H
     --root-letters 2:E,F` on every later card of this set" (j3b's values). A one-root set
     keeps today's form, "`--root-letters B,D`".
   - **AT28 (MD33 → (c)).** One literal command per root plate:
     - "with root 1's plate: `mr child --check --network <net> --letters B,C,D,G,H <new card
       strings> <chain cards>`; with root 2's plate: `mr child --check --network <net>
       --letters E,F <new card strings> <chain cards>`".
     - Each list is that root's kept grown letters, plus the letters the grown-from line
       grows from them (`--grown` values and detection).
     - A root with no kept letter is not named (master's rule, spec L22626-22630).
     - On j3b these per-root commands exit 0 (runs above). Under W-14, the union form run
       once per plate exits 1 (§4.4).
   - **The successor's rehearsal line.** The same, with MR1_CARD.
   - **G24, G25, AT87c, AT26b, the `--root-letters` help, and the pages that quote the
     line:** "one `--root-letters <n>:<letters>` per line \"root <n>: … it has grown letters
     …\" (the bare list when the set has one root)".
   - **AT47's printed successor command.** It echoes the per-root values.
3. **Rulings.** It relies on C5 (RF L175: the full per-root index line at every sitting) and
   L188 (a root grows at later sittings, so each root's list changes card by card). It
   strains none; it is MD33's own option (c), which no ruling decides.

   Reach, by `grep -c -- '--root-letters'`:

   | Place | Lines |
   |---|---|
   | Master spec | 69 |
   | Code | 62, in 13 files under `crates/*/src` |
   | Design | 41 |
   | GUI (`refugium-wallet` origin/main) | 1 spec line, 2 test lines |

   The bare form stays valid, so one-root texts change only in wording.
4. **Holder steps.** Copy one list per root from lines the notes print ready to copy. A
   one-root set adds none.

### (b) All roots: on a multi-root set, the own-root form takes every root

1. **mr: the own-root form.** G21 checks each listed letter (on a chain seat with a
   fingerprint) against every root given. A letter passes when one given root's child
   matches. When none does: (proposed) "letter <L> (seat @<i> of card <d>) is no given
   root's child with the passphrases typed: give every root plate of this set (`--root -`
   once each, in the order of the notes' lines root 1, root 2, …), and check
   `--root-letters`". G25 reads the masks of all the given plates. Matching by key splits the
   list per root for this run, so AT26 and the index lines print per root.

   **mr: runs without `--root -`.** An addendum or successor that grows nothing from a root
   still has one list. Its AT28 and the successor's rehearsal line keep MD33 (a)'s
   `--letters PLATE_LETTERS`.

   **GUI.** It asks for every root plate at such a sitting.
2. **Printed commands.** The G21 and G25 texts change. AT28 is literal per root only on
   own-root runs; elsewhere it stays the placeholder.
3. **Rulings.** None strained in words. Root numbers come from the order given, and nothing
   checks them. A swap renames the roots in the new notes, and a later rehearsal then fails
   (exit 1).
4. **Holder steps.** Every root plate and passphrase at every sitting that grows from any
   root, and root plates are stored apart.

### (c) One root: the own-root form serves one-root sets only

1. **mr.** G21 and G25 check as written. Their texts add the way out: (proposed) "if this set
   has more than one root, grow the new seed from a seat seed of this set (`mr child --parent
   -`), or give it an ordinary seed". Before the passphrase, G25 cannot tell another root's
   letter from a typo, so its text must name both causes. MD33 (a) stays. **GUI.** It offers
   root growth on later cards only in one-root Refugiums.
2. **Printed commands.** The G21 and G25 texts change. AT28 keeps `--letters PLATE_LETTERS`
   when there are two or more roots.
3. **Rulings.** It strains L188 (RF: any seed already on the chain, a root included, may grow
   a later seat) for multi-root sets. It keeps MD33 (a)'s under-fill weakness.
4. **Holder steps.** None added. Advanced multi-root creators lose root growth on later
   cards.

**Advice lens.**
- (a): every printed command is literal and runs as printed (the j3b per-root runs exit 0).
  No hand-filled list can leave a seat out. A wrong plate or passphrase matches no list
  (G21, exit 1).
- (b): G21 still refuses a wrong plate or passphrase. But the placeholder, and its
  under-fill risk, remain on every run without a root.
- (c): no new failure, but the under-fill risk stays, and G25's advice must cover two
  causes.

**Dependencies.** MD35 (b) becomes `<n>:none` in (a). MD34: none.

**Recommendation: (a). MD33's recommendation changes from (a) to (c).** One grammar change
covers both items: a per-root `--root-letters`, with the bare list kept for one root. Every
own-root check then compares the given root with its own letters. AT28 and the successor's
rehearsal line print one literal command per root plate, in place of a placeholder that a
holder can under-fill and so pass a miscut seat. One-root sets, which include every Guided
set, type what they type today.

---

## MD36: sibling addendum check

**The question.** A grandchild's parent seat may come from a sibling addendum: one added
by another addendum A of the same base N. Does a later addendum A3 carry that seat's letter,
so that MD36 (a)'s one-card walk reaches it?

**The code.** It carries it whenever A is given to A3's run:
- The run's live chain is the base and each addendum given with `--card`
  (`crates/mr-codec/src/app/create/chainrun.rs:804-806`).
- Its first new seat is 1 + the highest card seat of the base and those addenda
  (`crates/mr-codec/src/chain.rs:835-839`).
- Every seat below that takes its letter from the first live card that has the seat
  (`chainrun.rs:853-862`).
- The card's seat map is those kept letters, then the new seats' letters
  (`crates/mr-codec/src/app/create.rs:2079`).
- `mr child` walks every letter of the card's seat map (`crates/mr-cli/src/child.rs:182`).

**The run.** A temporary test, appended to `crates/mr-cli/tests/fj1_add.rs` with the fj1
fixtures, run once and then removed (`git status` clean afterwards):

```
CARGO_TARGET_DIR=/scratch/code/shibboleth/w14-regtest-probe/target \
  cargo nextest run --locked -p mr-cli --test cli_tests -E 'test(/zz_w14_sibling_probe$/)' --no-capture
```

The cards:
- N has seats B, C, F.
- A is fixture A: an addendum of N that adds @3 with letter G.
- A3 is `create --addendum-to N --card A --shapes 'wsh(multi(2,@1,@4))' --word1
  @4=<H's word 1> --keys @1=<C> @4=<H>`. It adds @4 with letter H. None of A3's shapes uses
  @3.

Output (letters as numbers: 1 = B, 2 = C, 5 = F, 6 = G, 7 = H):

```
PROBE N  letters [1, 2, 5] fps [Some(8d8cd58a), Some(b5120337), Some(c022b94b)]
PROBE A  link Some(Addendum { parent_set_id: […], sigma_base: 2, n_new: 1 })
PROBE A  letters [1, 2, 5, 6] fps [Some(8d8cd58a), None, None, Some(2a3ed0c9)]
PROBE A3 link Some(Addendum { parent_set_id: […], sigma_base: 3, n_new: 1 })
PROBE A3 letters [1, 2, 5, 6, 7] fps [None, Some(b5120337), None, None, Some(a1a84962)]
        PASS [   0.130s] (1/1) mr-cli::cli_tests fj1_add::zz_w14_sibling_probe
```

A3 carries sibling A's seat @3, with letter G and no fingerprint. That is the same state as
an unused parent seat of the base. With G as K's parent and K at @4, `mr child` on A3 alone
sees letter G at @3, unchecked. MD36 (a) walks level 2 from it, and K matches by its own
fingerprint.

**Can A be missing from A3's run?** Not on a sound chain:
- `create` refuses `--no-other-addenda` when an addendum is given with `--card` (test
  `fj1_add_no_other_addenda_with_addendum_refused`, `crates/mr-cli/tests/fj1_add.rs:262`).
- G26 refuses `--grown @i=G` unless a card given to the run has G.
- A false `--no-other-addenda` that leaves A out puts A3's new seat on A's seat. Later
  readers then refuse the pair (the σ_base overlap text, `crates/mr-cli/tests/fj1_succ.rs:941`).
  That is a broken chain, outside MD36.

**Verdict: MD36 (a) holds.** One wording change: its "an addendum's unused parent seat"
reads "a seat of the card that no shape of it uses (a parent seat, or a sibling addendum's
seat)". Nothing else is needed.
