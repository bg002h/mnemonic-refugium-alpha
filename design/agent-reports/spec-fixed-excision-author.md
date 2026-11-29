# Spec author: FIXED excision and the W-LOUD refusal without override (W54, W70)

Brief: `coordinator/briefs/spec-fixed-excision-author.md`. Worktree
`/scratch/code/shibboleth/mr-fixed-excision-spec`, branch `spec/fixed-excision`,
base origin/master 5ed5b66f. Draft PR #142. The artifact is complete and ready
for review. The author STOPPED once, on Q1-Q3 (history below); the coordinator's
rulings closed those points.

## Rulings applied (coordinator, after the STOP)

- Q1: the fixtures of QGF and QGFH become `alice=creator:H`.
- Q2: the bare-creator rows move to RG1, RG1A and RG3B. QSGF, QSGA and QOHA are deleted.
- Q3: the off-`--root` clause stays.
- Remedy words: "when `--root` or `--root-letters` lets <X> regrow a spending path of every refuge".

## Commits (5ed5b66f..head)

- 3fffb02c: `SPEC_refugium_mr1.md` body. FIXED is excised from §5c, §5f, §7 and §7a, with the texts back word for word to 8b41e843.
  - W-LOUD refuses with exit 1 and has no override.
  - The removed flag exits 2 with "unexpected argument at position <p> (not echoed)".
  - The §11.2 help lines and synopsis are updated, and void markers are added at §11.2 and §14.
- 709ea027: the codec API spec and the plan-analysis spec lose FIXED and the override.
- a4a62846: errata E67.
- f0b4f95f, ed861a6e: TRACE.
  - The 14 `w14s2_fixed_*` rows are dropped.
  - The 7 rows named in the brief are restored verbatim from 8b41e843. jf4_22 shares a line with them, so 8 rows came back.
  - The W54 rows are requoted, and the Q1/Q2 rows are re-fixtured.
- ad2ed7d7: the STOPPED report (superseded by this one).
- 2cda857d: the bare-creator remedies name the roots, plus a Q3 scope note. E67 now carries PR 142.
- a19cca1f: §15, "FIXED excision and the creator-cannot-spend refusal (W54, W70)", with a 13-item Build impact list.
- e2f9f450: FOLLOWUPS.
  - FIXED voids.
  - Gift closures.
  - `fixed-excision-build-impact` at L6741: 13 per-item `owed-to-build` lines plus the entry Status `owed-to-build`. The owner is the FIXED-excision build.
- 1091e05e: TRACE requote, `w14s2_role_creator_other_token`'s remedy (E67 item 5).
- be8622df: WORDING_REVIEW gets the new wordings: the why line, the three remedies, the exit-2 line and M5. W14S2-W27, W32 and GX-W4 are retired.
- 8928911c: TRACE fixes.
  - The DESTINATION text of `fj3_member_renumbered_shape_paths` is reverted. It was my own slip at TRACE 7052.
  - FIXED is dropped from `w14s2_plan_comparison_basis` (TRACE 7845).
- c65fea26: §15's TRACE count is 42, and it names the reverted and requoted rows.

## Machine checks (head before this report commit: c65fea26)

### Quote check

`python3 scripts/trace-quote-check.py` exited 0:

> 4381 rows with a Quote column: 3754 quote spec text, 627 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed

`python3 scripts/test_trace_quote_check.py`: "Ran 22 tests", OK.

### Runs check

`python3 scripts/trace-runs-check.py` exited 0:

> 830 printed-command rows (listed "printed"): 214 run a printed command, 615 run nothing printed, 1 name a test not found; 616 misses: 0 new, 616 allowlisted; 0 stale allowlist entries; 56 rows listed "not printed"; 0 stale rows entries; advisory check: 871 rows flagged (142 by their quote, 262 by a run note, 457 by a hint, 551 by their test), 0 not listed; 0 unparsed

The "1 name a test not found" was already there at the base. The script's tests: 65, OK. The 14 stale `w14s2_fixed_*` lines are gone from `scripts/trace-runs-rows.txt`. That file is a rows list, not an allowlist.

### Allowlists

`git diff --quiet 5ed5b66f -- scripts/trace-quote-allowlist.txt scripts/trace-runs-allowlist.txt` returned rc 0. **No allowlist entry was added.**

### Cite resolution

The resolver (scratch `tools/cites.py`, path handling fixed during this task) ran over the 747 added diff lines: "183 cites, 0 bad", exit 0. It checks that each `path@rev:Lx-y` file exists at that rev and that the lines are in range.

### Residue: `git grep -c -w -i -E 'fixed|eternal'`

| File | Hits | Classification |
|---|---|---|
| FOLLOWUPS.md | 372 | see the FOLLOWUPS breakdown below |
| SPEC_ERRATA_mr_v0_1.md | 66 | errata history, including E62, E63 and E67 |
| SPEC_mr_codec_api.md | 1 | L529, E67's void note |
| SPEC_refugium_mr1.md | 144 | see the spec breakdown below |
| SPEC_w14_stage2_fixed_advice.md | 53 | a void document, deliberately not edited (E67 item 8) |
| SPEC_w14_stage2_plan_analysis.md | 4 | L14, 18, 20 and 23: E67's note and the baseline history |
| TRACE_mr_v0_1.md | 40 | see the TRACE breakdown below |

SPEC_refugium_mr1.md:
- About 84 hits below L34900 are ordinary English ("fixed order", "a fixed …").
- §11.2's and §14's hits sit under the void markers.
- §15's hits are the errata text.
- L27711 is the E62/E67 void reference.

TRACE:
- Ordinary English, in unrelated rows: L979, 980, 992, 1729, 2238, 2360, 2709, 2819, 3083, 3427, 3442, 3668, 3707, 3978, 4109, 4257, 4367, 4549, 4681, 6632, 9595, 9879, 10280, 10325, 10439, 11667, 11784, 11806, 11834, 12023, 12492, 12857, 12971, 13663 and 13674.
- 7769 is the live row for the new "a `fixed` line is not a block key" refusal.
- 7593 is a history header that cites the old title.
- 7657 is a fixture note.
- 7921 and 7926 are history notes.

FOLLOWUPS:
- Before L6000, every hit is ordinary English in untouched base entries.
- From L6000 on, every reference to the FIXED feature in an open, owed-to-build or deferred-minor entry carries an E67 void note. Those are at L6016 (items 4, 5, 6 and 10), L6057, L6227, L6256/6263, L6317, L6349, L6364, L6377, L6420/6424, L6440, L6448/6459, L6473-6495, L6504/6506, L6543/6549/6564, L6669/6690/6732 and L6739 (closed).
- Ordinary English in this range: L6005, 6089, 6118, 6135, 6179, 6197, 6205, 6230, 6246, 6259, 6261, 6276, 6301, 6333, 6445, 6516 and 6530.
- L6685, 6688, 6727, 6730, 6734 and 6736 are titles or quotes of void or closed entries.
- From L6741 on is this PR's entry.

### Residue: `git grep -F accept-creator-cannot-spend`

| File | Hits | Classification |
|---|---|---|
| SPEC_refugium_mr1.md | 15 | see below |
| TRACE | 8 | every one an exit-2 row or a removed-flag row: L7750, 7751, 7752, 7759, 7760, 7761, 7793 and 7795 |
| FOLLOWUPS | 9 | void or closed history, the GUI-spec bullet at L6063, and this PR's item (1) at L6745 |
| ERRATA | 4 | errata |
| SPEC_w14_stage2_fixed_advice.md | 1 | void document |

SPEC_refugium_mr1.md:
- L16125 is the live exit-2 sentence.
- L35041-35487 are the §11-§13 history sections, plus §11.2's note at L35114-35115.
- L36353, 36389 and 36473 are in §14, under its void marker.
- L36608 and later are in §15.

### What these checks do not cover

- The quote check proves that a quote is present in the spec, not that the row means what the spec means.
- cites.py checks that a cited range exists, not that the cited lines say what the prose claims.
- The residue greps are lexical. My classification of each hit is judgement, not machine output.
- This is a spec-only PR, so no build and no tests ran. The code still implements FIXED. CI's FIXED steps in `.github/` (owned by the build, §15 item 8) and the TRACE rows of §15 item 13 stay red against this spec until the build lands.

## History: the W54 measurement behind the STOP

A scratch tree measured what W54 alone breaks. It was at 5ed5b66f, with a FIXED revert and a W54 plant in `kits.rs`, and ran the full nextest suite once. The plant added 39 failures to the revert's 58 (97 in total) and removed none. Those 39 are §15 item 10's re-fixtured tests. The plant does not model exit 2 for the removed flag, so the flag rows take exit 2 from the architect's M6, not from that run.

## Routine calls made (for the reviewer)

- **Exit-2 text.** <p> is the flag's 1-based argv index (M6).
- **Errata scope.** E67 voids the FIXED half of E62 item 5 and the flag half of E62 item 4. It supersedes E63 item 4, voids E63 item 5, and turns E63 item 6's renames into deletions.
- **QMSF.** It is re-fixtured as M10: QMS without `fixed`, with `--role alice=creator:A,H --role bob=cosigner:H`. Measured: exit 0, set id 85a1f858a1609aec. QMS itself becomes the W-LOUD fixture.
- **"Masked."** Reading the brief's word "masked" as "reverted to the pre-FIXED text" is my interpretation.
- **advice_runs.** §15 item 9 lists 6 more tests next to the 29 text-reverted tests. Those 6 depend on the advice_runs helper.
- **Historical artifacts.** The FIXED spec, plan, FIX, tsv and json are void and not edited (E67 item 8). The plan-inventory json stays void.
- **Self-fixes:**
  - TRACE 7744 was requoted.
  - The FX-W3 cite was corrected.
  - TRACE 7052 and 7845 were fixed (8928911c).

## Points for the coordinator (not graded by me)

**Open questions:**
- **WORDING_REVIEW retirements are undecided.** Should W14S2-W4, W5, W12, W21, W22, W53, GX-W1 and GX-W2 also be retired? Only the three names in E67 item 8 are marked (W27, W32, GX-W4).
- **Ownership of the ETERNAL rollover concern.** FOLLOWUPS L6507/6509 is an s1 design concern, "may be a latent Important". It is owned by "the next spec PR that touches ETERNAL rollover or `mr current` advice". Item 3 of PR 142 reverts those advice texts, so PR 142 may be that owner. Decide or grade.
- **L6256 M-1.** The spec says "Every refusal below names its override flag". W-LOUD now has no override, which adds another exception to that sentence.
- **OQ1 (the architect's).** The brief quotes no likelihood test, so the architect graded the 8(c) finding by the severity definitions alone. The architect's ruling assigns this to the coordinator.

**Housekeeping:**
- **Stale script.** `plan-gift-excision-gate.sh` is stale history (Minor).
- **Old-title cites.** W14S2-W23..26 and TRACE 7593 cite the old *Refuge names and FIXED* title as history.
- **Historical remedy wording.** L35352 still holds the old remedy wording in a history section (Minor).
- **Pre-existing typos.** The base already has "inbbd8b2ed" and "in0cb30a62". They are untouched.
- **FOLLOWUPS append.** origin/master 6665e4cb appends to FOLLOWUPS, so this PR's entry ends up mid-file after a rebase.
- **Recon count.** The recon's FOLLOWUPS count differs from what I found. The per-line classification above is the measured one.

**Owned by the build or others:**
- **Build-owned.** §14 item 9 and `w14s2-fixed-inventory.py` (inventory 110 -> 95 records, §15 items 7 and 10), the r5 creator letter (fj1_common L1678) and the duplicate G in p13s.
- **Closed gift line.** `gift-excision-plan-r3-i1` is closed via b96908ba/caeb8ab1.
- **Memory.** The memory file `w14-fixed-migration-advice.md` needs "superseded by W70".
- **Brian's call.** The FIXED halves of MD6 (a), D1 and D6 (W70).
- **Worktrees for the coordinator to remove.** `/scratch/code/shibboleth/mr-fixed-excision-measure` and the architect's `/scratch/code/shibboleth/arch-fixed-probe`.

Counts: 0 Critical, 0 Important, 2 Minor noted (stale gate script; L35352 historical remedy wording), 0 Nit; 4 open points for the coordinator (WORDING_REVIEW retirements, ETERNAL-rollover ownership, L6256 M-1, the architect's OQ1).
