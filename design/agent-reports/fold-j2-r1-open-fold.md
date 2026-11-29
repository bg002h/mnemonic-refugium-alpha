# Fold J2 spec: J2-OPEN-R1 Q1 and Q2, fold report

Fold author, high effort. Worktree `/scratch/code/shibboleth/mr-fold-j2`,
branch `spec/fold-j2`, base `c5f6ddb7`. Line numbers are at `92025f32`.
SPEC = `design/SPEC_refugium_mr1.md`, TRACE = `design/TRACE_mr_v0_1.md`.

Owner ruling (Brian, 2026-10-14), folded as given: Q1 A; Q1's sibling
(Important) fixed now; Q2 A. Sources: `fold-j2-r1-open-architect-opus.md`
and `fold-j2-r1-open-architect-fable.md`.

**STOP: none.** Two differences of substance between the architects were
already settled by the owner's ruling, so neither is a stop:
- `@<h>` in <replaced seats>: Fable's text adds "`@<h>` when `@<p>` is one
  of them", while Opus's never includes it. The ruling says "never … `@<h>`",
  so I took Opus's.
- `@<h>` in AT28's trigger: Fable's trigger is AT22's <kept seats>, which
  counts `@<h>`; Opus's excludes it. The ruling says "exclude `@<h>`", so I
  took Opus's.

AT29 also differs: Fable changes it and Opus does not address it. The ruling
names AT29, so I took Fable's change.

## Commits

| # | SHA | What |
| --- | --- | --- |
| 1 | `92025f32` | spec + TRACE fold, with the gate output in the message |
| 2 | `8e6fe23e` | FOLLOWUPS |
| 3 | this file | report |

## What changed

**SPEC**
- **Status block, SPEC:9959-9980.**
  - The I3 item now reads "once per root plate that made a letter the card keeps (I3; J2-OPEN-R1 Q2)".
  - "Open for the owner: …" is replaced by the ruling record.
  - Build impact (3) gains "AT22's <replaced seats> and its empty form (J2-OPEN-R1 Q1)" (SPEC:10000-10001).
  - Build impact (10) gains the <kept root letters>, trigger and AT29 clause (SPEC:10017-10021).
  - The "J2-OPEN-R1" label stays only here, 4 times, as the ruling's label. It is glossed as cited "r1 open" in §5e and TRACE.
- **AT22, SPEC:22130-22161.**
  - <replaced seats> is redefined (W1), SPEC:22143-22150.
  - The new empty form is W2, SPEC:22152-22161.
  - The whole `<!-- J2-OPEN-R1: Q1 -->` block is removed.
- **T21 / AT28, SPEC:22163-22197.**
  - New trigger (W3).
  - New AT28 text (W4).
  - <kept root letters>, the unnamed-plate rule and the `@<h>`-only rule (W5).
- **AT29, SPEC:22200-22213.** Trigger amended (W6).
- **Rehearsal line, SPEC:22216-22235.**
  - Trigger and text (W7).
  - The whole `<!-- J2-OPEN-R1: Q2 -->` block is removed.

**TRACE**
- **New fixtures.**
  - **RSp** (TRACE:6460): RN carry-over, both root seats privacy-replaced.
  - **RJS2** (TRACE:6503): RJ carry-over, root 2's seats @2 and @4 given K and M.
- **Amended rows.**
  - `fj2_at21_option1_runs` (6573): "letter B".
  - `fj2_at22_privacy_replacement` (6583): empty form; Gate column cleared.
  - `fj2_at22_new_root_added_seats_only` (6584): quote only.
  - `fj2_t21_at28_addendum` (6595): Gate column cleared.
  - `fj2_t21_at28_successor_runs` (6597).
  - `fj2_t21_rehearsal_line_successor` (6605): Gate column cleared.
  - `fj2_t21_two_roots` (6606): Gate column cleared.
- **New rows.**
  - `fj2_at22_privacy_replacement_runs` (6585)
  - `fj2_at22_privacy_beside_seed` (6586)
  - `fj2_at22_cosigner_seed_replacement` (6587)
  - `fj2_t21_at28_privacy_only` (6598)
  - `fj2_t21_at29_privacy_replacement` (6604)
  - `fj2_t21_unused_root_plate` (6607)

**FOLLOWUPS**
- `mr-fold-j2-r1-open-questions` is resolved `92025f32`, with the disposition.
- `mr-fold-j2-build` gains three `owed-to-build` lines:
  - (3) r1-open
  - (10) r1-open
  - (10) r1-open `@<h>`: there is no row for a card that keeps only `@<h>`. This is a build stop.
- The (3) r1 and (10) r1 lines now point to the new lines.
- New entry `mr-fold-j2-r1-open-deferred-minors`, with m1 to m3.
- Re-graded deferred minor: r1 M14 (a carry-over successor's AT29) is untouched. AT29 still applies only to room successors.

## Text-choice log (one line each: which, and why)

1. **<replaced seats>, the list.** Opus's members and exclusion parenthesis, with three pieces of Fable's:
   - "may give", because AT22 runs before the root is read.
   - "each whose", so the role condition binds seed-replaced and added seats alike.
   - the §5d *Which replacement `create` read* cite.

   `@<h>` is excluded, per the ruling.
2. **Empty-form trigger.** Opus's "When <replaced seats> is empty (the run gives the new root no seat)". Fable's spelled-out condition misses `--replace @<h>`.
3. **Empty-form text.** Fable's sentence, whole: "…, and this run gives the new root no seat (…). Leave out `--root -` and `--root-first-card`, … at a new letter each …". The ruling requires the text to say why the list is empty, and Opus's does not.
4. **AT28 trigger.** Opus's, which excludes `@<h>` per the ruling. I added a comma after "not in `--replace`" to match AT22's own punctuation.
5. **Fable's added sentence not taken.** It said a privacy replacement is still checked because AT15 holds the fingerprint. The trigger already names privacy replacements, so the sentence adds nothing.
6. **Letters in AT28 and the rehearsal line.**
   - Placeholder <kept root letters> (Fable's): it is the owner's term, and its fill is the owner's intersection.
   - "in capitals, each once" (Opus's).
   - "any of letters" (Fable's) over "one of letters" (Opus's): "one of" can read as "exactly one".
   - "of this set" (Opus's): it is the existing phrase.
7. **Kit-line pointer.** Opus's "in the kit notes of the first card and of each successor made with `--root -` say which root made which" over Fable's "in the kit notes say which". It matches r1 I4's every-kit-line wording elsewhere in §5e.
8. **Unnamed-plate sentence.** Fable's, which adds "so AT28 never names a run that fails as printed", with Opus's "check no seat".
9. **"it is never empty when AT28 prints".** Fable's. It decides an edge case for the implementer.
10. **`@<h>`-only sentence.** Opus's.
11. **Rehearsal line.** Opus's trigger ("other than `@<h>` (as AT28 counts one)") and word order ("typing in turn each root plate of this set that made …"), with the letters as in 6.
12. **AT29.**
    - Fable's change, worded "(as AT22's <kept seats> counts one, a privacy replacement included)" rather than "(as AT28 reads it)".
    - AT28's count drops `@<h>`, and AT29 already excludes `@<h>` on its own, so pointing straight at AT22 avoids a chain of references.
13. **Status block.** Opus's I3 wording. The ruling record merges both proposals and adds the owner's date. Build impact (3) uses Fable's ", its empty form".
14. **Fixture names.**
    - RSp (Fable's spelling), which follows RRm's lower-case suffix.
    - RJS2 with K and M (Opus's), not L and M (Fable's). `L2r1` would read as TRACE's `L<i>r<r>` template.
15. **Co-signer row.** Opus's fixture, letter E. Fable's uses letter X, which is outside B … P, so the parser would refuse it before AT22.
16. **Row names.**
    - `fj2_t21_at28_privacy_only` (Opus's) over `fj2_t21_at28_privacy_replacement`, which nearly collides with `fj2_at22_privacy_replacement`.
    - `fj2_t21_unused_root_plate` (Opus's) over `fj2_t21_one_root_retired`.
17. **AT22 run-what-you-print.** A separate row (Opus's), not an inline clause (Fable's). The row also runs AT28's printed command with FX5 (fold addition).
18. **`fj2_at22_privacy_replacement` keeps its quote** (Opus's). The empty form is quoted by the `_runs` row.
19. **Fold's own additions.**
    - Row `fj2_t21_at29_privacy_replacement`. Neither architect wrote one, but AT29's trigger changed and it prints a command.
    - The "letter B" substitution in `fj2_at21_option1_runs`.
20. **Citation labels.**
    - §5e and TRACE cite "owner 2026-10-14, r1 open Qn", which keeps "J2-OPEN-R1" in the status block alone.
    - "r1 open" is needed to tell these from J2-OPEN Q1 to Q9, which were ruled the same day.

## New wordings (exact, as in SPEC)

**W1** (<replaced seats>):
> <replaced seats> the seats this run may give the new root's children (review r1 I13 (b); owner 2026-10-14, r1 open Q1 A): each `--replace` seat but `@<h>` that is a seed replacement (§5d *Which replacement `create` read*: its letter on this card is not its old one) and each seat the run adds, each whose letter on this card a `creator` or `heir` role of the run lists, ascending (a privacy replacement, `@<h>`, and a seat whose letter only a `cosigner` role or no role lists are never in it); each joined as a list.

**W2** (AT22's empty form):
> When <replaced seats> is empty (the run gives the new root no seat), AT22 reads instead: "A new root cannot back seats <kept seats>: they come from your old root's words, and this run gives the new root no seat (a seat replaced at its old letter keeps its seed; a co-signer's seat takes no root child). Leave out `--root -` and `--root-first-card`, or replace every seat your old root made (<all root seats>, the hot seat included when your old root made its parent) at a new letter each to have one new root back them all", its fills and its hot clause as above (`--root-first-card` without `--root -` is an argument parser conflict, so both flags are named).

**W3** (AT28's trigger):
> and the new card keeps a root-made seat other than `@<h>` (on an addendum, every root-made seat; on a successor, each that AT22's <kept seats> counts: on its shapes or below its highest card seat, and not in `--replace`, or in `--replace` as a privacy replacement), it prints on stdout, …

**W4** (AT28):
> "before you engrave this card or deposit anything: with each root plate of this set that made any of letters <kept root letters> out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network <net> <new card strings> <chain cards>` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back"

**W5** (fills and edge rules):
> <kept root letters> is every letter of `--root-letters` that a seat of the new card has (a kept root-made seat's letter; a seed replacement's new letter is fresh, so never one of them), in capitals, each once, ascending, joined as a list; it is never empty when AT28 prints; with one letter, "any of letters <L>" reads "letter <L>". A root plate of this set none of whose letters is among them is not named: `mr child --check` with it would check no seat and exit 1 (AT27), so AT28 never names a run that fails as printed (owner 2026-10-14, r1 open Q2 A; review r1 I3). … When the only root-made seat the new card keeps is `@<h>` (a room successor that drops `@<p>`, *Dropping a seat*), AT28 does not print: no root letter is on the card, so its run would exit 1.

**W6** (AT29's trigger):
> for each seat `@<i>` it keeps (as AT22's <kept seats> counts one, a privacy replacement included) that is root-made and either has a letter …

**W7** (rehearsal line):
> whose card keeps a root-made seat other than `@<h>` (as AT28 counts one), prints, … "rehearse yearly, on the offline computer: `mr child --check --network <net> MR1_CARD`, typing in turn each root plate of this set that made any of letters <kept root letters> (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints \"letter <L>: replaced on this card\". If a run fails, … <the wipe line>", <kept root letters> as AT28 fills it (with one letter, "any of letters <L>" reads "letter <L>"; owner 2026-10-14, r1 open Q2 A), …

## Gate (at `92025f32`)

- `python3 scripts/trace-quote-check.py`: "3931 rows with a Quote column: 3310 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed". The base had 3925 rows, so the 6 new rows quote spec text. No allowlist entry was added.
- `git diff --stat scripts/`: empty.
- `cargo build --locked`: Finished `dev` profile.
- `<!-- J2-OPEN-R1` in SPEC and TRACE: 0. TRACE Gate columns holding J2-OPEN-R1: 0. "J2-OPEN-R1" anywhere in TRACE: 0. In SPEC it appears 4 times, all in the status block (the ruling's label).
- Changed lines scanned for model ids, emails and secrets: none. The only model family names are the two architect reports' file names, in FOLLOWUPS.

## Notes for the next review

- **Not machine-checked.** The new rows' expected outputs are derived from spec text, not from a build. AT22, AT28, AT29 and the rehearsal line are all unbuilt.
- **Residual approximation.** AT22 runs before the root is read, so a creator or heir seat whose letter the new root's mask lacks is still named. This was accepted in r1 I13 (b), and both architects re-accepted it.
