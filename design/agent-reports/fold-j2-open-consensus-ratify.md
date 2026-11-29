# Fold J, slice J2: J2-OPEN consensus round C, RATIFY (Fable)

Worktree `mr-fold-j2`, head `8e47ee2d`; the consensus text
(`fold-j2-open-consensus-text.md`) applied, uncommitted, in
`/scratch/code/shibboleth/scratch-j2-consensus` (base `4ac458ec`).
Nothing in `mr-fold-j2` edited but this file; nothing committed anywhere.
The scratch copy was edited only to test the item-5 erratum and was
restored to the writer's state (gate output below).

**Machine-checked in this round** (fold I built at `4ac458ec`):
- The writer's three Q6 probes (`q6-probe/zz_q6_probe.rs`), re-wired
  into `all.rs` and run with nextest, then unwired: all nine
  measurements reproduce exactly. Control exit 0; the four fingerprint
  forms (real; @0 `00000000`; @2 `00000000`; both) each exit 1 with
  "mr: seat 2: `--seat-map` says letter F, but seed 0, which derives its
  key, has letter B"; the two-root swap exits 1 with the T20c line
  beginning "mr: seat @2 (letter E) is root 2's child E, but the key
  given is not its key at m/270028'/1'/2'. Seat @3 (letter F) matched
  with this root (fingerprint eacb304d)"; child B's own words in
  `--seeds` with an ordinary F at @2: exit 0; the same with @2 keyed
  FX1.B2r0: exit 1, the same refusal naming "seed 1".
- One probe of my own (`--word1 @2=<F's word 1>` in place of
  `--seat-map`, same three key forms): every form exits 2, "mr: a
  `--root` run takes `--seat-map` with every cold seat's letter". So a
  root run always has a seat map, and `check_word1`
  (`crates/mr-codec/src/seeds.rs:1632`) also refuses a word-1 letter
  that differs from the deriving seed's. The text's "the letter checks
  over the seat map" is exact.
- `create.rs:2194` (`rootrun::join_seed_set`) and `seating.rs:5528`
  (`SeatMapDisagreesSeed`, keyed by which seed derives the key, not by
  fingerprint): as the writer cites.
- Spec at the scratch head: `--root-first-card` is required on "any run:
  a first card or a `--supersedes` run" (T25, L21841-21845), so the two
  new Q6 rows' first-card commands, which add it, are right for the J2
  build (the probe ran on fold I, which has no T25).
- §5d *Terms* (L20087-20095): an addendum's parent "is always the live
  base card … never another addendum and never a retired card", and a
  successor "replaces a base card". So the live base card is the
  positional card of every later-card run (item 3).
- §5d *The command*: "7. "…"" (L21250), so item 8's "part 7's "…"" is
  right.
- Design note L471-472: "In AT21 (2), the new person's seat then takes
  the next such letter, <L+>" (item 2). O24 (L1148-1152): the check
  "must pass, under O13's rule for replaced letters" (item 4). O31
  (L1924-1931) and AT26 (spec L21866-21870, the `--root-first-card`
  print-back) (item 5). AT33-AT36 are J3's (note L1803-1806); AT26b is
  unused.
- Gate: see the end.

---

## 1. Q6 B′ — ACCEPT

The writer's measurements hold (above), and the override of both
round-A positions is right:
- Opus's round-A `00000000` case is caught without any `--keys` arm,
  in all four fingerprint forms, by the seat-map letter check, because
  the root's children are in the seed set and the check asks which seed
  derives the key. My round-A "fails closed only by T10" reading was
  wrong.
- My round-A claim that child B's words in `--seeds` are refused before
  T10 by the mask check is false (exit 0, measured). The row
  `fj2_t10_seed_in_mask_refused_first` would fail; dropping it is right.
- The replacement row `fj2_t10_own_keys_not_compared` and the new row
  `fj2_t10_own_key_seat_letter_check` pin what was measured, and pin
  "seed " without its number (robust to the "seed 0"/"seed 1" naming
  that F5 records).

## 2. Q5 plain A + deferred-minor — ACCEPT

RBAc's four exits are as the writer lists; no wrong card, no wrong
binding, no printed command fails when filled as told; two unusual
choices (`--root -` on an addendum, then option (2)); Minor. Filing F2
**does** need the frozen note's Letters bullet amended: note L471-472
says outright "In AT21 (2), the new person's seat then takes the next
such letter, <L+>", and keeping the addendum run's letter departs from
it. Confirmed.

## 3. Q1 AT87c remedy — ACCEPT

Both branches give a correct instruction, and the writer's premise is
measured against §5d: a live seat's letter is on the live base card,
which is the positional card of every `--addendum-to` or `--supersedes`
run (L20087-20095, L20113-20116), and an addendum repeats its parent's
seats. So a `--root-letters` letter on no card given is either not in
the kit line (a typo: "give its letters exactly") or in it and replaced
(give the retired card, or leave it out: "a letter that names a seat
only of a retired card given makes no live seat root-made"). A typo
that is also a replaced letter resolves in two rounds, each correct.
The residue (a typo landing on a retired card's letter when that card
is given) is the writer's and both drafts'; Minor.

## 4. N1 — ACCEPT (Important; the fix stays inside O24)

- **Moment, verified against the text.** RSA keeps @0 (B) so AT28
  prints; `--letters` defaults to every mask letter (L27174); D is on
  no seat of RSA; §7 `mr child` prints T17 and exits 1
  (`fi_mr_child_t17_letter_on_no_seat`); the author's AT27 applied to
  successors only ("On a first card or an addendum, T17 is unchanged").
  A printed command fails as printed; one condition (an earlier
  successor replaced a root-made seat). Important.
- **Inside O24's frozen text.** O24 says the check "must pass, under
  O13's rule for replaced letters"; O13 names the rule by its content
  (a replaced mask letter prints AT27 and is neither failed nor
  checked), and nothing in the note confines it to the successor
  itself. Extending AT27 to an addendum of such a successor is what
  O24's "must pass" requires; it is a text repair, not a design change.
- **Safe.** On an addendum of a first card every mask letter is on a
  seat (T11m, parent seats repeated), so nothing changes there; a mask
  letter absent from an addendum is absent from its base, hence
  replaced. The exit-code rule is unchanged.
- The row `fj2_child_at27_addendum`'s `<chain cards>` (`--card <RS>
  --card <RN>`) follows AT4's order for RSA's run. Correct.
- Under Q3 = B the drop to Minor is right (a hand-run check only).

## 5. The omitted letter — **OBJECT: Important**, erratum below

**Grade.** Kit line "B,D"; Alice types `--root-letters B` on
`--supersedes RN --root - --root-first-card --replace @0 …`, keeping @1
(D, the old root's child). AT22 does not fire (D is not root-made by
the input), and the card is made with the new root at @0 and the old
root's child at @1: the two-root card O22 refuses with "no override",
and, in the stolen-root case this run exists for (F3 §3.6), the thief's
key stays live on the new card while the kit says the move is done.
Likelihood test: (1) it does not fail closed (so Minor is out); the
usual grade applies, and this is a wrong card by one slip (one letter
left out when copying the kit line), on the designed path. It is the
same card the typo makes, which both drafts and the writer graded
Important and closed with AT87c. **Important**, however rare; it cannot
be a Minor because `create` lacks the information.

**No refusal can close it without a card record** (O29 = A, R-Q1): the
old root is never given again, the Fingerprints TLV does not mark
root-made seats, and roles do not determine root-madeness (RS2A's
creator and heir hold ordinary seeds). So the smallest fix is a
print-back the creator checks against the kit line, as AT26 already
prints back `--root-first-card`. It adds no wire bit and no refusal;
it is a new printed line (a new AT), so it is for the owner. If the
owner declines it, the item stays an owner-accepted limit of O31,
recorded as Important-residual in FOLLOWUPS, not silently Minor.

**Erratum (exact text; tested on the scratch copy, gate below).**

§5e *Root-made seats*, a new bullet after "… the successor's rehearsal
line) do not print, as below.":

> - **Printed back** (**AT26b**; O31's limit: a letter left out of
>   `--root-letters` is on no input, so no check can find it). A
>   `--supersedes` run given `--root -` and `--root-letters` prints on
>   stdout, in step 6 of *What `create` checks*, right after AT87c passes
>   and before any prompt: "`--root-letters <list>`: root-made seats
>   <seats>; every other seat is an ordinary seed to this run. If the line
>   \"root … made letters …\" in your first card's kit notes names a
>   letter not in <list>, stop and run `create` again with every letter of
>   that line: a letter left out keeps that seat's old-root seed on this
>   card", <list> as part 1b prints it and <seats> every root-made seat,
>   ascending, joined as a list ("none" when empty).

TRACE, a new row after `fj2_root_letters_no_seat`:

> | §5e | L21820 | "a letter left out keeps that seat's old-root seed on this card" | (produced by §5e *Root-made seats*, AT26b) RBR: exit 0, its stdout holds, before any prompt, the line "`--root-letters B`: root-made seats @0; every other seat is an ordinary seed to this run. If the line \"root … made letters …\" in your first card's kit notes names a letter not in B, stop and run `create` again with every letter of that line: a letter left out keeps that seat's old-root seed on this card"; RS (no `--root`) and RA: no line of their stdout begins "`--root-letters" | P | FJ2 | fj2_root_letters_printed_back | |

Also: build impact (1) gains "AT26b printed back"; the J2 steps' step 6
bullet gains ", then AT26b"; FOLLOWUPS `mr-fold-j2-build` (1) gains an
`owed-to-build` line; the manual chapter (18) gains AT26b. The negative
clause (RS, RA print no such line) is the build's to pin if a kit line
reaches stdout. The script that applies the spec and TRACE text is
`j2c-ratify-item5.py` in the scratch worktree (untracked), run after
`j2c-apply.py`.

Why only `--supersedes --root -`: on an addendum or a carry-over
successor an omitted letter only loses AT28 and AT29 for that seat, and
the seat's fingerprint is still held by chain check 6 or AT89 (F3,
fails safe); the forbidden card arises only where a new root joins.

## 6. Everything else — ACCEPT

Q1 (flag, AT87c scope "never a `--sibling`, never the new card's own
seats", lowest <L>, the empty-<seats> bullet, step 6, page step 3,
fixtures RSA/RS2/RS2A, the lists "B and D", "B and H", "C and H"); Q2
(the merged no-`mr` text, the Rule's "continues with <dA>'s first 8
characters"); Q3 (A stays marked, B text ready); Q4 (F1); Q7, Q8, Q9
(Q9 stays marked); item 8 (one pair, "…" inside as part 7, hot flags
outside keep their pair; rows reworded); the status block; the
FOLLOWUPS lines F1-F5 and the `owed-to-build` updates. The RA, RS, RRm,
RBA, RBR, RH, LX, RB `--root-letters` values name letters on their
cards given, so AT87c pre-empts no existing row (checked RB: FX5 {B} at
@0; LX names all letters; RH's `j4` is B, D).

Nits, not folded: AT87c's remedy says "the line" where a two-root set's
kit has two such lines (F3's territory); the N1 row's status column is
"O" like its sibling row. Neither affects a result.

---

## Gate output (scratch copy)

With the item-5 erratum applied on top of the writer's text:

```
$ python3 j2c-ratify-item5.py && python3 scripts/trace-quote-check.py | tail -1
item5 applied
3916 rows with a Quote column: 3295 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
```

Restored to the writer's state (`git checkout -q design/ && python3
j2c-apply.py`):

```
applied with N1
3915 rows with a Quote column: 3294 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
026614d25368d88baef080bb45a684f5  scripts/trace-quote-allowlist.txt
```

`all.rs` and the probe files were restored after each probe run; `git
status` in the scratch worktree shows only the two design files
modified and `j2c-apply.py`, `j2c-ratify-item5.py`, `q6-probe/`
untracked.

---

## Residual C/I and items for the owner

- **0 Critical.** **1 Important open**: item 5 (the omitted root
  letter), closed by AT26b if the owner takes it; otherwise recorded as
  an owner-accepted limit of O31 (Important-residual, not Minor). N1 is
  Important and closed by block N1 (keep it under Q3 = A).
- For the owner: Q3 (A or B; N1's grade follows it); Q9's placement;
  the seven wordings in the writer's list plus AT26b; F2 (the frozen
  note's Letters bullet); whether AT26b, a new printed line, is within
  J2 (O31 gives J2 the input's definition; AT26 is the precedent).
