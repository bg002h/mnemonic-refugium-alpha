# Fold J1, review r4 I-1: consensus text (Opus architect + Fable architect)

Branch `spec/fold-j1`, head `75001daf`, read-only (SPEC, TRACE and
FOLLOWUPS unchanged since `1feb9f1c`). Inputs:
`fold-j1-r4-i1-architect-opus.md`, `fold-j1-r4-i1-architect-fable.md`,
`fold-j1-spec-r4.md` (I-1, I-2). The texts below are applied and gated on
`/scratch/code/shibboleth/scratch-r4i1-consensus/` (diffs saved there as
`SPEC_refugium_mr1.md.diff`, `TRACE_mr_v0_1.md.diff` and
`FOLLOWUPS.md.diff`, against `design.orig/`). SPEC line numbers marked
"scratch" are from the edited copy. Nothing is committed.

## 1. Exact texts

### 1a. AT12 (SPEC head L20667-20672)

Replace:

```
  as AT11's forms read); and when it fills the seat on a
  retired card and on no live card, "seat @<i> (letter <L>): replaced
  on card <d live>; your seed still spends card <d old>'s funds until
  they are swept: keep it", <d live> the live base card and <d old> the
  newest retired card on which it fills the seat. A chain run with
```

with:

```
  as AT11's forms read); and, when it fills the seat on no live card
  some shape of which uses it, for each retired card on which it fills
  the seat and some shape of that card uses it, "seat @<i> (letter <L>):
  replaced on card <d live>; your seed still spends card <d old>'s funds
  until they are swept: keep it", <d live> the live base card, <d old>
  that retired card and <L> the seat's letter on it: one line per such
  card, since late deposits can reach each of them and the seed spends
  each one's funds until they are swept (review r4 I-1). A retired card
  whose shapes do not use the seat, such as an addendum's parent seat,
  gets no line, since the seed spends none of its funds; so an input
  that fills the seat only on cards whose shapes do not use it prints no
  line for that seat. A chain run with
```

The order sentence (head L20659-20661, MD-Q1 / r3 I-5) is unchanged:
replaced lines of one seat print "in the order their <d old> cards were
given", after the still-live lines.

### 1b. *Seating in a chain run* (SPEC head L20678): amended

Replace:

```
  given is neither refused nor named by today's lines; AT12 reports it.
```

with:

```
  given is neither refused nor named by today's lines; AT12 reports it
  at each seat it fills on a card given some shape of which uses that
  seat, and no line names it at a seat it fills only on cards whose
  shapes do not use it (review r4 I-1).
```

### 1c. Build impact (33) (SPEC head L9823)

Replace "`fj1_verify_at12_replaced`. (19), (20) and" with:

```
> `fj1_verify_at12_replaced`;
> (33) AT12's replaced lines: when an input fills a seat on no live card
> some shape of which uses it, one line per retired card on which it
> fills the seat and some shape of that card uses it, in the order those
> cards were given, and none for a card whose shapes do not use the
> seat, and the *Seating in a chain run* sentence to match (review r4
> I-1; mr-cli `verify`); rows
> `fj1_at12_replaced_names_a_card_that_uses_the_seat`,
> `fj1_at12_replaced_one_line_per_retired_card`,
> `fj1_at12_replaced_none_when_no_card_uses_the_seat`. (19), (20) and
```

### 1d. FOLLOWUPS `mr-fold-j1-build`

- Surfaced line: after "(3) extended by the r3 Q1 fold,
  `design/agent-reports/fold-j1-r3-q1-fold.md`" add "; (33) by the review
  r4 I-1 fold, `design/agent-reports/fold-j1-r4-i1-fold.md`". The
  controller puts in the fold report's real name; the scratch copy uses
  this placeholder.
- After the (32) line, add:

```
  - **(33)** (review r4 I-1) AT12's replaced lines: when an input fills a seat on no live card some shape of which uses it, one line per retired card on which it fills the seat and some shape of that card uses it, in the order those cards were given, and none for a card whose shapes do not use the seat, and the *Seating in a chain run* sentence to match (mr-cli `verify`); rows `fj1_at12_replaced_names_a_card_that_uses_the_seat`, `fj1_at12_replaced_one_line_per_retired_card`, `fj1_at12_replaced_none_when_no_card_uses_the_seat`: `owed-to-build`.
```

### 1e. Fixtures: none new

The rows use only fixtures that already exist: N, A, S, SA and R;
B-plate, C-plate, F-plate, G-plate and H-plate; and `<H ms1>`. No
fixture bullet and no plate definition is added.

- **H-plate stands in for "SA's @2 plate".** Both architects defined
  that plate (Fable: HA-plate; Opus: "<SA's @2 plate>"). H-plate already
  fills SA's @2:
  - Key and path: SA is "S with `--card A` …", so it keeps S's `@2=H2r1`
    (TRACE L6127-6128). H-plate is S's @2 plate (letter H, round 1,
    TRACE L6166), so its key and origin path are SA's @2.
  - Stubs: the plate carries <N0>, the stub of S's shape 0. SA's shape 0
    prints <N0> (TRACE L6101-6103, and the fixture asserts it), so the
    chain-wide stub check passes it (SPEC scratch L20566-20569).
  - So it fills SA's @2 (scratch L20666-20667).
- **Row 2 uses N, R and A** in place of Fable's SB plus J-plate or
  Opus's RS plus R's @0 and @1 plates.
  - R is the room successor of N, made `--no-other-addenda`, so A's
    shape is dropped. "a chain shape given that no successor shape
    replaces is dropped" (scratch L20624-20625).
  - B-plate (round 0) fills @0 of N and of A, both retired. It does not
    fill R's @0, which is at round 1.
  - With N positional, seeds C and F fill every other seat of N, so the
    run needs no round-1 plate.

**Why this is the smallest set.** It has 0 new items, against Fable's 3
and Opus's 4, and all three rows can fail:
- **Row 1** fails under the head rule. The "newest" retired card is A,
  which has no shape on @2.
- **Row 2** fails under the head rule, which prints only A's line, and
  under r4's "first given" rule, which prints only N's line. The row pins
  both lines.
- **Row 3** fails under the head rule, which prints a line naming A.

**Fallback.** If the owner rejects the dropped-addendum chain (R given
with A), use Fable's SB and J-plate for row 2, with Fable's row-2 text.
SB would then go into r4 I-2's `--hot-cold-seed` list, because it carries
N's two blocks. Since no new fixture is kept, this fold adds nothing to
r4 I-2's list. RS and SB are not needed.

### 1f. TRACE rows: after `fj1_at12_replaced_after_still_live` (head L6245)

```
| §5d | L20684 | "A retired card whose shapes do not use the seat, such as an addendum's parent seat, gets no line" | (review r4 I-1) Bob at his N and A kit when SA arrives: `mr verify SA --network testnet --card N --card A --seeds "<C words>" --keys B-plate F-plate G-plate H-plate` (H-plate fills SA's @2, which SA keeps from S: letter H, round 1): exit 0; exactly one line contains "replaced on card", and it is exactly "seat @2 (letter F): replaced on card <dSA>; your seed still spends card <dN>'s funds until they are swept: keep it" (F-plate fills @2 of N and of A, both retired, and of no live card; N's shape 0 uses @2, A's only shape does not); the line "seat @2 (letter H): still live on card <dSA>, in shape 0" comes before it; no line contains "card <dA>'s funds"; the same with `--card A --card N`. Carol's form, `mr verify SA --network testnet --card N --card A --seeds "<F words>" "<H ms1>" --keys B-plate C-plate G-plate`, in both card orders: exit 0, the same one "replaced on card" line exactly, and no line contains "card <dA>'s funds" | O | FJ1 | fj1_at12_replaced_names_a_card_that_uses_the_seat | |
| §5d | L20678 | "for each retired card on which it fills the seat and some shape of that card uses it" | (review r4 I-1) N, its room successor R and its addendum A (R made without A, so A's shape is dropped), with B's round-0 plate: `mr verify N --network testnet --card R --card A --seeds "<C words>" "<F words>" --keys B-plate`: exit 0; of the lines containing "still live on card" or "replaced on card", exactly these, in this order: "seat @0 (letter B): replaced on card <dR>; your seed still spends card <dN>'s funds until they are swept: keep it", "seat @0 (letter B): replaced on card <dR>; your seed still spends card <dA>'s funds until they are swept: keep it", "seat @1 (letter C): still live on card <dR>, in shapes 0 and 1", "seat @2 (letter F): still live on card <dR>, in shape 0" (B-plate fills @0 of N and of A, both at round 0 and retired, and not R's @0, at round 1; N's shapes 0 and 1 and A's shape use @0); with `--card A --card R`: the same four lines in the same order (N, the positional card, is given first) | O | FJ1 | fj1_at12_replaced_one_line_per_retired_card | |
| §5d | L20686 | "an input that fills the seat only on cards whose shapes do not use it prints no line for that seat" | (review r4 I-1) `fj1_at12_replaced_names_a_card_that_uses_the_seat`'s first run without N (A links to SA through SA's `pred_set_id`): `mr verify SA --network testnet --card A --seeds "<C words>" --keys B-plate F-plate G-plate H-plate`: exit 0; no line contains "replaced on card" and no line contains "seat @2 (letter F)" (F-plate fills @2 of A alone, whose shape does not use it, so it is neither refused nor named, *Seating in a chain run*); the line "seat @2 (letter H): still live on card <dSA>, in shape 0" is printed. The negative control is `fj1_at12_replaced_names_a_card_that_uses_the_seat`'s first run, which adds `--card N` and prints the line naming <dN> | O | FJ1 | fj1_at12_replaced_none_when_no_card_uses_the_seat | |
```

No existing row changes:
- L6242 (`fj1_verify_at12_replaced`) and L6245: their one retired card,
  N, uses @2.
- L6287 and L6346 pin no replaced line for an addendum.

**Producing lines for each pinned output** (scratch SPEC):

- **Row 1.**
  - **Exit 0.** Every seat of SA is filled:
    - @0 by B-plate (SA keeps `@0=B0r0`);
    - @1 by seed C;
    - @2 by H-plate (§1e);
    - @3 by G-plate (`@3=G3r0`).

    That leaves no "no seed and no plate given" (L20690-20691).
    F-plate fills no seat of SA, because SA's @2 is H at round 1. It does
    fill a seat of another card given, so it is not refused
    (L20692-20694). Every plate carries a stub of a shape of a card
    given (L20566-20569).
  - **The F line.**
    - "Fills": L20664-20667.
    - Live and retired: L20435-20442. SA is live; N and A are retired.
    - F-plate's path is @2 at round 0. That is N's @2 and A's @2, because
      A repeats N's round (L19949-19952).
    - N's shape 0 `multi(2,@0,@1,@2)` uses @2. A's `multi(2,@0,@3)` does
      not (TRACE L6104-6115).
    - So there is one line, naming N (L20677-20682), and none naming A
      (L20684-20686).
  - **The H line comes first.** H-plate fills SA's @2, and SA's shape 0
    uses it (L20671-20677). Still-live lines come first within a seat
    (L20668-20670).
  - **Both orders print it.** There is one replaced line, so the card
    order does not change it.
  - **Carol's form.**
    - Seed `<H ms1>` fills SA's @2.
    - Seed F fills N's @2 by letter and fingerprint (L20664-20665). It is
      therefore not refused (L20692-20694).
    - The line is the same. Whether seed F fills A's @2 does not change
      it (§3).
- **Row 2.**
  - **Exit 0.** N is filled: @0 by B-plate, @1 by seed C, @2 by seed F. A
    retired positional card is verified, as row L6245 does.
  - **The chain.**
    - The chain is one linked group. R links to N, and A links to N
      (L20413-20418).
    - Contiguity: N's addenda start at y = Σ S_k of N = 2, and A's σ_base
      is 2 (L20492-20496).
    - The chain-wide checks run over the live chain, which is R alone
      (L20521-20522).
  - **The two replaced lines.**
    - B-plate fills @0 of N and A, both at round 0. R raises every round
      (TRACE L6129-6131).
    - R is the only live card, and B-plate does not fill it. So the input
      fills the seat on no live card whose shapes use it.
    - N's shapes 0 and 1 use @0. A's only shape uses @0.
    - So there are two lines (L20677-20682), in the order their <d old>
      cards were given (L20669-20670): N (positional, given first), then
      A.
  - **The still-live lines.**
    - Seeds C and F fill R's @1 and @2. R keeps the same seeds, so the
      letter and fingerprint match.
    - Shapes that use each seat: @1 is in R's shapes 0 and 1; @2 is in
      shape 0 (L20671-20677).
    - Each of these inputs fills a live card that uses the seat, so it
      gets no replaced line.
- **Row 3.**
  - **The link.** A links to SA through SA's `pred_set_id` (L20415-20416)
    and is retired (L20438-20440). Row L6240 already runs `verify A
    --card SA`.
  - **No contiguity check for A.** It is neither the live base card's
    addendum nor that of a retired base card given (L20492-20494). AT10
    does not apply, because the positional card SA is not an addendum.
  - **No F line.**
    - F-plate fills only A's @2. A's shape does not use @2, so it gets no
      line (L20686-20688).
    - It is not refused, and no line names it (scratch L20692-20697,
      the amended sentence).
  - **The H line.** As in row 1.
  - **A plate, not seed F, on purpose.** Whether seed F fills A's unused
    @2 is the open point of §3. If it does not, F fills no card given, so
    today's seating would name it.

## 2. Differences resolved (one line each)

1. **The live-card condition: Opus's "on no live card some shape of
   which uses it"**, as agreed. Under it, AT12 never asks whether an
   input fills a seat on a card that does not use the seat, so its
   neutrality (§3) follows from the text alone. Fable's "on no live
   card" is equivalent only through AT15 and the J1 refusal of mixed
   fingerprint chains.
2. **Seating in a chain run: amended (Fable).** In row 3's case the
   input fills a seat of another card given and AT12 prints nothing, so
   head L20678's "AT12 reports it" would be false. The new wording is
   exact: AT12 prints a line for a seat exactly when the input fills it
   on a card given whose shapes use it (still live, or replaced).
3. **<L> is bound: kept from Opus**, "<L> the seat's letter on it". The
   head text never bound <L> in the replaced form, and the line's wording
   is unchanged.
4. **The rationale clause: Opus's** ("late deposits can reach each of
   them"; AT53 step 2, scratch L21087; AT14). Fable's "swept or dropped,
   never carried" is dropped, because it needs a multi-hop argument and
   Opus's case 9, the dropped seat.
5. **The Build impact form: Opus's.** It continues the ";" list as
   (28)-(32) do, and adds "and the *Seating in a chain run* sentence to
   match" for item 2 above.
6. **The FOLLOWUPS Surfaced line: names the fold report**, as the
   earlier entries do. The controller substitutes its real name.
7. **The row names: Opus's third name.** Fable's
   `fj1_at12_no_line_when_no_retired_shape_uses_the_seat` breaks the
   `fj1_at12_replaced_` prefix.
8. **Row 1 merges both architects.** It keeps Fable's still-live-first
   pin and Opus's Carol seed form, which pins the seed path under the
   consensus condition. H-plate replaces the new plate.
9. **Row 2 is neither architect's.** It covers a retired base card and a
   retired addendum that both use the seat, with no new fixture (§1e).
10. **Row 3 pins "seat @2 (letter F)"**, not Fable's broader "letter F",
    because the amended sentence speaks of seat lines. It runs a plate,
    not a seed, for Opus's reason. It pins the H line, not Fable's G
    line, so as to share row 1's grounding.
11. **AT11 and AT53: no change.** Both architects agree. AT53's "whether
    your seat is still live on it" is answered, and each replaced line
    says "keep it".

## 3. The Fingerprints / parent-seat point, and AT11

**For AT12's lines, the point is output-neutral under the consensus
rule.**
- Both seat-line clauses test "fills" only on a card some shape of
  which uses the seat:
  - still live: "for each live card on which it fills the seat and some
    shape of that card uses it", scratch L20671-20672;
  - replaced: "when it fills the seat on no live card some shape of which
    uses it, for each retired card on which it fills the seat and some
    shape of that card uses it", scratch L20677-20679.
- On such a card, every shape that uses the seat carries the seat's
  Fingerprints entry, or none of them does:
  - canonical rule 11, scratch L10733-10737;
  - chain check 6, L20542-20547;
  - P_k holds the TLV, L20632.
- So an addendum's empty entry at a parent seat it does not use (it has
  no shape there) is never consulted.

Fable's claim holds for the lines. Opus is right that the point is
**not** neutral beyond AT12's lines:
- (i) AT11's seed form on a positional addendum;
- (ii) whether a seed that fills only such a seat is refused or named by
  today's seating (one-card runs), or in a chain run where it fills no
  other card given. Row 3 uses a plate for this reason.

**AT11: the spec does not decide it.**
- AT11 (scratch L20645-20653) says "for each seat a given seed …
  fills on the positional card" and offers "sits in no shape of this
  card" for an addendum's unused parent seat. It does not define a
  seed's fill.
- The only definitions are these. Neither covers a seat that has the
  letter but, on a card with the TLV, no entry because no shape uses
  it:
  - AT12's parenthetical, scratch L20664-20665, "a seed fills seat @<i>
    of a card when that seat has its letter, and, on a card with the
    Fingerprints TLV, its master fingerprint". It is scoped to AT12.
  - §5c seating (b), scratch L16261-16263, "a lettered seat takes the
    given seed of its letter whose master fingerprint … equals the
    seat's". It presumes the seat declares one.
- Row L6237 (`fj1_verify_at11_addendum_parent_seats`) tests plates only.
- Existing rows L6287 (`fj1_add_order_commands_run`) and L6346 already
  reach the case: `verify A --card N --seeds "<F words>"`. They pin no
  AT11 line, and their exit 0 holds under every option, because F fills
  N's @2.

**Must-decide (owner): does a seed fill an addendum's parent seat that
no shape of the addendum uses, on a card with the Fingerprints TLV?**
- **(A) By letter alone.** AT11 prints "seat @<i> (letter <L>): sits in
  no shape of this card" for the seed. A one-card `verify A --seeds "<F
  words>"` seats F and does not refuse it. Cost: any seed of letter F,
  including another set's, is "seated" there. It spends nothing on A.
- **(B) By the chain's fingerprint, else by letter (Opus's
  recommendation).** The seed fills the seat when its master fingerprint
  is the seat's on a card given whose shapes use the seat. When no such
  card is given, it fills by letter alone. A one-card run behaves as
  (A). In a chain run with N given, a wrong F-letter seed is not seated
  on A, and AT11 then prints no line for it.
- **(C) Never (the literal reading of AT12's parenthetical).** AT11
  never prints the seed form; "sits in no shape" is for plates and
  records only.
  - A one-card `verify A --seeds "<F words>"`: F fills no seat and has
    a seat's letter, so §5c (scratch L16524-16529) refuses it, exit 1:
    "seed <n> (letter F, fp …) derives no seat's key: …". This is
    Carol's own right seed on her A kit.
  - A chain run with N given is unaffected, because F fills N's @2.
- Under any option, AT12's lines and rows 1 to 3 are unchanged. The
  decision belongs to the spec (AT11 and §5c) or the J1 build plan. It
  does not block this fold.

## 4. Flag check

`cargo run --locked -q -p mr-cli -- create --help` at this head: exit
0, 136 lines (saved as `scratch-r4i1-consensus/create-help.txt`).
- Flags the fixtures in these rows use that `create` takes today:
  - `--network`, `--shapes`, `--seat-map`, `--keys`, `--role`,
    `--word1`;
  - `--room`, `--hot-cold-seed`, `--no-other-cards-on-these-paths`.

  All are present.
- Flags that are absent, all J1-new by the spec:
  - `--addendum-to`, `--card`, `--no-other-addenda` (Build impact (10),
    SPEC L9700);
  - `--supersedes`, `--replace` (§5d, L20024 and L20110).

The card-wide hot/cold test is `create.rs:3124-3139`
(`guard::hot_cold_guard_card` over every shape). A seed that sits at a
seat that alone spends now, and also sits in a multi-key quorum, needs
`--hot-cold-seed`.
- N, S, SA and R carry N's block 1 `or_d(pk(@0),…)` beside block 0's
  `multi(2,@0,@1,@2)`, so each needs the flag. Each has it through the
  TRACE preamble (L6094-6095).
- A's only shape, `multi(2,@0,@3)`, needs none.
- A needless flag only warns (`create.rs:3141-3146`).

No fixture is added, so nothing joins r4 I-2's list. The dropped
alternatives would each need it:
- Opus's RS gives `--hot-cold-seed` explicitly.
- Fable's SB inherits it from SA's command.

The row commands and the J1 creates cannot run at this head, because
AT12, `--card` and `--supersedes` are unbuilt. The J1 build's RED step
runs them.

## 5. Gate

The scratch copy holds SPEC, TRACE and FOLLOWUPS from head, plus
`scripts/trace-quote-check.py` and its allowlist. The allowlist is
unchanged: `diff` against head is empty.

- **Before** the edits, `python3 scripts/trace-quote-check.py`: "3856
  rows with a Quote column: 3235 quote spec text, 621 cite none; 192 rows
  with a quote the spec does not hold (194 pieces: 0 new, 194
  allowlisted); 0 stale allowlist entries; 0 unparsed", exit 0.
- **After** the edits: "3859 rows with a Quote column: 3238 quote spec
  text, 621 cite none; 192 rows with a quote the spec does not hold (194
  pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0
  unparsed", exit 0. The three new rows' quotes are all found, and no
  existing quote is stranded.
- `grep -c J1-OPEN design/SPEC_refugium_mr1.md`: 0 (also 0 in TRACE).

No allowlist entries were added.
