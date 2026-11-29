**⚠ r1: 0C/4I/5M/2N**
# Review r1: W-14 stage 3 slim plan (PR #159, head 76b9bf41)

Reviewer: Opus, medium. Worktree /scratch/cache/w14s3-plan. Fold 76b9bf41 (Q1/Q2) authored by the controller running architect report -2's edit script (architect: Opus).

## Findings (appended as found)

Gate: `CARGO_TARGET_DIR=/scratch/cache/w14s3-review-target bash scripts/plan-w14s3-gate.sh plan` rc 0, 12 PASS lines (the brief says 13; the script prints 12 PASS lines plus the "GATE plan: PASS" line: plan-no-code-blocks, check-selftest, rows, steps, coverage, trace-quote, trace-runs, build-mr, edits-pre, followups-p0, spec-gate-default, spec-gate-selftest).

Checked and found sound (no finding):
- Q1 clap text. Master `mr create --network signet --root-first-card </dev/null` (the `requires = "root"` precedent, create.rs:104) prints `error: the following required arguments were not provided:\n  --root <->`, exit 2; `common.rs:627-637` builds that text for every `MissingRequiredArgument`. The 8.1 row's two `contains` strings match it. Master on `--accept-grown-cosigner` prints "unexpected argument at position 4 (not echoed)", exit 2, so the RED fails on text, as the plan row says.
- Q2 fixture can be made on master with a plain create (no `--root`, so G4's no-seat refusal never reaches it). Run and seen: card minted rc 0 by
  `mr create 'wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))' --network signet --height 1000000 --time 1900000000 --accept-tip --hot @0 --hot-child A:24 --first-hot-child A --seeds "<abandon x23 art>" --keys "@1=[5436d724/270028'/1'/1']tpubDCceVE1iNcyo…" --role alice=creator:A --preset none --no-other-cards-on-these-paths` (stdin: a device name). Master `mr child --network signet <card>` with the spec gate's ROOT1 prints "this root makes letters B and D", "letter B is on no seat of this card", "letter D is on no seat of this card", exit 1, no nothing-to-walk text: the RED fails for the reason it names.
- `mr: ` prefix: `main.rs:430` and `child.rs:75` add it, so spec 3.2's "mr: nothing to check: every seat …" is the printed form of `Failure::fail("nothing to check: every seat …")`, consistent with the spec's other refusal texts.
- Toolkit `45-mr.md` has not moved since the pinned `21241e0a` (`git log 21241e0a..origin/master -- docs/manual/src/40-cli-reference/45-mr.md` empty), so item 17's line cites hold for step M; `ci/doc-flag-lint.test.sh` and `make audit` exist there.

### I-1 [pre-existing, plan commit b4590c2f] Four test rows sit at a step where the green gate must fail, and the plan has no rule for a test row

Where: `design/PLAN_w14s3.md` rows table L147, L150, L158, L160; gate rows table L187-L195; step texts L82-L84 (G2), L89 (G3), L98 (G5); counts L205-L206.

The only re-stepping rule (L201-203) covers "a gate row [that] cannot pass at its step because a later step is needed". `green STEP` also fails when a test row of STEP does not pass (`due-pass`) or a test row of a later step already passes (`later-fail`). Four rows hit that, so the gate fails at G2, G3, G4 and G5 and Sonnet must either STOP or invent a rule:

1. `w14s3_g10a_child_and_create` (G2) cannot pass at G2. Its `mr child --letters B` leg wants exit 0 and "this plate is not letter A: it names no letters". At G2 the plate names no letter (mask 0), so master's AT20 check (`crates/mr-cli/src/child.rs:123-129`, `mask & (1 << (15 - n)) == 0`) refuses `--letters B` with exit 2. The first line is still master's "this root makes letters {}" (`child.rs:157`). AT20's removal and the new first line are G3 work. Its create leg ("goes on (refused later only by what master refuses)") pins no outcome, so the earliest step depends on what the test asserts. That is an undecided cell.
2. `w14s3_child_unnamed_letter_grown` (G5) already passes at G3, so `green G3`'s `later-fail` fails. It runs gate row `w14s3_gate_child_hint_lines`, `mr child --check CARD5`. CARD5 needs only ROOT1's child C, which G3's `mr child --letters C` prints. Master's own `create` mints CARD5. Run and seen: a probe build whose `child` walks all 15 letters gave ROOT1's children B, C and D. Master `mr create … --root - --root-first-card … --role alice=creator:B,D --role bob=heir:C --seat-map B,C,D` with those keys exited rc 0. `mr child --check` on the result printed "seat @1 letter C: child of this root at index 274130: matches" and "letter C: matched". Every assertion of the gate row (first line, per-seat line, matched, hint line, no second hint) is G3 text. The table's reason "needs CARD5 from G5" is wrong.
3. `w14s3_create_g1_root_form` (G5) cannot pass at G5. Its gate row `w14s3_gate_create_g1` (spec L778) requires the 3.4 index line "root 1: its plate names letters B and D; it has grown letters …", which G6 builds.
4. `w14s3_create_unnamed_creator_letter` (G4) cannot pass at G4. Its gate row's `built-stdout-re` (spec L791) is the same 3.4 index line (G6).
Gate rows `w14s3_gate_create_g1` (G5), `w14s3_gate_create_unnamed_creator_letter` (G4) and `w14s3_gate_create_t11m_warning` (G4, `built-stdout-re` index line at spec L744) also cannot pass before G6. The L201 rule covers those three, but they belong in the same fix.

Fix (exact):
- Rows table: change the last cell of `w14s3_g10a_child_and_create` from `G2` to `G4`. Change its "Runs" cell to `` `mr child --letters B` with a letter-B plate; `create --root -` with it as root 1 on the CARD1 command `` and append to its "Wrong build" cell `; the create run exits other than 1 or lacks "(its plate names no letter)"`.
- Spec 8.1 L457: replace "The same plate in `create --root -` prints G10a and goes on (refused later only by what master refuses)." with "The same plate as root 1 in `create --root -` on `w14s3_gate_create_first_card`'s command prints G10a and goes on to the no-seat refusal in its \"(its plate names no letter)\" form, exit 1." (The plate grows neither seat B nor seat D, so 4.3 item 7 refuses. That is G4 text, and at G3 master's "no seat of this card is root 1's" fails it.)
- Rows table: `w14s3_child_unnamed_letter_grown` `G5` → `G3`; `w14s3_create_g1_root_form` `G5` → `G6`; `w14s3_create_unnamed_creator_letter` `G4` → `G6`.
- Gate rows table: `| \`w14s3_gate_child_hint_lines\` | CARD5: master's create once G3's \`mr child --letters C\` grows ROOT1's C | G3 |`; `| \`w14s3_gate_create_g1\` | the G1 line (G5) and the index line (G6) | G6 |`; `| \`w14s3_gate_create_unnamed_creator_letter\` | built index line | G6 |`; `| \`w14s3_gate_create_t11m_warning\` | built index line | G6 |`.
- L84: "GREEN: `w14s3_g10a_child_and_create`. Closes item (3)." → "GREEN: no row of its own (`w14s3_g10a_child_and_create` needs G3's first line and AT20's removal and G4's no-seat refusal; it is a G4 row). Closes item (3)."
- L89: "the eight G3 rows (seven spec rows and `w14s3_plan_help_texts`) and the seven `w14s3_gate_` rows of G3" → "the nine G3 rows (eight spec rows and `w14s3_plan_help_texts`) and the eight `w14s3_gate_` rows of G3".
- L205-206: "G1 4, G2 1, G3 8, G4 6, G5 4, G6 3, G7 1 (27 in all)" → "G1 4, G2 0, G3 9, G4 6, G5 2, G6 5, G7 1 (27 in all)".
- After L203 add: "A test row (rows table) whose `green` check fails at its step, because it passes earlier or needs a later step, is a STOP: report the row, the step it first passes and why."
Check: G4 loses `unnamed_creator_letter` and gains `g10a`, so it stays 6. 4+0+9+6+2+5+1 = 27.

### I-2 [fold 76b9bf41, architect report -2 (Opus) via the controller's script] The nothing-to-walk RED does not pin the refusal's place in the run

Where: spec 8.1 `w14s3_child_exit_rule` (SPEC L464); plan row L154; spec 4.2 item 3 (L332-333).

Spec 4.2 fixes the order: card read, root prompt, root read, passphrase, fingerprint line, children, first line (3.2). Then, with a card, items 1-3: hint lines, then "the nothing-to-walk refusal … comes ahead of both of master's". A card alone gives the walked set (section 2: the card's seats' letters but A and the hot seat). The obvious build puts `if walked.is_empty() { return Err(..) }` where master computes `selected` (`child.rs:119`). That is before `ask_root_passphrase` (`child.rs:136`) and before the first line and the hint lines. The 8.1 cell checks only the refusal text, "no per-seat or per-letter line", the absence of master's no-fingerprint text and exit 1, and the plan row's "wrong build" names only "prints no nothing-to-walk text". So the early-return build passes RED→GREEN. With the spec gate's ROOT1 (it names B and D), that build skips the passphrase and drops the first line and hint line 2 ("letters named on this plate but on no seat of this card: B and D …"), contrary to 4.2. Master shows the fixture works: with that card and ROOT1, master asks the passphrase and prints its first line (run above).

Fix (exact):
- Spec L464, in the `w14s3_child_exit_rule` cell, after "not 'nothing to check: this card carries no fingerprints', exit 1." insert: " With ROOT1 (its plate names B and D) as the root: stderr has 'root fingerprint with this passphrase:' before the refusal, and stdout has 'this plate names letters B and D' and 'letters named on this plate but on no seat of this card: B and D (planned and never seated, or seated on another card of this Refugium)' (4.2's order: the passphrase, the first line, the hint lines, then the refusal)."
- Plan L154 "Wrong build" cell: append `; refuses before the root prompt or the hint lines (the walked set read from the card alone)`.

### I-3 [pre-existing, plan commit b4590c2f] "`flag_coverage.rs` and `synopses.txt` change with it" is an undecided edit

Where: plan L22-24 (Scope) and L99 (G5).

`crates/mr-cli/tests/synopses.txt` is a copy of the §7 synopses taken at `9c0dc44`, and it holds no `--root` flag at all (`grep -c -- '--root' crates/mr-cli/tests/synopses.txt` prints 0; `--root-first-card` is missing too). `flag_coverage.rs` holds no flag list. It requires a test named `m<phase>_<verb>_flag_<flag>` for every flag in `synopses.txt`. So the plan's line forces Sonnet to choose:
- (a) add `[--accept-grown-cosigner]` to the create synopsis, with a 28th test whose `m<digits>` phase name the plan does not give. The test also needs a TRACE "Kind F" row the plan does not count (the RED gate expects 27 TRACE rows).
- (b) change neither file, as the precedent for `--root`, `--root-first-card` and `--root-letters` does.
There is no change to `flag_coverage.rs` itself under either choice.

Fix (exact; this picks (b), the precedent):
- L22-24: replace "the manual lockstep and `crates/mr-cli/tests/flag_coverage.rs` and `crates/mr-cli/tests/synopses.txt` change with it (G5)." with "the manual lockstep changes with it (G5). `crates/mr-cli/tests/synopses.txt` (a §7 copy at `9c0dc44` holding none of create's `--root` flags) and `flag_coverage.rs` do not change; `w14s3_create_g5_g6_root_form` covers the flag."
- L99: delete ", `flag_coverage.rs` and `synopses.txt`".
If the controller prefers (a), it is a product and process point for the architect: the test name, the TRACE row and the counts all move.

### I-4 [pre-existing, plan commit b4590c2f] The trace-runs instruction adds an allowlist line the repo forbids and leaves "printed" or "not printed" open

Where: plan L70-72 (step R, TRACE bullet).

"List a row in `scripts/trace-runs-rows.txt` only where `scripts/trace-runs-check.py` flags it; its allowlist line names FOLLOWUP `w14s3-build-impact` item (23)." Taken literally, every flagged row gets a line in `scripts/trace-runs-allowlist.txt`. CLAUDE.md "Process gates" lets a build add one only for a row that a FOLLOWUP marks as partial-command advice ("The build adds no other line"). Item (23) ("spec section 8.1's new rows and 8.2's changed tests") marks no row so. An allowlist line silences the check for that row, so a printed-command row whose test runs nothing printed would pass: a gate that cannot fail. The sentence also does not say whether a flagged row is listed "printed" or "not printed".

Fix (exact): replace L70-72's sentence from "List a row" to "item (23)." with: "List in `scripts/trace-runs-rows.txt` each new row that `python3 scripts/trace-runs-check.py` flags: \"printed\" when the row is about a command `mr` prints (its test then runs that command), \"not printed\" otherwise. Add no line to `scripts/trace-runs-allowlist.txt`. A \"printed\" row whose test cannot run its printed command is a STOP."

## Minors and nits
- M-1 [pre-existing] Spec L466 / plan L156: in `w14s3_create_mask_warnings`, "each warning of 3.3" also covers G10a, G6, G10b and G5's override warning. Those are G2/G5 work, so a literal test fails `green G4`. Fix: "each mask warning of 3.3 (the six under **Mask warnings**)". It fails closed: the gate stops.
- M-2 [pre-existing] Gate rows `w14s3_gate_t8_first_card` and `w14s3_gate_restore_line` (plan L192-193, G4) are `mr child` runs with nothing from G4, so they pass at G3. `specrows` checks only rows that are due, so this is harmless, but the table states the wrong earliest step.
- M-3 [fold] Neither the spec nor the plan prints a command for the Q2 fixture (a letter-A and hot-seat card). The hot seat needs `--first-hot-child A` and a device name on stdin. A working master command is under "Checked and found sound".
- M-4 [pre-existing] Plan L253 says `ci/doc-flag-lint.test.sh` "must see" `--accept-grown-cosigner`. It runs the lint with a stub `mr` (its header, L13-15), so it cannot see an mr flag. The real check is mr's `manual-mr` job, which is the gate's `manual-lint`. Reword the line to name that check.
- M-5 [pre-existing] `final` with `TOOLKIT_REPO` lints the checkout's HEAD, not the commit in `ci/toolkit-manual.rev`. Add a check that `git -C "$TOOLKIT_REPO" rev-parse HEAD` equals the pin. CI's `manual-mr` catches a mismatch, so it fails closed.
- N-1 [fold] The "Decided questions" heading (plan L219) cites only `architect-w14s3-plan-stops.md`. Q2's replacement text and the edit list are in `-2`.
- N-2 (brief, not the artifact) The brief says "13 PASS rows"; `plan` prints 12 PASS lines and a "GATE plan: PASS" line.

Deferred minors in touched text: `w14s3-spec-r1-m3` and `-m6` were changed by the fold and are now applied, closing at G5 and G3. No other deferred minor's text changed.

Provenance: 1 I (I-2) and 2 of the minors and nits (M-3, N-1) come from fold 76b9bf41. That fold is architect report -2 (Opus), applied by the controller's script. The rest (I-1, I-3, I-4, M-1, M-2, M-4, M-5) come from the plan commit b4590c2f, whose author is in `plan-w14s3-author.md`. N-2 is about the brief.

Scratch used (outside the worktree): `/scratch/cache/w14s3-review-target` (the branch's mr), `/scratch/cache/w14s3-review-probe` and `-probe-target` (a `git archive` copy whose `child` walks all 15 letters, used only to get ROOT1's child C); all three deleted after the review.

C / I / M / N: 0 / 4 / 5 / 2
