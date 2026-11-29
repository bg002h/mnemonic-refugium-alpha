# REVIEW-mr1-r118 — how far create checks, r117 re-check

Scope: commit dc7b664b (`git diff fa856940..dc7b664b`), read with the
whole guard-horizon fold (`git diff 384a9a1d..HEAD -- design/SPEC_refugium_mr1.md`),
both owner rulings ("Two horizons", 22:28 UTC; "Refuse at hand-out",
22:41 UTC), the 2026-09-28 S' = S ruling (§7a), §7's e_hi definition
(L13278-13317, L9952-9956) and the build at
`origin/claude/project-thread-o0042a`. Line numbers are HEAD's (dc7b664b).

Counts (new findings): C / I / M / N = 0 / 0 / 3 / 4

## r117 verdicts

| r117 item | Verdict | Note |
|---|---|---|
| I-1 §7a step (2) sends reorder-refused funds to slot 0 | resolved | L13427-13429: "move the funds by 'Moving to a new set' (below); S' stays S, as for every other refusal here". No other remedy names slot 0. Wording nit N-1. |
| M-1 build impact omits `jf3_items.rs` | resolved | L3525-3526. The build's `jf3_items.rs` holds the old text at 3344 and 3597, as cited. |
| M-2 printed line overstates, `<date>` not two horizons | partly | (a) "two horizons past the tip" is dropped, (c) "in-range" is added and (d) "earliest" is used throughout. (b) The new gloss "a little more than 20 years out" is still wrong by about 3 years (new M-1). |
| M-3 kit-note suffix names only `--reorder-slot` | partly | `--lockup-no-window` is added (L11196-11197). It contradicts §7a's remedy for a window refusal, and the "on a lock-up row" qualifier was dropped (new M-2). |
| M-4 at-tip trade not recorded as unasked | resolved | L3490-3494. The status entry says the owner "was told after his tap". This review could not check that claim, because hearthbot tools were out of scope. |
| N-1 preset note "at `create`" only | resolved | L227-228 and L10781-10783. |
| N-2 "the same open column" has no antecedent | resolved | The dangling column is gone (L9405-9407). No "open column" exists elsewhere in the spec, so nothing was lost. |
| N-3 time-axis reason and mixed-card effect | partly | The reason and the mixed-card effect are added (L9430-9434). The text still says "time axis" where it means a time kind (new M-3). The shared at-tip text was not done (optional). |
| N-4 short lines | partly | L9259 and L13414 are fixed. Still short: L9269, L9425, L9434, L9943, L11196-11197, L13434, L14545, L14551 (N-4 below). |

## Important

None. No Critical or Important problem was found, either in the new commit or in the rest of the fold. See "Checked and found sound".

## Minor

**M-1. The gloss on `<date>` puts it "a little more than 20 years out"; it is about 22.8 to 23.8 years out (L9423-9425).**
§7 converts the horizon at **9 minutes per block**: 2H + 180 days is
1,168,800 + 28,800 = 1,197,600 blocks. e₂ is the first epoch whose
D_k lies strictly beyond that, so D_k(e₂) is up to one Δ further. The
printed `<date>` dates heights "as §6 dates heights", that is at 600 s.
1,197,600 × 600 s comes to 22.77 years of 365.25 days, and Δ = 52,560
adds up to 1.0 year more. The gloss gives the wrong reason: most of the
excess comes from the 9-versus-10-minute conversion (about 2.2 years),
not from the 180-day margin (about 0.5 years). The gloss is also false
when c = e_f > e₂ (a large `--min-lead`), which was r117 M-2(a)'s case.
*Fix:* "with the default horizon, about 23 to 24 years out on a height
card: §7 converts the two horizons and 180 days at 9 minutes per block,
the date is printed at 10, and e₂ is the first epoch beyond them".
Alternatively, drop the gloss, since the line prints the real date.

**M-2. The kit-note suffix tells a migrator a later hand-out "may then need `--lockup-no-window`", which §7a never prescribes for such a row (L11194-11197 vs L13429-13445).**
§7a step (2) has two rules for this flag:

- the destination repeats `--lockup-no-window` only "for a row created with it";
- when `address` refuses for a short window at a row created without it, the remedy is a longer lead from `current`, or else "Moving to a new set".

The suffix appears only on a row whose window test `create` passed,
which is a row created without the flag. On that row it reads as a
consent to give. It also prints on rows that are not lock-ups, where
the flag cannot apply. r117's suggested text limited it to a lock-up
row and pointed to §7a step (2); the fold dropped both parts.
*Fix:* "…, which may then need `--reorder-slot` or, on a lock-up row,
a longer lead (§7a step (2))". Or name `--lockup-no-window` with "(§7a
step (2) says when not to give it)".

**M-3. "The cap never binds … on a time axis" uses "axis" in the wrong sense (L9430-9432).**
In §6, "axis" is chosen per ordered pair of paths (L9288-9291, **Axis**).
A pair is on the time axis whenever any of its locks is a time lock,
for example a seconds-based `older()` against a height `after()`. A
height-kind card with such a path therefore has pairs on the time axis.
Its E_s is still height-bound (thousands of epochs), so the cap does
bind there.

The intended claim concerns a **time kind**: its rows end with
`after()`'s range in 2038, so e₂ ≥ E_time. The text reads as a
normative exemption, and an implementer could take it to mean "do not
cap pairs decided on the time axis", which is harmless but not what the
cap defines.
*Fix:* "nor on a card whose only kind is time: the tip plus two
horizons and 180 days lies past 2038, where that kind's `after()`s
leave their range (§5), so e₂ reaches E_s; on a card with both kinds
…".

## Nit

**N-1 (L13428-13429).** "S' stays S" sits next to "move the funds by
'Moving to a new set'", which takes them off this card, so there is no
S'. The ended-row case at L13410-13412 says "such a row has no S' …
not to slot 0". Write "not to slot 0 (only the open refusal sends funds
there, owner ruling 2026-09-28)".

**N-2 (L9433-9434).** In "so the cap binds only where the height kind
outlasts it", the "it" is ambiguous: the time kind, or e₂? Write "only
on rows whose height `after()`s outlast e₂".

**N-3 (L9343-9346 vs L9183-9187).** A marked row's at-tip warning and
the new unmarked at-tip line still have separate texts (r117 N-3,
optional). If they cannot share one text, say so.

**N-4. Wrap.** Short lines remain at L9269 "tip at which", L9425,
L9434, L9943 "inverts" keeps that date.", L11196-11197, L13434,
L14545 and L14551. Reflow them.

## Checked and found sound

- **Faithfulness to "Two horizons".** e₂ uses §7's function with twice
  the horizon (horizon field, else 10 years) plus one 180-day margin, as
  `export` computes e_hi over both kinds (L9394-9399). The cap is
  min(E_s, max(e_f, e₂)).
- **Faithfulness to "Refuse at hand-out".** Every unmarked row is
  covered (L9335-9346). Own-wallet rows still only warn (L9182-9188),
  which matches create, where the mark is the consent.
- **Faithfulness to S' = S (2026-09-28).** §7a step (2) no longer names
  slot 0 for any refusal but the open one (L13447-13449). §6's
  marked-row bullet (L9194-9197) and the step (2) text agree.
- **Safety past the cap.** Every receiving route (`member`, `address`)
  re-tests the reorder over deposits from the hand-out tip to the same
  range end, and now refuses later-deposit inversions too. The window
  test runs for a deposit at the hand-out tip, which is the same deposit
  point create uses at its own tip. For a row that passed `create`
  without the flag, every epoch ≤ c meets no new refusal, because the
  hand-out deposit range is a subset of create's. Marked rows keep a
  full-range open test, and their consent bit is unaffected.
- **`<date>` definition.** "Slot 0's earliest in-range deadline at
  epoch <c>" is well defined against §7's D_k. When the cap stops any
  row, c = max(e_f, e₂), because all rows share e_f and e₂. A mixed
  card's time kind, out of range at c ≥ E_time, is excluded by
  "in-range". Only the gloss is wrong (M-1).
- **Mixed-card cap.** In §7, a kind whose every in-range epoch lies
  within the horizon counts as E_k (L13291-13296), so a time kind gives
  e₂ ≥ E_time. A row with a time `after()` has E_s ≤ E_time, so the cap
  stops only height-only rows, as L9432-9434 says.
- **Consistency.** The following agree with the hand-out refusal:
  - the readings (L9936-9943);
  - the r36 vector (L9086-9088);
  - the preset note (L224-229, L10779-10783);
  - §10 (L14540-14551);
  - the kit notes' later-epoch wording (L11186-11195);
  - the status entry and build list (L3487-3529);
  - the `create` and `upgrade` synopses, and the flag text.
- **Build cross-check.** `kits.rs:1833` and `jf3_items.rs:3344` and
  `3597` hold the replaced kit-note text, so the build list is complete
  for it.
