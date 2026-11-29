# REVIEW-mr1-r162: re-check of the r161 fold

Scope: uncommitted `git diff` of `design/SPEC_refugium_mr1.md`: status entry "Fix-list errata: a card as a flag's first value…" (L3937-3973), §5c L7312, L7784-7789 and L8609-8618, §6 L10528-10562, §7 placeholder/first-value paragraph (L11229-11322), closing checklist L12106-12110. Read-only.

## C / I / M / N

**0 / 0 / 1 / 3**

## r161 fold verification

- M1 (`--sibling-keys` refusal names `--keys`): handled through Build impact ("a card string as `--sibling-keys`' first value refused naming `--sibling-keys`, not `--keys`"). Accepted.
- N4 orphan lines: not fully fixed; see N2 below.
- R4-18: the status entry still says "left for a later fold" and names no tracker. The follow-up is recorded outside the repo, as stated in the task; acceptable.
- N1 (md1 under `verify`) and N3 (verb missing in "KEY_1, KEY_2 and so on a record or plate…") were deliberately left; not re-counted here.
- Backticks and quotes balance in every changed passage, including the `", … KEY_1, KEY_2 …"` and `(EXTRA_PLATE_1 … plate)"` spans. Status and §7 agree on exit 2, `--try-seatings`, bare `THEIR_KIT_*`, hint-keeps-its-word, and the "§5c's warning: each seat those seeds fill" variant (status only; §7 states the base form). Placeholders in capitals throughout.

## Minor

**M1. §7 (about L11271-11275): "the numbered form is the build's for the closing checklist and the extra-plate lines" is incomplete.**
The status entry (2) and §5c/§6 apply the `"KEY_1" "KEY_2"` form to §5c's unconfirmed-seeds warning and §6's "unrecoverable until" line as well, which are not the closing checklist or extra-plate lines. As written, a reader could take the numbered form to apply only to those two. Fix: "for the closing checklist, the `unrecoverable until` and unconfirmed-seeds lines and the extra-plate lines", or simply "for every `--keys` line above".

## Nits

**N1. Status L3970-3972: "`REVIEW-mr1-r159.md`: 0 / 5 / 7 / 4 `REVIEW-mr1-r160.md`: 0 / 1 / 5 / 4 and …"** has no separator between the r159 counts and the r160 file name; add a comma ("… / 4, `REVIEW-mr1-r160.md`: …").

**N2. Wrapping and orphans (cosmetic, carried from r161 N4):**
- L8613: "each" (<net> the run's network; E51 items 9 to 11 review r1 M-1, printed placeholders" is 89 columns beside 65-72 neighbours; rewrap.
- L12108: "language other than English, the consent warning, the plate check and the rehearsal line" is 90 columns; rewrap.
- L7787-7789: "creator's kit-notes" line is 74 columns, followed by short lines "twin names the other seeds" (28) and "by letter, `--seeds SEED_B,SEED_H`; the hot".
- L10561-10562: "creator's own check covers" is a 28-column line.

**N3. Status L3957-3959: "(M5) quote no spec text (R4-18's compromised line is not yet in the spec, left for a later fold)".** "M2"/"M5" and "R4-18" are unexplained to a spec reader who lacks E54; add "E54" before "M2" (e.g. "E54's M2 and M5") for stand-alone reading. Cosmetic.
