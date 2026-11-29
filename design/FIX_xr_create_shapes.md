# FIX: `create`'s shapes numbering, re-mint sheet, block warning and two printed remedies (xhigh review pass 2: s14 C-1, I-1, I-2; s11 I-1, I-2)

Decision source: coordinator report `agent-reports/xr-grade-mr-2.md` (refugium-coordinator), §0
(Fold J J1-J3 shipped, in scope), §1 job **mr-6** (s14 C-1 **Critical**; s14 I-1, I-2, s11 I-1,
I-2 **Important**; small-fix track), §3 (the stacked runs), §4 (s14 OQ-1: refuse, the reviewer's
text; s14 OQ-3: the reviewer's block text, "shape 0: " on a card of two or more shapes;
s11-verify: add the AT30 later-card row), §5 Q1 and §7 (order). Taken by the coordinator for
this document (brief `briefs/xr-fix-mr-6-author.md`): **Q1 = yes** (Brian may overturn it before
the build: item 2 is cut whole, see section 12), and the two same-class SEEDS_YOU_HOLD lines join
because each turns RED when run as printed (item 7, section 5).

Base: mr `e5f1e816c69ce3460037918294f4d2d55fb901ab` (origin/master after a fetch); every line
number below is at that commit. Toolkit manual: `docs/manual/src/40-cli-reference/45-mr.md` at
toolkit origin/master `3982c148842dc6be3a48be9f6be1e7d6bc432865`. Gate:
`scripts/xr-create-shapes-fix-gate.sh` (section 10). Track: small-fix (spec sentences and
printed text; no flag, type or command).

**P-1 and P-2 are ruled** (review r1, I-3 and I-2): item 2's first-card refusal and its manual
sentence also name the command's `@j` flags (P-1), and item 7's gloss on the line without
`--root` takes T20's head and its passphrase clause (P-2). The blocks carry the review's words;
the gate runs them.

**Merge master first.** `fix/xr-current-chain` (#170) changes `app/create.rs` (L2483-2536) and
`create/policy.rs` (`guards`, L103 and L246-264); `fix/xr-codec-refusals` changes `app/create.rs`
near L3369-3383, `kits.rs`, `lost.rs` and `network.rs`. Both land first (grade §7). This FIX's
hunks in a file they change: `app/create.rs` (items 1, 2, 4, 5) and `create/policy.rs` (item 4).
No hunk overlaps theirs: the gate's `heads` stage applies this FIX's code and tests blocks on the
base merged with #170 and with every code block of the codec FIX applied (section 10). The TRACE
section (section 8) is anchored on the "## Counts per phase" heading alone and the runs list is
appended, so both apply after those branches' own TRACE and runs-list additions. The builder
merges origin/master into the build branch before applying anything.

## 0. Items

1. **s14 C-1 (Critical): a room successor mints shape 0 with its seats permuted.** A room
   successor takes its shapes from `--shapes`, in card seats; `create` numbers block 0 by first
   occurrence and binds stored `@i` to card seat `i`, and a successor writes no shape 0 mapping
   (`header.rs:676`; spec L11136-11138), so a block 0 typed out of first-occurrence order mints,
   exit 0, a shape 0 bound to other seats than typed. Fix (taken as written, grade §4 s14
   OQ-1): refuse, exit 1, with the reviewer's text; stdout holds only the run's `root values given: …` line, no line of the card.
2. **Q1 (s14 OQ-4), the first-card form of item 1; cuttable whole.** On a first card a later
   block's `@j` names block 0's typed `@j` where block 0 has one and card seat `j` where it has
   not (`shapes.rs:280-287`), so a holder who types one person as `@j` in every block can get a
   later shape bound to another person (reviewer's `scratch/alias.out:37`, exit 0). Fix: `create`
   refuses, exit 1, a `--shapes` file of **two or more blocks** whose block 0 is out of
   first-occurrence order; a one-block file keeps today's renumbering and its "(typed @j)" notes.
   It has its own spec sentence (S2), code block (3.2), row (R2), TRACE row and manual sentence
   (M3); cutting it removes those five and nothing else (section 12).
3. **s14 I-1 (Important): the re-mint sheet's shapes file is refused as printed.** The kit notes
   and the bag sheet print "the shapes file, in full, every block verbatim" through the typed
   numbering's rewrite (`Numbering::line`), so a file whose block 0 is out of first-occurrence
   order prints as `template wsh(or_d(pk(@1 (typed @0)),…` and `create` refuses it as printed
   ("placeholder @0 occurs 2 times …"). Fix (taken as written): the file's own lines print as
   given, in `print_kits`, the bag sheet and `kit_views`. With item 2 the case is a one-block file
   (a two-block one is refused), so the row is one block (grade §1 mr-6). No spec change: spec
   L29195-29197 already says "every block verbatim".
4. **s14 I-2 (Important): a `--shapes` block's `slots classic` gets no repeated-rows warning.**
   Only `--preset classic` is read (`create.rs:4117`). Fix (taken as written, grade §4 s14
   OQ-3): the block form of the warning, naming `slots classic`, `slots none` and `slots FILE`,
   prefixed "shape <k>: " on a card of two or more shapes, shape 0 included.
5. **s11 I-1 (Important): "no master fingerprint known" offers a refused `--no-fingerprints`.**
   In a `--root` run (T2) and on a later card after a card with the Fingerprints TLV (AT30) the
   refusal ends "or pass `--no-fingerprints`", and the rerun it prints is refused. Fix (taken as
   written): the clause is left out where the run refuses the flag, as the capacity refusal's
   lever is (spec L11274). The AT30 row the grade owes (§4 s11-verify) is R6, its RED shown.
6. **s11 I-2 (Important): T20's SEEDS_YOU_HOLD names no separator.** J1's creator holds two
   root-made word sets; filled into the one pair of quotes as printed, the command is refused
   ("seed 1: … 48 words"). Fix (taken as written): the heir check's gloss, "comma-separated
   inside the one pair of quotes, or one pair of quotes each".
7. **The same class, two lines (joined: each RED when run as printed, rows R8 and R9).** (a) The
   closing checklist's first line without `--root` (`guard.rs:3215-3224`) glosses no
   SEEDS_YOU_HOLD at all; (b) the parentage check's gloss (`hotrun.rs:1348`) names no
   separator. Each, filled with two seeds' words in the one pair of quotes, exits 1 "seed 1: …
   48 words". Fix: (b) the same gloss words as item 6; (a) a gloss naming the separator, T20's
   head and its passphrase clause (review r1, I-2).

## 1. What the holder sees

Every line below is the run's output as the rows print it. "Before" is at the base; "after" is
with sections 2-4 applied.

**Item 1**, `create --supersedes N --no-other-addenda --room 16 --shapes F --keys @0=… @1=… @2=…
--role alice=creator:B --role bob=heir:C --role carol=cosigner:F --hot-cold-seed` (fixture N of
`fj1_common`, testnet), F's block 0 `wsh(or_d(multi(2,@1,@2),and_v(v:pk(@0),older(52560))))`,
block 1 N's `wsh(multi(2,@0,@1,@2))`:
- Before: exit 0. The card is minted; its shape 0 is
  `wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),older(52560))))` over card seats 0, 1, 2: the timelock
  key typed `@0` (alice's seat) is seat @2's (carol's). The role table says `@0 (typed @0)`.
- After: exit 1; stdout holds only the run's `root values given: …` line, no line of the card; stderr:

```text
mr: `--shapes` block 0 is the new card's shape 0, which must use exactly @0 … @2 in order of first occurrence (§3 *Shapes*); this block reads @1, @2, @0: put first a block whose seats occur in that order, in card seats (a first card's shape 0 as `create` printed it "in the stored numbering"), or, when no shape you keep does, start a new seed set (a successor never renumbers seats)
```

**Item 2**, `create` (first card, J1 of `root_fixtures`, testnet, no `--root`) with a two-block
`--shapes` file, block 0 `template wsh(or_d(pk(@1),and_v(v:pkh(@0),older(52560))))`, block 1
`template wsh(or_d(pk(@1),and_v(v:pkh(@0),older(60000))))`, each `slots none`:
- Before: exit 0; shape 0 stored as `wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))` with
  "(typed @j)" notes; shape 1's `@0` and `@1` are read through block 0's numbering.
- After: exit 1, nothing on stdout, stderr:

```text
mr: `--shapes` block 0 is the card's shape 0, which must use exactly @0 … @1 in order of first occurrence when later blocks follow (§3 *Shapes*); this block reads @1, @0: number the seats again so that block 0 reads @0 … @1 in that order, and give every later block and every `@j` of the command (`--keys`, `--round`, `--word1`, `--hot`, `--accept-typed-letter`) the same number for the same seat
```

- The same file with block 0 alone: unchanged, exit 0, with its "(typed @1)" notes.

**Item 3**, that one-block file (`template wsh(or_d(pk(@1),and_v(v:pkh(@0),older(52560))))`,
`slots none`), keys swapped to match. The kit notes' and the bag sheet's lines after "the shapes
file, in full, every block verbatim (give it to `create` as `--shapes FILE`):":
- Before (kit notes; the bag sheet the same after "  sheet in the bag: "):

```text
      template wsh(or_d(pk(@1 (typed @0)),and_v(v:pkh(@0 (typed @1)),older(52560))))
      slots none
```

- After:

```text
      template wsh(or_d(pk(@1),and_v(v:pkh(@0),older(52560))))
      slots none
```

  and `create` given those lines as `--shapes` mints the same card digest (before: exit 1,
  "placeholder @0 occurs 2 times: …"). Every other kit note keeps its "(typed @j)" rewrite. The
  API's `kit_views` notes change the same way.

**Item 4**, J1 (testnet) with `--shapes` blocks whose `slots classic` repeats a row:
- Before: no warning.
- After, a one-shape card (stderr, one line; `<D>` and `<time>` as `--preset classic` prints them):

```text
warning: `slots classic` repeats rows on this template: slot 16 repeats slot 15; a repeated slot has, at every epoch, the same spending paths and locks as the slot it repeats at that epoch, on other keys of the same seats, so funds moved to it from that slot within one epoch can be spent by the same seats at the same times, though it looks like a different wallet; the heir scans every repeat like any other slot (the default scan: <D> descriptors for 17 slots, <time>, of which 16 slots are distinct rows); spec §5b keeps these rows as they are: `slots none` gives one slot, and `slots FILE` a table whose rows differ
```

- On a card of two or more shapes the same text follows "warning: shape <k>: " (k = 0 for block
  0, as every later shape's warnings already say "shape <k>: ").
- `--preset classic` (no `--shapes`) is unchanged. A carry-over successor (no `--shapes`) prints no
  such warning, as before.

**Item 5**, J2 (`--root`, signet) with eve's seat @2 a privacy-preserving mk1 plate; and A on N
(`--addendum-to`, testnet) with seat @3 a privacy-preserving mk1 plate:
- Before: exit 1, `mr: seat 2: no master fingerprint known: give its device record or seed, or
  re-mint its plate with its origin fingerprint, or pass `--no-fingerprints`` (seat 3 on A); the
  rerun with `--no-fingerprints` exits 1 with T2 ("root mode needs fingerprints on the card: …")
  or AT30 ("the card this one follows carries fingerprints: …").
- After: exit 1:

```text
mr: seat 2: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint
```

  (seat 3 on A). A first card without `--root`, a room successor of a card without the TLV, and
  `upgrade` keep the clause.

**Item 6**, T20's line (closing checklist of every `--root` run). Before:

```text
… SEEDS_YOU_HOLD every word set `mr child` printed for this card, and every other seed your role lists that has no passphrase of its own: its ms1 plate or its words, and KEY_1, KEY_2 and so on those fresh records and plates, …
```

After:

```text
… SEEDS_YOU_HOLD every word set `mr child` printed for this card, and every other seed your role lists that has no passphrase of its own: its ms1 plate or its words, comma-separated inside the one pair of quotes, or one pair of quotes each, and KEY_1, KEY_2 and so on those fresh records and plates, …
```

**Item 7 (a)**, the closing checklist's first line without `--root` (`create` and `upgrade`,
creator role with letters). Before:

```text
this set is unrecoverable until this card is engraved and `mr verify MR1_CARD --network <net> --set-id <id> --seeds "SEEDS_YOU_HOLD" --keys "KEY_1" "KEY_2"` passes, MR1_CARD being this card's strings and KEY_1, KEY_2 and so on the record or plate of each seat, one quoted value each
```

After:

```text
this set is unrecoverable until this card is engraved and `mr verify MR1_CARD --network <net> --set-id <id> --seeds "SEEDS_YOU_HOLD" --keys "KEY_1" "KEY_2"` passes, MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1, KEY_2 and so on the record or plate of each seat, one quoted value each
```

A creator role with no letters keeps its line (no `--seeds`, no gloss).

**Item 7 (b)**, the parentage check's gloss (a hot run from the child's public record). Before:

```text
… (MR1_CARD this card; SEEDS_YOU_HOLD seed A and every other seed your role lists that has no passphrase of its own, a seed with its own passphrase given by its seat's plate or record in `--keys`; …
```

After:

```text
… (MR1_CARD this card; SEEDS_YOU_HOLD seed A and every other seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each, a seed with its own passphrase given by its seat's plate or record in `--keys`; …
```

## 2. Spec delta (`design/SPEC_refugium_mr1.md`)

The pairs apply in this order; each old text is found exactly once in the file as the earlier
pairs leave it (the gate's `text` stage). No errata entry: the sentences state the rule the
review graded and the coordinator took (as `fix/xr-codec-refusals` P3); see section 12.

### S1, §3 *Shapes*, L11088 (item 1)

<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
  mapping from its local `@j` to card seats. Members: shape k, epoch e,
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
  mapping from its local `@j` to card seats. Only an addendum writes
  shape 0's mapping (§5d), so a room successor's shape 0 is its
  `--shapes` block 0 as typed, in card seats: `create` refuses, exit 1,
  a room successor's block 0 whose seats do not occur as `@0 … @(n₀−1)`
  in order of first occurrence, never minting it with its seats
  permuted: "`--shapes` block 0 is the new card's shape 0, which must
  use exactly @0 … @<n₀−1> in order of first occurrence (§3 *Shapes*);
  this block reads <seats>: put first a block whose seats occur in that
  order, in card seats (a first card's shape 0 as `create` printed it
  "in the stored numbering"), or, when no shape you keep does, start a
  new seed set (a successor never renumbers seats)", <seats> the block's `@j` in their
  order of first occurrence, comma-separated (xhigh review s14 C-1).
  Members: shape k, epoch e,
```

### S2, §3 *Shapes*, after S1 (item 2)

<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
  order of first occurrence, comma-separated (xhigh review s14 C-1).
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
  order of first occurrence, comma-separated (xhigh review s14 C-1).
  On a first card a later block's `@j` is read in block 0's numbering
  (typed block 0's `@j` where it has one, card seat j where it has
  not), so `create` refuses, exit 1, a `--shapes` file of two or more
  blocks whose block 0 does not use `@0 … @(n₀−1)` in order of first
  occurrence, as typed (a `sortedmulti`'s keys and the tap branches
  too): "`--shapes` block 0 is the card's shape 0, which must use
  exactly @0 … @<n₀−1> in order of first occurrence when later blocks
  follow (§3 *Shapes*); this block reads <seats>: number the seats
  again so that block 0 reads @0 … @<n₀−1> in that order, and give
  every later block and every `@j` of the command (`--keys`, `--round`, `--word1`,
  `--hot`, `--accept-typed-letter`) the same number for the same seat";
  a one-block file is renumbered by first occurrence, as before (xhigh
  review s14 OQ-4).
```

### S3, §5d *What `create` checks, in order*, step 10, L22691 (item 1)

The refusal runs in `run_numbered`, after `chainrun::prelude` (steps 1-9). The grade's pointer
"§5d step 3's list (L22623-22627)" names the linking checks, which run before the letters; the
sentence goes where the code runs it.

<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
10. Today's `create` checks in today's order, on the new card: keys at
    their paths (today's no-key and path refusals, the no-key refusal
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
10. Today's `create` checks in today's order, on the new card: on a
    room successor, after block 0's template is read, its `--shapes`
    block 0's order of first occurrence (§3 *Shapes*, xhigh review s14
    C-1); keys at
    their paths (today's no-key and path refusals, the no-key refusal
```

### S4, §5b `classic`, L14404 (item 4)

<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
  I-1). `create` and
  `upgrade` refuse `classic` (P) when the template has no lock (L = 0):
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
  I-1). A `--shapes` block's `slots classic` warns as `--preset classic`
  does, naming `slots classic` for `--preset classic` and `slots none`
  and `slots FILE` for `--preset none` and `--slots` (which `--shapes`
  refuses, exit 2), prefixed `shape <k>: ` on a card of two or more
  shapes (xhigh review s14 I-2). A carry-over successor (no `--shapes`)
  prints no such warning, as before. `create` and
  `upgrade` refuse `classic` (P) when the template has no lock (L = 0):
```

### S5, §5c *Fingerprints on every card by default*, L17598 (item 5)

<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
    plate with its origin fingerprint, or pass `--no-fingerprints`"), so
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
    plate with its origin fingerprint, or pass `--no-fingerprints`"; the
    clause ", or pass `--no-fingerprints`" is left out where the run
    refuses that flag: in a `--root` run (T2) and on a later card that
    follows a card with the Fingerprints TLV (AT30), as §7's capacity
    refusal leaves out its lever, xhigh review s11 I-1), so
```

### S6, §6 *Unengraved sets*, L26237, and §7 `create` *Root mode: day-0 checks* T20, L27992 (item 6)

Each stays one line (the report's edit, taken as written).

<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
  `mr child` printed, every other one as its ms1 plate or its words, a
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
  `mr child` printed, every other one as its ms1 plate or its words, comma-separated inside the one pair of quotes, or one pair of quotes each, a
```
<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
  its own: its ms1 plate or its words> --keys <those fresh records and
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
  its own: its ms1 plate or its words, comma-separated inside the one pair of quotes, or one pair of quotes each> --keys <those fresh records and
```

### S7, §6 *Unengraved sets*, L26242-26244 and L26251, and §7 `create` the parentage check, L29495 (item 7)

<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
  "KEY_1" "KEY_2"` passes, MR1_CARD being this card's strings and
  KEY_1, KEY_2 and so on the record or plate of each seat, one quoted
  value each" (r19 I1: always both, whether or not any kit keeps mk1
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
  "KEY_1" "KEY_2"` passes, MR1_CARD being this card's strings,
  SEEDS_YOU_HOLD every seed your role lists that has no passphrase of
  its own, comma-separated inside the one pair of quotes, or one pair of
  quotes each (a seed with its own passphrase is given by its seat's
  record or plate in `--keys`), and KEY_1, KEY_2 and so on the record or
  plate of each seat, one quoted value each" (the gloss of
  SEEDS_YOU_HOLD, xhigh review s11 I-2's class; r19 I1: always both,
  whether or not any kit keeps mk1
```
<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
  holds no seed, so its line leaves `--seeds SEEDS_YOU_HOLD` out, W-14
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
  holds no seed, so its line leaves `--seeds SEEDS_YOU_HOLD` and its
  gloss out, W-14
```
<!-- gate:old design/SPEC_refugium_mr1.md -->
```text
  seed your role lists that has no passphrase of its own, a seed with
  its own passphrase given by its seat's plate or record in `--keys`;
```
<!-- gate:new design/SPEC_refugium_mr1.md -->
```text
  seed your role lists that has no passphrase of its own,
  comma-separated inside the one pair of quotes, or one pair of quotes
  each (xhigh review s11 I-2's class), a seed with
  its own passphrase given by its seat's plate or record in `--keys`;
```

## 3. Code delta

Each block applies on the base after the blocks before it (`git apply`, in document order). The
file overlap with the branches that land first is in the header: `app/create.rs` (3.1, 3.2, 3.4,
3.5) and `create/policy.rs` (3.4).

### 3.1 `crates/mr-codec/src/app/create.rs`: item 1, the room successor's refusal

The reviewer's hunk (`/scratch/cache/xr-s14/red/fix-C-1.patch`), `cargo fmt` applied.

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/app/create.rs b/crates/mr-codec/src/app/create.rs
index 9b942c7d..bfc7aa3a 100644
--- a/crates/mr-codec/src/app/create.rs
+++ b/crates/mr-codec/src/app/create.rs
@@ -1722,6 +1722,25 @@ fn run_numbered(
             (t, preset)
         }
     };
+    // Spec §3 *Shapes*: shape 0 uses exactly `@0 … @(n₀−1)`, in md1's order
+    // of first occurrence; only an addendum writes shape 0's mapping
+    // (`header.rs`), so a successor's block 0 typed in card seats in any
+    // other order is refused, never minted with its seats permuted.
+    if chain.as_ref().is_some_and(|c| c.shape0_mapping.is_none())
+        && t.typed_to_stored.iter().any(|(j, i)| *j != u32::from(*i))
+    {
+        let mut order: Vec<(u8, u32)> = t.typed_to_stored.iter().map(|(j, i)| (*i, *j)).collect();
+        order.sort_unstable();
+        return Err(Failure::fail(format!(
+            "`--shapes` block 0 is the new card's shape 0, which must use exactly @0 … @{} in order of first occurrence (§3 *Shapes*); this block reads {}: put first a block whose seats occur in that order, in card seats (a first card's shape 0 as `create` printed it \"in the stored numbering\"), or, when no shape you keep does, start a new seed set (a successor never renumbers seats)",
+            t.descriptor.n - 1,
+            order
+                .iter()
+                .map(|(_, j)| format!("@{j}"))
+                .collect::<Vec<_>>()
+                .join(", ")
+        )));
+    }
     // On a chain run every `@<i>` of `--keys`, `--word1`, `--replace` and
     // `--accept-typed-letter` is a card seat (spec §5d L20597-20599): the
     // identity numbering over the new card's seats.
```

### 3.2 `crates/mr-codec/src/app/create.rs`: item 2, the first-card refusal

Right after the numbering `nb` is built; `upgrade` never reaches it (its `specs` is empty). Its
context lines are not item 1's, so this block is dropped alone when item 2 is cut.

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/app/create.rs b/crates/mr-codec/src/app/create.rs
index bfc7aa3a..59fddcbe 100644
--- a/crates/mr-codec/src/app/create.rs
+++ b/crates/mr-codec/src/app/create.rs
@@ -1748,6 +1748,26 @@ fn run_numbered(
         Some(ch) => Numbering::new((0..ch.m).map(|c| (u32::from(c), c)).collect()),
         None => Numbering::new(t.typed_to_stored.clone()),
     };
+    // Spec §3 *Shapes*: on a first card a later block's `@j` is read by
+    // block 0's numbering, so a `--shapes` file of two or more blocks whose
+    // block 0 is not `@0 … @(n₀−1)` in order of first occurrence is
+    // refused; a one-block file is renumbered by first occurrence.
+    if chain.is_none()
+        && specs.len() > 1
+        && t.typed_to_stored.iter().any(|(j, i)| *j != u32::from(*i))
+    {
+        let mut order: Vec<(u8, u32)> = t.typed_to_stored.iter().map(|(j, i)| (*i, *j)).collect();
+        order.sort_unstable();
+        return Err(Failure::fail(format!(
+            "`--shapes` block 0 is the card's shape 0, which must use exactly @0 … @{n} in order of first occurrence when later blocks follow (§3 *Shapes*); this block reads {}: number the seats again so that block 0 reads @0 … @{n} in that order, and give every later block and every `@j` of the command (`--keys`, `--round`, `--word1`, `--hot`, `--accept-typed-letter`) the same number for the same seat",
+            order
+                .iter()
+                .map(|(_, j)| format!("@{j}"))
+                .collect::<Vec<_>>()
+                .join(", "),
+            n = t.descriptor.n - 1,
+        )));
+    }
     // The later shapes (spec §3 *Shapes*): each template in card seats,
     // written in rules 4 and 9's order, its own `@j` numbered by first
     // occurrence; `mapping[j]` its card seat. The numbering covers every
```

### 3.3 `crates/mr-codec/src/app/create/kitrun.rs`: item 3, the shapes file printed as given

The reviewer's hunks (`fix-I-1.patch`), `cargo fmt` applied. `mapped` finds the file's lines by
the head line's text (`kits.rs:4575-4577`), as the grade allows; the file's lines are the head's
following lines that are blank or start with two spaces (`kits.rs:4579-4585`).

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/app/create/kitrun.rs b/crates/mr-codec/src/app/create/kitrun.rs
index 1e5c6c6b..c6da219c 100644
--- a/crates/mr-codec/src/app/create/kitrun.rs
+++ b/crates/mr-codec/src/app/create/kitrun.rs
@@ -249,6 +249,26 @@ fn secret_notes(seeds: Option<&SeedSet>) -> BTreeSet<String> {
     out
 }
 
+/// The kit notes' head line of the re-mint sheet's shapes file (`kits.rs`).
+const SHAPES_FILE_HEAD: &str = "the shapes file, in full, every block verbatim";
+
+/// Each line of `lines` mapped to the typed numbering, but the shapes
+/// file's own lines (after its head line, each blank or indented), which
+/// are the file as given: `None` for those.
+fn mapped(lines: &[String], nb: &Numbering) -> Vec<Option<String>> {
+    let mut verbatim = false;
+    lines
+        .iter()
+        .map(|n| {
+            if verbatim && (n.is_empty() || n.starts_with("  ")) {
+                return None;
+            }
+            verbatim = n.starts_with(SHAPES_FILE_HEAD);
+            Some(nb.line(n))
+        })
+        .collect()
+}
+
 /// Prints the kits (errata E47 layout), the library's prints and warnings,
 /// and the `--heir-holds-hot-path` report. A note naming a seed's word 1 goes
 /// to the secret channel. `md1` is `Some` on an `upgrade` run, `true` when
@@ -269,12 +289,12 @@ pub fn print_kits(
         r.line(format!("kit {} ({}):", kit.name, kit.role.text()));
         r.lines(kit_body(kit, nb, md1, later));
         r.line("  notes:");
-        for n in &kit.notes {
+        for (n, m) in kit.notes.iter().zip(mapped(&kit.notes, nb)) {
             if secret.contains(n) {
                 hidden.push(format!("kit {} note: {}", kit.label, nb.line(n)));
                 r.line(public_note(n, nb, &secret));
             } else {
-                r.line(public_note(n, nb, &secret));
+                r.line(m.map_or_else(|| format!("    {n}"), |_| public_note(n, nb, &secret)));
             }
         }
     }
@@ -394,8 +414,11 @@ fn kit_body(
                 }
             ));
         out.push(format!("  bag label: \"{}\"", nb.line(&bag.label)));
-        for l in &bag.sheet {
-            out.push(format!("  sheet in the bag: {}", nb.line(l)));
+        for (l, m) in bag.sheet.iter().zip(mapped(&bag.sheet, nb)) {
+            out.push(format!(
+                "  sheet in the bag: {}",
+                m.unwrap_or_else(|| l.clone())
+            ));
         }
     }
     if let Some(h) = kit.mode.as_ref().and_then(|m| m.executor()) {
@@ -466,7 +489,11 @@ pub fn kit_views(
                 notes: kit
                     .notes
                     .iter()
-                    .map(|n| public_note(n, text.nb, &secret))
+                    .zip(mapped(&kit.notes, text.nb))
+                    .map(|(n, m)| match m {
+                        None if !secret.contains(n) => format!("    {n}"),
+                        _ => public_note(n, text.nb, &secret),
+                    })
                     .collect(),
                 plate_lines: plates
                     .iter()
```

### 3.4 `crates/mr-codec/src/app/create/policy.rs` and `app/create.rs`: item 4, the block warning

The reviewer's hunks (`fix-I-2.patch`), `cargo fmt` applied.

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/app/create.rs b/crates/mr-codec/src/app/create.rs
index 59fddcbe..e4b82b5c 100644
--- a/crates/mr-codec/src/app/create.rs
+++ b/crates/mr-codec/src/app/create.rs
@@ -4160,6 +4160,21 @@ fn run_numbered(
             r.warn(w);
         }
     }
+    // Spec §5b: a `--shapes` block's `slots classic` warns as `--preset
+    // classic` does, naming its shape on a card of two or more.
+    let classic =
+        |s: &shapes::Slots| matches!(s, shapes::Slots::Preset(p) if p.trim() == "classic");
+    if a.shapes.is_some() && spec0.is_some_and(|s| classic(&s.slots)) {
+        if let Some(w) =
+            policy::classic_repeat_warning_block(&rows, walk.units.len(), &ev, tip, horizon_years)
+        {
+            r.warn(if more.is_empty() {
+                w
+            } else {
+                format!("shape 0: {w}")
+            });
+        }
+    }
     r.lines(policy::scan_lines(&ev, tip, horizon_years));
     // The later shapes' blocks, as shape 0's (spec §6 *Per shape*).
     for (((x, b), mev), p) in more.iter().zip(&built).zip(&more_evs).zip(&more_pols) {
@@ -4196,6 +4211,18 @@ fn run_numbered(
         if describe::internal_key_spendable(&x.template.descriptor) && policy::row_tunes_lock(mev) {
             r.warn(format!("shape {}: {}", x.k, describe::TR_KEY_PATH_NOTICE));
         }
+        if a.shapes.is_some() && classic(&x.spec.slots) {
+            let (rows, _, _) = slots_of(&x.spec.slots, &x.walk, verb)?;
+            if let Some(w) = policy::classic_repeat_warning_block(
+                &rows,
+                x.walk.units.len(),
+                mev,
+                tip,
+                horizon_years,
+            ) {
+                r.warn(format!("shape {}: {w}", x.k));
+            }
+        }
         r.lines(policy::scan_lines(mev, tip, horizon_years));
     }
     // Spec §3 *Card length* (journeys round 6 fix-list items, item 3): the
diff --git a/crates/mr-codec/src/app/create/policy.rs b/crates/mr-codec/src/app/create/policy.rs
index 4d112818..7365f1b5 100644
--- a/crates/mr-codec/src/app/create/policy.rs
+++ b/crates/mr-codec/src/app/create/policy.rs
@@ -371,6 +371,26 @@ pub fn classic_repeat_warning(
     ))
 }
 
+/// [`classic_repeat_warning`] for a `--shapes` block's `slots classic`
+/// (spec §5b), in the block's own keys: `--preset` and `--slots` are
+/// refused with `--shapes`.
+pub fn classic_repeat_warning_block(
+    rows: &[mr_codec::eval::Row],
+    units: usize,
+    ev: &Evaluator,
+    tip: Tip,
+    horizon_years: u32,
+) -> Option<String> {
+    classic_repeat_warning(rows, units, ev, tip, horizon_years).map(|w| {
+        w.replacen("`--preset classic`", "`slots classic`", 1)
+            .replacen(
+                "`--preset none` gives one slot, and `--slots` a table",
+                "`slots none` gives one slot, and `slots FILE` a table",
+                1,
+            )
+    })
+}
+
 /// A scan of `descriptors` descriptors in words, by `export`'s estimator
 /// (errata E52 R2-32: `create` and `export` agree).
 pub fn scan_time(descriptors: u64) -> String {
```

### 3.5 `crates/mr-codec/src/app/create.rs`: item 5, the clause left out where the flag is refused

The reviewer's hunks (`/scratch/cache/xr-s11/plants/I-1-fix-no-fp-lever.diff`), `cargo fmt`
applied. `no_fp_lever` is the capacity lever's rule (`create.rs:3418-3448`) without its `fps_on`
term: `upgrade` always, otherwise not in a `--root` run, and on a chain run only a room successor
of a card without the TLV (which takes `--no-fingerprints`, `fj1_later_card_after_card_without_fingerprints`).

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/app/create.rs b/crates/mr-codec/src/app/create.rs
index e4b82b5c..dd77d9f1 100644
--- a/crates/mr-codec/src/app/create.rs
+++ b/crates/mr-codec/src/app/create.rs
@@ -1687,6 +1687,29 @@ fn run_numbered(
     // checks, T2 and the report's first line ran at step 1
     // (`rootrun::step1`, called by `run`).
     let root_mode = !a.root.is_empty();
+    // The "no master fingerprint known" refusal names `--no-fingerprints`
+    // only where the run takes that flag: never in a `--root` run (T2) or
+    // on a later card after one with the Fingerprints TLV (AT30), as the
+    // capacity refusal's lever (spec §3 *Shapes*).
+    let no_fp_lever = up.is_some()
+        || (!root_mode
+            && chain.as_ref().is_none_or(|ch| {
+                ch.kind == chainrun::Kind::Room
+                    && !ch.cards[0]
+                        .card
+                        .card_seats()
+                        .fingerprints
+                        .iter()
+                        .any(Option::is_some)
+            }));
+    let no_fp_unlever = |e: mr_codec::Error| -> Failure {
+        match e {
+            mr_codec::Error::SeatNoFingerprintKnown(i) if !no_fp_lever => Failure::fail(format!(
+                "seat {i}: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint"
+            )),
+            e => e.into(),
+        }
+    };
     let spec0 = specs.first();
     // The run's shape for the printed `mr current` lines (plan D9 (a)).
     let printed = |k: usize| (specs.len() > 1).then_some(k);
@@ -2771,7 +2794,7 @@ fn run_numbered(
                     skip_seat: hot_seat,
                     chain_kept: chain_kept.clone(),
                 };
-                let letters = seating::create_letters(&seats, &li)?;
+                let letters = seating::create_letters(&seats, &li).map_err(no_fp_unlever)?;
                 Ok((0..n)
                     .filter(|&i| Some(i as u8) != hot_seat)
                     .map(|i| KnownSeat {
@@ -2943,7 +2966,7 @@ fn run_numbered(
         chain_kept: chain_kept.clone(),
     };
     // Failures and warnings are mapped once, in `run`.
-    let letters = seating::create_letters(&seats, &li)?;
+    let letters = seating::create_letters(&seats, &li).map_err(no_fp_unlever)?;
     // `upgrade`: a given seed that derives a seat's key and disproves the
     // fingerprint the md1 declares there is refused once the letters are
     // known, before any line of the card (spec §5c *A seed that disproves a
```

### 3.6 `crates/mr-codec/src/error.rs`: item 6, T20's gloss

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/error.rs b/crates/mr-codec/src/error.rs
index e0c0eccd..052775cb 100644
--- a/crates/mr-codec/src/error.rs
+++ b/crates/mr-codec/src/error.rs
@@ -791,7 +791,7 @@ pub fn t20_line_chain(net: &str, set_id: &str, chain: &[Vec<String>]) -> String
         format!(" {}", crate::chain_text::chain_cards(chain))
     };
     format!(
-        "after `create`, export each seat's key again now from its loaded signer (a co-signer exports again from theirs; not the file given to `create`, which T20c already checked; a seat whose signer is not at this sitting: its mk1 plate) and run `mr verify MR1_CARD --network {net} --set-id {set_id} --seeds \"SEEDS_YOU_HOLD\" --keys \"KEY_1\" \"KEY_2\"{cards}`, MR1_CARD being this card's strings, SEEDS_YOU_HOLD every word set `mr child` printed for this card, and every other seed your role lists that has no passphrase of its own: its ms1 plate or its words, and KEY_1, KEY_2 and so on those fresh records and plates, one quoted value each (a seed with its own passphrase is given by its seat's record in `--keys`): it passes when it exits 0 and prints, for your seat, a line beginning `record <k> → seat @<i>` (a `, sc:…` suffix follows; it is the seat check, not a failure). If your signer's export has no fingerprint (you wrote `00000000` for `create`), write in its place the fingerprint `create` printed for that seat, as `[<fp>/<path>]XPUB`: a record left at `00000000` always fails this line. Deposit nothing until it passes. Never leave a seed out of `--seeds` to make this line pass. If it fails, never wipe a signer that holds someone else's seed (an heir's, a co-signer's, or yours from before); for a word set `mr child` printed (`mr child`, on the offline computer, and its prompt are where the root's passphrase is typed, never this line or a signer): {T23}; {}",
+        "after `create`, export each seat's key again now from its loaded signer (a co-signer exports again from theirs; not the file given to `create`, which T20c already checked; a seat whose signer is not at this sitting: its mk1 plate) and run `mr verify MR1_CARD --network {net} --set-id {set_id} --seeds \"SEEDS_YOU_HOLD\" --keys \"KEY_1\" \"KEY_2\"{cards}`, MR1_CARD being this card's strings, SEEDS_YOU_HOLD every word set `mr child` printed for this card, and every other seed your role lists that has no passphrase of its own: its ms1 plate or its words, comma-separated inside the one pair of quotes, or one pair of quotes each, and KEY_1, KEY_2 and so on those fresh records and plates, one quoted value each (a seed with its own passphrase is given by its seat's record in `--keys`): it passes when it exits 0 and prints, for your seat, a line beginning `record <k> → seat @<i>` (a `, sc:…` suffix follows; it is the seat check, not a failure). If your signer's export has no fingerprint (you wrote `00000000` for `create`), write in its place the fingerprint `create` printed for that seat, as `[<fp>/<path>]XPUB`: a record left at `00000000` always fails this line. Deposit nothing until it passes. Never leave a seed out of `--seeds` to make this line pass. If it fails, never wipe a signer that holds someone else's seed (an heir's, a co-signer's, or yours from before); for a word set `mr child` printed (`mr child`, on the offline computer, and its prompt are where the root's passphrase is typed, never this line or a signer): {T23}; {}",
         procedure_pointer(Procedure::WhenADay0CheckFails)
     )
 }
```

### 3.7 `crates/mr-codec/src/guard.rs` and `app/create/hotrun.rs`: item 7

<!-- gate:diff code -->
```diff
diff --git a/crates/mr-codec/src/app/create/hotrun.rs b/crates/mr-codec/src/app/create/hotrun.rs
index fa30b1ca..73e86538 100644
--- a/crates/mr-codec/src/app/create/hotrun.rs
+++ b/crates/mr-codec/src/app/create/hotrun.rs
@@ -1345,7 +1345,7 @@ impl HotRun {
             gloss.push_str("MD1_CARD the md1 card this card upgraded; ");
         }
         gloss.push_str(&format!(
-            "SEEDS_YOU_HOLD seed {l} and every other seed your role lists that has no passphrase of its own, a seed with its own passphrase given by its seat's plate or record in `--keys`; KEY_1, KEY_2 and so on the plate or record of each seat your kit holds one for, the hot seat's mk1 plate included, one quoted value each"
+            "SEEDS_YOU_HOLD seed {l} and every other seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each, a seed with its own passphrase given by its seat's plate or record in `--keys`; KEY_1, KEY_2 and so on the plate or record of each seat your kit holds one for, the hot seat's mk1 plate included, one quoted value each"
         ));
         if had_cards {
             gloss.push_str("; SIBLING_CARDS this run's `--sibling` and `--bundle-card` cards, each after its flag and with its `--sibling-keys`");
diff --git a/crates/mr-codec/src/guard.rs b/crates/mr-codec/src/guard.rs
index df189398..98540125 100644
--- a/crates/mr-codec/src/guard.rs
+++ b/crates/mr-codec/src/guard.rs
@@ -3215,12 +3215,20 @@ pub fn unengraved_lines_chain(chain: &[Vec<String>], u: &Unengraved) -> Vec<Stri
         out.push(format!(
             "this set is unrecoverable until this card is engraved and {v} --set-id {id}{} \
              --keys \"KEY_1\" \"KEY_2\"` passes, \
-             {CARD_PLACEHOLDER} being this card's strings and KEY_1, KEY_2 and so on the \
+             {CARD_PLACEHOLDER} being this card's strings{} KEY_1, KEY_2 and so on the \
              record or plate of each seat, one quoted value each",
             if u.seedless_creator {
                 ""
             } else {
                 " --seeds \"SEEDS_YOU_HOLD\""
+            },
+            if u.seedless_creator {
+                " and"
+            } else {
+                ", SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its \
+                 own, comma-separated inside the one pair of quotes, or one pair of quotes \
+                 each (a seed with its own passphrase is given by its seat's record or \
+                 plate in `--keys`), and"
             }
         ));
     }
```

## 4. New rows

Ten rows, in six existing suite files (no new file, so `tests/all.rs` is unchanged), each
placed beside the rows of its rule as the grade says (`fi4_shapes.rs`, `fj1_succ.rs`,
`fi6_create_root.rs` beside `fi_create_root_t2_no_fingerprints_refused`, `fi8_checklist.rs`
beside `fi_checklist_t20_*`, `jf8_d_items.rs` beside the parentage rows, and `mr-codec`'s `api.rs`
at its end). The reviewers'
rows (`xr14_red.rs`, `xr_s11_red.rs`) are renamed to the suites' naming; item 3's row is one
block (item 2 refuses its two-block file), and R3 reads the bag sheet as well as the kit notes
(R10 reads the API's `kit_views` notes). Each row that follows printed advice runs it: R3 the
printed shapes file, R5 and R6 the printed `--no-fingerprints` rerun, R7-R9 the printed
`mr verify` command with its placeholders filled as the line says.

<!-- gate:diff tests -->
```diff
diff --git a/crates/mr-cli/tests/fi4_shapes.rs b/crates/mr-cli/tests/fi4_shapes.rs
index b4753e33..0b3ebcd4 100644
--- a/crates/mr-cli/tests/fi4_shapes.rs
+++ b/crates/mr-cli/tests/fi4_shapes.rs
@@ -1472,3 +1472,173 @@ fn fi_shapes_upgrade_room_non_convention_md1_refused() {
     // Without `--room`, the same md1 upgrades.
     code(&Up::new(crate::m13b_common::OH).run(), 0);
 }
+
+// ---- FIX xr create shapes (xhigh review s14 C-1 with Q1, I-1, I-2) --------
+
+/// The `card digest:` line's value.
+fn digest_line(text: &str) -> String {
+    text.lines()
+        .find_map(|l| l.strip_prefix("card digest: "))
+        .expect("a card digest line")
+        .to_owned()
+}
+
+/// J1 (testnet) with `file` as its `--shapes` file, typed `@0` and `@1`'s
+/// keys swapped when `swap` (typed @1 is then stored seat 0, first
+/// occurrence, and its key is the record at seat 0's path).
+fn j1_shapes(file: &str, swap: bool) -> Journey {
+    let mut j = root_fixtures::j1();
+    j.shapes_file = Some(file.to_owned());
+    j.keys_from_children(N, "");
+    if swap {
+        j.keys = j
+            .keys
+            .iter()
+            .map(|k| match k.split_once('=') {
+                Some(("@0", r)) => format!("@1={r}"),
+                Some(("@1", r)) => format!("@0={r}"),
+                _ => k.clone(),
+            })
+            .collect();
+    }
+    j
+}
+
+#[test]
+fn fi_shapes_remint_file_runs_as_printed() {
+    // Spec §7 *Re-mint lines on a shapes or root-mode card*: the re-mint
+    // sheet's shapes file is printed "every block verbatim", so `create`
+    // given it as printed mints the same card; here a one-block file whose
+    // shape 0 is typed out of first-occurrence order.
+    let t0 = "wsh(or_d(pk(@1),and_v(v:pkh(@0),older(52560))))";
+    let file = format!("template {t0}\nslots none\n");
+    let j = j1_shapes(&file, true);
+    let o = run_with_stdin(&j.create_args(NET, false), DEV);
+    code(&o, 0);
+    let text = out(&o);
+    let ls: Vec<&str> = text.lines().collect();
+    let at = ls
+        .iter()
+        .position(|l| l.trim_start().starts_with("the shapes file, in full"))
+        .expect("the re-mint sheet's shapes file");
+    // Kit notes print at 4 spaces, the file's lines 2 more; a blank line of
+    // the file is a note of its own.
+    let mut sheet = String::new();
+    for l in &ls[at + 1..] {
+        let l = l.strip_prefix("    ").unwrap_or(l);
+        if l.is_empty() {
+            sheet.push('\n');
+            continue;
+        }
+        let Some(b) = l.strip_prefix("  ") else { break };
+        sheet.push_str(b);
+        sheet.push('\n');
+    }
+    assert_eq!(
+        sheet, file,
+        "the sheet's shapes file is not the file as given"
+    );
+    // The sheet in the heir's bag prints the same file.
+    let bag: Vec<&str> = text
+        .lines()
+        .filter_map(|l| l.strip_prefix("  sheet in the bag: "))
+        .collect();
+    let at = bag
+        .iter()
+        .position(|l| l.starts_with("the shapes file, in full"))
+        .expect("the bag sheet's shapes file");
+    let mut bag_file = String::new();
+    for l in &bag[at + 1..] {
+        if l.is_empty() {
+            bag_file.push('\n');
+            continue;
+        }
+        let Some(b) = l.strip_prefix("  ") else { break };
+        bag_file.push_str(b);
+        bag_file.push('\n');
+    }
+    assert_eq!(
+        bag_file, file,
+        "the bag sheet's shapes file is not the file as given"
+    );
+    // `create` given the sheet's file as printed mints the same card.
+    let mut again = j.clone();
+    again.shapes_file = Some(sheet);
+    let o2 = run_with_stdin(&again.create_args(NET, false), DEV);
+    code(&o2, 0);
+    assert_eq!(digest_line(&out(&o2)), digest_line(&text));
+}
+
+#[test]
+fn fi_shapes_block_slots_classic_warns_of_repeats() {
+    // Spec §5b: a `--shapes` block's `slots classic` warns as `--preset
+    // classic` does, naming `slots none` and `slots FILE`, prefixed
+    // `shape <k>: ` on a card of two or more shapes.
+    let t0 = "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))";
+    let t1 = "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(60000))))";
+    let run = |file: String| {
+        let j = j1_shapes(&file, false);
+        run_with_stdin(&j.create_args(NET, false), DEV)
+    };
+    // One shape.
+    let o = run(format!("template {t0}\nslots classic\n"));
+    code(&o, 0);
+    has(
+        &o,
+        "warning: `slots classic` repeats rows on this template: slot 16 repeats slot 15;",
+    );
+    has(
+        &o,
+        "`slots none` gives one slot, and `slots FILE` a table whose rows differ",
+    );
+    lacks(&o, "`--preset none`");
+    // Shape 0 of two.
+    let o = run(format!(
+        "template {t0}\nslots classic\n\ntemplate {t1}\nslots none\n"
+    ));
+    code(&o, 0);
+    has(
+        &o,
+        "warning: shape 0: `slots classic` repeats rows on this template: slot 16 repeats slot 15;",
+    );
+    // Shape 1 of two.
+    let o = run(format!(
+        "template {t0}\nslots none\n\ntemplate {t1}\nslots classic\n"
+    ));
+    code(&o, 0);
+    has(
+        &o,
+        "warning: shape 1: `slots classic` repeats rows on this template: slot 16 repeats slot 15;",
+    );
+    lacks(&o, "warning: `--preset classic`");
+    // A carry-over successor (S of N, no `--shapes`) whose block 0, or whose
+    // block 1, has `slots classic` prints no such warning, as before.
+    for which in 0..2 {
+        use crate::fj1_common::{
+            N_BLOCKS, N_ROLES, create_output, key, made_from, roles, s_args, shapes,
+        };
+        let c = |i: usize| format!("template {}\nslots classic", N_BLOCKS[i]);
+        let (x0, x1) = if which == 0 {
+            (
+                "template wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:pk(@2),older(52560)))))\nslots classic".to_string(),
+                N_BLOCKS[1].to_owned(),
+            )
+        } else {
+            (N_BLOCKS[0].to_owned(), c(1))
+        };
+        let mut a = s(&[
+            "--shapes",
+            &shapes(&[&x0, &x1]),
+            "--seat-map",
+            "B,C,F",
+            "--keys",
+        ]);
+        a.extend([key('B', 0, 0), key('C', 1, 0), key('F', 2, 0)]);
+        a.extend(roles(&N_ROLES));
+        a.push("--hot-cold-seed".to_owned());
+        let n = made_from(&a, &create_output(&a));
+        let o = create_output(&s_args(&n, &s(&["--no-other-addenda"]), "bob=heir:C", &[]));
+        code(&o, 0);
+        lacks(&o, "`slots classic` repeats rows");
+    }
+}
diff --git a/crates/mr-cli/tests/fi6_create_root.rs b/crates/mr-cli/tests/fi6_create_root.rs
index 88f1c154..5d358e49 100644
--- a/crates/mr-cli/tests/fi6_create_root.rs
+++ b/crates/mr-cli/tests/fi6_create_root.rs
@@ -2033,3 +2033,58 @@ fn fi_create_root_rerun_prints_the_same_strings() {
         plate_after(&err(&third), "root 1's plate: engrave this ms1 string:")
     );
 }
+
+#[test]
+fn fi_create_root_no_fp_known_names_no_refused_flag() {
+    // Spec §5c (FIX xr create shapes item 5): in a `--root` run (T2 refuses
+    // `--no-fingerprints`) the "no master fingerprint known" refusal leaves
+    // out its `--no-fingerprints` clause. J2 on signet, eve's seat @2 given
+    // as a privacy-preserving mk1 plate of her own key, as `mk encode
+    // --privacy-preserving` mints it.
+    use std::str::FromStr;
+    let mut j = root_fixtures::j2('A');
+    j.keys_from_children(Network::Signet, "");
+    let rec = j
+        .keys
+        .iter()
+        .find(|k| k.starts_with("@2="))
+        .expect("eve's key")
+        .clone();
+    let xpub =
+        bitcoin::bip32::Xpub::from_str(rec.split(']').nth(1).expect("record")).expect("xpub");
+    let path = bitcoin::bip32::DerivationPath::from_str("m/270028'/1'/2'").expect("path");
+    // The card's (0, 0) stub: the template id prefix `create` prints in its
+    // `mk encode … --policy-id-stub` lines for this template.
+    let stub = [0xcf, 0x4b, 0xb2, 0x5e];
+    let kc = mk_codec::KeyCard::new(vec![stub], None, path, xpub);
+    let plate = mk_codec::encode(&kc).expect("mk1").join(" ");
+    j.keys = j
+        .keys
+        .iter()
+        .map(|k| {
+            if k.starts_with("@2=") {
+                format!("@2={plate}")
+            } else {
+                k.clone()
+            }
+        })
+        .collect();
+    let args = j.create_args("signet", true);
+    let stdin = j.stdin(&[""]);
+    let o = run_with_stdin(&args, &stdin);
+    code(&o, 1);
+    let e = err(&o);
+    assert!(
+        e.contains("mr: seat 2: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint"),
+        "the refusal: {e}"
+    );
+    // The clause's rerun, run as the base printed it, meets T2.
+    let mut again = args.clone();
+    again.push("--no-fingerprints".into());
+    let e2 = err(&run_with_stdin(&again, &stdin));
+    assert!(
+        !(e2.contains("root mode needs fingerprints on the card")
+            && e.contains("`--no-fingerprints`")),
+        "the refusal offers `--no-fingerprints`, and the rerun it prints is refused by T2:\nfirst: {e}\nrerun: {e2}"
+    );
+}
diff --git a/crates/mr-cli/tests/fi8_checklist.rs b/crates/mr-cli/tests/fi8_checklist.rs
index 69cb60d4..b137e5f9 100644
--- a/crates/mr-cli/tests/fi8_checklist.rs
+++ b/crates/mr-cli/tests/fi8_checklist.rs
@@ -934,3 +934,77 @@ fn fi_checklist_remake_after_t20_failure_same_strings() {
         out(&passed)
     );
 }
+
+// ---- FIX xr create shapes (xhigh review s11 I-2 and its class) ------------
+
+/// J1 on signet, keys from the children's records, `--root` when `root`:
+/// the run (exit 0), its card, seeds B and D as `mr child` prints their
+/// words, and their fresh records.
+fn j1_signet(root: bool) -> (Output, Vec<String>, Vec<String>, Vec<String>) {
+    let mut j = root_fixtures::j1();
+    j.keys_from_children(Network::Signet, "");
+    let o = run_with_stdin(&j.create_args("signet", root), &j.stdin(&[""]));
+    code(&o, 0);
+    let seed = |l: char| child_seed(&FX1, l, Network::Signet, "", "");
+    let words = ['B', 'D']
+        .iter()
+        .map(|l| seed(*l).words_text().to_string())
+        .collect();
+    let keys = [('B', 0), ('D', 1)]
+        .iter()
+        .map(|(l, i)| record(&seed(*l), *i, Network::Signet))
+        .collect();
+    let card = card_strings(&o);
+    (o, card, words, keys)
+}
+
+/// Runs `line`'s `mr verify MR1_CARD` command as printed, SEEDS_YOU_HOLD one
+/// value: `words` joined by "," when the line names that separator, else
+/// by a space (the words as `mr child` printed them). Asserts exit 0.
+fn seeds_you_hold_as_printed(line: &str, card: &[String], words: &[String], keys: &[String]) {
+    let sep = if line.contains("comma-separated inside the one pair of quotes") {
+        ","
+    } else {
+        " "
+    };
+    let v = run_printed(
+        line,
+        "mr verify MR1_CARD",
+        &[
+            ("MR1_CARD", card.to_vec()),
+            ("SEEDS_YOU_HOLD", vec![words.join(sep)]),
+            ("KEY_1", keys.to_vec()),
+            ("KEY_2", Vec::new()),
+        ],
+    );
+    assert_eq!(
+        v.status.code(),
+        Some(0),
+        "the command, filled as its line says (SEEDS_YOU_HOLD in one pair of quotes, separator {sep:?}), is refused:\nline: {line}\nstderr: {}",
+        err(&v)
+    );
+}
+
+#[test]
+fn fi_checklist_t20_seeds_you_hold_names_its_separator() {
+    // Spec §6 *Unengraved sets* and §7 `create` *Root mode: day-0 checks*
+    // (FIX xr create shapes item 6): T20's SEEDS_YOU_HOLD, one pair of
+    // quotes, names its separator. J1: the creator holds B and D, both
+    // root-made, so it is two word sets.
+    let (o, card, words, keys) = j1_signet(true);
+    let c = checklist(&o);
+    let line = c[at(&c, "after `create`, export each seat's key again")].clone();
+    seeds_you_hold_as_printed(&line, &card, &words, &keys);
+}
+
+#[test]
+fn fi_checklist_non_root_seeds_you_hold_names_its_separator() {
+    // Spec §6 *Unengraved sets* (FIX xr create shapes item 7, the class of
+    // s11 I-2): without `--root` the first line's SEEDS_YOU_HOLD names its
+    // separator. J1's card made without `--root`: the creator's role lists
+    // B and D, so it is two seeds.
+    let (o, card, words, keys) = j1_signet(false);
+    let c = checklist(&o);
+    let line = c[at(&c, "this set is unrecoverable until this card is engraved")].clone();
+    seeds_you_hold_as_printed(&line, &card, &words, &keys);
+}
diff --git a/crates/mr-cli/tests/fj1_succ.rs b/crates/mr-cli/tests/fj1_succ.rs
index c5c8fdb0..53643aec 100644
--- a/crates/mr-cli/tests/fj1_succ.rs
+++ b/crates/mr-cli/tests/fj1_succ.rs
@@ -1480,3 +1480,80 @@ fn fj1_succ_retired_by_sibling() {
         ),
     );
 }
+
+// ---- FIX xr create shapes (xhigh review s14 C-1, s11 I-1) ----------------
+
+#[test]
+fn fj1_room_successor_block_0_out_of_order_refused() {
+    // Spec §3 *Shapes* and §5d step 10 (FIX xr create shapes item 1): a room
+    // successor's `--shapes` block 0 typed in card seats out of
+    // first-occurrence order is refused, never minted with its seats
+    // permuted (only an addendum writes shape 0's mapping).
+    let n = n();
+    let blocks = [
+        "wsh(or_d(multi(2,@1,@2),and_v(v:pk(@0),older(52560))))",
+        N_BLOCKS[0],
+    ];
+    let mut v = s(&[
+        "--supersedes",
+        &n.value(),
+        "--no-other-addenda",
+        "--room",
+        "16",
+        "--shapes",
+        &shapes(&blocks),
+        "--keys",
+    ]);
+    v.extend([key('B', 0, 1), key('C', 1, 1), key('F', 2, 1)]);
+    v.extend(roles(&N_ROLES));
+    v.push("--hot-cold-seed".to_owned());
+    let o = create_output(&v);
+    exit(&o, 1);
+    holds(
+        &err(&o),
+        "mr: `--shapes` block 0 is the new card's shape 0, which must use exactly @0 … @2 in order of first occurrence (§3 *Shapes*); this block reads @1, @2, @0: put first a block whose seats occur in that order, in card seats (a first card's shape 0 as `create` printed it \"in the stored numbering\"), or, when no shape you keep does, start a new seed set (a successor never renumbers seats)",
+    );
+    lacks(&out(&o), "card digest:");
+}
+
+#[test]
+fn fj1_later_card_no_fp_known_names_no_refused_flag() {
+    // Spec §5c (FIX xr create shapes item 5): on a later card after a card
+    // with the Fingerprints TLV (AT30 refuses `--no-fingerprints` there),
+    // the "no master fingerprint known" refusal leaves out its
+    // `--no-fingerprints` clause. A on N, seat @3 given as a
+    // privacy-preserving mk1 plate (no origin fingerprint).
+    let n = n();
+    let a = a(&n);
+    let cmd = a.mk_line("kit mk1 plate for seat @3:");
+    let w: Vec<&str> = cmd.split_whitespace().collect();
+    let at = w
+        .iter()
+        .position(|x| *x == "--origin-fingerprint")
+        .expect("the plate's fingerprint");
+    let mut pp: Vec<&str> = w[..at].to_vec();
+    pp.push("--privacy-preserving");
+    pp.extend(&w[at + 2..]);
+    let plate = plate_of(&pp.join(" "));
+    let three = key('G', 3, 0);
+    let args: Vec<String> = a_args(&n, &[])
+        .into_iter()
+        .map(|x| if x == three { format!("@3={plate}") } else { x })
+        .collect();
+    let o = create_output(&args);
+    exit(&o, 1);
+    let e = err(&o);
+    holds(
+        &e,
+        "mr: seat 3: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint",
+    );
+    // The clause's rerun, run as the base printed it, meets AT30.
+    let mut again = args.clone();
+    again.push("--no-fingerprints".to_owned());
+    let o2 = create_output(&again);
+    assert!(
+        !(err(&o2).contains(AT30) && e.contains("`--no-fingerprints`")),
+        "the refusal offers `--no-fingerprints`, and the rerun it prints is refused by AT30:\nfirst: {e}\nrerun: {}",
+        err(&o2)
+    );
+}
diff --git a/crates/mr-cli/tests/jf8_d_items.rs b/crates/mr-cli/tests/jf8_d_items.rs
index 27fa672f..ea0cd6c1 100644
--- a/crates/mr-cli/tests/jf8_d_items.rs
+++ b/crates/mr-cli/tests/jf8_d_items.rs
@@ -1508,3 +1508,82 @@ fn jf8_d_r2_m2_seed_not_hot_parent_names_the_record_card_cause_and_check() {
     }
     follow_parentage_way(&c, &card);
 }
+
+#[test]
+fn jf8_d_parentage_seeds_you_hold_names_its_separator() {
+    // FIX xr create shapes item 7 (the same class as s11 I-2): the hot
+    // run's parentage check glosses SEEDS_YOU_HOLD "seed A and every other
+    // seed your role lists that has no passphrase of its own", one pair of
+    // quotes. Alice's role lists A and B, so it is two seeds. Filled as the
+    // line says (commas only if the gloss names them, else the words, a
+    // space between the seeds) the printed command must pass.
+    let mut c = oh_hot().roles(&["alice=creator:A,B", "bob=heir:B"]);
+    c.seat_map_off = false;
+    let parent = c.owners[0].seed().expect("seed");
+    let c0 = child_of(&parent, 0);
+    c.letter_over.insert(0, (b'A' + c0.letter()) as char);
+    let w1 = c0
+        .words_text()
+        .split_whitespace()
+        .next()
+        .expect("word")
+        .to_owned();
+    let keys = hot_keys(&c0, &c.path(0));
+    let mut a: Vec<String> = vec![
+        "--first-hot-child".into(),
+        "A".into(),
+        "--hot-record".into(),
+        format!("A/24/0={w1}"),
+        "--hot-key".into(),
+    ];
+    a.extend(keys.iter().cloned());
+    a.extend([
+        "--hot-parent-passphrase".to_owned(),
+        "no".to_owned(),
+        "--hot-parent-fp".to_owned(),
+        parent.master_fingerprint().to_string(),
+    ]);
+    let refs: Vec<&str> = a.iter().map(String::as_str).collect();
+    let c = c.seeds_of(&[1]).with(&refs);
+    let created = c.run_in(DEVICE);
+    code(&created, 0);
+    let card = c13::card_strings(&created);
+    let line = text(&created)
+        .lines()
+        .find(|l| l.contains("'s parentage with seed "))
+        .expect("the parentage step")
+        .to_owned();
+    let sep = if line.contains("comma-separated inside the one pair of quotes") {
+        ","
+    } else {
+        " "
+    };
+    let words: Vec<String> = [0usize, 1]
+        .iter()
+        .map(|i| c.owners[*i].seed().expect("seed").words_text().to_string())
+        .collect();
+    let step = parentage_step(&created);
+    assert_eq!(step[..2], ["mr", "verify"], "{step:?}");
+    let mut v: Vec<String> = Vec::new();
+    for w in &step[1..] {
+        match w.as_str() {
+            "MR1_CARD" => v.extend(card.iter().cloned()),
+            "SEEDS_YOU_HOLD" => v.push(words.join(sep)),
+            "KEY_1" => v.push(c.record(1)),
+            "KEY_2" => {}
+            _ => v.push(w.clone()),
+        }
+    }
+    let o = mr(&v);
+    assert_eq!(
+        o.status.code(),
+        Some(0),
+        "the parentage check, filled as its line says (SEEDS_YOU_HOLD in one pair of quotes, separator {sep:?}), is refused:\nline: {line}\nstderr: {}",
+        err(&o)
+    );
+    assert!(
+        text(&o).contains("verify: passed for hot child 24/0's parentage"),
+        "{}",
+        text(&o)
+    );
+}
```

Item 2's row, last in `fi4_shapes.rs` (dropped alone when item 2 is cut):

<!-- gate:diff tests -->
```diff
diff --git a/crates/mr-cli/tests/fi4_shapes.rs b/crates/mr-cli/tests/fi4_shapes.rs
index 0b3ebcd4..807b3f88 100644
--- a/crates/mr-cli/tests/fi4_shapes.rs
+++ b/crates/mr-cli/tests/fi4_shapes.rs
@@ -1634,3 +1634,27 @@ fn fi_shapes_block_slots_classic_warns_of_repeats() {
         lacks(&o, "`slots classic` repeats rows");
     }
 }
+
+#[test]
+fn fi_shapes_block_0_out_of_order_refused_with_later_blocks() {
+    // Spec §3 *Shapes* (FIX xr create shapes item 2, Q1): on a first card a
+    // `--shapes` file of two or more blocks whose block 0 is out of
+    // first-occurrence order is refused; a one-block file is renumbered as
+    // before.
+    let t0 = "wsh(or_d(pk(@1),and_v(v:pkh(@0),older(52560))))";
+    let t1 = "wsh(or_d(pk(@1),and_v(v:pkh(@0),older(60000))))";
+    let two = format!("template {t0}\nslots none\n\ntemplate {t1}\nslots none\n");
+    let j = j1_shapes(&two, true);
+    let o = run_with_stdin(&j.create_args(NET, false), DEV);
+    code(&o, 1);
+    has(
+        &o,
+        "mr: `--shapes` block 0 is the card's shape 0, which must use exactly @0 … @1 in order of first occurrence when later blocks follow (§3 *Shapes*); this block reads @1, @0: number the seats again so that block 0 reads @0 … @1 in that order, and give every later block and every `@j` of the command (`--keys`, `--round`, `--word1`, `--hot`, `--accept-typed-letter`) the same number for the same seat",
+    );
+    lacks(&o, "card digest:");
+    // One block: renumbered by first occurrence, as before.
+    let j = j1_shapes(&format!("template {t0}\nslots none\n"), true);
+    let o = run_with_stdin(&j.create_args(NET, false), DEV);
+    code(&o, 0);
+    has(&o, "(typed @1)");
+}
```

Item 3's API row, in `crates/mr-codec/tests/api.rs` (`on_stack`, `typed_qoh`, `TypedShapes` and
`typed_parity` are that file's own helpers; the `kit_views` arm of 3.3 is what it pins):

<!-- gate:diff tests -->
```diff
diff --git a/crates/mr-codec/tests/api.rs b/crates/mr-codec/tests/api.rs
index 87055809..6e8a9ab9 100644
--- a/crates/mr-codec/tests/api.rs
+++ b/crates/mr-codec/tests/api.rs
@@ -2134,3 +2134,44 @@ fn api_verify_digest_upper_case() {
     assert_eq!(code, 0);
     assert_eq!(out.lines().last(), Some("verify: passed"));
 }
+
+#[test]
+fn api_kit_views_shapes_file_lines_as_given() {
+    // FIX xr create shapes item 3: `kit_views` notes print the re-mint
+    // sheet's shapes file as given, as `print_kits` does.
+    on_stack(|| {
+        let text = "template wsh(or_d(pk(@1),and_v(v:pkh(@0),after(1260000))))\nslots none\ndelta-blocks 52560\n";
+        let file = TypedShapes::new(text);
+        let make = || {
+            let mut r = typed_qoh();
+            r.template_preset = None;
+            r.preset = None;
+            r.shapes = Some(file.0.clone());
+            r.keys.keys = s(&[
+                &TYPED_Q_K0.replacen("@0=", "@1=", 1),
+                &TYPED_Q_K1.replacen("@1=", "@0=", 1),
+            ]);
+            r
+        };
+        let (o, _) = typed_parity(make, "");
+        assert_eq!(o.outcome.code(), 0, "{}", o.outcome.stderr().as_str());
+        let mut seen = 0;
+        for kit in &o.kits {
+            let Some(at) = kit
+                .notes
+                .iter()
+                .position(|n| n.trim_start().starts_with("the shapes file, in full"))
+            else {
+                continue;
+            };
+            seen += 1;
+            assert_eq!(
+                kit.notes[at + 1].trim_start(),
+                "template wsh(or_d(pk(@1),and_v(v:pkh(@0),after(1260000))))",
+                "{:?}",
+                kit.notes
+            );
+        }
+        assert!(seen > 0, "no kit prints the re-mint sheet's shapes file");
+    });
+}
```

## 5. RED rows

Each command is run from the repository root at the base with section 4 applied and sections 2
and 3 not; it fails for the stated reason (one test run, 0 passed, 1 failed). With sections 2,
3, 6 and 8 applied each passes ("1 test run: 1 passed"). The lines under each are printed by the
RED run (the gate checks each).

### R1 `fj1_room_successor_block_0_out_of_order_refused` (item 1)

N's room successor with block 0 `wsh(or_d(multi(2,@1,@2),and_v(v:pk(@0),older(52560))))`. RED:
exit 0 where 1 is asserted, the card minted with shape 0 permuted.

<!-- gate:red R1 -->
```sh
cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)fj1_room_successor_block_0_out_of_order_refused$/)'
```
<!-- gate:expect R1 -->
```text
assertion `left == right` failed: exit, in:
template, in the stored numbering: wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),older(52560))))
  left: Some(0)
 right: Some(1)
```

### R2 `fi_shapes_block_0_out_of_order_refused_with_later_blocks` (item 2)

J1, first card, two blocks, block 0 `wsh(or_d(pk(@1),and_v(v:pkh(@0),older(52560))))`. RED: exit
0 where 1 is asserted.

<!-- gate:red R2 -->
```sh
cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)fi_shapes_block_0_out_of_order_refused_with_later_blocks$/)'
```
<!-- gate:expect R2 -->
```text
numbering: stored @0 = typed @1, stored @1 = typed @0
  left: Some(0)
 right: Some(1)
```

### R3 `fi_shapes_remint_file_runs_as_printed` (item 3)

J1, one block typed out of order. RED: the sheet's shapes file is printed renumbered (the kit
notes' check fails first; the bag-sheet check after it goes red only with the plant of section 10).

<!-- gate:red R3 -->
```sh
cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)fi_shapes_remint_file_runs_as_printed$/)'
```
<!-- gate:expect R3 -->
```text
the sheet's shapes file is not the file as given
  left: "template wsh(or_d(pk(@1 (typed @0)),and_v(v:pkh(@0 (typed @1)),older(52560))))\nslots none\n"
 right: "template wsh(or_d(pk(@1),and_v(v:pkh(@0),older(52560))))\nslots none\n"
```

### R4 `fi_shapes_block_slots_classic_warns_of_repeats` (item 4)

J1, `slots classic` in a block: one shape, shape 0 of two, shape 1 of two; then S, the carry-over
successor (no `--shapes`) of N whose block 0 or block 1 has `slots classic`, prints no such warning.
RED: no warning (the third case passes on the base, and goes red only with the plants of section 10
(plants 3.4c and 3.4d)).

<!-- gate:red R4 -->
```sh
cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)fi_shapes_block_slots_classic_warns_of_repeats$/)'
```
<!-- gate:expect R4 -->
```text
missing "warning: `slots classic` repeats rows on this template: slot 16 repeats slot 15;" in:
```

### R5 `fi_create_root_no_fp_known_names_no_refused_flag` (item 5, T2)

J2 (`--root`, signet), seat @2 a privacy-preserving mk1 plate. RED: the refusal offers
`--no-fingerprints`, and its rerun meets T2.

<!-- gate:red R5 -->
```sh
cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)fi_create_root_no_fp_known_names_no_refused_flag$/)'
```
<!-- gate:expect R5 -->
```text
the refusal offers `--no-fingerprints`, and the rerun it prints is refused by T2:
mr: seat 2: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint, or pass `--no-fingerprints`
rerun: mr: root mode needs fingerprints on the card: a wrong root passphrase gives children with the right letters and other keys
```

### R6 `fj1_later_card_no_fp_known_names_no_refused_flag` (item 5, AT30)

A on N (`--addendum-to`, N carries the Fingerprints TLV), seat @3 a privacy-preserving mk1 plate
(the plate `create` prints for seat @3, its `--origin-fingerprint` dropped). RED: the refusal
offers `--no-fingerprints`, and its rerun meets AT30. This is the AT30 row grade §4 owes; no one
had run it.

<!-- gate:red R6 -->
```sh
cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)fj1_later_card_no_fp_known_names_no_refused_flag$/)'
```
<!-- gate:expect R6 -->
```text
the refusal offers `--no-fingerprints`, and the rerun it prints is refused by AT30:
first: mr: seat 3: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint, or pass `--no-fingerprints`
rerun: mr: the card this one follows carries fingerprints: later cards keep them (`mr child` checks nothing without them); drop `--no-fingerprints`
```

### R7 `fi_checklist_t20_seeds_you_hold_names_its_separator` (item 6)

J1 (`--root`, signet): T20's command run as printed, SEEDS_YOU_HOLD the two word sets in one
pair of quotes, joined by "," when the line names that, else by a space. RED: exit 1.

<!-- gate:red R7 -->
```sh
cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)fi_checklist_t20_seeds_you_hold_names_its_separator$/)'
```
<!-- gate:expect R7 -->
```text
the command, filled as its line says (SEEDS_YOU_HOLD in one pair of quotes, separator " "), is refused:
stderr: mr: seed 1: these words are not a valid BIP-39 phrase in any wordlist: 48 words, and a BIP-39 phrase has 12, 15, 18, 21 or 24
```

### R8 `fi_checklist_non_root_seeds_you_hold_names_its_separator` (item 7 (a))

J1's card made without `--root` (signet): the first checklist line's command run as printed, the
same fill. RED: exit 1.

<!-- gate:red R8 -->
```sh
cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)fi_checklist_non_root_seeds_you_hold_names_its_separator$/)'
```
<!-- gate:expect R8 -->
```text
line: this set is unrecoverable until this card is engraved and `mr verify MR1_CARD --network signet --set-id
stderr: mr: seed 1: these words are not a valid BIP-39 phrase in any wordlist: 48 words, and a BIP-39 phrase has 12, 15, 18, 21 or 24
```

### R9 `jf8_d_parentage_seeds_you_hold_names_its_separator` (item 7 (b))

The owner-heir hot card minted from child 24/0's public record of seed A (testnet, the suite's
public test seeds), alice's role `creator:A,B`: the parentage check's command run as printed,
SEEDS_YOU_HOLD seeds A and B, the same fill. RED: exit 1.

<!-- gate:red R9 -->
```sh
cargo nextest run --locked -p mr-cli -j 6 -E 'test(/(^|::)jf8_d_parentage_seeds_you_hold_names_its_separator$/)'
```
<!-- gate:expect R9 -->
```text
the parentage check, filled as its line says (SEEDS_YOU_HOLD in one pair of quotes, separator " "), is refused:
stderr: mr: seed 1: these words are not a valid BIP-39 phrase in any wordlist: 48 words, and a BIP-39 phrase has 12, 15, 18, 21 or 24
```

### R10 `api_kit_views_shapes_file_lines_as_given` (item 3, `kit_views`)

The one-block file of R3 through the API (`typed_parity`): every kit that prints the shapes file
prints its first line as given. RED: the line is printed renumbered.

<!-- gate:red R10 -->
```sh
cargo nextest run --locked -p mr-codec -j 6 -E 'test(/(^|::)api_kit_views_shapes_file_lines_as_given$/)'
```
<!-- gate:expect R10 -->
```text
left: "template wsh(or_d(pk(@1 (typed @0)),and_v(v:pkh(@0 (typed @1)),after(1260000))))"
right: "template wsh(or_d(pk(@1),and_v(v:pkh(@0),after(1260000))))"
```

## 6. Tests that change

The whole suite of both crates under the fix (first run) (`cargo nextest run --locked --workspace -j 8
--no-fail-fast`, after `cargo clean -p mr-cli`, sections 3 and 4 applied and only RX1's re-expects,
run once: `/scratch/cache/xr-create-shapes-fold-logs/suite-rx1-only.log`): "4568 tests run: 4547
passed, 21 failed, 34 skipped". The 21 are the tests that change below (the version-stamp row
passes on this fresh `target/`). The 5 that RX1 re-expects (a filtered run of `fi8_checklist`,
`fj1_guard` and `fj2_guard` without RX1: "22 tests run: 15 passed, 7 failed", `t20-noreexpect.log`)
and the J3 guard's row (`fj3_kits`, which fails only with RX2 and without RX5) are listed too: 27 in
all. Each fails without this section and passes with it:

- Item 1 (the fixture RHBR is itself C-1's case: a room successor whose one block,
  `wsh(or_d(pk(@1),and_v(v:pk(@0),older(52560))))`, is out of first-occurrence order, so the base
  minted it with the typed seats swapped; the row checks only the dropped seat):
  `fj2_t21::fj2_t21_hot_seat_only_kept` fails (exit 1, item 1's refusal). RX4 writes the block in
  order, `wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))`, the template in the stored numbering
  the base minted, and TRACE's row for it says so.
- Item 6 (RX1): `fi8_checklist::fi_checklist_t20_root_opening_and_set_id` fails,
  `fi8_checklist::fi_checklist_t20_seeds_placeholder_names_other_seeds` fails,
  `fi8_checklist::fi_checklist_t20_never_leave_a_seed_out` fails,
  `fi8_checklist::fi_checklist_t20_j8_heir_passphrase_seed_reexported_without_it` fails (the
  `t20()` pin, `fi8_checklist.rs:47`), `fj2_guard::fj2_root_outputs_gain_only_j2_lines` fails
  (`fj2_base/runs.json`), and `fj1_guard::fj1_first_card_outputs_gain_only_j1_lines` fails
  (`fj1_base/runs.json`, with RX2).
- Item 7 (a) (RX2): `fi8_checklist::fi_checklist_non_root_lines_unchanged` fails,
  `jf4_items::jf4_r1_m3_checklist_keys_placeholders_stand_for_one_value_each` fails,
  `m13a_create_close::m13a_create_print_closing_checklist` fails,
  `gs_items::gs_create_height31_output_unchanged` fails, `pe_items::pe_create_height_table_output_unchanged` fails,
  `m13a_fold_r5::m13a_fold_r5_block_table_not_masked` fails, `m13a_fold_r5::m13a_fold_r5_decaying_units_unchanged` fails,
  `m13a_fold_r5::m13a_fold_r5_golden_create_unchanged` fails, `m13a_fold_r5::m13a_fold_r5_nums_template_unchanged` fails,
  `m13a_fold_r5::m13a_fold_r5_older12_template_unchanged` fails, `m13a_fold_r5::m13a_fold_r5_role_beside_phrase_word` fails,
  `m13a_fold_r5::m13a_fold_r5_stress_template_unchanged` fails, `m13a_fold_r5::m13a_fold_r5_word1_block_line_kept` fails,
  `jf_items::jf9_unengraved_verify_lines_name_card` fails, `m9_guard::m9_guard_unengraved_text` fails and
  `m9_guard::m9_guard_unrecoverable_line_keys` fails (the last three in `mr-codec`'s suite).
  RX2's twelve snapshot files are also golden inputs of the J3 guard, whose base capture
  `fj3_base/kits.json` holds each one's SHA-256: `fj3_kits::fj3_kit_outputs_gain_only_j3_lines` fails
  with RX2 and without RX5 (first: `file/tests/snapshots/gs__create_height31_out.txt: differs from
  the base by more than the J3 lines that end its kits' notes`). RX5 writes each file's hash with
  RX2's line, as the guard computes it (a probe run printing the guard's hash for every file:
  `/scratch/cache/xr-create-shapes-fold-logs/rx5-probe.log`, re-run on the fixed tree after review r1 I-2); nothing else in the capture changes.
- Item 7 (b) (RX3): `pr45_build::pr45_record_prints_and_checklist` fails,
  `pr51_build::pr51_checklist_gloss_no_has_no_passphrase_clause` fails and
  `pr51_build::pr51_record_mint_passphrase_yes_mints` fails.

The line a seedless creator prints (`w14s2_cli.rs:2779`, no `--seeds`) does not change and is
not re-expected. Each re-expect below replaces every one of exactly the stated number of
occurrences in its file (the gate checks the counts). Items 1-5 change no existing row's text.

### RX1, item 6: T20's gloss

<!-- gate:replace crates/mr-cli/tests/fi8_checklist.rs 1 -->
```text
its ms1 plate or its words, and KEY_1
```
<!-- gate:with crates/mr-cli/tests/fi8_checklist.rs -->
```text
its ms1 plate or its words, comma-separated inside the one pair of quotes, or one pair of quotes each, and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/fj1_base/runs.json 3 -->
```text
its ms1 plate or its words, and KEY_1
```
<!-- gate:with crates/mr-cli/tests/fj1_base/runs.json -->
```text
its ms1 plate or its words, comma-separated inside the one pair of quotes, or one pair of quotes each, and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/fj2_base/runs.json 9 -->
```text
its ms1 plate or its words, and KEY_1
```
<!-- gate:with crates/mr-cli/tests/fj2_base/runs.json -->
```text
its ms1 plate or its words, comma-separated inside the one pair of quotes, or one pair of quotes each, and KEY_1
```

### RX2, item 7 (a): the line without `--root`

<!-- gate:replace crates/mr-cli/tests/fi8_checklist.rs 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/fi8_checklist.rs -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/fj1_base/runs.json 8 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/fj1_base/runs.json -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/jf4_items.rs 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/jf4_items.rs -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/m13a_create_close.rs 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/m13a_create_close.rs -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/snapshots/gs__create_height31_out.txt 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/snapshots/gs__create_height31_out.txt -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/snapshots/m13a_fold_r5__3of5_create.txt 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/snapshots/m13a_fold_r5__3of5_create.txt -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/snapshots/m13a_fold_r5__block_table_seeds.txt 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/snapshots/m13a_fold_r5__block_table_seeds.txt -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/snapshots/m13a_fold_r5__decaying_create.txt 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/snapshots/m13a_fold_r5__decaying_create.txt -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/snapshots/m13a_fold_r5__nums_create.txt 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/snapshots/m13a_fold_r5__nums_create.txt -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_create.txt 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_create.txt -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_tr_create.txt 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_tr_create.txt -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/snapshots/m13a_fold_r5__older12_create.txt 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/snapshots/m13a_fold_r5__older12_create.txt -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/snapshots/m13a_fold_r5__role_vault.txt 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/snapshots/m13a_fold_r5__role_vault.txt -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/snapshots/m13a_fold_r5__stress_create.txt 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/snapshots/m13a_fold_r5__stress_create.txt -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/snapshots/m13a_fold_r5__word1_abandon.txt 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/snapshots/m13a_fold_r5__word1_abandon.txt -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-cli/tests/snapshots/pe__create_height8_out.txt 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-cli/tests/snapshots/pe__create_height8_out.txt -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-codec/tests/m9_guard.rs 2 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-codec/tests/m9_guard.rs -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

<!-- gate:replace crates/mr-codec/tests/jf_items.rs 1 -->
```text
MR1_CARD being this card's strings and KEY_1
```
<!-- gate:with crates/mr-codec/tests/jf_items.rs -->
```text
MR1_CARD being this card's strings, SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each (a seed with its own passphrase is given by its seat's record or plate in `--keys`), and KEY_1
```

### RX5, item 7 (a): the J3 guard's base hashes of RX2's snapshot files

`file/tests/snapshots/gs__create_height31_out.txt`:

<!-- gate:replace crates/mr-cli/tests/fj3_base/kits.json 1 -->
```text
b76b4620e854f4d7ca162cd07ca5330d3aeb1151e3c2914412ed9d8e59cb4993
```
<!-- gate:with crates/mr-cli/tests/fj3_base/kits.json -->
```text
e52fdf1a0d44802e568f874087327931a4a5a8de58f3483c36ac1ff6b680f981
```

`file/tests/snapshots/m13a_fold_r5__3of5_create.txt`:

<!-- gate:replace crates/mr-cli/tests/fj3_base/kits.json 1 -->
```text
6879e8adad1fb53f5dbb2708f7b2190bafa157a2036c53cee3bdc6867b0d4d90
```
<!-- gate:with crates/mr-cli/tests/fj3_base/kits.json -->
```text
70a90b51853118dd1a01167efee6e90123964bb5f2c9b99ae5d7227ac7a183c4
```

`file/tests/snapshots/m13a_fold_r5__block_table_seeds.txt`:

<!-- gate:replace crates/mr-cli/tests/fj3_base/kits.json 1 -->
```text
df5709d36bcfb98cc8bfd50a0d97dfd3bab7aaf8b81a7d43d5330d48b791e1fe
```
<!-- gate:with crates/mr-cli/tests/fj3_base/kits.json -->
```text
46ec462ec2f635d665901c2e7b8c74190fe469397048ec37ddfd9f067e5a8182
```

`file/tests/snapshots/m13a_fold_r5__decaying_create.txt`:

<!-- gate:replace crates/mr-cli/tests/fj3_base/kits.json 1 -->
```text
a2d1b0f08940cb7fe6ea166e12c0a93c0f9f41aa40fab99d0f5b684418cd7616
```
<!-- gate:with crates/mr-cli/tests/fj3_base/kits.json -->
```text
776d0500be5b962c65085905157c60d4367c878f20a3e75ec08fc72cd8554f26
```

`file/tests/snapshots/m13a_fold_r5__nums_create.txt`:

<!-- gate:replace crates/mr-cli/tests/fj3_base/kits.json 1 -->
```text
860940080f62c82f7ffc0e9b3f8bdfa2f1e08acc9c40b7f2d9a5ef83844c7986
```
<!-- gate:with crates/mr-cli/tests/fj3_base/kits.json -->
```text
1d5c96fbf55866d88d7c0cbd385da4ea0b09b6d8701ec378c606b1e6e34d6630
```

`file/tests/snapshots/m13a_fold_r5__oh_create.txt`:

<!-- gate:replace crates/mr-cli/tests/fj3_base/kits.json 1 -->
```text
0494e3623a1a1ca258cba936af1e4b0dad62ebc64d127b60bde7d17c7db048b3
```
<!-- gate:with crates/mr-cli/tests/fj3_base/kits.json -->
```text
9f4a5050b2f4beb4a214223696b8bdfd39d1494bbd7b2906626efb1e6777ddbf
```

`file/tests/snapshots/m13a_fold_r5__oh_tr_create.txt`:

<!-- gate:replace crates/mr-cli/tests/fj3_base/kits.json 1 -->
```text
5fbc52a0f57ebc9adce238d0b32026a34c14bb4fc11db2b1cdfaa2e5b921ea33
```
<!-- gate:with crates/mr-cli/tests/fj3_base/kits.json -->
```text
49606cd0837075213c12add60cfb7908e1c81e1375fcb5492547d4122e72de17
```

`file/tests/snapshots/m13a_fold_r5__older12_create.txt`:

<!-- gate:replace crates/mr-cli/tests/fj3_base/kits.json 1 -->
```text
29b41b6a4e7081c7acbe66c13ad8e22c02d2346a02eef7f8fb659862ffdc8877
```
<!-- gate:with crates/mr-cli/tests/fj3_base/kits.json -->
```text
6e805abed46e52ddb9e0c20160f219ad5a266fa2059664238ce5698be4f2d88b
```

`file/tests/snapshots/m13a_fold_r5__role_vault.txt`:

<!-- gate:replace crates/mr-cli/tests/fj3_base/kits.json 1 -->
```text
0405371c05e4d796d0a71de660c8e5fd3a5e921a3a70bb4aadd892c6b7b3ad5e
```
<!-- gate:with crates/mr-cli/tests/fj3_base/kits.json -->
```text
a9291738f7b33741b7632152f947a4f3d6b2c32e7bc8c19ee53f9d5e63c00d5f
```

`file/tests/snapshots/m13a_fold_r5__stress_create.txt`:

<!-- gate:replace crates/mr-cli/tests/fj3_base/kits.json 1 -->
```text
773a42f16ffe1598e6d1288d4c85ead3071d4a1bbce5d1101366d7316fc4c99b
```
<!-- gate:with crates/mr-cli/tests/fj3_base/kits.json -->
```text
216f5762eda56994f90a8e3f32caa8bb9d6ea16082a97855f0318f569bee9dda
```

`file/tests/snapshots/m13a_fold_r5__word1_abandon.txt`:

<!-- gate:replace crates/mr-cli/tests/fj3_base/kits.json 1 -->
```text
3fdd894355759b5369700ddde110b90e6a9eba5a28dddb0c10a38eb55dba6146
```
<!-- gate:with crates/mr-cli/tests/fj3_base/kits.json -->
```text
012dacbf27cc833de7587c1dc19a2f66736c91a3cc0540c760ee8c8009635ae2
```

`file/tests/snapshots/pe__create_height8_out.txt`:

<!-- gate:replace crates/mr-cli/tests/fj3_base/kits.json 1 -->
```text
100c5a4456d7495a868c796b58a03296fd02b8adc8d00eb92d33145983338b26
```
<!-- gate:with crates/mr-cli/tests/fj3_base/kits.json -->
```text
a9c6f126a0e40348fcce22db04853cb8b36fe8adee6286e9c72d53de741fd079
```

### RX3, item 7 (b): the parentage gloss

<!-- gate:replace crates/mr-cli/tests/pr45_build.rs 1 -->
```text
has no passphrase of its own, a seed with its own passphrase given by
```
<!-- gate:with crates/mr-cli/tests/pr45_build.rs -->
```text
has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each, a seed with its own passphrase given by
```

<!-- gate:replace crates/mr-cli/tests/pr51_build.rs 2 -->
```text
has no passphrase of its own, a seed with its own passphrase given by
```
<!-- gate:with crates/mr-cli/tests/pr51_build.rs -->
```text
has no passphrase of its own, comma-separated inside the one pair of quotes, or one pair of quotes each, a seed with its own passphrase given by
```

### RX4, item 1: the fixture RHBR and its TRACE row

<!-- gate:old crates/mr-cli/tests/fj2_common/mod.rs -->
```text
        &shapes(&["wsh(or_d(pk(@1),and_v(v:pk(@0),older(52560))))"]),
```
<!-- gate:new crates/mr-cli/tests/fj2_common/mod.rs -->
```text
        &shapes(&["wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))"]),
```
<!-- gate:old design/TRACE_mr_v0_1.md -->
```text
`RHBR.shapes` one block `template wsh(or_d(pk(@1),and_v(v:pk(@0),older(52560))))`, `slots none`: exit 0;
```
<!-- gate:new design/TRACE_mr_v0_1.md -->
```text
`RHBR.shapes` one block `template wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))` (in first-occurrence order, xhigh review s14 C-1), `slots none`: exit 0;
```

## 7. Spec sentence to row coverage map

| Spec sentence | Rows |
|---|---|
| S1 "`create` refuses, exit 1, a room successor's block 0 whose seats do not occur as `@0 … @(n₀−1)` in order of first occurrence", its text | R1 |
| S3 "on a room successor, after block 0's template is read, its `--shapes` block 0's order of first occurrence" | R1 (exit 1 before any line of the card; the no-key and path checks after it are today's rows, unchanged) |
| S2 "`create` refuses, exit 1, a `--shapes` file of two or more blocks whose block 0 does not use …", its text | R2 (first half) |
| S2 "a one-block file is renumbered by first occurrence, as before" | R2 (second half), R3 |
| spec L29195-29197 "every block verbatim" (no change; item 3) | R3 (kit notes and bag sheet), R10 (`kit_views`) |
| S4 "A `--shapes` block's `slots classic` warns as `--preset classic` does, naming `slots classic` … `slots none` and `slots FILE`" | R4 (one shape) |
| S4 "prefixed `shape <k>: ` on a card of two or more shapes" | R4 (shape 0 of two, shape 1 of two) |
| S4 "A carry-over successor (no `--shapes`) prints no such warning, as before." | R4 (third case) |
| S5 "left out … in a `--root` run (T2)" | R5 |
| S5 "and on a later card that follows a card with the Fingerprints TLV (AT30)" | R6 |
| S6 (L26237 and L27992) "comma-separated inside the one pair of quotes, or one pair of quotes each" | R7 |
| S7 the line without `--root`, "SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated …" | R8 |
| S7 the parentage gloss, "comma-separated inside the one pair of quotes, or one pair of quotes each" | R9 |

Not covered by a new row: S7's seedless form ("leaves `--seeds SEEDS_YOU_HOLD` and its gloss
out"), pinned by the existing rows of the seedless creator line, unchanged and green (section
6); S5's "keep the clause" cases (a first card without `--root`: `m10a_seat_unknown_fp*` and
`m13a_create_core`; `upgrade`: `m13b_upgrade_seating`), unchanged and green; the "or one pair of
quotes each" half of each gloss (the reviewer ran it by hand, `fx/vs_each.out`, exit 0; every row
fills the comma form the line names first).

## 8. TRACE rows (`design/TRACE_mr_v0_1.md`) and the runs list

A new section before "## Counts per phase", phase **XRCS**, ten rows. The Counts table is not
changed (as for the last sections). Line numbers are after section 2. The anchor is the heading
alone, so the block applies after the sections #170 and the codec FIX add before it.

<!-- gate:old design/TRACE_mr_v0_1.md -->
```text

## Counts per phase
```
<!-- gate:new design/TRACE_mr_v0_1.md -->
```text

## FIX xr create shapes: `create`'s shapes numbering, re-mint sheet, block warning and two printed remedies

FIX `design/FIX_xr_create_shapes.md` (xhigh review pass 2: s14 C-1, I-1, I-2; s11 I-1, I-2, and two lines of its class; Q1 of the grading). Phase **XRCS**; the rows are in `crates/mr-cli/tests/fi4_shapes.rs`, `fj1_succ.rs`, `fi6_create_root.rs`, `fi8_checklist.rs` and `jf8_d_items.rs`, and `crates/mr-codec/tests/api.rs`. One row per test.

| Spec § | Line | Quote | Rule (short) | Kind | Phase | Test-row prefix | Gate |
|---|---|---|---|---|---|---|---|
| §3 *Shapes* | L11092 | "never minting it with its seats" | N's room successor (`--supersedes N --room 16`), `--shapes` block 0 `wsh(or_d(multi(2,@1,@2),and_v(v:pk(@0),older(52560))))`: exit 1, stderr holds "mr: `--shapes` block 0 is the new card's shape 0, which must use exactly @0 … @2 in order of first occurrence (§3 *Shapes*); this block reads @1, @2, @0: put first a block whose seats occur in that order, in card seats (a first card's shape 0 as `create` printed it "in the stored numbering"), or, when no shape you keep does, start a new seed set (a successor never renumbers seats)"; stdout holds no "card digest:" | P | XRCS | fj1_room_successor_block_0_out_of_order_refused | |
| §3 *Shapes* | L11102 | "a `--shapes` file of two or more" | J1 (testnet, first card), two blocks, block 0 `wsh(or_d(pk(@1),and_v(v:pkh(@0),older(52560))))`, keys swapped to match: exit 1, the first-card refusal "mr: `--shapes` block 0 is the card's shape 0, which must use exactly @0 … @1 in order of first occurrence when later blocks follow (§3 *Shapes*); this block reads @1, @0: number the seats again so that block 0 reads @0 … @1 in that order, and give every later block and every `@j` of the command (`--keys`, `--round`, `--word1`, `--hot`, `--accept-typed-letter`) the same number for the same seat"; block 0 alone: exit 0, "(typed @1)" printed | P | XRCS | fi_shapes_block_0_out_of_order_refused_with_later_blocks | |
| §7 `create` *Re-mint lines on a shapes or root-mode card* | L29239 | "the shapes file printed in full" | J1 (testnet), one block `template wsh(or_d(pk(@1),and_v(v:pkh(@0),older(52560))))` / `slots none`, keys swapped: the kit notes' lines after "the shapes file, in full, every block verbatim" are the file as given, so are the bag sheet's lines after "  sheet in the bag: the shapes file, in full", and `create` given the kit notes' lines as `--shapes` prints the same "card digest:" | O | XRCS | fi_shapes_remint_file_runs_as_printed | |
| §5b `classic` | L14429 | "block's `slots classic` warns as" | J1 (testnet) with `slots classic` in a block: one shape, "warning: `slots classic` repeats rows on this template: slot 16 repeats slot 15;" and "`slots none` gives one slot, and `slots FILE` a table whose rows differ", no "`--preset none`"; block 0 of two, "warning: shape 0: `slots classic` …"; block 1 of two, "warning: shape 1: `slots classic` …"; S, the carry-over successor of N whose block 0 or block 1 has `slots classic` (no `--shapes`): exit 0, no "`slots classic` repeats rows" | W | XRCS | fi_shapes_block_slots_classic_warns_of_repeats | |
| §5c *Fingerprints on every card by default* | L17630 | "refuses that flag: in a" | J2 (`--root`, signet), eve's seat @2 a privacy-preserving mk1 plate: exit 1, "mr: seat 2: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint" with no "`--no-fingerprints`" (the rerun with the flag meets T2) | P | XRCS | fi_create_root_no_fp_known_names_no_refused_flag | |
| §5c *Fingerprints on every card by default* | L17631 | "follows a card with the Fingerprints TLV (AT30)" | A on N (`--addendum-to`, testnet), seat @3 a privacy-preserving mk1 plate: exit 1, "mr: seat 3: no master fingerprint known: give its device record or seed, or re-mint its plate with its origin fingerprint" with no "`--no-fingerprints`" (the rerun with the flag meets AT30) | P | XRCS | fj1_later_card_no_fp_known_names_no_refused_flag | |
| §7 `create` *Root mode: day-0 checks* | L28035 | "its ms1 plate or its words, comma-separated inside the one pair of quotes, or one pair of quotes each" | J1 (`--root`, signet): T20's `mr verify` command, run as printed with SEEDS_YOU_HOLD the two word sets in one pair of quotes, "," between them as the line names: exit 0 | O | XRCS | fi_checklist_t20_seeds_you_hold_names_its_separator | |
| §6 *Unengraved sets* | L26280 | "SEEDS_YOU_HOLD every seed your role lists that has no passphrase of its own, comma-separated" | J1's card without `--root` (signet): the closing checklist's first line's `mr verify` command, run as printed with SEEDS_YOU_HOLD seeds B and D's words in one pair of quotes, "," between them as the line names: exit 0 | O | XRCS | fi_checklist_non_root_seeds_you_hold_names_its_separator | |
| §7 `create` *the parentage check* | L29538 | "has no passphrase of its own, comma-separated inside the one pair of quotes" | the owner-heir hot card minted from child 24/0's record of seed A (testnet), alice `creator:A,B`: the parentage check's `mr verify` command, run as printed with SEEDS_YOU_HOLD seeds A and B's words in one pair of quotes, "," between them as the line names: exit 0 and "verify: passed for hot child 24/0's parentage" | O | XRCS | jf8_d_parentage_seeds_you_hold_names_its_separator | |
| §7 `create` *Re-mint lines on a shapes or root-mode card* | L29239 | "the shapes file printed in full" | the API (`kit_views`), the one-block file of the row above with `template wsh(or_d(pk(@1),and_v(v:pkh(@0),after(1260000))))`, keys swapped: every kit that prints "the shapes file, in full" prints the file's first line as given, with no "(typed @j)" | O | XRCS | api_kit_views_shapes_file_lines_as_given | |

## Counts per phase
```

`scripts/trace-runs-rows.txt` lists the rows that run a printed command "printed", at the end of
the file:

<!-- gate:append scripts/trace-runs-rows.txt -->
```text
["fi_checklist_t20_seeds_you_hold_names_its_separator", "printed"]
["fi_checklist_non_root_seeds_you_hold_names_its_separator", "printed"]
["jf8_d_parentage_seeds_you_hold_names_its_separator", "printed"]
```

## 9. Toolkit manual delta (`docs/manual/src/40-cli-reference/45-mr.md` at `3982c148`; not edited here)

One toolkit PR, merged before the mr build PR is offered; the build bumps
`ci/toolkit-manual.rev` to toolkit master. The gate checks each old text once at `3982c148` and
applies the new ones there in a scratch copy. A grep of the manual for "no master fingerprint
known", "room successor" reading rules, "first occurrence" and "every block verbatim" finds no
text that restates items 1, 3 or 5 (grade §1 mr-6); the line without `--root` (item 7 (a)) is
not quoted in the manual (L3587 quotes only the seedless form, which does not change).

### M1, L7682, T20 (item 6)

<!-- gate:old toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
its ms1 plate or its words, and KEY\_1, KEY\_2 and so on those fresh records and plates
```
<!-- gate:new toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
its ms1 plate or its words, comma-separated inside the one pair of quotes, or one pair of quotes each, and KEY\_1, KEY\_2 and so on those fresh records and plates
```

### M2, L3106-3107, the `--preset classic` warning (item 4)

<!-- gate:old toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
rows as they are: `--preset none` gives one slot, and `--slots` a table
whose rows differ".
```
<!-- gate:new toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
rows as they are: `--preset none` gives one slot, and `--slots` a table
whose rows differ". A `--shapes` block's `slots classic` warns the same way, with
`slots classic`, `slots none` and `slots FILE` in place of `--preset classic`,
`--preset none` and `--slots` (which `--shapes` refuses), prefixed "shape \<k\>: " on a
card of two or more shapes.
```

### M3, L3715, the `--shapes` file (item 2)

<!-- gate:old toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
and a card at most 256 slots in all. A fault names its line and block
```
<!-- gate:new toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
and a card at most 256 slots in all. In a file of two or more blocks on a first card, block 0 uses exactly
`@0 … @(n−1)` in order of first occurrence, or `create` refuses the file (exit 1): number the
seats again, and every `@j` of the command with them; on a first card one block alone may
number its seats in any order (its `@j` flags then take its typed numbers), but a room
successor's block 0 is always in that order. A fault names its line and block
```

### M4, L3955-3957, the parentage check's gloss (item 7 (b))

<!-- gate:old toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
other seed your role lists that has no passphrase of its own, a seed
with its own passphrase given by its seat's plate or record in `--keys`;
```
<!-- gate:new toolkit:docs/manual/src/40-cli-reference/45-mr.md -->
```text
other seed your role lists that has no passphrase of its own,
comma-separated inside the one pair of quotes, or one pair of quotes each, a seed
with its own passphrase given by its seat's plate or record in `--keys`;
```

## 10. Gate

`scripts/xr-create-shapes-fix-gate.sh` (committed with this document; its header says what it
does not cover). Stages: `text` (every text delta of sections 2, 6, 8, 9 holds in order at the
base, the manual's at `3982c148`), `red` (section 4 on the base; each RED command run as printed
fails with its lines), `green` (sections 3, 2, 6, 8 too; each row passes; `trace-quote-check.py`
and `trace-runs-check.py`), `heads` (sections 3 and 4 apply on the base merged with #170 and the
codec FIX's code blocks), `suite` (the whole workspace under the fix, after `cargo clean -p
mr-cli`: no test fails and every test section 6 names runs and passes; `cargo fmt --check`;
clippy), `self-test` (a broken expected line turns `red` FAIL).

Run on this document as committed (cargo 1.85.0; `bash scripts/xr-create-shapes-fix-gate.sh text
red green suite self-test heads`, one invocation; full log
`/scratch/cache/xr-create-shapes-fold-logs/final2-gate.log`):

```text
extracted: 54 text deltas, 3 tests diff blocks, 7 code diff blocks, 10 RED rows
text: PASS
red R1-R9: each "1 test run: 0 passed, 1 failed, 3344 skipped"; R10: "1 test run: 0 passed, 1 failed, 1256 skipped"; every expected line held
red: PASS (every row RED for its stated reason)
green R1-R9: each "1 test run: 1 passed, 3344 skipped"; R10: "1 test run: 1 passed, 1256 skipped"
4469 rows with a Quote column: 3814 quote spec text, 655 cite none; 191 rows with a quote the spec does not hold (193 pieces: 0 new, 193 allowlisted); 0 stale allowlist entries; 0 unparsed
850 printed-command rows (listed "printed"): 220 run a printed command, 629 run nothing printed, 1 name a test not found; 630 misses: 0 new, 630 allowlisted; 0 stale allowlist entries; 62 rows listed "not printed"; 0 stale rows entries; advisory check: 886 rows flagged (143 by their quote, 266 by a run note, 470 by a hint, 553 by their test), 0 not listed; 0 unparsed
green: PASS
     Summary [ 516.016s] 4568 tests run: 4568 passed, 34 skipped
failing: 0; section 6 lists 27, of which passed: 27
suite: PASS
FAIL R1: missing: THIS LINE IS NOT PRINTED assertion `left == right` failed: exit, in:
self-test: PASS (the gate went red on the broken row)
codec-refusals code blocks: ['A-code', 'B-code', 'C-code']
ok   code blocks apply
ok   tests blocks apply
heads: PASS
```

After that run the TRACE rows' spec line numbers were corrected to the spec as section 2 leaves
it (no executable block of any other kind changed: the extract of the other blocks is identical);
`text red green` ran again (`/scratch/cache/xr-create-shapes-fold-logs/final3-gate.log`) with the
same lines: `text: PASS`, `red: PASS`, `green: PASS`, and the same two check lines.

The `suite` stage ran `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D
warnings` on the applied tree: both clean. The `heads` stage's default `HEADS`
(`origin/fix/xr-current-chain`) no longer exists: #170 is merged (origin/master `59584090`), so
that run merged nothing of it. It was run again as `HEADS=origin/master bash
scripts/xr-create-shapes-fix-gate.sh heads` (origin/master `361c4135`, with
`origin/fix/xr-codec-refusals` `bcb69496` for the codec FIX's code blocks): the same four lines,
`heads: PASS`.

Plants (the gate has no plant stage; each run once in scratch on the applied tree, the arm put
back to the base's code, only its row run; log
`/scratch/cache/xr-create-shapes-fold-logs/plants.out`):

```text
3.3b bag arm back to nb.line(l): fi_shapes_remint_file_runs_as_printed: 1 test run: 0 passed, 1 failed; the bag sheet's shapes file is not the file as given
3.3c kit_views arm off: api_kit_views_shapes_file_lines_as_given: 1 test run: 0 passed, 1 failed; assertion `left == right` failed (left: "template wsh(or_d(pk(@1 (typed @0)),and_v(v:pkh(@0 (typed @1)),after(1260000))))")
3.4c carry-over guard off (shape k>=1 block): fi_shapes_block_slots_classic_warns_of_repeats: 1 test run: 0 passed, 1 failed; unexpected "`slots classic` repeats rows"
3.4d carry-over guard off (shape 0 block): fi_shapes_block_slots_classic_warns_of_repeats: 1 test run: 0 passed, 1 failed; unexpected "`slots classic` repeats rows"
```

## 11. FOLLOWUPS edits (`design/FOLLOWUPS.md`, appended at the end)

<!-- gate:append design/FOLLOWUPS.md -->
```text

### `xr-create-shapes-fix`

- **Status:** `owed-to-build`
- **Owning phase:** XRCS (`design/FIX_xr_create_shapes.md`)
- **Source:** coordinator `agent-reports/xr-grade-mr-2.md` job mr-6 (xhigh review pass 2: s14 C-1, Critical; s14 I-1, I-2, s11 I-1, I-2, Important; Q1 taken yes; two lines of s11 I-2's class)
- **Tier:** mr (code, spec, TRACE) and toolkit (manual)
- **Owed:** the FIX's sections 2 to 4, 6, 8 and 11 in one build PR (RED R1-R10 first, then GREEN), after origin/master holds `fix/xr-current-chain` and `fix/xr-codec-refusals`; the toolkit PR with section 9's edits merged first and `ci/toolkit-manual.rev` bumped to toolkit master; refugium-wallet sees items 2, 3, 4, 6 and 7 at its next mr-codec pin bump with no rw code change (the bump's author greps rw for "its ms1 plate or its words" and "SEEDS_YOU_HOLD", and also runs rw's create rows with a two-refuge `slots classic` plane: rw's "Build my own" writes `slots classic` blocks, `crates/refugium-view/src/create/menu/derive.rs:206-212` and `tests/create_menu.rs:2133`, so item 4's warning reaches it; item 2's refusal reaches any rw-written file of two or more blocks but cannot fire, as rw numbers seats by first appearance in plane order and writes fragments in path order, `derive.rs:34-63` and `:150-170`). Closed by the build's GREEN commit.

### `xr-create-shapes-r1-n2`

- **Status:** `deferred-minor`
- **Owning phase:** ownerless (Minor batch)
- **Source:** coordinator `agent-reports/review-fix-xr-create-shapes-r1.md@3a7cd8cf` N-2
- **Tier:** mr (text)
- **Owed:** "this block reads <seats>" lists the seats after canonical order, not as typed: `tr(@1,{pk(@2),pk(@0)})` would read "@1, @0, @2". S1's "<seats> the block's `@j` in their order of first occurrence" could add "once `sortedmulti` keys and tap branches are sorted (§3 rules 4 and 9)".
```

## 12. Points not decided here (STOPs)

- **P-1 (item 2's words) and P-2 (item 7 (a)'s gloss): ruled** by review r1 (I-3 and I-2), taken
  as written. P-1: the first-card refusal (3.2, S2, R2's `has` string) and M3 also name the
  command's `@j` flags (`--keys`, `--round`, `--word1`, `--hot`, `--accept-typed-letter`). P-2: the line
  without `--root` takes T20's head and its passphrase clause (3.7 `guard.rs`, S7's first two
  pairs, section 6's re-expects and hashes), so the three SEEDS_YOU_HOLD lines say the same.
  Review r1 I-1, also ruled: a carry-over successor (no `--shapes`) prints no block warning (3.4,
  S4, R4's third case).
- **Q1 can be overturned (Brian).** Cutting item 2 removes, and only removes: S2, block 3.2,
  section 4's second tests block, R2, its TRACE row and its runs-list line if any, M3. Then item
  3's row (one block) stands as is; item 1 is unchanged.
- Wordings this document wrote where the report gives the meaning but not the words: S1's and
  S3's framing around the reviewer's text, S4's "naming `slots classic` for `--preset classic`"
  (the code renames it too), S7's parenthetical citations, M2. The coordinator confirms them.
- No errata entry (as the codec FIX's P3): if the coordinator wants one, it is the next free
  number after the branches that land first take theirs (#170 takes E78; `spec/w14s5a-mr` names
  an E80).

## 13. Not in this FIX

- s14 M-1 (`--room 65535` panics, `xr14_room_at_u16_max_is_refused_not_a_panic`) and its
  successor twin (`chainrun.rs:1589`): left to `xr-s14-m1-room-u16-overflow` (grade §1 mr-6 lets
  it close here or not; not taken, to keep this FIX to its graded items).
- s14 M-2, M-3, N-1 and OQ-1's `slots FILE` rows in the re-mint sheet (`xr-s14-o1-remint-slots-file-rows`);
  s11 M-1, N-1, N-2; `lost.rs`' "the root plate" on a two-root set: their FOLLOWUPS entries
  (`briefs/xr-followups-mr-entries-3.md`).
- An addendum's block 0 out of order: an addendum writes shape 0's mapping, so it is read
  correctly today and is not refused (Q1 names first cards and successors only).
- Whether refugium-wallet's "Build my own" ever writes a two-block file out of order or `slots
  classic` (grade §0: not checked; a wallet that does meets the new refusal or warning).
