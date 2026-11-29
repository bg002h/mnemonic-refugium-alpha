**⚠ r1: 0C/2I/3M/1N**

# Review r1: FIX_creator_cannot_spend_warn.md (mr#155, head 95b5be46)

Reviewer: independent adversarial (Opus). Read-only on the worktree; scratch builds under the reviewer's scratch dir.

## Findings (appended as found)

### What I ran (spot checks, not a wholesale redo)

- Built master `mr` (`cargo build --locked --bin mr`, own CARGO_TARGET_DIR under /scratch/cache/rv-creator-warn-r1, scratch worktree there at 95b5be46).
- `MR=<master mr> bash scripts/creator-warn-fix-gate.sh c`: 27 FAIL, 10 ok (the 10 controls the FIX names). Matches the author.
- Applied FIX §2's `refuges.rs`, `kits.rs`, `create.rs` edits literally in the scratch worktree (no warnings at build), built, and ran stage c against it: 37 ok, 0 FAIL. Inspected every case's stderr/stdout by hand (QMS, QMS3, QSG, U1, RGM, RG3 without roots, gina).
- QSG (bare creator, first card, no root) now mints with set id 5842e27a293e9313, digest 941f11a60e10e61c (TRACE's fixture note values); alice's kit notes hold the W-LOUD line right after the alone-spend table; the closing checklist's first line is the seedless "this set is unrecoverable until ... `mr verify ... --set-id ... --keys`" form, as §1.10's new spec text (A1) says.

### Case table (check 1)

| Verb x case | Exit | stderr | kit notes | typed | FIX line deciding it | Row |
|---|---|---|---|---|---|---|
| create, W-LOUD only (QMS) | 0 | "warning: " + W once | W once, at W-REGROW's place | code 0, failure_kind None, kits non-empty | §0 L14; §1.1 | R1, R8, R8b |
| create, several W-LOUD (QMS3) | 0 | one line per refuge, refuge order, no bracket | one per refuge | same, lines once each | §0 L14 "once per such refuge"; §8 item 5 | R1b, R3, R8 |
| create, bare creator no root (QSG) | 0 | W(0) once | W(0) | - | §1.10 (A1) | R1c |
| create, W-REGROW only (RG3) | 0 | unchanged | unchanged | unchanged | §2 "runs unconditionally" | R6 control |
| create, both (RGM) | 0 | W(0), W-REGROW(1), W(2), consecutive | in refuge order | - | §2 kits.rs bullet; §8 item 5 | R5 |
| create, neither (QMSF, X) | 0 | no creator line | none | failure_kind None | unchanged | R8 control (QMSF) |
| create, role refusal first (order) | 1 | role refusal, no W-LOUD | - | - | §1.9 L7762 stays | R7 control |
| create + flag | 2 | parser line | - | - | §0 L14; §1.1 | R2 |
| upgrade, W-LOUD (U1) | 0 | W(0) once | W(0) once | (no typed upgrade) | §1.2 | R4 |
| upgrade + flag | 2 | parser line | - | - | §1.1 | R4b |
| upgrade, W-REGROW / both / several | unreachable: `upgrade` takes no root and no `--shapes` (spec L27733-27737 "W-LOUD, never W-REGROW") | | | | | n/a |

Every reachable cell is decided by a quoted FIX line and is checked by a row; the scratch-applied code delta produces each expected output.

### Suite spot check

On the scratch tree with FIX §2's `refuges.rs`, `kits.rs` and `create.rs` edits (variant not yet removed), `cargo nextest run --locked --workspace --all-targets --no-fail-fast`: `4519 tests run: 4510 passed, 9 failed, 34 skipped`. The 9 are exactly FIX §5's list (6 in w14s2_cli.rs, 3 in api.rs). With R8b's edit (QMS case `code: 0, failure: None`) `w14s2_typed_matches_print` PASSes on that tree. Its `tv::CreatorVerdict::Never` arm (tests/api.rs L901-905) now runs for QMS refuge 1 (it matches W-LOUD's warning line).

`bash scripts/creator-warn-fix-gate.sh pre e` on 95b5be46: PASS. refugium-wallet: there are 0 hits in `*.rs` on any remote branch for `FailureKind`, `CreatorCannotSpend`, `CreatorVerdict::Never` or `creator_refusal`, so removing the variant breaks nothing there. No `## E69` exists on any mr remote branch, so the number does not collide.

## Important

### I-1 [pre-existing, 31cf2f35] TRACE L7810 edit leaves the builder to write its text, and the row stays false about the creator verdict

Location: FIX L95 (§1.9, `w14s2_typed_matches_print`). The FIX's third clause is "and in the list of runs that reach every variant, QMS is an admitted run". It gives no old text and no new text. Today the row says:
- `RefugeView::creator` is read "from stderr's W-REGROW line for that refuge, `Holds` when it has neither"
- "`CreatorVerdict` Holds (X), Regrow (RG1, RG2);"

Failure: after the fix, QMS is admitted and its refuge 1 view holds `CreatorVerdict::Never`. No returned view held that value before. The test checks it against W-LOUD's line (tests/api.rs L901-905; spot-checked passing above). The row then has two problems:
- It still says the verdict is read from the W-REGROW line only.
- Its "reach every variant" list leaves out `Never`.

The builder has to invent wording, or leaves a TRACE row that misdescribes its test. No gate catches this: trace-quote-check reads only the Quote cell. This is the "implementer must choose" gap that the brief asks to be reported as Important.

Fix wording (replace the clause in FIX L95):
> and two more edits in the same Rule cell: "`RefugeView::creator` from stderr's W-REGROW line for that refuge, `Holds` when it has neither" becomes "`RefugeView::creator` from stderr's W-REGROW or W-LOUD line for that refuge, `Holds` when it has neither"; "`CreatorVerdict` Holds (X), Regrow (RG1, RG2);" becomes "`CreatorVerdict` Holds (X), Regrow (RG1, RG2), Never (QMS);".

Checked: each old string occurs exactly once in TRACE after whitespace normalisation (python count = 1 for each), and the new variant list is absent on master. Put the matching OLD/NEW pair in gate stage b (see I-2).

### I-2 [pre-existing, 31cf2f35] Gate stage b claims a coverage it does not have

Location: scripts/creator-warn-fix-gate.sh L10-12 (header: "every NEW text is present and every OLD text absent in the spec, the codec API spec, the errata (E69) and TRACE"), lists L58-90.

Failure: the lists have no pair for any of these edits:
- API spec L498's `Never` cell (FIX §1.8, "L497").
- L499's new first cell `| `FailureKind` | `ShapesLine …``.
- E69's body (only its title is checked).
- TRACE L7757's gina leg ("exit 1, stderr's last two lines W-LOUD's refusal for refuge 0 and its why").
- L7759's Rule cell ("QMS: exit 1, W-LOUD's refusal and its why, no override line").
- L7761's Rule cell ("U1's `upgrade`: exit 1,").

trace-quote-check reads Quote cells only, so a build that skips any of these edits passes stage b and stage d. Stage b is a gate that cannot fail for edits it says it checks, and the "Does NOT cover" list does not mention them.

Fix: add to `OLD` (before the `plan L478` entry):
```
 (api, "api creator row Never", "`Never` (the run is refused, so no returned view holds it; mr spec §15, errata E67)"),
 (trace, "TRACE wregrow_addendum gina leg", "exit 1, stderr's last two lines W-LOUD's refusal for refuge 0 and its why"),
 (trace, "TRACE wloud_flag row", "QMS: exit 1, W-LOUD's refusal and its why, no override line"),
 (trace, "TRACE wloud_upgrade row", "U1's `upgrade`: exit 1,"),
```
and to `NEW` (at the end):
```
 (api, "api creator row Never", "`Never` (W-LOUD: the creator can never spend it; the run warns; mr spec §5c, errata E69)"),
 (api, "api FailureKind first row", "| `FailureKind` | `ShapesLine { line, block }` | a `--shapes` `name` refusal |"),
 (err, "errata E69 body", "It reverses E67 item 3 (W-LOUD refuses with no override), item 5's `upgrade` sentence, item 7's `CreatorVerdict::Never` doc and item 9's `FailureKind::CreatorCannotSpend` clause."),
```
plus I-1's pair. Run in a scratch copy of the gate on master: `pre` still PASSes (`textcheck pre bad = 0`), each OLD string occurs once, and stage `b` reports 12 NEW MISSING (9 before), so each new NEW pair is RED on master. Each NEW string is a substring of the FIX's own text.

## Minor

- M-1 [pre-existing] FIX L80 (API spec L523 row 5). After the edit the datum "W-LOUD's line" maps to no field ("`RefugeView::creator` (`Regrow`)"). Write "`RefugeView::creator` (`Regrow`, `Never`)" so the GUI coverage table names the field that now carries it.
- M-2 [pre-existing] FIX L78 says "L497" for the `creator` row. On c364ccc9 the `creator` row is L498 and L497 is `needs`. The FIX anchors the edit by text, so only the line number is wrong.
- M-3 [pre-existing] gate L222-223 (the RGM adjacency row) compares only the first 29 characters ("warning: refuge 1 has no seat"), which W-LOUD and W-REGROW share. It would pass if refuge 1 wrongly printed W-LOUD. Fix: for line n+1, use `sed -n "$((n+1))p" "$f" | grep -q "^warning: refuge 1 has no seat of creator alice.s: alice cannot spend it with a seed of their own"`. Run against the kept outputs, it returns 0 on the fixed binary and 1 on master.

## Nit

- N-1 [pre-existing] §1.1's bullet says E69 reverses "E67 item 3 and item 5's `upgrade` sentence". E69's body (P1) also reverses items 7 and 9. This is true but partial. The bullet is the architect's settled text, so record only.

## Mandatory checks: results

1. Case table: above. Every reachable case is decided by a quoted FIX line, and the scratch-applied code delta produces each expected output. `upgrade` cannot reach W-REGROW, "both" or several refuges (no root, no `--shapes`).
2. Run what you print: I ran gate stage c against master (27 FAIL / 10 ok) and against the scratch fix (37 ok). I also ran FIX R5's command exactly as printed, outside the gate (its argument order differs from the gate's): master exits 1 with the old three lines; the fix exits 0 with W(0), W-REGROW(1), W(2) adjacent, and its stderr is byte-identical to the gate's run. Rows that only pin text are stage b (spec/TRACE text) and stage e. R8/R8b are library rows stated as test edits; R8b was run (PASS on the fix). Every RED row printed in my report was run.
3. Advice lens on the new warning:
   - The warning names no action, so a holder cannot be led into a wrong command by it.
   - Its claim ("<c> can never spend it or take it back") is the one already made under the roles-as-given rule (E67 item 6, unchanged).
   - The creator's re-mint note (QSG, a bare creator) lists only inputs and needs no consent flag. Re-minting with those inputs warns and exits 0 with the same set id and digest, so it runs as printed.
   - The bare-creator remedies (spec L16137-16139, L16172-16173; manual L3562-3564) now advise a narrower set of cases than `mr` admits. Each command they print still runs as printed (architect A1), so no remedy fails.
   - QSG's closing-checklist first line is the seedless `mr verify … --set-id … --keys` form, matching §1.10's new text.
4. Lockstep:
   - Toolkit `origin/master` is 3d92e9bf. `grep -n -i W-LOUD 45-mr.md` gives L3601, L3605, L3606 and L3756, as the FIX says.
   - The §1.7 replacement is given in full. It matches mr's new output: the `warning:` prefix on stderr, the main line without its bracket, no why line, the line in the kit notes at W-REGROW's place (verified on QMS and QSG stdout), and one line per refuge.
   - L3756 stays true.
   - The `ci/toolkit-manual.rev` bump is assigned (§6, after the manual PR merges) and is required by the §7 gate.

Attribution: 2 I, 3 M and 1 N come from 31cf2f35 (Sonnet implementer, medium). None come from the fold commits a87203dd (Haiku, medium) or 95b5be46 (controller Opus): the P1 E69 body, the A1/A2 texts and their stage-b pairs, and the P6 comment line all check out. This is round r1, so no earlier round's fix is involved.

C / I / M / N: 0 / 2 / 3 / 1
