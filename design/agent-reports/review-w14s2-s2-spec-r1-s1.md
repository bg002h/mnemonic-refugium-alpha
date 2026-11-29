**⚠** r1 s1: 0C/1I/8M/6N

# Review r1, slice s1 (rules and advice): W14S2 S2 spec §16, head 3d9ab320

Reviewer: independent adversarial, read-only in `/scratch/cache/w14s2-s2-spec`.
`mr` built at head (no Rust change since afac5572) into
`/scratch/cache/w14s2s2-r1-s1-target` (removed at the end); every command
below ran against that binary with §16's fixtures expanded word for word.
External facts re-read from raw bitcoin/bips master (BIP-65, BIP-68, BIP-379).

## Findings (appended as found)

### I-1 [fold4b] The boundary line's "pass `--epoch <e+1>`" is a wrong epoch from block B(e+1) on, and at once when B(e+1) is already reached

Where: `design/SPEC_refugium_mr1.md` L37243 (template), L37247 (V example),
L37252-37255 (*Ending*), L37265-37266 (VS9, VC60/VC65 reached examples), L37268-37270 (hand-out floor
sentence), the six boundary rows (`w14s2s2_boundary_create_line`,
`_upgrade_line`, `_tie_smallest_i`, `_reached_inverted`, `_reached_short`,
`_reached_capped`, L37461-37520), E68 item 3 and its "Fold 4b" paragraph.

The line ends "so for a coin deposited from then on pass `--epoch <e+1>` to
`mr address`". Every height `after()` moves by Δ per epoch and the pair set
does not change, so B(e+1) = B(e) + Δ. Followed literally, the advice is wrong
in two cases:

1. Common (every card with a boundary, the wizard's defaults included): the
   kit notes are kept for years, and "from then on" never ends. On V the note
   says "from block 371,180 … pass `--epoch 1`", but B(1) = 423,740: a coin
   deposited at 423,740 or later in epoch 1 again opens path 3 no earlier than
   path 4's after() date. Run: `mr current CARD_V --network signet --height
   423740 --time 1854044000 --lead 30d` answers "slot 0: epoch 1", so under
   item 5 that run warns and names `--epoch 2`, contradicting the kit note.
   On VL (a refuge item 2 already warns about) epoch 1 coins from 423,741 have
   the real flip W97 is about, and `address --epoch 1` prints nothing (item 5
   *override*: `address` never warns).
2. Immediate (reached form, small Δ): template
   `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(26280)),or_i(and_v(v:pkh(@2),older(56940)),and_v(v:pkh(@3),after(330000))))))`
   with `TIP --preset none --delta-blocks 16384 SEATS` is accepted (rc 0,
   "earliest epoch the tool will hand out (≥ 30 days): 0"). B(0) = 273,060,
   B(1) = 289,444, B(2) = 305,828, B(3) = 322,212 are all at or below the tip
   323,000; B(4) = 338,596. The spec makes `create` print "… so for a coin
   deposited from then on pass `--epoch 1` to `mr address`". Ran it:
   `mr address <that card> TIP --epoch 1 --slot 0 --index 0 --seeds …` rc 0,
   "deadline: height 346,384": a coin deposited now opens Bob's path at
   379,940 and Carol's at 346,384, Carol first, the exact flip the line is
   there to avoid. `--epoch 4` gives "deadline: height 395,536" (rc 0), Bob
   first. Item 5's own e' rule (smallest later epoch whose boundary the tip
   has not reached) gives 4, so `create`'s line and `current`'s warning name
   different epochs for the same card at the same tip.

Fold 4b dropped round 2's "or later" (E68 "Fold 4b" paragraph) and with it the
only words that covered case 1; case 2 was never covered.

Fix (wording is the owner's/coordinator's to settle; a concrete text that is
correct in both cases, with e' the item 5 rule applied at the run's tip):
replace the ending with ", so for a coin deposited from then on pass
`--epoch <e'>` to `mr address` until block <B'>, and a later epoch after that
(`mr current` warns when the epoch it answers has passed its boundary)", where
"<e'> is the smallest epoch of slot 0 greater than <e>, up to slot 0's last
valid epoch, whose boundary B_0(e') is above both <B> and the run's tip, and
<B'> is B_0(e') − 1, with thousands separators; when no such epoch exists the
ending is ', and slot 0 has no later epoch'". Values this gives (checked by
the arithmetic above and the runs named): V/VL/VEB "`--epoch 1` … until block
423,739"; VS9 "`--epoch 1` … until block 368,619"; VC60/VC65 "`--epoch 1` …
until block 371,179"; the small-Δ card "`--epoch 4` … until block 338,595".
Ran the advised commands: `mr address CARD_V AT_B --epoch 1 --slot 0 --index 0
--seeds MS1_A MS1_H MS1_I MS1_P` rc 0 (also with `--change`), `mr address
<small-Δ card> TIP --epoch 4 …` rc 0. The six rows, the hand-out floor
sentence, E68 item 3, Build impact (5)/(7) and FOLLOWUPS (5)/(7) change with
it. Horizon check: at any tip ≥ B(e'−1), D(e'−1) ≤ B(e'−1) + O_i ≤ tip + 455
days < tip + 10 y, so e' ≤ e_hi and `address --epoch <e'>` never meets "beyond
the heir's default scan" (ran `address CARD_V TIP --epoch 11`: that refusal
is real, so the bound matters).

### Minors and Nits (one line each)

- M-1 [pre-existing, e9e5e1a6] L37205: "a card made correctly would warn there about 6.5 months later (105,120 − 65,535 = 39,585 blocks)": 39,585 blocks are 274.9 days at 600 s (9.0 months) or 247.4 days at 540 s (8.1 months); fix "about 8 months later (39,585 blocks, 247 days at 540 s per block)".
- M-2 [pre-existing, 1fa65282] L37060-37061: "two heights or a height and a time of one kind may not share an `and`": BIP-379 *Timelock Type Mixing* forbids only a height and a time of one kind (absolute or relative) in an `and`/`thresh` k ≥ 2; two heights may share; fix "a height and a time of one kind (two absolute, or two relative) may not share …". No effect on admission (the next sentence says so).
- M-3 [fold4b] Stale "or later" after fold 4b withdrew it: Coverage L37705 "item 4's definition and `create` line with \"or later\"" (the line has no "or later" now) and L37711-37712 "\"or later\" at a long lead (S6) is `current`'s answer today, guarded by …" (nothing in §16 claims it any more); *What binds it* still says S10-S17 "add \"or later\" to S6's line" with no note of its withdrawal, and *Status* never mentions fold 4b; fix: drop the two coverage clauses and add "fold 4b withdrew round 2's \"or later\" (E68)" to *What binds it* and *Status*.
- M-4 [pre-existing] Item 4's line names no slot ("a coin deposited in epoch <e>") but is slot 0's (member (0, E)); a slot row that lengthens path i's `older()` (or moves j's `after()`) has an earlier B_s(e), and the kit line is silent for it (`current` warns per slot, so it fails safe at the next `current` run); fix "a slot-0 coin deposited in epoch <e>".
- M-5 [pre-existing] Item 2's "opens before … at height <h> or later" with h = A_j − O_i + 1 is true in §6's model, but at d = h consensus gives a tie (i first valid at c + O_i = A_j + 1, j's after(A_j) first valid at A_j + 1, BIP-68 L155/L166, BIP-65); the *Opening model* paragraph covers only the converse (a modelled tie); conservative (warns one block early), so Minor; fix: add "and a modelled one-block lead of the `after()` path is a consensus tie" to *Opening model*.
- M-6 [known gap] Item 5's no-remedy form is unrowed: reaching it needs slot E_s within a few epochs of the answered one (a time lock ending 2038 or `--accept-set-end`) plus a passed boundary; decided text, fails safe (no command printed). Minor.
- M-7 [known gap] Item 4's slot-0 "no later epoch" ending is unrowed: needs E = E_0 at the run's tip, which `create` refuses without `--accept-set-end` (§5), plus a boundary; decided text. Minor.
- M-8 [known gap] Two-shape seat mapping (item 2's order by k, `<q>`, heir paths per refuge) unrowed: no fixture has two shapes; a wrong k/q prints wrong text silently, but needs a two-shape card with a boundary or a qualifying pair. Minor.
- N-1 [known gap] S16 unrowed: unreachable in `create` (a receivable E has D(E) ≥ tip + lead and A_j(E) ≥ D(E), so n > 0; a slot with no receivable epoch is refused, §5 L13541-13545); the sentence is dead text, not a gap.
- N-2 [known gap, slice s2 owns rows] The printed-command check has no plant since W103: §16 now prints only partial advice (`--epoch <n>` to `mr address`), which the check's placeholder grammar does not read; record it as definition-2 partial-command advice in the FOLLOWUP.
- N-3 [fold4] §16 heading L37002 "(W80, W81, W89-W100)" omits W103, which now binds items 4-5.
- N-4 [fold3/4] E68's opening parenthesis lists S1-S9 and S10-S17 and fold 4 but not round 3 (S18-S23, `architect-w14s2-s2-stops-3.md@5d2dfb30`), which its body cites.
- N-5 [fold4b] E68 "Fold 4b" paragraph: "Item 3's line no longer says …" means E68's item 3 (§16 item 4); write "E68 item 3's (§16 item 4's) line".
- N-6 [pre-existing] L37058 "(BIP-65: nLockTime must be below the block's height)": that is the nLockTime finality rule BIP-65 relies on, not BIP-65's own text (BIP-65 L307 checks the script value against nLockTime); cite "consensus (IsFinalTx), with BIP-65's check nLockTime ≥ H".

## Case tables (item 1-5; each cell quotes or cites the deciding line)

Item 1 (values): fixed values, no flag ("it gains no default lock, preset or flag", L37078). Ran `create V TIP INPUTS` and `create VA TIP INPUTS`: path lines "164 days", "355 days", "estimated to open between 2028-09-18 and 2028-11-30 (block 428,120), and 409 days", VA "82 days" all print today (floor of 13,140/26,280/56,940/65,535 × 540 s). 105,120 − 56,940 = 48,180, 323,000 + 48,180 = 371,180. No undecided cell.

Item 2 (order warning), per pair (i, j):
| case | decided output | line |
|---|---|---|
| A_j absent | no warning | "qualifies when A_j is present" |
| O_j ≥ O_i | none (V, VT tie) | "O_j < O_i"; V/VT rows |
| A_i ≥ A_j | none | "A_i is absent or A_i < A_j" (checked: j then opens first for every d or ties, so no inversion) |
| qualifies, A_j − O_i + 1 > tip | warn, h = A_j − O_i + 1 | VL 371,181 |
| qualifies, already inverted at tip | warn, h = tip | S9 clamp, VS9 323,000 |
| several i for one j | one line, largest O_i, tie smallest i | S5; VEB names 2 |
| time `after()`/time `older()` | not read; note when an `after()` and a time lock | S3; VLT, VTA; VNA no note |
| no receivable epoch | E = 0 | "epoch 0 when it has none" |
| verbs | create, upgrade only | S4 |
Advice "give path <j> an older() of at least <b> blocks": followed on VL gives VT (Carol `older(56940)`), which is silent (`w14s2s2_order_tie_not_before`, green today); b = O_i ≤ 65,535 so the advice is always a writable lock; on VS9 the same advice clears item 2 but item 3 still warns (n = 50,000), which is that warning's own decided case, not a contradiction.

Item 3 (455 days):
| case | decided | line |
|---|---|---|
| not an heir path (creator key, two people) | none | S2; VCR, VBC rows |
| height, n < 65,535 and O_j < 65,535 | warn n blocks | VC60 52,560, VS9 50,000 |
| height, O_j = 65,535 | none | VC65, V |
| height, n ≥ 65,535 | none | V n = 105,120 |
| time, n < 39,321,000, no block older(65535) | warn n seconds | VTA 30,000,000 |
| time, with block older(65535) | none | VTA65 |
| n ≤ 0 | none (S16; unreachable, N-1) | L37199 |
| verbs | create only | S1; upgrade row |
No undecided cell.

Item 4 (boundary line, `create`/`upgrade`):
| case | decided | line |
|---|---|---|
| member (0, E) has no pair | no line | "printed only when" |
| B > tip | "(estimated between d1 and d2)" | V; dates ran: a template with `after(371180)` prints "between 2027-09-09 and 2027-10-12 (block 371,180)" |
| B ≤ tip | "(≈ date, reached by this run's tip)" | S15; 316,060 → 2026-09-12, 318,620 → 2026-09-28 (540 s from tip time 1,793,000,000, computed) |
| tie in least value | smallest j, then i | S12; VEB path 2 |
| e+1 past slot 0's last valid | ", and slot 0 has no later epoch" | S21 |
| e+1 valid but B(e+1) ≤ tip, or deposit ≥ B(e+1) | prints `--epoch <e+1>`: **wrong** | I-1 |
| slot s ≠ 0 | not printed (slot 0 only) | M-4 |
| `current` (j any `after()` path) | `Answer.boundary` only, nothing printed by the line | *Typed*; API §3.9 |

Item 5 (`current` warning):
| case | decided | line |
|---|---|---|
| value > tip | no warning; answer as today | BEFORE_B row |
| value ≤ tip, some later epoch unreached | warning with `--epoch <e'>` | V at AT_B e' = 1 (B(1) = 423,740); VCR at TIP e' = 1 (B(1) = 371,180) |
| no later unreached epoch | text ends at "after() date" | M-6 |
| several slots | one warning per answered slot | S22 |
| place among warnings | BEYOND_HORIZON, this, older() warnings | S22 |
| answered at e_hi (cap line) or beyond (`--beyond-horizon`) | cannot warn: D(e) ≥ tip + 10 y there, so B(e) ≥ D(e) − 455 d > tip | derived, no cell needed |
| no epoch axis / no height `after()` | `boundary: None`, no warning | API §3.9 |
Advice followed: `mr address CARD_V AT_B --epoch 1 --slot 0 --index 0 --seeds MS1_A MS1_H MS1_I MS1_P` rc 0 ("deadline: height 480,680"), with `--change` rc 0; `mr address CARD_VCR TIP --epoch 1 …` rc 0 ("deadline: height 428,120"). e' ≤ e_hi always (D(e'−1) ≤ tip + 455 d), so the advice never meets the beyond-horizon refusal (`address CARD_V TIP --epoch 11` refuses with "override: --beyond-horizon", confirming the bound matters). The override (`address --epoch <source or current>`) is today's `address`, which may still refuse near a deadline ("closer than --min-lead", ran at height 427,000); that is today's rule, unchanged.

## Worked-example arithmetic (all checked)

V: B(0) 428,120 − 56,940 = 371,180; B(1) 480,680 − 56,940 = 423,740; B(2) 533,240 − 56,940 = 476,300; item 2 silent (65,535 ≥ 56,940); item 3 n = 105,120. VL: h = 371,181, b = 56,940; B(0) = 371,180 (pair 3/4; (2,4) gives 401,840). VEB: (2,4) and (3,4) both 371,180, names 2. VCR: `current` pairs (3,2) 318,620 and (3,4) 371,180, least 318,620; B(1) = 371,180 > 323,000; `create` (heir j only) 371,180. VS9: h = max(316,061, 323,000) = 323,000; n = 50,000; B(0) = 316,060 reached; B(1) = 368,620. VC60: n = 52,560, O_j 60,000 warns; B 318,620 reached. VC65: silent item 3; B 318,620. AT_B/BEFORE_B times: 1,793,000,000 + 48,180 × 600 = 1,821,908,000 and −600. 4,224,304 = 2²² + 30,000 (30,000 × 512 s = 177.8 days). Protocol constants: 65,535 × 600 = 39,321,000 s (455.1 d); 65,535 × 512 = 33,553,920 s (388.4 d); BIP-68 mask 0x0000ffff (L40/L83), type flag 1 << 22 (L36/L79), nMinHeight = c + n − 1 and valid when nMinHeight < height (L155, L166). All correct.

## Consistency with §5-§7 and E68 after folds 4/4b

No `--heir-seats` or `--beyond-horizon` remains as live text in §16, API §3.9 or FOLLOWUPS (grep); E68 keeps them only as recorded history, each followed by its withdrawal paragraph. `mr` refuses a height `after()` with only `--delta-seconds` ("a height after() needs its delta"), so every boundary moves by a block Δ ≥ 16,384 ("delta_blocks 1,000 is below the minimum of 16,384"), which the e' arithmetic relies on. API §3.9's `Answer` fields and line range match `current.rs` L149-158; `Tip::height` is `i64` (tip.rs L24). Stale items: M-3, N-3, N-4, N-5.

## Re-review provenance

Round 1: not a re-review. Of the findings, I-1, M-3 and N-5 come from fold 4b (93dc6d5b, Haiku medium per the brief's tag key), N-3 from fold 4 (Sonnet medium), N-4 from fold 3/4; the rest are pre-existing or known gaps.

Design concern (ungraded): the kit notes print a one-time epoch for an open-ended future; any static text will go stale over time, so pointing the holder at `mr current` before each deposit (which warns with the right e') may be the only text that stays true.

C / I / M / N: 0 / 1 / 8 / 6
