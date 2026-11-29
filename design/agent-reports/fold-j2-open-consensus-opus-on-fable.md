# Fold J slice J2, J2-OPEN consensus round A: Opus on Fable

Worktree `mr-fold-j2`, branch `spec/fold-j2`, head `a7e1b114`. Read-only
except this file. Inputs: `fold-j2-open-architect-opus.md` (mine),
`fold-j2-open-architect-fable.md` (Fable's), `fold-j2-spec-author.md` §3,
spec §5e.

**Machine-settled on this head** (`grep`/`sed` on spec, note, FOLLOWUPS,
TRACE, `crates/`):
- *What `create` checks, the J2 steps* (spec L22289-22313): AT21 is in
  step 7; letters (and so AT15's freshness check) are step 8. **AT21
  runs before any added seat's letter is checked for freshness.** That
  matters for Q5.
- *Root mode: order of the run* (L25050-25062): the mask checks ("a
  `--seeds` letter in a mask") run before T10. T10 runs before T20r/T20c
  and before "the letter checks over the seat map".
- The seat-map fingerprint rule (L15114-15121) excludes `00000000`
  ("`00000000` not compared here"). A root-child seat's `00000000`
  record is replaced by the child's fingerprint (L10658-10670,
  L24726-24730), but the text says that replacement governs "what a
  minted card declares". Nothing says the seat-map comparison uses the
  replaced value. That matters for Q6.
- FOLLOWUPS L3350 (`mr-fold-j2-spec-carried`) carries r1 N5 as
  "owner-ruled cost, keep or narrow". So Fable's citation is accurate.
  The note's O24 (L1148-1150) still says "every successor and every
  addendum".
- `mr child --check` compares master fingerprints only: the card's
  entries against the root's children (L27131-27138).
- §5d *The successor command* (L21183-21186): "In J1 only AT80, AT81
  and AT83 print parts of it …; J2 (AT18, AT21) and J3 (AT47) print
  whole commands". `error.rs:687` prints a whole command in one
  backtick pair.
- The no-`mr` sheet (L14554 ff.) is the creator's root-recovery
  procedure. It is not a holder's confirmation path. AT53 (L21362-21402)
  tells every mailed holder to run `mr verify`.
- TRACE L6514 shows that RA's command gives only RN, and RA adds G.

**A correction to the controller's reading of Q7.** Fable does not
grade the author's Q7 text Important. It grades option **B** (keep the
`mr lost-or-stolen` clause) Important, and picks A as written. The
grade difference between us is on **Q9's** option B: I said Minor,
Fable said Important. Neither changes a pick.

---

## Q1. `--root-letters` and the typo refusal

**Agreed.** The flag is admissible under R-Q1, where "flag" means a card
header flag. A letter on no chain card must be refused. My draft and
Fable's both mirror the design note's AT87.

**Where Fable's text differs, and the moment that decides it.**

1. **Fable counts `--sibling` cards.** Alice's set has root letters B
   and D. A sibling set given to the run has a seat at E. She types
   `--supersedes RN --root - … --root-letters B,E` for `B,D`.
   - Under Fable's text, E is "on a card given", so the run passes.
     Seat @1 (D) is then not root-made, and AT22 does not fire. The card
     is made with the stolen old root's D beside the new root. That is
     the two-root card O22 refuses.
   - The run does not fail closed. It needs two conditions, the typo and
     a sibling at that letter, but the result is a wrong card, so it
     stays **Important**.
   - A sibling is not part of the chain (§5d step 3, L21614). Its letters
     say nothing about this set's roots. **HOLD:** never a `--sibling`.
2. **Fable's remedy says "drop it".** Take the same typo case without a
   sibling, so the run is refused. Following the advice literally, Alice
   drops E and runs `--root-letters B`. D is again not root-made, and
   the same wrong card is made silently. The advice lens fails:
   **Important**.
   - My remedy never says drop. It says to copy the letters again from
     the kit line, and to give every card with `--card`, retired cards
     included.
   - Follow that in the legitimate case (D on retired RN, RN not given):
     she gives `--card RN`, and the run passes.
   - Follow it in the typo case: she re-copies `B,D`, and the run passes
     correctly.
   - **HOLD.**
3. **Fable's TRACE rows contradict its own rule.** The rows read "(their
   letters: B, D and G)" for RA and "B, G and H" for RSA. G is the new
   card's own letter, not a letter on a card given. Counting the new
   card would also reopen the hole. Example: on a `--supersedes --root
   -` run, a typo names the new root's fresh letter, and the run passes.
   **HOLD:** the new card's letters never count. The lists are "B and D"
   and "B and H".
4. **Which letter is named.** Fable names the first letter in
   `--root-letters` order; I name the lowest. The flag is normalised
   (either case, a duplicate counts once, part 1b prints it ascending),
   so "lowest" is the deterministic one. **HOLD**, as a Nit.
5. **Fable defines AT21's empty-<seats> case. CONCEDE.**
   - The case is reachable under my refusal too: every root letter is on
     a retired card that is given. Without a definition, AT21 prints "(,
     the hot seat …)".
   - Residual, Minor, recorded and not folded: with <seats> empty and no
     added seat filled by the new root, "make the new root with letters"
     has nothing to list. Running the command is then refused by the
     mask checks, so it fails closed. It needs three unusual conditions.

**Residue common to both drafts (not a difference; for the owner).**
- A typo that names a letter on a retired card given, at a seat a
  successor replaced, cannot be told apart from a real replaced root
  letter. Typed input (O31) cannot close this.
- The kit line is the only source. Record it as a known limit of O31.
- It is not a J2-OPEN difference.

**Merged text I would accept.** This is my A1 items 1-5 as drafted, with
these changes:
- Item 2, the sentence on the cards counted, reads: "(the `--addendum-to`
  or `--supersedes` card and each `--card`, retired cards included;
  never a `--sibling`, and never the new card's own seats)".
- Add Fable's sentence after AT87c's text: "A letter that names a seat
  only of a retired card given makes no live seat root-made."
- Add Fable's AT21 bullet, verbatim: "**<seats> empty** (every letter of
  `--root-letters` names only retired cards' seats): the parenthesis
  "(<seats>, the hot seat …)" reads "(none is left on this set's live
  cards)", <R> is empty, part 4 prints nothing, and "with letters
  <letters> and <L+>" is the added seats' letters alone."
- Item 4, the sentence on the "Adding a person" page, stands only if Q3
  is A. If the owner rules Q3 = B, drop it.
- TRACE: my two rows (`fj2_flag_root_letters_values` amended;
  `fj2_root_letters_no_seat`, with RSA and the RSA-without-`--card RN`
  form). Add one sibling form to `fj2_root_letters_no_seat`: "RS's
  successor with `--root - --root-first-card` and `--root-letters B,E`,
  given a `--sibling` whose seat has letter E: exit 1, AT87c naming
  letter E".

## Q2. AT59's no-`mr` branch

**Critique.**
- My draft dropped the branch because it has no reader. Fable's argument
  is stronger on the binding rule.
- The frozen note's AT59 (L1829) decides that a holder without `mr`
  confirms. Only its value is a text defect: "the set id on the card's
  face" is not engraved.
- Under the thrash breaker a frozen note's decisions bind, and its text
  defects go to the spec to repair. Dropping the branch departs from the
  decision. Fable's version repairs the text instead.
- The moment: Carol has not installed `mr`, and Alice mailed her the
  wrong card. Under plain A, Alice writes "confirmed" on Carol's word,
  and Carol's kit lacks the addendum. Fable's 8 characters catch it
  against Alice's copy.
- **CONCEDE**, but Fable's text says to compare twice: "which you
  compare with your own copy … You compare them with the journal". The
  journal holds the digest, not the string. So the text needs a fix, and
  I keep my sharpening of "card dig".

**Merged spec text** (L22216-22219):
"Call each holder. They read the first 8 characters of the digest on the
first \"card digest: \" line that `mr verify MR1_CARD --network NET
--digest DIGEST` prints, and you compare them with the journal; a
holder without `mr` reads instead the last 8 characters of the card's
first string, and you compare them with the same characters of your own
copy of the card. Then write \"confirmed\"."

**TRACE** `fj2_proc_page_adding_a_person`:
- Rule: "the first line of its stdout that begins "card digest: "
  continues with <dA>'s first 8 characters". This is mine.
- Add: "the third paragraph holds \"a holder without `mr` reads instead
  the last 8 characters of the card's first string\"".
- Delete Q2 from the Gate.

## Q3. T21 on an addendum

**Critique.**
- Fable's soundness proof matches mine and the author's: check 6 holds
  the entries, and `child --check` compares fingerprints only. So AT28
  on an addendum cannot fail where check 6 passed.
- Fable's added point is fair and is for the owner: a ritual that cannot
  fail teaches the user to skip AT28, which matters on a room successor.
- Fable's licence is the FOLLOWUPS line "owner-ruled cost, keep or
  narrow". That line is a J1-spec disposition. It is not an owner ruling
  that narrows O24.
- O24's frozen text says "every addendum", and the settled facts say the
  frozen note binds. Narrowing is an owner decision.

**HOLD A** as the spec's written text. Put B to the owner, ready to
drop in: Fable's replacement texts (the AT28 sentence, the "An addendum
prints no AT28" sentence, the help text) and its TRACE changes
(`fj2_t21_at28_addendum` negated; the `_runs` row renamed
`fj2_child_check_addendum_parent_seats`). If B is ruled, also drop Q1
item 4 and the "AT28 printed" clause of RSA.

## Q4. J1 Q8's optional AT74 ending

**AGREED: A.** Minor by the likelihood test, all three clauses. I adopt
Fable's filing: a `deferred-minor` line in FOLLOWUPS, owning phase "the
next PR that edits §5d *Reading a chain*". Spec item 7 stands.

## Q5. The seats an addendum adds (AT21 (2))

**Critique.**
- A seed's letter is fixed by its word 1's block (L21841 ff.; the
  `--seeds`-in-mask rule).
- The author's "takes the next such letter" re-letters Gina, a
  co-signer: G becomes F. That forces a new seed and a new ms1 plate for
  a seed she already made at step 1 of the "Adding a person" page.
- My draft recorded this as a role-text Minor and missed the forced
  re-make. **CONCEDE** to Fable's sharpening.
- One fix to Fable: its reason "G is fresh (AT15 checked it in this very
  run)" is false. AT21 is in step 7, and letters are checked in step 8.
- So the kept letter must be conditioned on freshness. Otherwise a used
  letter typed in the addendum run is printed into the command, and that
  run is then refused by AT15. That fails closed and is Minor, but it is
  closed for one clause.

**Merged spec text.** In the AT21 Letters bullet, the sentence "Then
each seat the addendum run adds, ascending, takes the next such letter:
… not among the new root's letters." becomes:

"Then each seat the addendum run adds, ascending: a seat whose letter in
the addendum run (from its `--seat-map`, `--seeds` or `--word1`) a
`creator` or `heir` role lists is filled by the new root's child and
takes the next such letter, which is among the new root's letters; any
other added seat (a co-signer's, or one whose letter no role lists) gets
an ordinary seed, not among the new root's letters: the seed the
addendum run was given, at the letter the run gave it when that letter
is fresh (§5d *Fresh letters*; the letters step above then skips it),
else, or when the run names no letter for it, the next such letter. In
the <file> clause such a seat reads "filled by an ordinary seed at
<L>", <L> that letter."

The "<letters> and <L+> prints as one list" sentence stands.

**TRACE** `fj2_at21_cosigner_seat_ordinary`: Fable's row, verbatim
(`--seat-map E,C,D,G`; "filled by an ordinary seed at G"; decode letters
E, C, D, G). Add a form: "the same with Gina's `--word1 @3=B1` (B used):
the command's seat-map item and <file> letter are the next fresh letter
after E, not B".

## Q6. T10's reach

**Critique.**
- My B′ argued that the run's own-`--keys` arm adds no coverage,
  because the seat-map rule "equal fingerprint, equal letter" catches a
  mask child's key at a non-root seat.
- That rule excludes `00000000`. Nothing says it compares the
  zero-replaced fingerprint, which governs only what the card declares.
- The moment: first card, root {B, D}. Alice's signer exports seat @0's
  record as `00000000` with B's xpub; T20c accepts it by xpub. Co-signer
  seat @2 (letter F) is given `--keys @2=<root child B at @2's path>`,
  with a real fingerprint fp(B).
- The seat-map rule compares nothing, because one side is `00000000`.
  T20c checks root seats only.
- So only the `--keys` arm refuses it. Without the arm, the card binds
  "letter F, Carol's seed" to the root's child: a wrong seat binding,
  **Important** however rare.
- My "adds no coverage" was wrong. **CONCEDE** to Fable's B, sharpened:
  keep `--keys` at the seats this root does not make, and drop the
  unreachable `--seeds` arm and its "seed <m>" filling. The `--seeds`
  arm is unreachable because the mask checks precede T10 (L25056-25057,
  verified).
- My first-card premise point stays, graded Minor: AT25's "a root makes
  seeds only at its first card … or use a new root" misleads at a first
  card, but it fails closed. File it `deferred-minor` (owning phase: the
  J2 build's AT25 row). Do not fold it now.

**Merged text.** Fable's replacement, verbatim:
- the third bullet, with "`00000000`: by nothing" and the sentence that
  T10 compares no seed;
- AT25's filling, with "seed <m>" deleted and "(on the new card for a
  `--keys` value)";
- the order of matches, with "; then each seed in order" deleted.

**TRACE:**
- Keep `fj2_t10_key_at_another_roots_seat` and add Fable's
  `fj2_t10_seed_in_mask_refused_first`.
- Add the row that justifies the arm, `fj2_t10_key_zero_fp_root_seat`:
  the RN-like first card with `--keys @0=<FX1.B0r0 as a 00000000
  record> @1=FX1.D1r0 @2=FX1.B2r0` at a co-signer seat F. Expected:
  exit 1, stderr holds "root 1 made seat @2 of key record".
- My replacement row `fj2_t10_own_keys_not_compared` is withdrawn.

## Q7. AT78's `mr lost-or-stolen` clause

**AGREED: A, as written.** Both drafts grade option B Important,
because the printed command fails before J3.

## Q8. The journal's J2 events

**AGREED: A, as written.**

## Q9. Where AT29 prints

**AGREED: A, as written.** On B's grade I CONCEDE to Fable: Important,
not Minor.
- On a root set with a sealed heir, a room successor reaches this state
  under one condition, so clause (3) of the likelihood test fails.
- The remedy cannot reach the user before the refusal it explains.
- The pick does not change. The note's "with the move order" is a
  placement, as both drafts say.

## Aside: backticks in the composed command

**CONCEDE** to Fable's placement.
- §5d says J1 prints only parts of the command (AT80, AT81, AT83). J2's
  AT18 and AT21 are the first rows that print whole commands. So the
  defect first bites in J2.
- §5e's list *What J2 changes in §5d* is the existing way for J2 to
  amend §5d without reopening frozen J1 text. My "one J1 sentence" is
  unnecessary.
- Grade: Important, agreed. Fable's note that the FOLLOWUPS tier
  `v0.1-nice-to-have` understates it is agreed too.

**Merged text** (§5e, *What J2 changes in §5d*, new item 8): "8. *The
successor command*: a whole command a J2 row prints (AT18's line 4,
AT21's two commands) is printed in one backtick pair, its parts joined
by one space inside it, each part without its own backticks; AT80, AT81
and AT83's parts keep their own pairs. J3's AT47 follows this item."

TRACE: `fj2_at21_text` and the AT18 rows pin the single-pair form and
drop "with the parts' backticks removed". The FOLLOWUPS entry
`mr-fold-j-composed-command-backticks` is resolved by J2 item 8.

---

| item | position | one-line reason |
|---|---|---|
| Q1 flag | AGREED | R-Q1's "flag" means a card header bit; `--root-letters` writes no wire bit |
| Q1 refusal scope | HOLD (mine: chain cards given, retired included, never `--sibling`, never the new card) | Counting a sibling's or the new card's letter lets a typo pass and makes the O22 two-root card silently |
| Q1 remedy text | HOLD (mine: no "drop it") | Following "drop it" on a typo leaves a root seat unprotected and silently makes the wrong card |
| Q1 letter named / lists | HOLD (lowest; "B and D") | The flag is normalised; Fable's rows count the new card's letter, which contradicts its own rule |
| Q1 AT21 empty <seats> | CONCEDE (adopt Fable's bullet) | Reachable under either refusal; otherwise prints a garbled parenthesis |
| Q2 | CONCEDE (keep the no-`mr` branch: the last 8 characters of the card's first string vs your copy), text fixed | The frozen note decided a no-`mr` confirmation; only its value was a text defect |
| Q3 | HOLD A; B to the owner with Fable's text ready | O24's frozen "every addendum" binds; FOLLOWUPS "keep or narrow" is not an owner ruling to narrow |
| Q4 | AGREED A, plus Fable's `deferred-minor` filing | Fails closed, two unusual conditions, no printed command |
| Q5 | CONCEDE (an added co-signer keeps its letter), with a freshness clause | The author's text forces a needless new seed; AT21 (step 7) runs before AT15 (step 8), so "fresh" must be stated |
| Q6 | CONCEDE (Fable's B sharpened: keep `--keys`, drop `--seeds`) | A `00000000` root-seat record leaves only T10's `--keys` arm to stop a wrong seat binding |
| Q7 | AGREED A | `mr lost-or-stolen` does not exist before J3; A's pointer is true today |
| Q8 | AGREED A | Documentation only; the J2 page carries the event |
| Q9 | AGREED A; CONCEDE that B is Important | AT29 must reach the user at the AT76 refusal, not after a success that cannot happen first |
| Aside | CONCEDE (J2 §5e item 8, no J1 change) | J1 prints only command parts; J2's rows are the first whole commands, and item 8 is the existing way to amend §5d |
