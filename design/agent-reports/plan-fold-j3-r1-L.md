r1-L: 0C/2I/5M/2N

# Plan fold J3 review r1, slice L (Step 3, plan 2224-3925; §8.3, 15854-16043)

Reviewer: Opus high. Plan head ad0b5ec8, base 1ae6382c.

## Progress
All done: §3.2/§7 read; Step 3 (2224-3925) and §8.3 (R201, R202) read
against spec §5f; case tables (below); the plan replayed from ad0b5ec8
to step 10 (P) in `/scratch/code/shibboleth/scratch-j3-r1-L` (every
step's blocks applied, build exit 0 at each; test gates stripped, then
`-E 'test(/fj3_/)'` at the final tree: `186 tests run: 186 passed`);
24 one-line mutations of `lost.rs` run against all 186 fj3 rows; nine
CLI probes run on the final build (unmutated, then under each surviving
mutation). Worktree removed.

(Findings are appended below as each is confirmed; see "Case tables" for
what was checked clean.)

## Case tables (L1/L2 against spec §5f, at ad0b5ec8)

Every cell quotes the decided line; "=" means the code (plan line) does
what the spec line says.

**T_c** (spec L23319-23327; code 2931-2958):
| Input | Decided | Code |
|---|---|---|
| plain `@i`/`ms1@i`/`signer@i` | seats its seed fills on c | `k.fills(card, h)` = |
| plain `@L` (seatless parent) | the hot seat (fills rule) | `fills` adds `h.seat` when `entry.parent == letter` = |
| plain `root` | root-made seats of c, hot seat when parent root-made | `root_made[c]` (2806-2822) = |
| plain `hot`, c's entry = positional child | c's hot seat | `same_child` = |
| plain `hot`, c's entry another child | nothing | = |
| privacy items | nothing | = |
| a copy (dup_of) | read once | empty sets (V-D "read once") = |

**Carriers / gone** (L23330-23350; code 2880-2912, 2962-2978):
| Case | Decided | Code |
|---|---|---|
| non-root-made seed | plates = ms1 | `ms1_plate = !root_made` = |
| root-made, no `ms1@` named | plates = root | = |
| root-made, `ms1@` named plain or `-d` | root + ms1 | `ms1_named` over both lists = |
| no carrier left | no plate left + `-d signer@` + not held | = |
| held read on c | "a seat it fills, other than the hot seat," among runner's seats on c | 2894-2899 = |
| `@<h>` held | hot seat only, never parent | 2830-2836 = |
| parent's seat held | holds `@<h>` too | via `fills` (hot seat) = |
| hot seat gone | parent no carrier, `-d hot`, `@<h>` not runner's | 2970-2977, plus `same_child` (plan decision, 3709-3716) |
| seatless parent destroyed both carriers | seed {P, fp None} no carrier | 2858-2863 = |

**Openings** (L23352-23417; code L2): members at Zero/Es/Member =;
reached = `value <= tip` (2 places) =; wait ceil((t-tip)/600) =; until
forms are the caller's; ties (wait, no-rel first, slot, path) = (strict
`<` keeps the first); e_s bisection over 0..E_s, E_s when `last` is
reached =; relative days floor =.

**Sweep order** (L23419-23424): key `(none-last, wait, wait0&&rel, c, k)` =.

**Live chain** (L23426-23436): live cards = base, then live addenda
(not copy, not retired) in order given =; alone: retain new seats =;
`at43_seats` = live_gone + `@<h>` when the base's parent has no carrier
(AT43 L23500-23504) =; <R> (AT47 L23660-23668) = union =.

**AT48 <letters>** (L23827-23849): see finding M-1 (one path).

## Findings

### I-1 [pre-existing spec text, carried by author code] A retired addendum given positionally takes the LIVE chain's hot child: `hot` is read silently as the new child, the old child's funds are never flagged, and the retired-hot warning cannot fire

Location: plan 3418-3431 (`hot_of`: an addendum's `src = chain.live_base_of(c)`), and V's `positional_hot` (plan 4065, same rule), following spec L23097-23100 ("its hot seat and hot entry are its live base card's"). For a *retired* addendum, `live_base_of` is the successor, not the base whose bundle list it shares.

Measured on the final replayed build (fixtures HN, HN1 = HN's successor with hot child B/24/1, AH = HN's addendum; digests HN 8c0ee144…, HN1 ed37cca5…, AH 5bc2c69f…):
- `mr lost-or-stolen <AH> hot --held @0 --card <HN> --card <HN1> …`: exit 0; "EMERGENCY. Whoever holds the hot device can spend shape 1 of card ed37cca53cc4a300 now … F alone …", sweep order "shape 1 of card ed37cca53cc4a300" only, AT47 "replacing seats @2"; **stderr empty**.
- `mr lost-or-stolen <HN> hot --held @0 --card <HN1> …` (the same cards, a retired BASE card positional): the verdict names card 8c0ee144's shape 1 (J, the old child) and stderr warns "card 8c0ee14407a62551 is retired: `hot` names its hot child B/24/0 (letter J); the live chain's hot child is now B/24/1 (letter F): if the device held F, run this again …".

Failure: a holder who lost the old hot device (child J) and starts from the old addendum card is told to sweep HN1's shape 1, never HN's shape 1 (which J alone spends now), with no warning to choose. A wrong result, not a refusal. Conditions: positional card a retired addendum; a successor with a new hot child given; the device held the old child. Rare, but a wrong result, so it stays I (RULES likelihood test).

Fix (a plan-owned erratum, as Q1's): spec §5f *Seats and seeds of an ITEM*, replace "its hot seat and hot entry are its live base card's, when that card is given" with "its hot seat and hot entry are its own base card's (the base card given whose set id is its `parent_set_id`), else its live base card's, when that card is given"; and in `hot_of` and `positional_hot`, for an addendum take `src` = the given base card whose `set_id` equals the addendum's `parent_set_id` (not retired-filtered), falling back to `chain.live_base_of(c)`. Then V's existing `retired_hot` arm fires on the AH run (entry B/24/0 vs the live B/24/1). Add the AH leg above to `fj3_retired_hot_warning`: exactly one "is retired: `hot`" line, and the verdict names card <dHN>'s shape 1.

### I-2 [author] Six rules of step L's computation change printed output on single plausible runs, yet no row kills their one-line mutation; §7's known-gaps list names none of them

Location: §7 "Whether each row checks its rule … Known gaps" (14232-14245); step L *Not covered* (3819-3826) says only that later rows cover the API. The plan's lesson (a)/(c) ("one row per input a rule reads … the disagreeing leg") is unmet for these. Measured: each mutation leaves `186 tests run: 186 passed`, and changes the probe's output as shown (unmutated output is the expected text below):

| Rule (plan line) | Mutation | Run (final build) | Line that changes |
|---|---|---|---|
| AT40's parent compromised by plain `root` (2955) | drop `\|\| (plain root && parent root-made)` | HN `root --root-letters B --held @1` | "your hot wallet's seed is a child of B: sweep it first; it needs no other key" disappears |
| `@<h>` held counts only on c with the positional child (2833) | drop `h.same_child` | HN + `--card` HN1, `ms1@0 --held @2` | "you cannot sweep shape 1 of card ed37cca53cc4a300 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats." disappears |
| live cards exclude retired addenda (3044) | drop `!is_retired(i)` | AH + HN + HN1, `ms1@3 --held @0` | "…; no seat of the live chain uses the ms1 plate of G, so no successor is needed" becomes "… then make a successor replacing seats @3" (and AT47 a `--replace @3` on HN1, which has no seat @3) |
| a card given twice is read once (2779) | `copy` all false | N + `--card` N, `ms1@2 --held @0` | "sweep order: shape 0 of card f79525197a3787c2" gains "and shape 0 of card f79525197a3787c2"; AT48's line prints twice |
| `-d hot` gone only on the positional child (2972, decision 3709) | drop `h.same_child` | HN + HN1, `--destroyed hot --destroyed ms1@0 --destroyed signer@0 --held @1` | "shape 1 of card ed37cca53cc4a300: still spendable now by F (its F path)" and "sweep shape 1 of card ed37cca53cc4a300 now by its F path" become "… spendable by D 52560 blocks after each deposit" |
| Q4 D: a named `ms1@` is a plate of a root-made seed (2883) | `ms1_plate = !root_made` | RN `ms1@0 --destroyed root --destroyed signer@0 --root-letters B,D --held @1` | "no seat is left without a plate or signer: every shape spends as before" becomes "seat @0 (letter B): counted as gone …" |

Fix: add each run above as a leg, asserting the unmutated line (exit 0 for all six): to `fj3_verdict_at40_forms` (row 1), `fj3_held_hot_seat` (2), `fj3_addendum_needs_base` (3), `fj3_at47_chain_flags`' existing N + N leg (4: the exact "sweep order:" line and exactly one line starting "you cannot sweep shape 0"), `fj3_hot_gone_three_conditions` (5), `fj3_destroyed_root` (6), each leg's TRACE text quoting its line, and §4.3's Kills column naming the mutation. Alternatively list all six in §7's known gaps; the first is the fix the plan's own lessons call for.

### Minors and Nits

- **M-1** [author] plan 3747-3754 (`shortfall`, decision "AT48's shortfall comes from one path") vs spec L23845-23849 (Q8 erratum: "when several sets of that fewest size sign *such a path*"): the spec's text reads alternatives over every now path; the plan takes one path's only. The plan's reading is the only one that keeps "by its <path> path" true, and the printed set does sign the printed path, so no wrong output; the spec sentence should say "on that path" (wording/spec pass).
- **N-1** [author] `fj3_compute_openings_epoch0` (R202) claims "for every s of the shape", but N's shapes have one slot, so a mutation reading slot 0 only survives; step L's *Not covered* says it ("a template with several slots"), §7's known-gaps list does not.
- **M-2** [author] `form_of` time wait rounding (3455): the "rounded up" leg is unpinned (`/600` without `+599` survives every row); it differs only within 600 s of a time lock, where floor would read it reached ("now").
- **M-3** [author] Relative time days (3476): `fj3_destroyed_at43_time_forms` (60,750 units) and `fj3_at48_time_and_both_forms` (16,875 units) are both exact day multiples, so "rounded down" is unpinned (ceil survives); the deferred M-6 is about exactly this rounding.
- **M-4** [author] `fj3_od_e_s_past_slot_end` names "e_s is the slot's last valid epoch E_s", but `e_s: 0` in place of `e_s: last` survives: on a one-lock member every epoch then opens now, so the row cannot tell them apart (the rule shows only on a member with two absolute locks; no fixture). Say so in §7.
- **M-5** [author] Q1's §7 entry says "no addendum shape can use the hot seat: unobservable"; true, but `hot_of`'s choice IS observable for the positional retired addendum (I-1), via `same_child` and the warning; §7 and L-Q1's consequence ("A, B and C print the same lines on every reachable input") should not claim otherwise.
- **N-2** [author] The `live_compromised`/`live_gone` retain to new seats (3060-3061), `SeedKey::fills`' fingerprint test (2717) and the hot seat's "never by its own child letter" root-made rule (2814) survive every row; each is unobservable on reachable inputs (step 7 refuses every non-new-seat item when the base is not given; no chain has one letter with two fingerprints; a child letter is never a root letter). Nit only.

Deferred minors in this slice (re-graded, text changed by this PR): r1 M-6, M-10, M-12; r2 M-2; `mr-fold-j3-root-made-hot-only-parent`; `mr-fold-j3-held-merge-other-holder`: none is now C or I (M-12's needless successor command runs; M-6 errs toward urgency).

## Mandatory checks, summary
1. Create-input table: step L prints no command and adds no flag; the commands it tells the implementer to run (`plan-edits.py --step L`, the gate lines, `git add/status/commit`) ran as printed in the replay (`applied 2 edit(s) of step L to 1 file(s)`, `build exit 0`, `unexpected: 1`). The Q1 measurement (`create --addendum-to HN --shapes wsh(multi(2,@2,@3))` exits 1) was not re-run; `chain_text.rs:70`'s text matches the quote.
2. Case tables: above; the only undecided-looking cell is AT48's multi-path alternatives (M-1, decided by the plan).
3. Advice lens: step L prints nothing; its values feed AT41/AT43/AT47/AT48. On a seed theft (P2b, P3, P5, P7 runs) and a lost device (P1b, P4), <R>, the gone seats and AT48's letters agree with the spec, except I-1 (retired addendum) and the unpinned legs of I-2.
4. Run what you print: R202 is a codec row (no printed command); its four named mutations are the author's; 24 more in I-2 and the Minors (one, the shortfall tie, did not apply: two matches).
6. External protocol facts: none in this slice beyond BIP-68's 512-s unit, which `Rel::Time` uses correctly.

No Critical outside the slice found.
