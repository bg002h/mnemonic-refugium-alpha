r1 s2: 0C/0I/1M/0N

# Whole-diff review, fold J slice J3 build, r1, slice s2 (the verb and the verdict)

Reviewer: independent, Opus, medium effort. Scope: GREEN V (8dbbee6d:
`lost_or_stolen.rs`, `triage.rs`, `main.rs`, `lost_text.rs` step V,
`m12_fold_e45.rs`) and GREEN O (a8408a69: `verdict.rs`, `lost_text.rs`
step O), and their rows in `fj3_los.rs`. Against spec §5f (*Invocation*,
*ITEMs*, *Seats and seeds of an ITEM*, *`--held`*, *`--root-letters`*,
*`--sibling`*, *The tip*, *The chain*, *Streams and exit codes*, *What
`mr lost-or-stolen` checks, in order* 1-7, *The triage, in this order*
items 1-4, 6-9, 11 and 12's AT51) and plan steps 4 and 5. Nothing in
either worktree was edited. Probes and mutations ran in a detached
worktree `review-j3-s2` at 93c3003e, since removed.

## Method

- Read both diffs whole, and `lost.rs`'s `Item::parse`, `seat_number`,
  `seat_ref`, `Item::text`, `Held` and `Input`, which the slice reads.
- Probe: a throwaway test file (never committed) ran 20 invocations
  through the built `mr` on the TRACE fixtures (N, S, HN, HN1, HS, AH)
  and printed stdout and stderr whole. The cases: HN `hot`; HN `@0`
  (hot parent); HS `@e` (lower-case letter item, a parent that fills no
  seat); HS with both of E's carriers destroyed; HN retired-positional
  with HN1 live, for `hot` and for `--held @2`; AH positional with its
  base, for `hot`; AH alone with `card`; `--root-letters` equal to the
  hot child's letter; `mk1@<h>`; `card hot journal`; N `card --held
  none`; N `@2 --destroyed signer@2`; S,N `@0`; N,S retired-positional
  `@2 --held @2`; `--held none --held none`; `--held ""`; `--held @00`;
  no `--held` with only `--destroyed`; `--sibling md1…`.
- Every line of my slice in those outputs was checked against §5f by
  hand.
- Two mutations of my own (below). `create` was also run with a hot
  seat no template uses, to see whether AT41's or AT45's `<ids>` can
  come out empty.

## 1. Create-input table (printed commands and remedies in this slice)

| Printed text | Command or flags it prints | Checked against `--help` / run |
|---|---|---|
| step 2 `NO_CARD` | `mr lost-or-stolen MR1_CARD … ITEM …`, `--card` | placeholders; the verb and `--card` exist |
| step 2 `held_value`, `HELD_NONE_ALONE` | `--held @0,@2`, `--held none` | both forms ran (exit 0) in the probes |
| step 2 `not_an_item`, `NO_ITEM`, AT35, both-forms | the ITEM forms, `ms1@<i>`, `signer@<i>`, `--destroyed` | each form parses (`Item::parse`); AT35's remedies ran in `fj3_refuse_remedies_run` |
| AT33 | `--held @<i>,@<j>`, `--held none` | ran (N: "@0 letter B, @1 letter C and @2 letter F") |
| AT34 | `--root-letters B,C,D` | `parse_root_letters` value; RN runs with `--root-letters B,D` exit 0 |
| AT87 | rerun with every card as `--card` | `--card` exists; one card per value |
| retired-seat and retired-hot warnings | rerun with the live card positional and this one as `--card` | ran: N,S with `@2 --held @2` warns; the swapped run S,N exits 0 and names H |
| step 7 refusals (no seat, AT79, hot-seat item, AT86, addendum) | `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `--card` | each named form is a valid ITEM; rows run them |
| AT42 `root` | `--destroyed root` | `--destroyed` takes one ITEM; `fj3_out_at42_root_rerun` runs it |
| AT42 `signer@` | `mr procedure restoring-from-the-root-plate` | ran, exit 0 |
| privacy form | `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen` | ran, exit 0 |

No printed command in the slice fails as printed.

## 2. Case tables

**Step 2** (usage, exit 2; spec "first … then … then …"). The order is
(a) a bad `--held` value (`mr1…` masked), (b) `none` with another value,
(c) no `mr1` value, (d) not an item (plain, then `--destroyed`), (e)
AT35, (f) both forms, (g) no item. The code's order is exactly that.
Measured: `--held none --held none` gives HELD_NONE_ALONE (exit 2);
`--held ""` and `--held @00` give `held_value` (exit 2: `seat_number`
refuses a leading zero, D7). `@E` vs `@e` both parse to the same item,
which prints as `@E`.

**Steps 3-6.** Step 3 reads the cards, then each `--sibling` value
("sibling <k>: "). The md1 `--sibling` value is clap's card-argument
text, exit 2 (step 1). Step 4, `--held` absent, prints AT33 (exit 2;
measured with only `--destroyed`). Step 5 is AT34. Step 6 runs
`chain_checks(Warn)`, then the card's own warnings, then the
retired-card warnings, all before step 7.

**Retired-card warnings** (*The chain*). Each seat ITEM and each `--held`
seat whose letter differs prints a line, in step 7's order. `hot` prints
when the live hot child differs in parent, length or index. Measured on
N,S: two lines, `@2` then `--held @2`. HN with HN1: one `hot` line
(B/24/0 J vs B/24/1 F). No line on HN1 positional.

**Step 7** (exit 1). The addendum bullet runs first over every item.
After it the checks are item-major (V-D5): no seat, AT79, the hot-seat
item, AT86 (cold-seat, hot-child, no-seat, and the parent passes), the
`mk1@` range, then `--held` (the lowest bad seat), then AT87. This
matches the spec's bullets and their order. AT87's letter set is every
card's `seat_letters`. It includes the hot child's letter (V-D11's
reading). Measured: that letter passes AT87 and marks nothing root-made,
which is harmless.

**Triage order.** `triage::lines` calls items 1-12 in §5f's order. In
the probes the order is: the tip line, AT36, AT37, the verdict,
AT43/AT44, AT40, the sweep order, AT41/42, AT45/46, AT47, AT48, AT49,
AT50, AT51.

**Verdict.**
- AT38 prints on the first wait-0 shape in the sweep order, then AT38's
  "also" line for each further wait-0 shape, then "opens to them" for
  each shape with a wait above 0. `<spend>` takes the old-deposit form
  only for `Form::Relative`. Measured on HN retired with `@1`: four
  old-deposit lines in sweep order.
- AT39 takes the until form of the first shape with an opening, or the
  bare form when there is none.

**AT40.** It prints for the live chain's hot seat compromised through
its parent (HN `@0`, HS `@e`), or for `hot` named plain. That includes a
retired positional card, where `<P>` is the positional card's parent.
No line for `signer@1` (row).

**AT41.**
- The full form prints when the live chain has compromised seats.
- The no-successor form prints when the seed sits only on a retired
  card. Measured on N,S `@2`: "no seat of the live chain uses seed F, so
  no successor is needed". HN retired `hot` (the live child differs)
  gives the same form.
- The privacy form prints when every plain item is `mk1@`, `card` or
  `journal`. "Optionally …" is dropped when there are no seats.
- `<ids>` cannot be empty on a non-privacy run: `create` refuses a hot
  seat that no template uses ("`--hot @2`: the template has no
  placeholder `@2`"), so every compromised seat lies in a shape.

**AT42.** Each item takes its form. The `hot` same-child form needs a
carrier left and no compromise (row `fj3_at42_hot_successor_child`,
both legs).

**AT45/AT46.**
- AT45 prints one line per live compromised seat, ascending, with the
  live letter. Its hot-seat `<ids>` are those of the shapes using each
  card's hot seat within `T_c`.
- AT46 drops its seats clause when the list is empty and its ids clause
  when there are no ids. Measured: N,S retired `@2` prints "…; shapes
  1160cd94 stopped" with no seats clause.

**AT49 and AT51.** AT49 prints only for plain items. AT51's `<what>` is
the plain items, then the destroyed items, as a list.

## 3. Advice lens

I followed every new remedy above literally. The retired-card warning's
rerun (live card positional, this one as `--card`) was run, and it names
the live letter. AT33's and `held_value`'s `--held` forms run.

AT42's decline branches are reached only under "If you are certain no
one has …", and none of them names a seed the run holds compromised.
The `hot` same-child form never prints when the parent is compromised or
has no carrier (row-pinned, measured). No wrong card, seat binding or
unrunnable command was found.

## 4. False-PASS hunt (own mutations, 188 J3 rows by name)

- **M-s2-a**: in `retired_warnings`' `hot` arm,
  `(p, c.length, c.index) != (lp, lc.length, lc.index)` was cut to
  compare `c.index` only. Result: 188/188 still pass. **Survived** (M1
  below).
- **M-s2-b**: in `at45_ids`, the hot branch was forced off
  (`let hot = false && …`). Result: `fj3_out_at45_two_cards` fails.
  **Killed.**

The plan's tables also record its own runs: V's M1-M44 and O's
M-O1-M-O47.

## 5. External protocol facts

None introduced in this slice. The ITEM grammar and the BIP-85 sentence
of *Compromised seeds* are spec text, and the slice only prints the
latter's consequences, which `lost.rs` (s1) computes.

## 6. Seed theft as well as a lost device

On a theft (plain item), the verdict, AT40, the sweep order, AT41, AT45
and AT49 lead the run, and the decline branch (AT42) prints only after
the recommended branch.

A stolen hot device whose parent is compromised never gets the
same-child advice: the parent compromised by a stolen signer
(`hot signer@0`) and the parent with no carrier left both print "never
B's same child".

A theft whose seed only a retired card carries says "no successor is
needed". The sweep order and AT48 still cover that retired card's
shapes, which is no worse than saying nothing.

## Findings

### M1 [build]: the retired-hot warning's parent and length legs are pinned by no row

`lost_or_stolen.rs` `retired_warnings`, the `Item::Hot` arm, compares
(parent, length, index), as §5f *The chain* says ("another parent,
length or index"). The code is correct. But the rows `fj3_retired_hot_warning` and
`fj3_retired_hot_no_line` only cover HN→HN1, where only the index
changes, and a kept-hot-seat successor, where nothing changes. Mutation
M-s2-a (index only) passes all 188 J3 rows.

Two cases go unpinned:
- An H-S successor: the parent is replaced and the new child is again
  index 0, so the live child is A/24/0 against B/24/0.
- A child of another length.

On either, a regression would silently drop the warning, and the holder
could then name the retired card's child while their device held the
live one.

Minor by the likelihood test:
- the code is right today;
- no printed command fails;
- the path needs a retired card given positionally, plus a successor
  that changed the hot parent or length.

Fix: add a leg to `fj3_retired_hot_warning` with HN positional and an
H-S successor of HN (`--replace @0 --hot-child A:24 --first-hot-child
A`) as `--card`. Assert the one "is retired: `hot` names its hot child
B/24/0 … now A/24/0" line.

### Ungraded design line (outside s2, step G's)

HS with `--destroyed signer@E --destroyed ms1@E` (the hot parent, which
fills no seat, has no carrier left; `hot` itself is not destroyed)
prints AT43's "no seat is left without a plate or signer: every shape
spends as before", then AT47's "next: … its parent E, which fills no
seat, is replaced". Both lines follow the spec's conditions, since the
hot seat is not gone while the device holds the child. But the pair
reads as contradictory to a holder, and AT43's "then make a successor
replacing seats … with `@<h>` when its parent seed has no carrier left"
does not print, because no seat is gone. That is s3's to judge.
