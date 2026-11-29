# REVIEW-mr1-r239 — Sonnet re-check of the r238 fold (30e407bf)

Reviewed commit: 30e407bf ("spec: fold review r238").
Base: 3a2f7413. Model: Sonnet (adversarial spec re-check).
Scope: `git diff 3a2f7413 30e407bf -- design/SPEC_refugium_mr1.md`
(+108/-95), read against `design/agent-reports/REVIEW-mr1-r238.md`
(0 / 0 / 2 / 4). Line numbers are in the spec at 30e407bf.

Tally: 0 / 0 / 1 / 3

## r238 findings: disposition

| r238 | Status | Where |
|---|---|---|
| M-1 reason "always differs in a key half" | resolved: the reason now says a swapped candidate differs in a key half only where a value sits at a moved seat, else it too withholds the clause; test adds the swap-moves-a-given-seat case and the value-outside-the-group case | L15488-L15494, L6715-L6720 |
| M-2 former-form ordering | resolved in §5c and §7 `--seat-check`; wording as asked, "safe side" replaced by the remedy reason; one placement defect (M-1 below) | L12351-L12355, L15503-L15506 |
| N-1 labels | resolved: "when some candidate's given key halves all match", "ending as §5c's wallet-half text does", and the full forged-key text quoted in the entry and Build impact | L15483-L15486, L6561-L6565, L6715-L6718 |
| N-2 Build impact (2) | resolved: "naming a given card ... (one naming no card given warned of and ignored)" and the per-candidate key-half record with both endings | L6681-L6689 |
| N-3 `member` cite | resolved: now L18697 to L18873, which is the end of the former-form sentence | L6652 |
| N-4 short lines | resolved: both paragraphs reflowed | L12332-L12375, L15481-L15506 |

## Minor

**M-1. The §7 former-form ordering clause detaches the `*default*`
reason of the shared-prefix refusal and gives its own no reason.**
L15501-L15506. The sentence now reads: `a prefix that two given cards
share is refused ... "...give the full set id"; a former-form value is
refused with §5c's former-form text first (§5c, review r238 M-2),
*default*, review r201 M-3, as `export --next` refuses a shared prefix`.
The trailing `*default*, review r201 M-3` was the reason for the
shared-prefix refusal; with the new clause between them it reads as the
default for the ordering, whose reason (the re-print is the remedy) is
only in §5c, and the reason offered ("as `export --next` refuses a shared
prefix") does not fit an ordering. Style rule: every *default* gives its
reason.
Fix: move the clause after the parenthetical:
`..."give the full set id", *default*, review r201 M-3, as `export --next`
refuses a shared prefix; a former-form value is refused with §5c's
former-form text first (*default*, §5c, review r238 M-2: the re-print is
the remedy a full set id would not give))`.

## Nits

**N-1. Short mid-paragraph line.** L15506 `shared prefix);` (15
characters). Goes away with the M-1 reflow.

**N-2. Awkward tail wording in the entry.** L6564-L6565 "its tail §5c's
wallet-half text's" is hard to parse (and the entry's cite list at L6565
carries r238 N-1 but not M-1, which the reason is in §7 and Build impact
only, acceptable). Fix: "ending as §5c's wallet-half text does", as §7
(L15486) now words it.

**N-3. "withholds the clause" has no antecedent.** L15493-L15494 (the
parenthetical beginning at L15487 never names the clause; "or leave the
value out" is named 12 lines earlier). Fix: "and withholds 'or leave the
value out', the safe side".

## Independent checks

- **Greps.** `leave the value out`, `may be forged`, `former-form`,
  `prefix two given cards share`, `given key halves`: the forged-key text
  is word-identical in the entry (L6561-L6564), Build impact (L6715-L6718)
  and §7 (L15483-L15485); the condition ("no dropped candidate differs in
  a wallet half alone" / "every dropped candidate has a value that differs
  in its key half" / "some candidate's given key halves all match") is the
  same condition in three phrasings, equivalent because a dropped
  candidate must differ somewhere. §5c's per-half wallet text (L12323)
  still adds no "leave the value out", as the entry says. §7 refusals
  list L15805 names the shared-prefix refusal without the former-form
  precedence; no conflict (the list only names refusals), optional.
- **Lost text.** Bag-of-words removed-minus-added per hunk: the §5c
  reflow (L12332-L12375, net 0 lines) loses only "refusing is the safe
  side" and "any"/"names that card", replaced on purpose by M-2's text;
  the §7 reflow loses only the superseded "values differ in their wallet
  halves alone", "so the true seating's evidence decides" and "beside it
  always"; the entry and Build impact hunks lose only the sentences they
  replace. No unintended loss.
- **Cites.** All 21 "Cited by" ranges (42 endpoints) compared by text,
  old line at 3a2f7413 against new line at 30e407bf: each lands on the
  same text (shift +10 to L15473, +13 after, as the §7 hunk grew 3
  lines). Three differ in text only because the fold rewrapped it, and
  each still lands correctly: L12374 (end of the §5c refusal, "stays)."
  in the reflowed last line), L15500 (the line with "one)." ending the
  Dropping default) and L18873 (the end of the former-form sentence, per
  r238 N-3). New "review r238" cites (N-1 at L6565, L6718, L15494; N-2 at
  L6689; M-1 at L6718, L15494; M-2 at L12353-L12354, L15505) sit beside
  their text.
- **Style.** No added line exceeds 74 characters; no added line starts
  with a list marker; no gendered pronoun; no miniscript changed; backticks
  and double quotes balance in each changed paragraph; parentheses balance
  (the §7 sentence's nested parenthesis closes at L15506). One short
  mid-paragraph line (N-1).
