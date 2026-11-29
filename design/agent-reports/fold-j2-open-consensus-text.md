# Fold J, slice J2: J2-OPEN consensus text (round C, Opus writer)

Worktree `mr-fold-j2`, branch `spec/fold-j2`, head `4ac458ec`. Inputs:
the author's report §3, both architect drafts, both round-A critiques.
Nothing in this worktree was edited except this file; nothing committed.

**Where the text is.** The exact spec and TRACE text is a script,
`j2c-apply.py`, reproduced verbatim in the Appendix. It lives in the
scratch worktree `/scratch/code/shibboleth/scratch-j2-consensus`
(detached at `4ac458ec`), where it has been applied, uncommitted, for
the ratifier: `git -C ../scratch-j2-consensus diff design/`. Every
replacement in it matches its anchor exactly once or the script stops.
`--no-n1` leaves out block N1 (below), which neither architect has seen.
Probe tests and their logs are in `scratch-j2-consensus/q6-probe/`, not
wired into `all.rs`.

**Machine-checked in this round** (on `4ac458ec`, fold I built; J1 and
J2 not built):
- Q6 probe (`q6-probe/zz_q6_probe.rs`): a one-root first card, FX1
  {B, D}, `--seat-map B,D,F`, seat @2 (co-signer F) keyed with
  FX1.B2r0. All four forms (real fingerprints; @0 written `00000000`;
  @2 written `00000000`; both) exit 1 with "mr: seat 2: `--seat-map`
  says letter F, but seed 0, which derives its key, has letter B; see
  \"If a seat's key is in doubt\" in `mr --help`". Control (an ordinary
  F at @2): exit 0.
- Q6 probe: the two-root swap (FX1 {B, D}, FX4 {E, F}, @2 =
  FX1.B2r0) exits 1, and its line begins "mr: seat @2 (letter E) is
  root 2's child E, but the key given is not its key at
  m/270028'/1'/2'. Seat @3 (letter F) matched with this root
  (fingerprint eacb304d)".
- Q6 probe: the root child's own words in `--seeds` (child B), with an
  ordinary F at @2: exit 0. The same with @2 keyed FX1.B2r0: exit 1,
  the same `--seat-map` refusal ("seed 1").
- Code: `create.rs:2194` `rootrun::join_seed_set` puts the root's
  children into the seed set before the letters are seated
  (`seating.rs:5528`, `SeatMapDisagreesSeed`, by derivation, not by
  fingerprint).
- Gate (below): `python3 scripts/trace-quote-check.py` on the applied
  copy, with and without N1; `scripts/test_trace_quote_check.py` OK.

---

## Crossed items: decisions and their moments

### Q6: **B′** (cards, md1s and `--sibling-keys`; never the run's own `--keys`, `--seeds` or hot inputs)

**The `00000000` moment.** First card, root FX1 {B, D}. Alice's signer
exports seat @0's record with fingerprint `00000000`. Carol's co-signer
seat @2 (letter F) is given `--keys @2=<root child B at @2's path>`.

Opus (round A) said only T10's `--keys` arm stops this, because the
seat-map fingerprint rule skips `00000000`. That rule is not the guard.
Root mode seats the letters by derivation: the root's children join
the seed set (spec §7 `create` *Root mode: keys*, "the root's children
enter the seed set before it is computed"; `create.rs:2194`). Child B
derives @2's key, so @2 takes letter B, and the `--seat-map` F is
refused (§5c L12815-12820, `SeatMapDisagreesSeed`). The probe confirms
this in all four fingerprint forms. **B′ lets no wrong seat binding
through.**

- Every other case is caught too:
  - another root's mask seat: T20c (probe);
  - a kept or replaced seat on a successor: the card arm, or the same
    letter check;
  - the old root given again: the card arm.
- The `--keys` arm would only add AT25 before T20c and the letter
  check. AT25 is the wrong remedy at a first card ("a root makes seeds
  only at its first card … or use a new root").
- So the remedy-ordering problem goes away with the arm. No AT25 fix
  is owed.

**A correction to Fable's round-A text.** It said "A `--seeds` seed
that is this root's child is refused before T10 by the
`--seeds`-in-mask refusal". That is false. The mask check passes the
child's own words ("the child's own words in `--seeds`, as on a
re-mint, pass", §7 *Root mode: mask checks*), and the probe exits 0.
So Fable's proposed row `fj2_t10_seed_in_mask_refused_first` would
fail. It is not adopted. Opus's round-1 reading (the seed seats at its
own letter) is the right one.

**Text** (Appendix S4):
- The T10 third bullet is deleted.
- New sentences: "The run's own `--keys`, `--seeds` and hot inputs are
  never compared. A key the run gives that is a root's child is refused
  at a seat that root makes by T20c or T20r, and at any other seat by
  the letter checks over the seat map: … whether or not either record
  carries `00000000`. A `--seeds` seed that is a root's child passes the
  mask checks, as the child's own words do on a re-mint, and is held to
  its seat by the same letter checks."
- AT25's "key record" now covers only a `--sibling-keys` value. "seed
  <m>" and the `--keys` and seed match orders are dropped.

**TRACE:**
- `fj2_t10_key_at_another_roots_seat` is replaced by
  `fj2_t10_own_keys_not_compared`: the two-root swap gives T20c and not
  AT25. Its output was measured.
- New row `fj2_t10_own_key_seat_letter_check`: the four `00000000`
  forms give the `--seat-map` refusal, and the `--seeds` child gives
  exit 0. Measured.
- `fj2_t10_old_root_on_sibling`: its Gate is cleared.

### Q5: **plain A** (part 4a as written) + `deferred-minor`

**Moment (RBAc).** Gina, a co-signer, has her own finished seed at G.
Alice gives `--root -` by mistake. AT21 (2) prints `--seat-map E,C,D,F`
and "filled by an ordinary seed at F". What Alice might do next, and
what happens:
- She fills it as told (a new seed at F): exit 0, and the card is
  right (`fj2_at21_cosigner_seat_ordinary`).
- She fills `--word1 @3=G1` with Gina's G seed: the `--seat-map` F and
  `--word1` G disagree, a clean refusal that names both letters.
- She edits the map to G: G is fresh, so the card is right.
- She retypes `gina=cosigner:G`: the role names a letter on no seat, a
  clean refusal.

There is no wrong card, no wrong seat binding, and no printed command
that fails when filled as told. The only cost is a needless new seed
for Gina. Plain A also follows the frozen note's Letters bullet ("the
new person's seat then takes the next such letter, <L+>"). Opus's
freshness point (AT21 is step 7, AT15 is step 8) only matters for the
sharpening, so it is filed with it.

**Text:** the three Q5 markers are deleted (S5); the TRACE Gates for Q5
are cleared. Filed `deferred-minor` (FOLLOWUPS line for the
controller, below, item F2).

### Q1 "drop it" remedy: both moments get a correct instruction

There are two moments:
- **(a) Typo.** The kit line says `B,D` and Alice types `B,E`. E is on
  no chain card given, so AT87c refuses. If she then "drops E", she
  runs `--root-letters B`. D is not root-made, and on `--supersedes
  --root -` the two-root card O22 forbids is made silently. Wrong.
- **(b) Replaced letter.** RS replaced D, and RN (retired) is not
  given. She types `B,D` as the kit line says, and AT87c refuses D.
  Giving RN with `--card` passes. Leaving D out also passes, with the
  same root-made seats, because D fills no live seat. Root letters sit
  only on base cards (AT21 refuses a root on an addendum), and the
  live base card is always given. Both exits are correct.

The kit line tells the two moments apart, so the remedy tests the
letter against it first:

> "`--root-letters`: letter <L> fills no seat of the cards given (their
> letters: <list>). Copy the letters again from the line \"root … made
> letters …\" in your first card's kit notes: if <L> is not in that
> line, give its letters exactly; if it is, a successor replaced its
> seat, so give the retired card that has it with `--card`, or leave
> <L> out"

Following it in (a): E is not in the line, so she types `B,D` exactly,
and the run is correct. In (b): D is in the line, so she gives RN, or
leaves D out, and the run is correct either way. A typo that lands on a
letter of a retired card that is given passes. That residue was in both
drafts (see Residuals).

---

## Every item: the final text

Anchors are quoted in the Appendix script. The S and T labels below
are the script's block labels.

| Item | Decision | Spec text (block) | TRACE (block) |
|---|---|---|---|
| Q1 | `--root-letters` flag, plus AT87c and the empty-<seats> bullet. The page sentence is written for Q3 = A. | Q1 markers deleted (S2). AT87c replaces "it is not refused (…)" (S3). Step 6 bullet in *the J2 steps* (S10). AT21 "<seats> empty" bullet (S6). Page step 3 (S8). Build impact (1) and (18) (S0). | `fj2_flag_root_letters_values`: the K clause moves out, Gate cleared. New `fj2_root_letters_no_seat` (RA K; RA with `--sibling N` F; RSA with and without `--card RN`; RSA with `--root-letters B`). New `fj2_at21_no_live_root_seat` (RS2A). Q1 Gates cleared. New fixtures RSA, RS2, RS2A. |
| Q2 | Keep the no-`mr` branch | Third paragraph of *Adding a person* replaced (S7) with Opus's merged round-A text | `fj2_proc_page_adding_a_person`: Rule sharpened ("the first line of its stdout that begins \"card digest: \" continues with <dA>'s first 8 characters"), plus the third-paragraph clause; Gate cleared |
| Q3 | A (O24): the marker **stays** (owner) | No change. B text below | `fj2_t21_at28_addendum` Gate "J2-OPEN Q3"; `_runs` keeps Q3 |
| Q4 | A, not folded | Marker deleted (S1) | none; FOLLOWUPS F1 |
| Q5 | plain A | Markers deleted (S5) | Q5 Gates cleared; FOLLOWUPS F2 |
| Q6 | B′ | T10 rewritten (S4) | as above |
| Q7 | A | Marker deleted (S9) | Gate cleared |
| Q8 | A | Marker deleted (S9) | Gates cleared |
| Q9 | A: the marker **stays** (owner confirms placement) | No change | `fj2_t21_at29_text` keeps "J2-OPEN Q9" |
| Aside | Important; item 8 | New item 8 of *What J2 changes in §5d* (S1); build impact (4) (S0) | `fj2_at21_text` and `fj2_at18_slots_text` pin one pair. `_option1_runs`, `_option2_runs` and `fj2_at18_slots_runs` read "the text inside its one backtick pair". `fj2_at18_hot_line` and `fj2_at21_hot_parent_root_made`: the part texts without inner backticks. |
| Status | J2-OPEN sentence rewritten: Q3 and Q9 pending the owner, item 8 named | S0 | none |

**Item 8, exact text:** "8. *The successor command*, its composition:
a whole command that a §5e row prints (AT18's line 4, AT21's option (1)
and option (2) commands) prints inside one backtick pair, opening
before `mr` and closing after its last part (after part 7's "…" when
that part prints), its parts joined by one space and no part in its own
backticks; a hot flag printed outside a whole command (AT18's line 3;
§5d's AT80, AT81 and AT83) keeps its own pair. J3's AT47 follows this
item."

This decides one point neither draft did: the "…" goes inside the
pair, because it is part 7.

**The AT87c rule in full:**
- **Cards that count:** the `--addendum-to` or `--supersedes` card and
  each `--card`, retired cards included. Never a `--sibling`, and never
  the new card's own seats.
- **When:** exit 1, on stderr after "mr: ", in step 6, after the
  chain-wide checks and before step 7, so before any prompt. No
  override.
- **Fillings:** <L> is the lowest such letter. <list> is every letter
  that a seat of those cards has, ascending, joined as a list.
- **A replaced root letter:** a letter that names a seat only of a
  retired card given makes no live seat root-made.

The rows that already pass `--root-letters` (RA, RS, RRm, RBA, RBR, RH,
LX's K, RB) name only letters on their cards given, so AT87c does not
pre-empt them. Checked against the fixtures: LX names all 16 letters,
and RH (`j4`) is B, D and hot.

---

## N1 (new in round C, not a J2-OPEN item): **⚠ Important**: AT28 on an addendum of a successor fails as printed

**Moment.** RS replaced Bob's root-made seat D (@1) with H. Later Alice
adds Gina, giving `--root-letters B,D` as the first card's kit line
tells her to ("on every later card"). @0 (B) is kept, so AT28 prints
`mr child --check --network testnet <RSA> --card <RS> …`. She runs it.
`--letters` defaults to the root's mask, B and D. D is on no seat of
the addendum, so T17 prints "letter D is on no seat of this card", and
T17 exits 1 (`fi_mr_child_t17_letter_on_no_seat`). The cause is that
AT27 applies only when "the positional card is a successor", and the
spec says "On a first card or an addendum, T17 is unchanged". AT28's
"If it fails, a key was exported with a passphrase or from another
seed: export it again" then sends her round a re-export loop.

- **Grade:** a printed command fails as printed, on a reachable path
  with one condition (a later card after any root-made seat was
  replaced). Important under the likelihood test.
- **Not caused by AT87c:** it is reachable under the author's text as
  it stands, and under the "leave D out" exit, since the mask still
  holds D.
- **The frozen note backs the fix:** O24 says the addendum check "must
  pass, under O13's rule for replaced letters".

**Fix (block N1):**
- AT27 also applies when the positional card is "an addendum (its
  addendum flag set: an addendum repeats every seat of its parent, so a
  mask letter on none of its seats was replaced by a successor of its
  chain)".
- "On a first card, T17 is unchanged."
- Build impact (11) is reworded to match.

The fix prints no new words. On an addendum of a first card every mask
letter is on a seat (T11m, and parent seats are repeated, §5d *Its
unused parent seats*), so nothing changes there. New row
`fj2_child_at27_addendum`. If the owner rules Q3 = B, addenda print no
AT28, and N1 drops to Minor (a hand-run check only). Keep the fix or
defer it then.

---

## Q3, text B, for the owner (not applied; it reopens O24)

These replace the A text if the owner narrows T21 to successors.
1. §5e *The move check T21 on a later card*:
   - Delete `<!-- J2-OPEN: Q3 -->`.
   - Replace "When a `create --addendum-to` or `create --supersedes` run
     is given `--root-letters` and the new card keeps a root-made seat
     (one not in `--replace`), it prints on stdout, right before the
     order of an addition or of a successor (§5d), **AT28**:" with "When
     a `create --supersedes` run is given `--root-letters` and the new
     card keeps a root-made seat (one not in `--replace`), it prints on
     stdout, right before the order of a successor (§5d), **AT28**:".
   - After "its new root's check is T8, as on any first card." insert:
     "An addendum prints no AT28 (owner <date>, O24 narrowed): its
     root-made seats are its parent's, whose Fingerprints entries
     chain-wide check 6 holds equal to the parent's (refused otherwise),
     and those passed T8 at the first card or AT28 at a successor; the
     root plate stays put."
2. `--root-letters` help (*Root-made seats*): "`create` then prints the
   root's move check (T21), and a new root" → "`create` then prints the
   root's move check (T21) on a successor, and a new root".
3. Page *Adding a person*, step 3 (S8): drop ": `create` then prints the
   root's move check, which runs before the card is engraved". The
   sentence then ends "… in your first card's kit notes." It keeps the
   instruction, because AT18's AT29 and AT21's option (2) use the
   letters.
4. Status block: Q3 reads "narrowed to successors by the owner (B)".
   Build impact (10) reads "AT28 (successors only)".
5. TRACE:
   - `fj2_t21_at28_addendum`: Rule "RA: exit 0; no line of its stdout
     begins \"before you engrave this card\"", Gate cleared.
   - `fj2_t21_at28_addendum_runs` is renamed
     `fj2_child_check_addendum_parent_seats`. Rule "`mr child --check
     --network testnet <RA's strings> --card <RN's strings>`, stdin FX1:
     exit 0" with the same four lines, Gate cleared.
   - `fj2_at21_option1_runs`: "it prints AT28 (…)" → "it prints no
     AT28".
   - `fj2_root_letters_no_seat`: "RSA: exit 0, its stdout holds AT28
     with … (D is on RN, retired)" → "RSA: exit 0 (D is on RN,
     retired)"; "…with `--root-letters B`: exit 0, its AT28 with `--card
     <RS's strings>` alone" → "…: exit 0".
   - `fj2_child_at27_addendum` (if N1 is kept): drop "run what you
     print, AT28" and "RSA's AT28 command". The same `mr child --check`
     line is run by hand.
6. FOLLOWUPS `mr-fold-j2-spec-carried`, r1 N5: "narrowed by the owner
   <date>".

---

## New user-facing wordings (for the owner)

1. **AT87c** (`create`, stderr): "mr: `--root-letters`: letter <L>
   fills no seat of the cards given (their letters: <list>). Copy the
   letters again from the line \"root … made letters …\" in your first
   card's kit notes: if <L> is not in that line, give its letters
   exactly; if it is, a successor replaced its seat, so give the retired
   card that has it with `--card`, or leave <L> out".
2. **AT21, <seats> empty:** the parenthesis reads "(none is left on this
   set's live cards)".
3. **Page *Adding a person*, step 3**, appended: ", the new person in a
   role and, if a root made any seed of this set, `--root-letters` with
   the letters from the line \"root … made letters …\" in your first
   card's kit notes: `create` then prints the root's move check, which
   runs before the card is engraved." (The last clause is dropped under
   Q3 = B.)
4. **Page *Adding a person*, third paragraph:** "Call each holder. They
   read the first 8 characters of the digest on the first \"card digest:
   \" line that `mr verify MR1_CARD --network NET --digest DIGEST`
   prints, and you compare them with the journal; a holder without `mr`
   reads instead the last 8 characters of the card's first string, and
   you compare them with the same characters of your own copy of the
   card. Then write \"confirmed\"."
5. **Item 8:** AT18's line 4 and AT21's two commands print as one
   backtick pair. This is a printed-form change, so the manual chapter
   follows it.
6. **N1:** AT27's existing "letter <L>: replaced on this card" now also
   prints on an addendum (no new words).
7. **Q3 = B only:** the `--root-letters` help gains " on a successor".

Removed text: AT25 no longer prints for the run's own `--keys` or
`--seeds` (Q6). The manual chapter (build impact (18)) gains AT87c.

---

## FOLLOWUPS lines for the controller (not written by me)

- **F1** (Q4) `deferred-minor`: "AT74's x < y form, J1 Q8's optional
  ending ('a room successor … moves both') not folded: chain check 3
  refuses that successor with its own remedy (fails closed; two unusual
  conditions)". Owning phase: the next PR that edits §5d *Reading a
  chain*.
- **F2** (Q5) `deferred-minor`: "AT21 (2): an added co-signer's seat
  keeps the addendum run's letter and seed when that letter is fresh
  (§5d *Fresh letters*; AT21 runs at step 7, before AT15 at step 8),
  else the next such letter, instead of a new ordinary seed at <L+>;
  needs the owner to amend the frozen note's Letters bullet". Fable's
  sharpened sentence plus Opus's freshness clause are in
  `fold-j2-open-consensus-opus-on-fable.md` Q5. Owning phase: the J3
  spec (AT47 shares the Letters step).
- **F3** (Q1, Opus's Minor) `deferred-minor`: "after a new-root
  successor, the first card's kit line (`--root-letters B,D`) and the
  successor's (`E,F`) disagree; following the first omits the new
  root's letters, so AT28 does not print (fails safe: AT89 and check 6
  hold the fingerprints)". Owning phase: J3 spec.
- **F4** (Q1) `deferred-minor`: "AT21 with <seats> empty and no added
  seat filled by the new root: 'make the new root with letters' lists
  nothing; the command, if run, is refused by the mask checks".
  Owning phase: J2 build.
- **F5** (Q6, an observation on fold I's built text) `deferred-minor`:
  "`SeatMapDisagreesSeed` names a root child with no `--seeds` position
  'seed 0' ('… but seed 0, which derives its key, has letter B'), a
  position the user never typed; fails closed". B′ makes it the text a
  first-card user sees for a root child's key at a co-signer seat. Row
  `fj2_t10_own_key_seat_letter_check` pins around "seed <n>". Owning
  phase: J2 build.
- `mr-fold-j-composed-command-backticks`: closed by J2 item 8. Its tier
  `v0.1-nice-to-have` understated it (Important).
- `mr-fold-j2-build` (1), (4), (11) and (18): their `owed-to-build`
  lines follow the reworded build-impact items (S0).
- **N1:** a new `owed-to-build` line under (11).

---

## Gate output (scratch copy, `4ac458ec` + the Appendix script)

```
$ git checkout -q design/ && python3 j2c-apply.py && python3 scripts/trace-quote-check.py | tail -1
applied with N1
3915 rows with a Quote column: 3294 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
$ git checkout -q design/ && python3 j2c-apply.py --no-n1 && python3 scripts/trace-quote-check.py | tail -1
applied without N1
3914 rows with a Quote column: 3293 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
$ python3 scripts/test_trace_quote_check.py | tail -1
OK
```

- **Rows:** the baseline at `4ac458ec` is 3911 rows (3290 quoting).
  With N1 there are 4 net new rows: AT87c, the empty <seats> row, the
  seat-letter check and N1, with one row replaced. 0 new misses, 0
  stale.
- **Allowlist:** unchanged (`md5 026614d25368d88baef080bb45a684f5`,
  `git diff --quiet scripts/` true). The old Q6 row's quote left the
  spec together with its row, so no allowlist entry was needed.
- **Markers left:** `<!-- J2-OPEN: Q3 -->` (spec L22063 in the copy)
  and `<!-- J2-OPEN: Q9 -->` (L22082). TRACE Gates: "J2-OPEN Q3" on two
  rows, "J2-OPEN Q9" on one.
- **Cosmetic:** three replaced paragraphs keep one over-long line where
  new text joins old (AT87c, page step 3, AT27). Spec wrapping is not
  checked, and the pages are re-wrapped by
  `scripts/fold-i-clean-procedures.py`.

---

## Residuals

- **Disputes I overrode by measurement:** Opus's round-A Q6 concession
  (the `00000000` case is caught without T10) and Fable's round-A
  `--seeds` claim (the child's own words pass). The ratifier should
  re-run `q6-probe` if in doubt. After those, no dispute between the
  architects remains open in this text.
- **N1** has been seen by neither architect. The ratifier rules on it.
- **The limit of typed input (O31), for the owner:**
  - An **omitted** letter cannot be detected. If Alice types `B` for
    `B,D`, D is not root-made, and on `--supersedes --root -` that
    keeps D, the O22 two-root card is made silently.
  - A typo that lands on a letter of a retired card that is given
    passes.
  - Neither is closable without a card bit (R-Q1 forbids one).
  - A print-back ("`--root-letters` B: seats @0 are root-made") would
    let the creator catch an omission. That is a design addition, not
    made here.
- **For the owner:** Q3 (A or B: under A, N1 is Important; under B it
  is Minor). Q9's placement (A, against the note's "with the move
  order"). The seven wordings above. F2 (a frozen-note Letters bullet
  change).

---

## Appendix: `j2c-apply.py` (the exact text)

```python
#!/usr/bin/env python3
"""J2-OPEN consensus round C: apply the consensus text to the spec and TRACE.

Run from the worktree root at 4ac458ec: `python3 j2c-apply.py [--no-n1]`.
Every replacement must match exactly once (white space between words is
matched loosely, so the spec's line wrapping does not matter); the script
stops on the first that does not. `--no-n1` leaves out block N1 (AT27 on
an addendum), which round A/B did not see.
"""
import re
import sys
from pathlib import Path

SPEC = Path("design/SPEC_refugium_mr1.md")
TRACE = Path("design/TRACE_mr_v0_1.md")
N1 = "--no-n1" not in sys.argv


def loose(old):
    return r"\s+".join(re.escape(t) for t in old.split())


def sub(text, old, new, label):
    pat = re.compile(loose(old))
    hits = pat.findall(text)
    if len(hits) != 1:
        sys.exit(f"{label}: {len(hits)} matches")
    return pat.sub(lambda _m: new, text, count=1)


def row(text, name, edits, label):
    """Apply (old, new) edits inside the one TRACE row whose name cell is `name`."""
    lines = text.split("\n")
    idx = [i for i, l in enumerate(lines) if l.startswith("|") and f"| {name} |" in l]
    if len(idx) != 1:
        sys.exit(f"{label}: row {name}: {len(idx)} rows")
    l = lines[idx[0]]
    for old, new in edits:
        if l.count(old) != 1:
            sys.exit(f"{label}: row {name}: {l.count(old)} x {old!r}")
        l = l.replace(old, new)
    lines[idx[0]] = l
    return "\n".join(lines)


def replace_row(text, name, new_row, label):
    lines = text.split("\n")
    idx = [i for i, l in enumerate(lines) if l.startswith("|") and f"| {name} |" in l]
    if len(idx) != 1:
        sys.exit(f"{label}: row {name}: {len(idx)} rows")
    lines[idx[0]] = new_row
    return "\n".join(lines)


def after_row(text, name, new_row, label):
    lines = text.split("\n")
    idx = [i for i, l in enumerate(lines) if l.startswith("|") and f"| {name} |" in l]
    if len(idx) != 1:
        sys.exit(f"{label}: row {name}: {len(idx)} rows")
    lines.insert(idx[0] + 1, new_row)
    return "\n".join(lines)


s = SPEC.read_text()
t = TRACE.read_text()

# ---------------------------------------------------------------- spec ----

# S0. Status block: the J2-OPEN sentence and build impact (1), (4), (11).
s = sub(s, """**J2-OPEN questions**
> (each spot marked `<!-- J2-OPEN: Qn -->`, written as the recommended
> option, pending the owner; options and recommendations in the
> report): Q1 the input naming root-made seats (O31, r8 I-5):
> `--root-letters` (A); Q2 AT59's no-`mr` branch (r1 M2): dropped (A);
> Q3 T21 on an addendum (r1 N5): kept as O24 rules (A); Q4 AT74's
> optional x < y ending (J1 Q8): not folded, J1 text unchanged (A); Q5
> the seats an addendum adds, in AT18's and AT21 (2)'s command: part 4a
> (A); Q6 T10's reach: cards, md1s, `--sibling-keys` and the run's keys
> and seeds at seats the root does not make (B); Q7 AT78's `mr
> lost-or-stolen` clause before J3: "`mr create` lists them" (A); Q8 the
> journal's J2 events: on J2's own pages, J1's page unchanged (A); Q9
> where AT29 prints: after AT76's line for the seat (A).""",
"""**J2-OPEN questions**
> (options in the author's report; the consensus text
> `design/agent-reports/fold-j2-open-consensus-text.md`): Q1 the input
> naming root-made seats (O31, r8 I-5): `--root-letters`, a letter no
> chain card given has refused (AT87c) (A); Q2 AT59's no-`mr` branch (r1
> M2): kept, the holder without `mr` reading the last 8 characters of
> the card's first string (A); Q3 T21 on an addendum (r1 N5): kept as
> O24 rules (A), pending the owner (its spot stays marked); Q4 AT74's
> optional x < y ending (J1 Q8): not folded, J1 text unchanged (A); Q5
> the seats an addendum adds, in AT18's and AT21 (2)'s command: part 4a
> (A); Q6 T10's reach: cards, md1s and `--sibling-keys`, never the run's
> own keys and seeds (B′); Q7 AT78's `mr lost-or-stolen` clause before
> J3: "`mr create` lists them" (A); Q8 the journal's J2 events: on J2's
> own pages, J1's page unchanged (A); Q9 where AT29 prints: after AT76's
> line for the seat (A), its placement pending the owner (its spot
> stays marked). Also decided: a whole command a J2 row prints is in one
> backtick pair (§5e, *What J2 changes in §5d*, item 8; FOLLOWUPS
> `mr-fold-j-composed-command-backticks`).""", "S0 status J2-OPEN")
s = sub(s, """(B … P, its conflict without a later card, its help, the usage
> refusal without it on `--supersedes --root -`); rows `fj2_flag_*`;""",
"""(B … P, its conflict without a later card, its help, the usage
> refusal without it on `--supersedes --root -`, AT87c for a letter no
> chain card given has); rows `fj2_flag_*`, `fj2_root_letters_*`;""", "S0 bi1")
s = sub(s, """part 1b, part 3's new-root form, H-S's new-root source line and
> part 4a; rows `fj2_cmd_*`;""",
"""part 1b, part 3's new-root form, H-S's new-root source line and
> part 4a, and a whole command in one backtick pair (§5e item 8); rows
> `fj2_cmd_*`, `fj2_at21_text`, `fj2_at18_slots_text`;""", "S0 bi4")
if N1:
    s = sub(s, """(11) mr-cli `mr child` (`crates/mr-cli/src/child.rs`): AT27 on a
> successor, AT20's way out; rows `fj2_child_*`;""",
"""(11) mr-cli `mr child` (`crates/mr-cli/src/child.rs`): AT27 on a
> successor or an addendum, AT20's way out; rows `fj2_child_*`;""", "S0 bi11")

s = sub(s, """> AT17, AT18, AT20 to AT29, AT31, AT32, the three pages, the reworded""",
"""> AT17, AT18, AT20 to AT29, AT31, AT32, AT87c, the three pages, the reworded""", "S0 bi18")

# S1. Q4 marker; item 8 (the aside).
s = sub(s, """7. *Reading a chain*'s AT74, its x < y form: unchanged <!-- J2-OPEN: Q4 -->
   (J1 Q8's optional ending is not folded: it would change J1 text).""",
"""7. *Reading a chain*'s AT74, its x < y form: unchanged
   (J1 Q8's optional ending is not folded: it would change J1 text).
8. *The successor command*, its composition: a whole command that a
   §5e row prints (AT18's line 4, AT21's option (1) and option (2)
   commands) prints inside one backtick pair, opening before `mr` and
   closing after its last part (after part 7's "…" when that part
   prints), its parts joined by one space and no part in its own
   backticks; a hot flag printed outside a whole command (AT18's line 3;
   §5d's AT80, AT81 and AT83) keeps its own pair. J3's AT47 follows this
   item.""", "S1 Q4/item8")

# S2. Q1 markers.
s = sub(s, "**Root-made seats: `--root-letters`** <!-- J2-OPEN: Q1 --> (design note",
        "**Root-made seats: `--root-letters`** (design note", "S2 Q1 head")
s = sub(s, "- **Without `--root-letters`** <!-- J2-OPEN: Q1 -->: option (2) reads",
        "- **Without `--root-letters`**: option (2) reads", "S2 Q1 AT21")
s = sub(s, "every later card of this set\" <!-- J2-OPEN: Q1 -->, <list> every mask",
        "every later card of this set\", <list> every mask", "S2 Q1 kit")

# S3. Q1: AT87c.
s = sub(s, """A letter of `--root-letters` that no card seat of the live chain has
  names no seat; it is not refused (a root letter whose seat an earlier
  successor already replaced).""",
"""A letter of `--root-letters` that no
  card seat of the live chain has names no seat. A letter that no seat
  of any chain card given to the run has (the `--addendum-to` or
  `--supersedes` card and each `--card`,
  retired cards included; never a `--sibling`, and never the new
  card's own seats) is refused, exit 1, on stderr after "mr: ", in step 6 of
  *What `create` checks*, after the chain-wide checks and before step 7,
  so before any prompt, with no override (**AT87c**, `create`'s form of
  the design note's AT87): "`--root-letters`: letter <L> fills no seat
  of the cards given (their letters: <list>). Copy the letters again
  from the line \\"root … made letters …\\" in your first card's kit
  notes: if <L> is not in that line, give its letters exactly; if it
  is, a successor replaced its seat, so give the retired card that has
  it with `--card`, or leave <L> out", <L> the lowest such letter and
  <list> every letter that a seat of those cards has, ascending, joined
  as a list. A letter that names a seat only of a retired card given
  makes no live seat root-made, so a root letter whose seat an earlier
  successor replaced passes when that retired card is given, and leaving
  it out changes no seat.""", "S3 AT87c")

# S4. Q6: T10.
s = sub(s, "**T10, a root's children on the cards given** <!-- J2-OPEN: Q6 -->",
        "**T10, a root's children on the cards given**", "S4 Q6 head")
s = sub(s, """- any `--sibling-keys` value (by its record's or plate's fingerprint,
  at the seat of the card it binds to);
- any `--keys` value or `--seeds` seed that fills a seat of the new card
  that this root does not make (a seat whose letter is not in this
  root's mask, or the hot seat), by its fingerprint.
A seat of the new card that this root makes is never compared (its key
is this root's child by design; T20c checks it). **AT25**: "root <n>
made seat @<i> of <card id or key record>: a root makes seeds only at
its first card; give that seat's key from its signer, or use a new
root", <card id or key record> filled as T5 fills it ("set <set id>"
for an mr1 card, "md1 <policy id prefix>" for an md1, "key record" for
a `--keys` or `--sibling-keys` value) and "seed <m>" for a `--seeds`
seed, <m> its position in `--seeds` as §5c numbers seeds; <i> the seat
on that card (on the new card for a `--keys` value or a seed). Of
several matches, AT25 names the first in this order: the cards in the
order of the run (the `--addendum-to` or `--supersedes` card, each
`--card`, each `--sibling`, each `--bundle-card`), seats ascending;
then each `--sibling-keys` value in order; then each `--keys` value,
seats ascending; then each seed in order.""",
"""- any `--sibling-keys` value (by its record's or plate's fingerprint,
  at the seat of the card it binds to).
The run's own `--keys`, `--seeds` and hot inputs are never compared. A
key the run gives that is a root's child is refused at a seat that root
makes by T20c or T20r, and at any other seat by the letter checks over
the seat map: the root's children enter the seed set (§7 `create`
*Root mode: keys*), so the seat takes the letter of the child that
derives its key, and a `--seat-map` letter that differs is refused
("`--seat-map` says letter <M>, but seed <n>, which derives its key,
has letter <L>", §5c), whether or not either record carries `00000000`.
A `--seeds` seed that is a root's child passes the mask checks, as the
child's own words do on a re-mint, and is held to its seat by the same
letter checks. **AT25**: "root <n> made seat @<i> of <card id or key
record>: a root makes seeds only at its first card; give that seat's
key from its signer, or use a new root", <card id or key record>
filled as T5 fills it ("set <set id>" for an mr1 card, "md1 <policy id
prefix>" for an md1, "key record" for a `--sibling-keys` value); <i>
the seat on that card. Of several matches, AT25 names the first in this
order: the cards in the order of the run (the `--addendum-to` or
`--supersedes` card, each `--card`, each `--sibling`, each
`--bundle-card`), seats ascending; then each `--sibling-keys` value in
order.""", "S4 T10 body")

# S5. Q5 markers (plain A).
s = sub(s, "- **Part 4a (J2), the seats an addendum adds** <!-- J2-OPEN: Q5 -->. In",
        "- **Part 4a (J2), the seats an addendum adds**. In", "S5 4a")
s = sub(s, "adds, ascending, takes the next such letter <!-- J2-OPEN: Q5 -->: a",
        "adds, ascending, takes the next such letter: a", "S5 letters")
s = sub(s, "else in AT76's no-letter form <!-- J2-OPEN: Q5 -->; each followed by",
        "else in AT76's no-letter form; each followed by", "S5 AT18")

# S6. Q1: AT21's empty <seats>.
s = sub(s, """- <seats> is every root-made seat (*Root-made seats*), ascending, joined
  as a list; <R> = <seats>.""",
"""- <seats> is every root-made seat (*Root-made seats*), ascending, joined
  as a list; <R> = <seats>.
- **<seats> empty** (every letter of `--root-letters` names only
  retired cards' seats): the parenthesis "(<seats>, the hot seat …)"
  reads "(none is left on this set's live cards)", <R> is empty, part 4
  prints nothing, and "with letters <letters> and <L+>" is the added
  seats' letters alone.""", "S6 empty seats")

# S7. Q2: the third paragraph of "Adding a person (addendum)".
s = sub(s, """<!-- J2-OPEN: Q2 -->"Call each holder. They read the first 8
  characters of the first \\"card digest: \\" line that `mr verify
  MR1_CARD --network NET --digest DIGEST` prints; you compare them with
  the journal, then write \\"confirmed\\".\"""",
"""\"Call each holder. They read the first 8 characters of the digest on
  the first \\"card digest: \\" line that `mr verify MR1_CARD --network
  NET --digest DIGEST` prints, and you compare them with the journal; a
  holder without `mr` reads instead the last 8 characters of the card's
  first string, and you compare them with the same characters of your
  own copy of the card. Then write \\"confirmed\\".\"""", "S7 Q2")

# S8. Q1: the page's step 3 (written for Q3 = A).
s = sub(s, """3. Run `mr create --addendum-to` with every other card of this
  set as `--card` (or `--no-other-addenda` when there is none) and the
  new person in a role.""",
"""3. Run `mr create --addendum-to` with every other card of this
  set as `--card` (or `--no-other-addenda` when there is none), the new
  person in a role and, if a root made any seed of this set,
  `--root-letters` with the letters from the line \\"root … made letters
  …\\" in your first card's kit notes: `create` then prints the root's
  move check, which runs before the card is engraved.""", "S8 page step 3")

# S9. Q7, Q8 markers.
s = sub(s, "<!-- J2-OPEN: Q7 -->\"Replacing a seat: the seat keeps its number and",
        "\"Replacing a seat: the seat keeps its number and", "S9 Q7")
s = sub(s, "- **The journal.** <!-- J2-OPEN: Q8 --> J1's page *The journal* (§5d)",
        "- **The journal.** J1's page *The journal* (§5d)", "S9 Q8")

# S10. Q1: the J2 steps, step 6.
s = sub(s, """given without `--root-first-card` and without `--addendum-to`; then
  the `--root-letters` refusal when `--supersedes` and `--root -` are
  given without it.""",
"""given without `--root-first-card` and without `--addendum-to`; then
  the `--root-letters` refusal when `--supersedes` and `--root -` are
  given without it.
- Step 6, after the chain-wide checks: AT87c (*Root-made seats*), when
  `--root-letters` is given.""", "S10 step 6")

# N1. AT27 on an addendum (new in round C; see the report).
if N1:
    s = sub(s, """When the positional card is a successor (its successor flag set, §3), a
letter of the root's mask (or of `--letters`) that no seat of the card
has prints""",
"""When the positional card is a successor (its successor flag set, §3),
or an addendum (its addendum flag set: an addendum repeats every seat
of its parent, so a mask letter on none of its seats was replaced by a
successor of its chain), a letter of the root's mask (or of
`--letters`) that no seat of the card has prints""", "N1 AT27 a")
    s = sub(s, """letter was replaced exits 1 (nothing checked), with no further line. On
a first card or an addendum, T17 is unchanged. `--card` (§5d) does not
change this rule.""",
"""letter was replaced exits 1 (nothing checked), with no further line. On
a first card, T17 is unchanged. `--card` (§5d) does not change this
rule.""", "N1 AT27 b")

# --------------------------------------------------------------- TRACE ----

# Fixtures: RSA, RS2, RS2A (after RRm's entry).
t = sub(t, """--keys @0=FX1.B0r1 @1=FX1.D1r1 --role alice=creator:B,D --role
  bob=heir:D --root-letters B,D --no-other-cards-on-these-paths`,
  `RN.shapes` one block `template` J1_TEMPLATE, `slots none`.""",
"""--keys @0=FX1.B0r1 @1=FX1.D1r1 --role alice=creator:B,D --role
  bob=heir:D --root-letters B,D --no-other-cards-on-these-paths`,
  `RN.shapes` one block `template` J1_TEMPLATE, `slots none`.
- **RSA** (addendum of RS adding co-signer Gina at @2, RN given as a
  retired card): `mr create --network testnet --addendum-to RS --card
  RN --no-other-addenda --shapes RA.shapes --word1 @2=G1 --keys
  @0=FX1.B0r0 @2=G2r0 --role alice=creator:B --role bob=heir:H --role
  gina=cosigner:G --root-letters B,D --no-other-cards-on-these-paths`.
- **RS2** (carry-over successor of RN replacing both root-made seats
  with ordinary seeds): `mr create --network testnet --supersedes RN
  --no-other-addenda --replace @0 --replace @1 --word1 @0=C1 --word1
  @1=H1 --keys @0=C0r1 @1=H1r1 --role alice=creator:C --role bob=heir:H
  --root-letters B,D --no-other-cards-on-these-paths`. **RS2A**: `mr
  create --network testnet --addendum-to RS2 --card RN
  --no-other-addenda --shapes RS2A.shapes --word1 @2=G1 --keys
  @0=C0r1 @2=G2r0 --role alice=creator:C --role bob=heir:H --role
  gina=heir:G --root - --root-letters B,D
  --no-other-cards-on-these-paths`, stdin FX1 (never read),
  `RS2A.shapes` one block `template wsh(multi(2,@0,@2))`, `slots none`.""",
"F fixtures")

# Q1 rows.
t = row(t, "fj2_flag_root_letters_values", [
    ("RA's with `--root-letters b,d,d`, and with `--root-letters B,D,K` (K names no seat, not refused): exit 0, the same card as RA",
     "RA's with `--root-letters b,d,d`: exit 0, the same card as RA (RA's with `--root-letters B,D,K` is `fj2_root_letters_no_seat`)"),
    ("| fj2_flag_root_letters_values | J2-OPEN Q1 |", "| fj2_flag_root_letters_values | |"),
], "T Q1 values")
for name in ["fj2_flag_root_letters_help", "fj2_flag_root_letters_required_with_new_root",
             "fj2_at21_without_root_letters", "fj2_at22_kept_root_seat",
             "fj2_t21_rehearsal_line_successor", "fj2_kit_later_card_line_and_at31",
             "fj2_t21_at28_successor_runs"]:
    t = row(t, name, [(f"| {name} | J2-OPEN Q1 |", f"| {name} | |")], f"T Q1 gate {name}")
t = row(t, "fj2_t21_at28_addendum", [("| fj2_t21_at28_addendum | J2-OPEN Q1, Q3 |",
                                      "| fj2_t21_at28_addendum | J2-OPEN Q3 |")], "T Q1 gate at28")
t = after_row(t, "fj2_flag_root_letters_values",
    "| §5e | L21780 | \"A letter that no seat of any chain card given to the run has\" | "
    "(produced by §5e *Root-made seats*, AT87c) RA's command with `--root-letters B,D,K`: exit 1, "
    "stderr exactly \"mr: `--root-letters`: letter K fills no seat of the cards given (their letters: B and D). "
    "Copy the letters again from the line \\\"root … made letters …\\\" in your first card's kit notes: "
    "if K is not in that line, give its letters exactly; if it is, a successor replaced its seat, so give the "
    "retired card that has it with `--card`, or leave K out\"; RA's command with `--root-letters B,F` and "
    "`--sibling <N's strings>` in place of `--no-other-cards-on-these-paths` (F is a seat's letter only on J1's N, "
    "another set): exit 1, the same text with F in place of K; RSA: exit 0, its stdout holds AT28 with "
    "`--card <RS's strings> --card <RN's strings>` (D is on RN, retired); RSA without `--card RN`: exit 1, the "
    "same text with D in place of K and \"(their letters: B and H)\"; RSA without `--card RN` and with "
    "`--root-letters B`: exit 0, its AT28 with `--card <RS's strings>` alone | P | FJ2 | fj2_root_letters_no_seat | |",
    "T Q1 AT87c row")
t = after_row(t, "fj2_at21_without_root_letters",
    "| §5e | L21929 | \"reads \\\"(none is left on this set's live cards)\\\", <R> is empty, part 4\" | "
    "(produced by §5e *AT21*, <seats> empty) RS2A: exit 1, AT21 whose option (2) holds \"replaces every seat "
    "root 1 made (none is left on this set's live cards) with a new root's children\" and \"make the new root "
    "with letters E, then run\", whose command holds \"--root - --root-first-card --seat-map C,H,E\" and no "
    "\"--replace\", and whose <file> clause reads \"with the new person's seat added as seat @2, filled by the new "
    "root's child at E\"; RS2A without `--card RN`: exit 1, AT87c for letter B, \"(their letters: C and H)\" | "
    "P | FJ2 | fj2_at21_no_live_root_seat | |",
    "T Q1 empty-seats row")

# Q5 gates (plain A) and the aside's single backtick pair.
t = row(t, "fj2_at21_text", [
    ("run `mr create --addendum-to <RB's strings> --no-other-addenda` `--network testnet` `--root-letters B` without `--root`",
     "run `mr create --addendum-to <RB's strings> --no-other-addenda --network testnet --root-letters B` without `--root`"),
    ("then run `mr create --supersedes <RB's strings> --no-other-addenda` `--network testnet` `--root-letters B` `--room 16` `--root - --root-first-card --seat-map E,C,D,F` `--replace @0 --keys @0=KEY --word1 @0=WORD1` `--keys @3=KEY --word1 @3=WORD1` `--shapes <file>` …, <file> holding",
     "then run `mr create --supersedes <RB's strings> --no-other-addenda --network testnet --root-letters B --room 16 --root - --root-first-card --seat-map E,C,D,F --replace @0 --keys @0=KEY --word1 @0=WORD1 --keys @3=KEY --word1 @3=WORD1 --shapes <file> …`, <file> holding"),
    ("(produced by §5e *AT21*, its bullets <n>, <free letters>, <seats>, Letters and part 1b, 3, 4, 4a, 6)",
     "(produced by §5e *AT21*, its bullets <n>, <free letters>, <seats>, Letters and part 1b, 3, 4, 4a, 6, one backtick pair by §5e item 8)"),
    ("| fj2_at21_text | J2-OPEN Q1, Q5 |", "| fj2_at21_text | |"),
], "T at21_text")
t = row(t, "fj2_at21_option1_runs", [
    ("AT21's option (1) command with the parts' backticks removed, filled from RBA",
     "AT21's option (1) command (the text inside its one backtick pair), filled from RBA"),
], "T at21_option1")
t = row(t, "fj2_at21_option2_runs", [
    ("RBR (AT21 (2)'s command with the parts' backticks removed, KEY, WORD1 and <file> filled",
     "RBR (AT21 (2)'s command, the text inside its one backtick pair, KEY, WORD1 and <file> filled"),
    ("| fj2_at21_option2_runs | J2-OPEN Q5 |", "| fj2_at21_option2_runs | |"),
], "T at21_option2")
t = row(t, "fj2_at21_cosigner_seat_ordinary", [
    ("| fj2_at21_cosigner_seat_ordinary | J2-OPEN Q5 |", "| fj2_at21_cosigner_seat_ordinary | |"),
], "T cosigner")
t = row(t, "fj2_at21_hot_parent_root_made", [
    ("part 5 \"`--replace @2` `--hot-child <P'>:24 --first-hot-child <P'>`\" with <P'> @0's new letter",
     "part 5 \"--replace @2 --hot-child <P'>:24 --first-hot-child <P'>\" (inside the command's one backtick pair) with <P'> @0's new letter"),
    ("| fj2_at21_hot_parent_root_made | J2-OPEN Q1, Q5 |", "| fj2_at21_hot_parent_root_made | |"),
], "T hot parent")
t = row(t, "fj2_at18_slots_text", [
    ("\"Then run `mr create --supersedes <N0's strings> --no-other-addenda` `--network testnet` `--room 16` `--keys @3=KEY --word1 @3=WORD1` `--shapes <file>` …, <file> holding",
     "\"Then run `mr create --supersedes <N0's strings> --no-other-addenda --network testnet --room 16 --keys @3=KEY --word1 @3=WORD1 --shapes <file> …`, <file> holding"),
    ("| fj2_at18_slots_text | J2-OPEN Q5 |", "| fj2_at18_slots_text | |"),
], "T at18 slots")
t = row(t, "fj2_at18_slots_runs", [
    ("AN0's AT18 command with the backticks removed, KEY, WORD1",
     "AN0's AT18 command (the text inside its one backtick pair), KEY, WORD1"),
    ("| fj2_at18_slots_runs | J2-OPEN Q5 |", "| fj2_at18_slots_runs | |"),
], "T at18 runs")
t = row(t, "fj2_at18_hot_line", [
    ("the command's parts 4a then 5 (\"`--hot-child B:24`\")",
     "the command holds \"--keys @3=KEY --word1 @3=WORD1 --hot-child B:24\" (parts 4a then 5, inside its one backtick pair)"),
    ("| fj2_at18_hot_line | J2-OPEN Q5 |", "| fj2_at18_hot_line | |"),
], "T at18 hot")

# Q6 rows.
t = row(t, "fj2_t10_old_root_on_sibling", [
    ("| fj2_t10_old_root_on_sibling | J2-OPEN Q6 |", "| fj2_t10_old_root_on_sibling | |"),
], "T Q6 sibling")
t = replace_row(t, "fj2_t10_key_at_another_roots_seat",
    "| §5e | L21841 | \"The run's own `--keys`, `--seeds` and hot inputs are never compared.\" | "
    "(produced by §7 `create` *Root mode: keys*, T20c) a first card with two roots, FX1 {B, D} and FX4 {E, F}: "
    "`mr create \"wsh(multi(2,@0,@1,@2,@3))\" --network testnet --preset none --root - --root - --root-first-card "
    "--keys @0=FX1.B0r0 @1=FX1.D1r0 @2=FX1.B2r0 @3=FX4.F3r0 --role alice=creator:B,D,E,F --seat-map B,D,E,F "
    "--no-other-cards-on-these-paths` and the tip, stdin FX1 then FX4: exit 1, stderr's line beginning \"mr: \" "
    "begins \"mr: seat @2 (letter E) is root 2's child E, but the key given is not its key at m/270028'/1'/2'. "
    "Seat @3 (letter F) matched with this root\", and stderr does not hold \"a root makes seeds only at its first card\" "
    "| P | FJ2 | fj2_t10_own_keys_not_compared | |", "T Q6 replace")
t = after_row(t, "fj2_t10_own_keys_not_compared",
    "| §5e | L21841 | \"and at any other seat by the letter checks over the seat map\" | "
    "(produced by §5c's map-against-seeds refusal, `SeatMapDisagreesSeed`, with §7 `create` *Root mode: keys*) "
    "`mr create \"wsh(multi(2,@0,@1,@2))\" --network testnet --preset none --root - --root-first-card --keys @0=Z "
    "@1=FX1.D1r0 @2=FX1.B2r0 --role alice=creator:B,D --role carol=cosigner:F --seat-map B,D,F "
    "--no-other-cards-on-these-paths` and the tip, stdin FX1, Z each of FX1.B0r0 and FX1.B0r0 with its fingerprint "
    "written `00000000`, and each again with @2's record's fingerprint written `00000000`: each exit 1, stderr holds "
    "\"mr: seat 2: `--seat-map` says letter F, but seed \" and \"which derives its key, has letter B\", and not "
    "\"a root makes seeds only at its first card\"; Z = FX1.B0r0 with @2 an ordinary seed F's record (F2r0) and "
    "`--seeds \"<FX1.B words>\"` added: exit 0 | P | FJ2 | fj2_t10_own_key_seat_letter_check | |",
    "T Q6 new row")

# Q2, Q7, Q8 rows.
t = row(t, "fj2_proc_page_adding_a_person", [
    ("exit 0, its first \"card digest: \" line's first 8 characters equal <dA>'s",
     "exit 0, the first line of its stdout that begins \"card digest: \" continues with <dA>'s first 8 characters; "
     "the third paragraph holds \"a holder without `mr` reads instead the last 8 characters of the card's first string\""),
    ("| fj2_proc_page_adding_a_person | J2-OPEN Q2, Q8 |", "| fj2_proc_page_adding_a_person | |"),
], "T Q2")
t = row(t, "fj2_proc_page_replacing_a_seat", [
    ("| fj2_proc_page_replacing_a_seat | J2-OPEN Q7, Q8 |", "| fj2_proc_page_replacing_a_seat | |"),
], "T Q7 Q8")

# N1 row.
if N1:
    t = after_row(t, "fj2_child_at27_successor",
        "| §5e | L22072 | \"or an addendum (its addendum flag set: an addendum repeats every seat of its parent\" | "
        "(produced by §5e *`mr child --check` on a successor*, its addendum clause; run what you print, AT28) RSA's "
        "AT28 command `mr child --check --network testnet <RSA's strings> --card <RS's strings> --card <RN's strings>`, "
        "stdin FX1: exit 0, stdout holds \"letter B: matched\" and \"letter D: replaced on this card\", and not "
        "\"letter D is on no seat of this card\"; the same without the two `--card`: the same; RA's AT28 command "
        "(`fj2_t21_at28_addendum_runs`) unchanged | O | FJ2 | fj2_child_at27_addendum | |",
        "T N1 row")

SPEC.write_text(s)
TRACE.write_text(t)
print("applied", "with N1" if N1 else "without N1")
```
