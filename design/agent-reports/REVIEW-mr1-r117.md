# REVIEW-mr1-r117 — how far create checks, r116 re-check

Scope: commit fa856940 (`git diff 1b97f4d8..fa856940`), read with the
whole guard-horizon fold (`git diff 384a9a1d..HEAD -- design/SPEC_refugium_mr1.md`),
both owner rulings ("Two horizons", 22:28 UTC; "Refuse at hand-out",
22:41 UTC), the proposal, the recon and the build at
`origin/claude/project-thread-o0042a`. Line numbers are HEAD's (fa856940).

Counts (new findings): C / I / M / N = 0 / 1 / 4 / 4

## r116 verdicts

| r116 item | Verdict | Note |
|---|---|---|
| I-1 §6 readings call a later-deposit inversion a warning | resolved | L9926-9930 now refuse at hand-out, and the flag's warning keeps the same date. |
| I-2 §7a has no step for a reorder refusal past the cap | partly | L13407-13413 add the step, but its "move the funds to slot 0" contradicts §7a's S' = S ruling (new I-1 below). The kit-note clause is added at L11181-11182. |
| I-3 at-tip alarm lost under a routine `--reorder-slot` | resolved | Option (a): the at-tip line is at L9336-9342. §10 L14535-14536 says "at every hand-out". The safety sentence no longer depends on a pending card, because the owner ruled. The trade itself was never put to the owner (new M-4). |
| M-1 build-impact gaps | partly | m11 and m9_guard tests and the 100,000-epoch refusal on E_s are listed (L3515-3520). The kit-note tests of the old wording are not (new M-1). The refusal still has no sentence of its own or message. |
| M-2 printed line overstates and `<date>` undefined | partly | The line now names the two tests, and `<date>` is defined (L9409-9415). "two horizons past the tip" stays unconditional (new M-2). |
| M-3 r36 vector hand-out sentence | resolved | L9078-9080. |
| M-4 slot-table open column | resolved (wording nit) | It is kept whole: "the same open column wherever `create` or `upgrade` prints it" (L9397-9398). See N-2. |
| M-5 "from epoch <e>" implies a suffix | resolved | L11173-11176: "at epochs <ranges>", merged as the refusal merges them. |
| M-6 time-axis claim | partly | L9419-9421: "nor on a time axis … so that e₂ reaches E_s" is true, since the horizon is at least 10 years and tip + 20.5 y lies past 2038. The reason (tip + 2H + 180 d past 2038) and the mixed-card effect (cap ≥ E_time) were not added. See N-3. |
| N-1 mixed bases | resolved | L9380-9381 now quote §5's own examples (9,495 at Δ = 52,560, 30,440 at Δ = 16,384). |
| N-2 "the row's first receivable epoch" | resolved | L9386: "the card's first receivable epoch e_f". |
| N-3 §5c heir test not listed | resolved | L9395-9396. |
| N-4 `--check-all-epochs` no-op | resolved | L9418-9419: "`--check-all-epochs` changes nothing here". |
| N-5 short lines | partly | Still short: L9259, L9930, L11180, L13414, L14530, L14536 (N-4 below). |

## Important

**I-1. §7a step (2)'s new remedy sends a reorder-refused row's funds to slot 0, against the owner's S' = S ruling (L13411-13413).**
The I-2 fold reads: "give `--reorder-slot` to consent now, …, or, when
that order is not acceptable, move the funds to slot 0 or by 'Moving to
a new set'". The rest of §7a contradicts this:

- L13380-13388 (owner ruling 2026-09-28, stress-2 I1): "**only an open row's go to slot 0** … A row that is not open and locks or switches off a path open at slot 0 … is therefore never migrated onto it".
- L13434-13435: "**Only the open refusal** … makes the row an open row: S' = 0 … every other refusal keeps S' = S".
- `current` prints the same rule in its §7a line (L12507-12508): "every row keeps its slot, and only an open row's funds go to slot 0".

A reorder row is typically one that locks an heir or owner path that is
unlocked or relative at slot 0. Two examples:

- §10's to-deadline row, which swaps heir `older()`s to deadlines;
- §10's positive heir shift.

Moving such funds to slot 0 brings back the very path timing the row
was made to avoid, for example an heir `older()` that matures within
about 410 days of each deposit. A reorder refusal is the only refusal
whose remedy names slot 0. This text came from r116's own suggested fix,
and that fix was wrong.

*Fix:* replace "move the funds to slot 0 or by 'Moving to a new set'
(below)" with "move the funds by 'Moving to a new set' (below), as for a
window no lead fixes; S' stays S, since only the open refusal sends funds
to slot 0". Optionally add: "the destination's later migrations repeat
that `--reorder-slot`, which no kit note records".

## Minor

**M-1. Build impact still omits the kit-note tests of the old wording (L3511-3518).**
The build pins the replaced text in two places:

- `crates/mr-codec/src/kits.rs:1833` holds "the order of paths changes later, and a hand-out only warns of that until it has changed at the tip, when it needs `--reorder-slot`";
- `crates/mr-cli/tests/jf3_items.rs` asserts it at ~3344 and ~3597.

Item (4), "the kit-note wording", covers `kits.rs`. The tests in (5) list
m11 and m9_guard but not `jf3_items.rs`, so a build agent following (5)
will meet two unexpected failures.
*Fix:* add "`jf3_items.rs` near its lines 3344 and 3597 (the kit note's
old later-epoch wording)" to (5).

**M-2. The printed line's "two horizons past the tip" is unconditional, and its `<date>` is not two horizons (L9409-9415).**
(a) When c = e_f > e₂ (a large `--min-lead`), the parenthetical is false. r116 M-2 asked to drop it in that case.
(b) `<date>` is "slot 0's earliest deadline at epoch <c> from the run's tip". e₂ is defined in §7 at 9 minutes per block plus 180 days, and it is the first epoch *beyond* that point. With a height deadline dated at 600 s (§6 *Prints*, L9919-9921), the printed date at the default horizon falls about 22.8 to 23.8 years past the tip, not 20. "about" does not cover a gap of 3 to 4 years.
(c) On a mixed card, D_k(c) of the time kind is out of range once c > E_time. Say "over the kinds in range at <c>".
(d) The line says "its first deadline", while the definition says "earliest". Pick one word.

*Fix:* write "(slot 0's earliest deadline then about <date>)". Then add
"two horizons past the tip" only when c = e₂, or drop it.

**M-3. The kit-note suffix names only `--reorder-slot`, but the cap also skips the lock-up window sweep (L11181-11183).**
The suffix reads ", checked to epoch <c>; a later epoch is checked at
hand-out, which may then need `--reorder-slot`". The lock-up window test
is capped too (L9384-9387). A lock-up row created without
`--lockup-no-window` can therefore meet a window refusal past <c> that
`create` would have raised. §7a covers the response, but the kit note
does not name it.
*Fix:* "…, which may then need `--reorder-slot` or, on a lock-up row,
`--lockup-no-window` (§7a step (2))".

**M-4. The trade behind the at-tip line was not put to the owner and is not recorded as such (status L3497-3502, L9336-9342).**
The 22:41 card offered "Refuse at hand-out … on every row; keeps today's
protection past the cap". It did not say that rows needing the flag on
every hand-out lose the at-tip *gate*: before, that case refused; now it
only prints a line under the flag. The fold adopts r116 I-3 option (a)
as *default*, which is a reasonable mitigation. The status entry
records it as a plain *default*. It should say that option (b), a
separate gate for the at-tip case, was not offered, so the owner can
revisit.
*Fix:* add to the status entry: "(the card did not show that such rows
lose the at-tip gate; option (b), a separate gate, not put to the owner,
r116 I-3)".

## Nit

**N-1 (L10768, L224-226).** The `classic` + `3of5-2heirs` note says the
table "needs `--reorder-slot`", meaning at `create`. As §10 now does,
add "at `create` and at every hand-out of its scale rows (§6)", since
these are the rows most often handed out.

**N-2 (L9397-9398).** "and the same open column wherever `create` or
`upgrade` prints it" has no antecedent for "same". Write: "and the open
column of the slot table `create` and `upgrade` print (`decode`'s, §7),
over 0 … E_s".

**N-3 (L9419-9421).** Give the reason and the mixed-card effect: "nor
on a time kind's rows: tip + 2H + 180 days lies past 2038, so e₂ ≥
E_time, and on a card with a time kind the cap is at least E_time (§7)".
Also note that a marked row's at-tip warning (L9176-9178) and the new
unmarked at-tip line (L9338-9339) could share one text.

**N-4. Wrap.** Short lines remain at L9259 "deposit time", L9930
"inverts" keeps that date.", L11180, L13414 "refuses for a", L14530 and
L14536. Reflow them.

## Checked and found sound

- **Faithfulness.** Both rulings are recorded with time and option text (L3486-3502, L9328-9332). "Two horizons" is e₂ at 2H. "Refuse at hand-out" is a refusal for every unmarked row. Own-wallet rows only warn, which matches create, where the mark is the reorder consent (L9121-9123, L9173-9179), so "keeps today's protection" holds for them.
- **Safety past the cap.** An epoch past the cap meets, at every receiving route (`member` in all forms, `address`), a reorder test over deposits from the hand-out tip to the same range end. That is a refusal now for later-deposit inversions too, and it covers every deposit that can still occur at that member. The window test runs for a deposit at the hand-out tip, which is no weaker than `create`'s at an earlier tip. `export` and `--for-spend` do not receive. Marked rows keep their full-range open test and consent bit.
- **Consistency.** The readings (L9926-9930), the r36 vector (L9078-9080), §10 (L14526-14536), the kit notes (L11168-11183), the synopses of `create` and `upgrade` (L10541, L11481) and the flag text (L10928-10930) agree with the hand-out refusal. `current` runs no reorder test.
- **Remaining "checks to E_s" claims.** The remaining claims are L4257, L9134, L9984 and L6649-6650. All of them concern the marked open test, the consent-bit warning or the heir test, which keep their ranges. None says the reorder or window sweep reaches E_s.
- The time-axis claim holds: `--horizon` is at least 11 (default 10), so e₂ ≥ E_time from any tip after 2017.
