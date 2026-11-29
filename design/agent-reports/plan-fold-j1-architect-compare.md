# J1 build plan: comparison of the two architect reports (Opus, Fable)

Inputs: `plan-fold-j1-architect-opus.md`, `plan-fold-j1-architect-fable.md`,
`plan-fold-j1-author.md` (J1-PLAN-OPEN Q1-Q14), `plan-fold-j1-horizon-recon.md`.
Worktree `/scratch/code/shibboleth/mr-plan-fold-j1`, head `93e81403`. Nothing
else edited; one temporary probe (below) was deleted and `all.rs` restored.

**Outcome:** 2 rows need an owner ruling (Q8; the addendum-horizon gap, which
the owner is already ruling). Every other difference is settled by evidence
(14 FYI rows). Two findings correct the reports:

- **Opus's Q8 figure is backwards.** Under option B, a wrong seed with letter
  P gets through about **1 time in 16**, not 15 in 16. The child-letter check
  (`history.rs:455`) refuses the other 15. Probe: 320 wrong seeds of the
  parent's letter against a card with no fingerprint and no key at the hot
  seat gave 15 `Unconfirmed` (these get through under B) and 305 `Disproved`.
- **Fable's Q3 addendum row cannot run under today's rule.** A's block
  `wsh(multi(2,@0,@3))` (plan L11351) has no epoch axis. `check_header_flags`
  (`card.rs:1266-1271`) refuses a horizon on such a card, and the plan does
  not touch it (`grep -c check_header_flags` on the plan gives 0).

## Table

| Q | Opus | Fable | evidence | verdict | label |
|---|---|---|---|---|---|
| Q1 | A. FOLLOWUPS Status line `` `resolved` (branch `plan/fold-j1`) `` | A, the same option. Its Status line is worded so it does not match step 0's grep. It also fixes the stale `q1-answered` reference (L334) and the `$Q1` sentence (L1054) | Step 0 (plan L889) expects `grep -c '^- \*\*Status:\*\* `resolved` (branch `plan/fold-j1`' FOLLOWUPS` = `1`. It already matches FOLLOWUPS L3324. Opus's line would make it `2`, and the build would stop at step 0. `grep -n q1-answered` finds one hit (L334) and nothing defines it | take Fable (the option itself stays the owner's) | FYI |
| Q2 | A | A, plus it updates the "open question Q2" sentence at L32-33 | L33 holds that sentence | take superset (Fable) | FYI |
| Q3 fixture / rows | Fixture **NT**. A's block on NT gets an epoch axis. New refusal `chain_text::addendum_horizon_no_axis` for an addendum with no axis (A-4 item 10). Files FOLLOWUPS `mr-fold-j1-addendum-horizon-epoch-axis` | Fixture **NE**. Row: "A's command with `--addendum-to NE`: horizon 20", with A's block unchanged. Gap not seen | `grep -cw` over the plan / TRACE / `crates/*/tests`: NH 3/0/0 (taken by K-C2 and L5635); NT 0/0/0; NE 0/0/0. A's block has no epoch axis, so Fable's addendum leg fails decode (see above). Every TRACE string Opus replaces occurs exactly once | Either name is free; take **Opus** (only Opus's rows can run under today's rule). Which text applies depends on the horizon ruling (next row) | FYI |
| Horizon gap | Keep the refusal: a clean `create` refusal now, with a FOLLOWUPS must-decide | Not seen | Recon §2: spec L11319-11326 against L20395-20396. An addendum must repeat the parent's horizon and must also have an epoch axis of its own. The spec does not resolve this | owner is ruling separately (keep the refusal / exempt addenda / also allow first cards with no axis) | **NEEDS OWNER RULING** |
| Q4 | "A, extended". New `RemintChain`. Names chain inputs by digest. Drops every input the card's kind refuses: `--seat-map`; `--horizon` on an addendum or carry-over; the bundle item; " with `--hot @j`"; axis, slot, `--preset none`, own-wallet and rounds. Prints `--room` exactly on a room successor. Skips per-seat lines for unused parent seats (`seat_sources`). A leg on `fj1_kit_room_line_at53_at54` | "A, made exact". Chain flags, `--word1` letters, no `--seat-map`, `--room` unfiltered, a later-card horizon clause. "Nothing else" changes: the hot item and bundle item print as today. New row `fj1_kit_remint_note_later_card` | Clap conflicts (plan edit A1, L3149+): `--supersedes` conflicts with `hot`, `bundle_account`, `bundle_card`, `seat_map`. `--addendum-to` conflicts with `horizon`, `room`, `hot`, `bundle_*`. `remint_note` prints the bundle item from the card (`kits.rs:3800-3816`), so it would print on R of NT/NE. It prints " with `--hot @j`" (`kits.rs:3818-3823`). Spec L20593-20600 refuses a carry-over's shape and field flags. `seat_sources` (`kits.rs:3951-3982`) prints a line for every seat, unused parent seats included, and Q5=B refuses a key there. `room` is a no-op difference: `--room` parses only with `--supersedes` and marks a room successor | take **Opus**. Fable's note still prints flags that clap rejects as conflicts on a successor | FYI |
| Q5 | B, **exit 1** (`Failure::fail`). A leg on `fj1_add_chain_checks_on_new_card` | B, **exit 2** (usage). Adds the site to `m12_fold_usage_error_closed_list`. New row | Spec §7 *Input and output* (L26022-26050) defines usage errors as "a closed list … Any other refused argument … is a refusal and exits 1". The J1 spec puts each chain-run usage error on that list one by one (e.g. L20673 `--replace`). It says nothing about this case. The nearest code path, `--keys @9` with no such placeholder, is `Failure::fail`, exit 1 (`create.rs:546-549`) | take **Opus** (both pick B over the author's A) | FYI |
| Q6 | B. Substitutes in `free_list`'s doc. List = all 16 letters. Says "no row reaches it". Extends to `at15_hot_parent` | B. Substitutes at H4 item 5's AT80 caller. List = letters of `i.named`. **New row** `fj1_hot_at80_seatless_no_free_letter`, on the chain from TRACE L6286 | TRACE L6286 already builds an all-16-letter chain, so a row can reach the case and Opus's "no row" is wrong. If the run's own `--seeds`/`--word1` take the last fresh letters, `i.named` lacks them and Fable's list is short (Opus's reason). `at15_hot_parent` (plan L12296) takes `&[u8]` and calls `at16_list` itself, and TRACE L6286 pins "never AT15's second form" when no letter is free, so Opus's extension does nothing | take **Fable**, with Opus's list (all 16 letters) | FYI |
| Q7 | C. Field docs for `p_seat`/`p_new`. Excludes the hot seat from `S_P` | C. New item H0 with the computation, plus FOLLOWUPS / §3.3 bookkeeping | Same rule. Fable leaves out "hot seat excluded". The hot seat's letter is the child's letter (`history.rs:240`), which can equal `<P>` by chance | take **Fable**, adding Opus's "(the hot seat excluded)" | FYI |
| Q8 | **A**. Premise corrected (HS confirms). Leg on `fj1_hot_at81_then_room_keeps_child`. Hint filed as a deferred minor. Claims B lets a wrong seed of letter P through "15 times in 16". FOLLOWUPS tier `v0.1-polish` | **B**. The `--supersedes` card counts as confirmed. Fixture HSP, new row, codec edit H2a | Both correct the premise the same way (`history.rs:484-489`). Probe: under B a wrong seed of letter P gets through **1 in 16** (15/320 measured), so Opus's figure is inverted but the direction holds: B adds a silent wrong-result path, A does not. `v0.1-polish` is not a valid tier (FOLLOWUPS L17). Fable's H2a FIND occurs once (`history.rs:1344`) | owner's call (see below) | **NEEDS OWNER RULING** |
| Q9 | A. Plan cells use `kit_values(&S.create, "carol"/"alice")` | A. Same TRACE edits as R39/R40. Plan cell uses `sheet_values(…)` | `kit_values` and `kit_notes` exist (plan L5645, L5666). `sheet_values` occurs nowhere. Each TRACE FIND occurs once | take Fable's R39/R40 blocks for TRACE and Opus's (d) for the plan cells | FYI |
| Q10 | A. Step-8 cell gives (0,0) = 4 and 2 and (1,0) from `chain_layout` | A. Edit R45. Step-8 cell gives only A's (0,0) = 4 | The row compares the (0,0) address of both A's shape 0 and N's shape 1. FIND occurs once | take Fable R45 (TRACE) and Opus (c) (plan cell) | FYI |
| Q11 | A, marker only | A, plus a C8 comment and FOLLOWUPS `mr-fold-j1-plan-decided-gaps` | — | take superset (Fable), with its gap lines edited to the merged picks | FYI |
| Q12 | as stated, marker only | as stated, plus replaces "(Stop Q12)" at L2159 | `grep -n '(Stop Q12)'` finds L2159 | take superset (Fable) | FYI |
| Q13 | A. Keeps "exactly" and states the one substitution | A. Drops "exactly" | Both FINDs occur once. Fable's text weakens the row | take **Opus**'s text in Fable's R46 block form | FYI |
| Q14 | A **and AT84** (same hole: AT84's "add `--replace @<h>` for a new child" leads to the same H-K run). TRACE row `fj1_hot_at84_then_each_remedy` too | A (AT85 only). Smaller spec FINDs. `at85_*` take `p: char`. FOLLOWUPS entry r2 (L3207) | Fable's two AT85 FINDs plus Opus's AT84 FIND each occur once. With all three applied to a scratch spec: `trace-quote-check --spec` gives `0 new, 199 allowlisted; 0 stale; 0 unparsed`. TRACE `when the hot device was lost or stolen); or drop` occurs 1 time. r2 M-7 sits in `mr-fold-j1-spec-r2-deferred-minors`, not r1 as Opus guessed | take superset (Fable + Opus's AT84 parts). The owner's Q14 answer then reads "A, with AT84" | FYI |
| Counts | "No count changes" (legs only). Does not update step 1.3's "applied 24 edit(s) of step R", although its own TRACE edits are new R edits | 189→193, Total 3,054→3,247, P 62→65, O 73→74, A/H/K +1/+2/+1, R count 24→40 | Fable's arithmetic is right: 3054+193 = 3247; `[11,65,5,74,12,2,24]` sums to 193; 24+16 = 40. **Fable misses two sites:** L579 ("188 rows after step 1's edits") and L1118 ("3054 → **3243**"). TRACE today: 187 FJ1 rows (`grep -cE` of step 1.6's pattern), Total `3054` (L6903). The merged set below adds **1** row (Q6) under Q8=A, or **2** under Q8=B | recompute with the merge rule below | FYI |

## NEEDS OWNER RULING

**Q8: a room successor keeping its hot child when the card it replaces cannot vouch for that child.**
This happens only when the old card was made without fingerprints and stores no key at the hot seat, a rare setup.
- **A (Opus):** `mr` refuses and stops. The refusal tells you to pass `--sibling-keys`, which does not work in this situation. A dead end, but nothing wrong is ever written.
- **B (Fable):** `mr` treats the old card as proof and goes ahead. If you give the wrong seed with the same letter (for example the "E" seed of another set), about 1 time in 16 it is accepted, and the new card's hot seat silently gets a key from the wrong seed.

Recommendation: **A**. The project's rules rank a silent wrong result above a misleading refusal. Separately, decide whether the bad `--sibling-keys` hint is fixed in J1 (a new text) or deferred as Opus files it.

**Addendum-horizon gap** (the owner is ruling separately; this comparison does not decide it).
The spec says an addendum copies its parent's horizon. It also says a card with a horizon must have an epoch axis of its own. So adding a person with a plain multisig to a card that has a horizon is impossible today.
- Opus refuses it cleanly and files the question.
- Fable's row assumes it works.

Recommendation: none here. The Q3 merge below branches on the ruling.

## Merge instructions (for the fold author)

General:
- Every TRACE change is an R-step edit block in §8.3, in `scripts/plan-edits.py`'s grammar (Fable's form).
- Number new blocks with free ids (free today: R10-R20, R26-R30, R37-R40, R45+).
- After the fold, set step 1.3's "applied N edit(s) of step R" (L1057) to `grep -cE '^#### Edit R[0-9]+' design/PLAN_build_fold-j1.md`.
- Never hand-count rows. After the fold, run step 1.6's script and §4.2's filter command on a scratch apply. Paste the printed values into L579, L1094, L1100, L1106, L1118, L1119, L1144, L1176, L6921, L6928, L6961 and L8057-8060.
- Each marker goes on the line after the question's `<!-- J1-PLAN-OPEN Qn -->`, so step 0's count is `14`.
- No FOLLOWUPS Status line written by this fold may begin `` `resolved` (branch `plan/fold-j1` ``. Step 0 expects that count to stay `1`.

Per question:

1. **Q1.** Use Fable § "Q1", "Exact text (option A)", all four parts (marker, L332-334, L1054-1055, FOLLOWUPS disposition and Status). If the owner picks B: use Opus § "Q1" "Exact text: option B", with Fable's `$Q1` sentence reading `Y` and Fable's Status wording.
2. **Q2.** Use Fable § "Q2" (marker, plus the L32-33 edit).
3. **Q3.** Branch on the horizon ruling:
   - **Keep the refusal:** use Opus § "Q3" (a)-(g). (b) goes into edit R1 after `pub fn n()`. (c) and (d) become two R blocks with Opus's replacement texts. (e) and (f) as given. In (g), set the disposition to the owner's ruling, with a Status that avoids the step-0 pattern.
   - **Exempt addenda, or allow first cards without an axis:** neither report has the codec or spec text. Stop and ask for the spec change. Rename Fable's NE to NT if Fable's R37/R38 are used.
4. **Q4.** Use Opus § "Q4" (a)-(d).
   - (b): insert before "**K.5 order of work**" (plan L5606) as **K.5**. Renumber the existing item to **K.6 order of work**, and in it change "write K.4" to "write K.4 and K.5".
   - (d) becomes an R block.
   - Do not take Fable's K.6, `chain_letters`, `later` or row `fj1_kit_remint_note_later_card`.
5. **Q5.** Use Opus § "Q5" (a)-(d). (d) becomes an R block. Do not add to `m12_fold_usage_error_closed_list`.
6. **Q6.** Use Fable § "Q6" (marker, H item 5 bullet, `free_list` doc, R43 doc, R52 row, §4.3 line, step H table line, L4198 and FOLLOWUPS M-2 appends).
   - One edit: in the bullet, replace "`used` = the letters of `i.named`, ascending" with "`used` = every letter A to P (`(0..16).collect::<Vec<u8>>()`): no letter is fresh, so the chain's cards and this run's `--seeds`/`--word1` name all 16".
   - Do not take Opus's `free_list` replacement or its `at15_hot_parent` extension.
7. **Q7.** Use Fable § "Q7".
   - Insert H0 right before "**H1. Texts.**" (plan L3794), so the items read H0, H1, H2.
   - In H0, change "every card seat of the predecessor whose letter is `<P>`" to "every card seat of the predecessor whose letter is `<P>`, the hot seat excluded".
8. **Q8.**
   - **A:** use Opus § "Q8" (a)-(d). In (a), change "(a wrong seed of letter `<P>` would then pass 15 times in 16)" to "(a wrong seed of letter `<P>` would then pass about 1 time in 16, when its child's letter matches by chance)". In (d), change the tier `v0.1-polish` to `v0.1-nice-to-have`. (c) becomes an R block.
   - **B:** use Fable § "Q8" in full (H2 append, H2a, R11, R53, §4.3 line, step H table line, §3.2 premise fix). That adds one row.
9. **Q9.** Use Fable's R39 and R40 blocks for TRACE, and Opus § "Q9" (d) for the plan cells at L4553 and L5366. Marker `A`.
10. **Q10.** Use Fable's R45 block for TRACE and Opus § "Q10" (c) for the plan cell at L5371. Marker `A`.
11. **Q11.** Use Fable § "Q11" (marker, C8 comment, FOLLOWUPS `mr-fold-j1-plan-decided-gaps`). Edit the entry's lines to the merged picks:
    - Q4: "names the chain inputs by digest and none its kind refuses; unused parent seats get no per-seat line".
    - Q5: "refused, exit 1 (a refusal, not on §7's closed list)".
    - Q6: "the list is every letter A to P".
    - Q7: add "the hot seat excluded".
    - Q8: per the ruling.
12. **Q12.** Use Fable § "Q12" (marker, L2159 edit, the gap line).
13. **Q13.** Use Fable's R46 block with Opus § "Q13" (b)'s replacement text, which keeps "exactly". Marker `A`.
14. **Q14.** Use Fable § "Q14": the spec FINDs, `at85_own`/`at85_below` with `p: char`, the L3948-3949 calls, R47-R50, and the §3.3, §3.4, L4208 and FOLLOWUPS r2 M-7 edits. Add from Opus § "Q14":
    - (c), the spec AT84 edit;
    - `at84` from (d), with `p: char` in place of `&str`, called as `at84(h, letter_char(P))` in H4 item 1;
    - the AT84 half of (e) as one more R block.
    - Marker `A, with AT84`. Add "and AT84" to Fable's §3.3, §3.4 and FOLLOWUPS texts.
15. **Counts (merged set).** One new row: Q6's `fj1_hot_at80_seatless_no_free_letter` (kind P, home H). Two if Q8=B (Fable's row: P, H).
    - With Q8=A: FJ1 190; Total 3,054→3,244; `add = [11, 63, 5, 73, 12, 2, 24]`; section rows 187→188; L579 "189 rows after step 1's edits"; H 20→21.
    - Confirm every number with the scripts above.

## Commands run

- `grep -cw {NH,NT,NE,HSP}` over the plan, TRACE and `crates/*/tests`.
- `grep -n q1-answered`, and the step-0 status grep against FOLLOWUPS.
- `grep -cE '^#### Edit R[0-9]+'` (24 blocks; ids R1-R9, R21-R25, R31-R36, R41-R44).
- `grep -nE '\b189\b|3243|3,243'` over the plan (count sites).
- Step 1.6's FJ1 row grep on TRACE (187).
- Python `str.count` for every TRACE FIND both reports use (each 1).
- Spec FIND counts for both Q14 versions (each 1), then `python3 scripts/trace-quote-check.py --spec <scratch copy>` with Fable's AT85 and Opus's AT84 applied (0 new).
- Read: `card.rs:1266-1272`, `create.rs:543-551` and `4325-4450`, `kits.rs:3664-3890` and `3951-3982`, `history.rs:447-494` and `1330-1350`, plan edit A1, spec L20396-20440, L20578-20602, L20669-20676, L20895-20915 and L26022-26050.
- Probe (`crates/mr-codec/tests/zz_cmp_probe.rs` plus an `all.rs` line, run with `cargo nextest run --locked -p mr-codec -E 'test(/zz_cmp_probe::/)'`, then deleted and `git checkout` of `all.rs`). Output: `wrong seeds of letter 0: 320; Unconfirmed (passes under B) 15; Disproved 305; Confirmed 0`.
