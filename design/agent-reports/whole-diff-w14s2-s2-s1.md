# Whole-diff review: W14S2 S2 build, slice 1 (advice and design/threat)

Targets: mr `build/w14s2-s2` head 0a49d82f (diff e7bd96e7..0a49d82f), toolkit `docs/mr-w14s2-s2` head bccabe8b (diff 951b1e14..bccabe8b). Binary: `mr` built at 0a49d82f with `cargo build --locked -p mr-cli` (CARGO_TARGET_DIR /scratch/cache/whole-diff-w14s2-s2/s1/target). Fixture runner: /scratch/cache/whole-diff-w14s2-s2/s1/bin/mrx.py (expands §16's `fixture:` names, runs `mr`, empty stdin). Probe outputs: /scratch/cache/whole-diff-w14s2-s2/s1/out/.

First review of this build round (no previous fix round of mine).

## Findings (appended as found)

### What was executed (advice lens), all on the head binary, outputs under /scratch/cache/whole-diff-w14s2-s2/s1/out/

- `create V TIP INPUTS`: the epoch-move line prints three times (one per kit that prints the refuge block), six spaces in, right after "spending path 4", with §16's exact text; stderr has no order, note or heir line (V is silent, as §16 says).
- `create V` at heights 340,000 / 371,179 / 371,180 / 371,181 / 380,000 (times at 600 s per block): below B(0) the band form, at and above it the "(≈ <date>, reached by this run's tip)" form; e' = 1 with B' = 423,740 throughout. At 424,000 E = 1, the line says epoch 1, reached, e' = 2, B' = 476,300 (the boundary line follows the block's epoch).
- `current CARD_V … --lead 30d` swept at 323,000, 371,179, 371,180, 371,181, 371,200 … 420,000, 423,739, 423,740, 476,299, 476,300: no warning below each B(e), the warning from B(e) on (both sides of the rule), the answered epoch never moved by it, e' = answered epoch + 1 each time, and the warning tracks the epoch `current` answers (epoch 1 from 423,739; its warning from 423,740 names `--epoch 2`). So the create line's "from block 423,740 on follow `mr current`" leads to a `current` run that names the right next epoch.
- `create VX TIP INPUTS` (e' = 2 past the passed B(1)) and `current CARD_VX` at 264,464 / 264,465 / 317,024 / 317,025 / 369,584 / 369,585: e' moves 1 → 2 → 3 exactly as each later boundary is reached.
- The printed advice typed into `mr address` as the holder would: `address CARD_VX` at 264,465 `--epoch 1`; `CARD_V` at 423,740 `--epoch 2`; `CARD_VX` at 369,585 `--epoch 3`; `CARD_V` at 371,180 `--epoch 1 --change`; `CARD_VCR` at TIP `--epoch 1` (each `--slot 0 --index 0 --seeds MS1_A MS1_H MS1_I MS1_P`): all exit 0 with an address of the named member, no `mr:` line. For each, the named epoch's boundary is above the run's tip, so a coin deposited at that tip keeps path i first (checked by hand against B(e') = A_j(e') − O_i).
- e' against `address`'s horizon refusal: `address` refuses above e_hi at the tip less 180 days while the e' loops cap at e_hi at the tip. VX with `--delta-blocks` 400,000 … 700,000: the printed `--epoch 1` ran (exit 0) every time. By `shape_e_hi` (guard.rs L2443-L2465, "the first epoch whose D_k(e) lies beyond the tip + the horizon + 180 days") and B(e'−1) ≤ tip ⇒ D(e'−1) ≤ tip + 65,535 blocks < tip + 10 years, e' ≤ e_hi(tip − 180 d) always holds, so the printed epoch is never refused for the horizon.
- `upgrade MD1_VL … --funded-address ADDR_VL --index 0` at 323,000 / 371,180 / 380,000: order warning with h = max(371,181, tip), no heir warning (create only), three epoch-move lines.
- Item 3 on both sides of the caps: `create VL` at 362,584 / 362,585 silent, 362,586 warns "65,534 blocks"; `create VTA … INPUTS_T` at tip time 1,783,679,000 silent, 1,783,679,001 warns "39,320,999 seconds" (and the note precedes it, S10).
- `current CARD_V AT_B --lead 10y|12y|15y --beyond-horizon`: BEYOND_HORIZON then the `older()` warnings; no boundary warning, since each far epoch's boundary is above the tip. The BEYOND_HORIZON-first leg of S22 cannot be reached with a height boundary: BEYOND_HORIZON needs every lock of the answered member beyond tip + horizon, which puts A_j(e) − O_i (O_i ≤ 65,535) above the tip. The code pushes BEYOND_HORIZON (current.rs L373-L376) before `boundary_part` (L498), so the order is right by construction.
- Protocol facts §16 relies on, checked against bitcoin/bips master raw text (saved in /scratch/cache/whole-diff-w14s2-s2/s1/bips/): BIP-68 L155 `nMinHeight = … nCoinHeight + (nSequence & SEQUENCE_LOCKTIME_MASK) - 1` and mask `0x0000ffff` (L40, L83), so a block `older(n)` is first valid at c + n; BIP-65 L243-L250 (height/time threshold split). They match §16 *Protocol facts*.
- Code read against §16: `unlock::order_warnings` (S9 condition, S5 largest O_i with smallest i on a tie, h clamp), `unlock::boundary` (O_i > 0, A_i absent or below A_j, S12 smallest j then i by strict `<` in j-outer order), `heir_after` (both caps, n ≤ 0 silent, S16), `time_lock_note`, `heir_paths` (same rule as `alone_rows`), `later_epoch` (above both B and tip) and `current::boundary_part` (tip < B(e')). `member_key_sets` keeps `member_paths`' order, so the kit-notes numbering and `Boundary`'s numbers agree. `refuges_block` has the one caller `kits.rs:3380` (create/upgrade kits only), so no other verb gains the line. No divergence found.
- The manual hunks (toolkit 45-mr.md) print no runnable command: their only advice is the `--epoch <e'>` partial command (run above with real epochs) and "follow `mr current`" (run above).

### Q2 re-review (fj3 guard, d14c61f0 amended per architect STOP-2)

`g_unstage_s2` (fj3_kits.rs L401-L437) and `s2_line` (fj1_guard.rs L646-L657) only remove head lines that match §16's line shapes before the hash or the line compare. A line that does not have those shapes is never removed. The base holds no such line, and if it did, removing it from the head would change the hash. So the guard cannot hide a change to a non-§16 line, a removed line, or a reordered non-§16 line. JSON re-serialisation only normalises what `k_strip_vector` already normalises. What the guard no longer sees is where §16's lines sit and how many there are. For the kit vector, `m10a_kit_vec_or_i_older5000.json`'s exact `notes` list (the codec vector test) pins the position. Nothing pins the count (it is unrowed in §16 Coverage). That is a Nit (N1), not a hiding defect. The 3of5 snapshot's added line is right by hand: path 3 after(1,260,000) with O = 0, path 2 older(65,535), so h = 1,260,000 − 65,535 + 1 = 1,194,466 and b = 65,535. No epoch-move line there is also right, because every seat is alice's, so path 3 is no heir path.

## Critical

None.

## Important

None.

## Minor

- M1 toolkit `45-mr.md` (bccabe8b), new `mr current` paragraph ("The boundary is the least `after()` height of any path … minus the `older()` of another path that waits") and the *epoch move* paragraph ("minus the `older()` of another path i that waits"): both leave out §16 item 4's "A_i is absent or A_i < A_j(e)". A reader who works B out by hand on a path i with its own later `after()` gets a smaller value than `mr` prints. This fails closed, since `mr` prints the true value. Fix: after "another path (i) that waits" add "and has no `after()` of its own, or an earlier one".
- M2 toolkit `45-mr.md`, *The unlock order, the heir's 455 days and the epoch move* lead: "Three checks … each is a line on stderr, before the report". The third, the epoch move, is a stdout line in the kit notes (its own paragraph says so). Fix: "The first two are lines on stderr, before the report, …; the epoch move is a stdout line in the kit notes (below)."
- M3 toolkit `45-mr.md`, end of *The epoch move*: "`address` still hands out the same epoch". `mr address` takes a required `--epoch <E>` (`mr address --help` Usage), so it hands out no epoch of its own. Fix: "the line moves no answer: `create`'s earliest-epoch line and `current`'s answer stay as they are, and the line only says which epoch to pass to `mr address --epoch` …".
- M4 toolkit `45-mr.md`, `mr current` paragraph: "\<e'\> is the smallest later epoch of the slot, up to its last valid epoch, whose boundary …". It leaves out §16 item 5's "and e_hi at the tip". With the e_hi cap the text ends at "after() date" while the manual's reading would still name an epoch. Fix: "up to its last valid epoch and e_hi at the tip".
- M5 mr `ci/toolkit-manual.rev` pins bccabe8b, the toolkit draft PR head, which is not on toolkit master. CI's `manual-mr` job refuses that until toolkit#142 merges and the pin moves to master (CLAUDE.md lockstep). This is a known merge-order step. Listed so it is not lost.

## Nit

- N1 Q2 hunk: after `g_unstage_s2`/`s2_line` the fj1/fj3 guards no longer see the position or count of §16 lines; the count ("three on `create V`") has no test (observed 3 here).
- N2 toolkit `45-mr.md` ending (a): "the next epoch e' whose boundary the tip has not reached" drops §16's "above <B>" (the same while Δ > 0).
- N3 toolkit `45-mr.md` *The epoch move*: "When a member has a reminder boundary" should say member (E, 0), slot 0 at the block's epoch.
- N4 `create V` one block below B: "(estimated between 2027-09-25 and 2027-09-25)", a one-day band printed as a range (existing `band_text`, now reached through the new line).

Previous-round count: not a re-review; 0 of these came from a prior fix round of this reviewer. The STOP-2 Q2 hunk was authored by the architect agent (model and effort not stated in its report).

C / I / M / N: 0 / 0 / 5 / 4
