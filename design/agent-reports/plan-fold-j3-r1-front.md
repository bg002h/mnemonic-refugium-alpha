r1-front: 0C/1I/5M/5N

# J3 build plan review r1, slice `front`

Plan `design/PLAN_build_fold-j3.md` at `ad0b5ec8` (base `1ae6382c`): §1-§4
(1-907), §6-§7 (14149-14255), §8.1 (14256-15066), and the PR's non-plan
diff (SPEC, TRACE, FOLLOWUPS, WORDING_REVIEW). Reviewer: Opus.

## Progress
- Done: §1-§4, §6-§7, §8.1 read in full; SPEC, TRACE, FOLLOWUPS and
  WORDING_REVIEW diffs read in full; deferred-minor re-grade; the probes
  below. No worktree was needed (every probe ran read-only on the plan
  head or read the earlier replays' logs).

## Machine checks run (beyond the fold's replay)
- §4.3's table: 199 rows (186 `fj3_` + 13 rewritten), no duplicates; it
  equals TRACE's 186 FJ3 rows both ways; base TRACE had 110 FJ3 rows, so
  110 + 1 + 1 + 74 = 186 holds; D16 lists 74 distinct names, all in TRACE.
- Row files against the built-A replay tree (`mr-j3-replay`): every row
  sits in the file §4.3 names (the four answers-fold rows are new; the
  `m10a_kitnote_placement_order` row is in `crates/mr-codec/tests/`).
- Step 0's every grep, the `ANSWERED` count (`9`), `mk 0.13.0`, and
  `plan-edits --step E --check` (19 apply) print as expected on `ad0b5ec8`.
- Quote check on the head: `4138 … 192 rows … (194 pieces: 0 new, 194
  allowlisted); 0 stale`, as §3.4 says. Built-A replay logs show step 1's E
  edits make it 187 / 189, which every GREEN step's own expected line gives.
- Step 1.4's arithmetic: 3329 + 186 = 3515; the column deltas
  [0,47,3,123,9,1,3] sum to 186 and give the new columns stated.
- RED and P counts: 4012 + 186 = 4198; 3999 + 199 = 4198; S0 + 1 = 36;
  P 4198 + 2 un-ignored = 4200, 35 + 1 - 2 = 34 skipped.
- `fj3_common`: `DATE` 2030-03-17 is T's UTC date; NT's 1,950,000,000 is
  2031-10-17; NR's `older(4194979)` is 675 × 512 s (4 days); GT's
  `older(4255054)` is 60,750 × 512 s (360 days); `seed_a` builds seed A
  exactly as `root_fixtures::own_seed` does (letter A, top nibble 0), with
  the new label.
- `--sibling`'s value parser in step V is `CardString { mr1_only: true,
  md1: false }` (plan L4035), and the current `CardString` (common.rs
  L1069) accepts only `mr1` for that setting.

## Create-input table (commands front prints)
| Command | Where | Status |
|---|---|---|
| step 0's git, cargo, grep, `plan-edits --check`, `mk --version` | §5 step 0 | ran on the head (above); replay ran the rest |
| step 1's `touch`, `plan-edits --step D/R/E`, capture `nextest --run-ignored only`, count script, RED gate, commit | §5 step 1 | replay ran all; counts verified above |
| §4.2 filter script, §5 checker script | §4.2, §5 | regexes match all 199 rows (above) |
| fixtures RV, NA, NS, OD, OM, AY (D6), and TRACE's NB, BO, NAB, NT, NR, GT, GW, SK, RVR, OL, SB `mr create` commands | §8.1, TRACE | run by the replay's fixtures; `create_output` adds `--network testnet`, `--no-other-cards-on-these-paths` (unless `--sibling`) and the tip, as TRACE writes |
| procedure 7's `mr member CARD … --for-spend …` (Q3 B text) | SPEC diff | run by `fj3_proc_page_heir_chain` (K = 0, K = 1, RV) |
| AT47 line 2a "run this again with each such card as `--sibling`" | SPEC diff (Q7) | run for an mr1 card by `fj3_at47_sibling_letter`; **fails for an md1 card** (I-1) |
| destination rule (a)/(b) "take it with `mr address` on …" | SPEC diff (Q9) | not full commands; (b)'s `--kits-updated` gap is r2 M-6 (Minor, fails closed) |

## Findings

### I-1 [fold-open] AT47 line 2a sends an md1 sibling to a flag that refuses it
- **Where:** `design/SPEC_refugium_mr1.md` L23700-23705 (§5f *AT47*, line
  2a, b0a852a6) and its copies (`lost_text::AT47_SIBLING_HINT`, WORDING_REVIEW
  J3-W138, TRACE `fj3_at47_sibling_hint`'s quote, step T's manual copy).
- **Failure:** line 2a says "if you have another card on these origin
  paths (one the command below takes as `--sibling`), run this again with
  each such card as `--sibling`". The command below is `create`, whose
  `--sibling` takes `<mr1|md1>` (SPEC L26557; §5d *What "…" stands for*:
  "`--sibling` with each card of the owner's on these origin paths"). So an
  md1 card is "such a card". The verb's `--sibling` is `CardString {
  mr1_only: true, md1: false }` (plan L4035), and the spec's own
  *`--sibling`* paragraph says "an md1 card names no letter and goes to
  `create` only". So a holder with an md1 card on these paths does what the
  printed line says and gets exit 2, "a card argument is not an mr1
  string". It fails closed, and the letters were already right, since md1
  names no letter. But it is a printed instruction that fails as printed,
  and it needs only one condition (an md1 card on the same origin paths,
  which the toolkit's md1 cards make ordinary). That fails likelihood
  tests (2) and (3), so it is Important. No row gives an md1 `--sibling`.
- **Fix (spec text, then each copy, as the Q7 fold placed them):** line 2a
  becomes: "these letters leave out only what the cards given to this run
  name: if you have another mr1 card on these origin paths (one the
  command below takes as `--sibling`), run this again with each such mr1
  card as `--sibling` before you make any seed; an md1 card names no
  letter: give it to the command below only". Re-pin
  `fj3_at47_sibling_hint`'s quote and every AT47 row that writes line 2a
  in full, J3-W138, and T's manual copy. Add a leg to
  `fj3_flag_sibling_values`: N, `ms1@2 --held @0 --sibling <an md1
  string>` exits 2 with "a card argument is not an mr1 string". That pins
  the refusal the new text points away from.

### Minor (one line each)
- M-1 [fold-open] FOLLOWUPS `mr-fold-j3-cross-verb-local-seat-audit` has
  **Status** `owed-to-build`, but step 11's B1-B19 edit only
  `mr-fold-j3-build`. The entry stays `owed-to-build` after the build.
  Close it in step 11, or make its status point at (14)'s line.
- M-2 [fold-open] That entry's **Disposition** still lists "2 kept
  (`member`'s `script:` line …)". Q3 B now maps the `script:` line (Build
  impact (13)/(14), row leg 1), so the 46-reader tally is stale.
- M-3 [author] §6 sends stop-and-ask notes to `status/mr-fold-j3-build.md`
  of `/scratch/code/shibboleth/refugium-coordinator`. The directory is
  `…/refugium-coordinator/coordinator/status/`, which holds `README.md`,
  and `…/refugium-coordinator/status/` does not exist. Haiku may write the
  note to a new wrong directory. This repeats J2 plan §6's wording.
- M-4 [author] §4.1 says "Every row names the mutation it kills". These
  §4.3 Kills cells name no mutation of their own rule, and §7's gap list
  does not list them: `fj3_flag_destroyed_one_value`,
  `fj3_addendum_needs_base`, `fj3_at47_hn_text`, `fj3_retired_hot_warning`,
  `fj3_at46_both_kinds_order`. Each pins literals and fails at RED; the
  gap is in the record, not in the rows.
- M-5 [author] Step 1.5's block runs `git commit -F
  target/gate/red-msg.txt` before the prose that says to write that file.
  A Haiku run of the block as given fails at the commit, which fails
  closed. Move "written with your file-editing tool" before the block, or
  split the block.

### Nit (one line each)
- N-1 [author] §5's shared expected text gives the quote line as `192 …
  (194 pieces …)`, and its `sed 's/.*; 192/192/'` only trims that form.
  After step 1 every GREEN step prints and expects `4138 … 187 … (189
  pieces …)`, untrimmed. The "(or the line the step gives, when it
  rewrites quoted rows)" escape is mislabelled: those steps rewrite no
  quoted rows.
- N-2 [author] §5 calls the GREEN run "the same eight commands". The
  block has nine command groups (build, fmt, clippy, rustdoc, doctest,
  nextest, grep, quote check, checker).
- N-3 [author] `fj3_common`'s module doc (D6) says "step 1, edit D2"; it
  is edit D6.
- N-4 [author] D10 says TRACE "names none" for `fj3_member.rs`, but this
  PR's TRACE **Files** sentence now names it. Also, §4.3's File
  `m10a_kits.rs` is in `crates/mr-codec/tests/`, while §4.1 says rows are
  in `crates/mr-cli/tests/`.
- N-5 [fold-open] FOLLOWUPS `mr-fold-j3-spec-asides`' "J3 plan, step S"
  line ("`mr lost-or-stolen` takes no `--sibling` … asked") and
  `…-spec-r3-deferred-minors`' "J3 plan, step K … built as frozen until the
  owner rules" now contradict the answers lines above them (Q7 C+, Q9 B+).
  Mark them superseded.

## Deferred minors in touched text (re-graded)
Open `deferred-minor` entries whose text this PR changed:
`mr-fold-j3-held-merge-other-holder`, `mr-fold-j3-at46-as-counted`,
`mr-fold-j3-root-made-hot-only-parent`,
`mr-fold-j3-spec-r1-deferred-minors` (M-3 to M-14, N-3 to N-5),
`…-spec-r2-deferred-minors` (M-1 to M-7, N-1),
`…-spec-r3-deferred-minors` (M-1, M-3 to M-6, the I-4 note),
`…-spec-r4-deferred-minors` (M-2 to M-4, N-1), and the new
`mr-fold-j3-audit-unreached-readers`. (`mr-fold-j3-spec-asides` is
`open`, not deferred; A2 is decided as Q7.)

Each one checked stays Minor or is decided as its line says, and none is
now C or I:
- Held-merge: fails closed at `member`.
- Root-made hot-only parent and r1 M-12: they fail toward a needless
  successor whose command runs.
- r1 M-6: "0 days" errs toward urgency.
- r2 M-2: a time lock equal to the tip. Checked against Core's
  `IsFinalTx`: a time lock needs nLockTime < MTP, a height lock nLockTime
  < height + 1. So "reached" is one block early on time locks only, and
  the node rejects the sweep until then (fails closed).
- r2 M-3: §7a's `mr lost-or-stolen MR1_CARD hot` is spec prose, not
  printed by `mr`. A non-main set read as main is a test-network set only.
- r2 M-6 and r4 M-4: fail closed (AT3, `address --compromised`).
- r1 M-9: the page's own instruction is right.
- r3 I-4 note and r4 M-3: decided by Q9 B+. I followed (a), (b) and the
  header on a seed theft, a lost hot device and both: (b)'s parenthetical
  now names the run that replaces every compromised seat.
- `audit-unreached-readers`: the first reader is unreachable while AT15
  and check 4 hold, and the second is a refusal.

I agree with §3.3's claim, and add I-1, which is new text rather than a
deferred minor.

## Advice lens (front's texts)
- Q3 B procedure 7 (heir page): K = 1 (heir's own path) → "a wallet of
  your own"; K = 0 on N → "the address `mr address` gave" → live card; RV
  K = 0 → the "if you are an heir spending after the owner" form → the
  heir's wallet. Each branch matches the page's clause, and
  `fj3_proc_page_heir_chain` runs all three.
- Q7 line 2a: it prints only when line 3 or 4 prints (code L8802), so a
  "command below" always follows; AT17 replaces it when letters run out.
  An mr1 sibling works; an md1 sibling does not: I-1.
- Q9 (a)/(b)/header: no wrong destination on a seed theft, a lost hot
  device or both.
- Q1, Q2, Q6, Q8 errata: Q1's citations (§5d *An addendum's bundle list
  and hot flags*, rule 8) exist and say what is claimed. Q2's text and
  rows agree. Q6 and Q8 belong to other slices.

## Ungraded design concern
- Q3 B: `member` now prints the `script:` line in card seats beside "member
  @<j> = card @<i>" lines and an unchanged descriptor in local seats, so
  the two numberings sit next to each other in one output.

## Outside the slice (Critical only)
- None found.
