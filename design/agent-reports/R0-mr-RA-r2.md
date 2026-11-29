# R0 review r2: phase RA (re-anchor to spec `5a12acd`)

Reviewer: independent R0, reviewing for plan correctness. 2026-09-29.
Worktree `/home/claude/wt/mr-ra`, branch `ra-reanchor` at `ee8a894`. The fold of r1
(`R0-mr-RA-r1.md`, 1C/2I/12m/8n) is in `ee8a894`, with its map in plan §14 "RA R0 r1 fold map".
Neither the spec nor any code changed since r1 (`git diff 7f31f56..HEAD -- design/SPEC_refugium_mr1.md crates/`
is empty). The spec file is still byte-identical to `5a12acd`.

**Verdict: GREEN.** 0 Critical, 0 Important, 3 Minor, 4 Nit.

---

## TRACE mechanics, re-run by script

| Check | Result |
|---|---|
| Rows | 1,263 table rows; 1,262 active, 1 retired |
| Names | all unique |
| Quotes | every quote found at its cited line in `5a12acd`, 0 misses; 12 rows marked `—` |
| Per phase | M3 90, M4 52, M5 31, M6 56, M7 12, M8 11, M9 94, M10a 241, M11 197, M12 109, M13a 177, M13b 86, total 1,262 |
| Kinds | D 89, P 219, W 49, O 241, F 195, V 163, A 306, equal to the Counts table |
| Gates | 74 gated rows (Q1 33, Q11 28, Q35 18); no prose left in any Gate cell |
| Marks | 16 marked RA (behaviour changes) and 30 RA confirm (27 in the main table and 3 in the added table) |
| Arithmetic | 68 new + 16 changed + 30 confirm = 114; 1,155 + 108 − 1 = 1,262 |
| Stage lists | new rows A 17 + B 16 + C 9 + D 26 = 68; changed 1 + 3 + 3 + 8 = 15, plus the held lexer row = 16; confirm 12 + 13 + 3 + 2 = 30. Every stage's lists equal the TRACE names row for row |
| Stale counts | none: no 1,257, 107, 103 or "66 new" left in the plan, TRACE, errata or FOLLOWUPS |

I checked the line numbers the errata now cite at `5a12acd`: E30 L2052, L2060, L2532 and
L2538; E31 L3721, L3728, L4526, L4538, L4597, L5345 and L5782; E32 L6133; E33 L4531,
L4539, L6731, L6937, L5894, L5901 and L3804; E34 L6775 and L4393. Each holds the text the
entry quotes.

---

## Each r1 fold, checked against the spec and the code

**C-1 is resolved.** The folded rate is right. §5c L4597 says "under the short-delay
threshold (§6)" and names no rate, while §6's threshold is 2016 · ρ. For a one-sided test,
"for some ρ" and 660 s decide alike, as I showed in r1. Keeping the check strict follows
the text as written, and E31 now says that each test follows its own word:

- "within" is closed: the open test's member side, the heir test, the hot-path warning and
  "key @i alone spends";
- "under" is strict: the template `older()` warning and the hot/cold test.

In the code, `guard::template_short_older_warning` compares `512·v < 2016·660` and
`v < 2016`. That is already strict at 660 s, so moving `m9_guard_template_short_older` to
confirm is correct. `opens_soon` taking its tie from the caller covers all four call
sites: closed at `hot.rs:648`, `kits.rs:729` and `kits.rs:1090`, strict at `hot.rs:593`.

I re-derived both new vectors:

- **`older(2400)`, time axis.** 2400 · 660 = 1,584,000 > 1,330,560, so the test passes.
  The build refused it: 2400 · 540 = 1,296,000.
- **`older(2016)` and `older(2015)`.** 2016 · 660 equals the threshold, so "under" fails and
  the test passes; the build refused it at 540 s. 2015 · 660 = 1,329,900, so `older(2015)` is
  refused. Its print is 2015 · 540 = 1,088,100 s, which is 12.59 days and prints as
  "after 12 days".
- **Height-axis `older(2016)`.** It passes, matching the existing
  `tests/m10a_hot.rs:920` assertion.

The template shape follows the existing hot/cold test (`or_i` of a single key and an
`after`-locked `multi`).

**I-1 is resolved.** `m9_cost_thresh_subsets`, `m9_cost_thresh_backstop` and
`m9_cost_thresh_unsignable_subset` exist in `tests/m9_cost.rs` (L121, L230, L316). Each
quote is at its line: L6520, L6523, L6528. They are marked RA confirm.

**I-2 is resolved.** RA stage D now writes the rerun in `create` mode only.
- The admitted-roles report is M13a's library half, carried by the rows
  `m13a_create_print_heir_holds_hot_path_hands` and
  `m13a_create_heir_holds_hot_path_not_needed`, whose Rule text says so.
- The `upgrade`-mode rerun is M13b's, carried by `m13b_upgrade_heir_holds_hot_path_epoch0`.
- So RA no longer ships untested library code. See m-1 for one gap this leaves.

**The Minor findings from r1 are resolved:**

- m-1: stage C and TRACE L1447 now describe the real delta. That matches the code: in
  `CardKey::key_info` the version already follows `network` and the parent fingerprint is
  already 0; depth and child become 0/0.
- m-2: new E34, not counted.
- m-3: `Seating` formats the letter.
- m-4: `card::md1_version`, tested over all 16 values, gives a RED that can fail.
- m-5: the property generators sort, and a raw swapping writer builds the order-refusal
  vector.
- m-6: `early_lines` and `window_end` are named.
- m-7: every stage lists its confirm rows.
- m-8: the S = 3 assertion is on `m3_eval_vec_index_limit`.
- m-9: `m13a_create_print_order_of_move` carries the note.
- m-10: the three vectors are declared vectors of the decision function, and block-cancel
  is declared card-level.
- m-11: E32 is reclassified as a build limitation, and stage E has a deadline.
- m-12: hours under a day. The existing pins support the claim:
  - `older(144)` prints "after 1 day" today (`tests/m10a_hot.rs:916`, `:973`), which is
    144 · 600 s rounded up;
  - at 540 s it is 77,760 s, which prints as "after 21 hours".

**The Nits from r1 are resolved:** n-1 through n-8, including Kind W on
`m6_pay_distinct_origin_paths`, no Q1 gate on `m4_hdr_u_field`, the prose moved out of the
Gate column, and the stale comments.

**The errata are sound.**
- E31 as revised is sound, and its suggested fold now asks the spec to name the hot/cold
  test.
- E33's default (hours under a day, "less than 1 hour") is reasonable. It is recorded as a
  default and asked of the spec thread.
- E34 is a real silence with a sound default. It counts nothing a signer cannot use: Ledger
  `register_wallet.c` L136–155 needs an origin whose fingerprint is its own. It needs no
  code change beyond the per-seat record, since today's exactness rule already excludes
  such a seat.
- E32 as reclassified is accurate, since md-codec `validate.rs` checks first occurrences only.

---

## Critical

None.

## Important

None.

## Minor

- **m-1.** The fold leaves `upgrade`'s rerun at the first receivable epoch assigned to no
  phase.
  - Where it happens: stage D (plan L639) runs the rerun "in `create` mode only". M13b's
    note (plan L805–807) and the row `m13b_upgrade_heir_holds_hot_path_epoch0` give M13b
    only "the `upgrade`-mode rerun **at epoch 0**".
  - What the spec needs: §5c L3852 says "`upgrade` runs the same rerun and needs the same
    flag, epoch 0 **included**". That covers the first receivable epoch as well.
  - Why it matters: `m13b_upgrade_vec_r21i3_hot_rerun` ("epoch 1 refuses without it and
    admits with it") would expose the gap. It would do so only at M13b, and only as a
    failing vector.
  - **Fix:** state it once. Either stage D's rerun runs at the first receivable epoch in both
    modes and M13b adds only epoch 0, or M13b writes both epochs. Word the M13b row to match.
- **m-2.** The phase table (plan L78–79) still lists crate `mr-cli` for M13a and M13b. They
  now write mr-codec library halves (the admitted-roles report; the `upgrade`-mode rerun).
  **Fix:** "mr-cli (+ mr-codec kits)" for both, so the dispatch and the whole-diff review
  cover `crates/mr-codec/src/kits.rs`.
- **m-3.** Stage E now has a deadline ("lands before M13a is dispatched") but no gates.
  **Fix:** give it the RA stage pattern:
  - a RED commit that flips `m3_lexer_repeated_placeholder_refused`, plus a library row for
    the one-index md1 tree (e.g. `m3_lexer_repeated_placeholder_one_index`);
  - a GREEN commit with the M3 drift gate;
  - a whole-diff review appended to `whole-diff-mr-RA.md`, or its own report.

## Nit

- **n-1.** The two new rows `m10a_hotcold_vec_time_older2400_passes` and
  `m10a_hotcold_vec_time_older2016_tie_passes` open their Rule with "V (build …)" but carry
  Kind **P**. Use V, and adjust the Counts table (P 217, V 165).
- **n-2.** In FOLLOWUPS `mr-ra-reanchor-5a12acd` (L324) and the TRACE log, "16 merged rows
  change behaviour (bundle entry order, …, the chunk count, …)" lists rules that are new
  rows, not among the 16. Say "16 marked rows change and new rows add …".
- **n-3.** E33's default applies "after N hours / less than 1 hour" to "the kit notes' N and
  M". M is printed as "<M days> after it", not "after M". Say that M under one hour prints
  "less than 1 hour".
- **n-4.** The hot/cold time-axis vectors carry both a time `after(1700000000)`, already past
  at the tip, and a height `after(1260000)`. That is fine for `hot::hot_cold_guard` called
  directly, as the existing test does. The row should say it is a library-level call with a
  given `Ctx`, not a `create` run: `create`'s anchor-range guardrail would object to a
  past `after()`.
