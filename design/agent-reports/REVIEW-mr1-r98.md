# REVIEW mr1 r98: re-check of the r97 fixes (Q42 lead-command fold)

Scope: uncommitted diff of `design/SPEC_refugium_mr1.md` on
`claude/project-thread-4lxmv5`, checked against
`design/agent-reports/REVIEW-mr1-r97.md` (0 / 0 / 1 / 4) and
`design/agent-reports/FOLD-q42-lead.md`. The spec was not edited.

Critical / Important / Minor / Nit: 0 / 0 / 0 / 1

## r97 findings verified

| Finding | Status | Evidence |
|---|---|---|
| M-1 (two orders unexplained) | Fixed | 12667-12668 "Unlike the general recipe above, the printed step (3) leads, in prose, with `sendall`". Status entry 3290-3293 (diff): "§7a's own general spend recipe, which the card did not name, keeps leading with `walletcreatefundedpsbt`, whose lock-field details it spells out (*default*, the spec thread's scoping, r97 M-1)". |
| N-1 (doubled blank `>`) | Fixed | One blank `>` line before the new entry (3280) and one after (3297); no consecutive pair. |
| N-2 (ragged wraps) | Fixed | Status entry lines are 63-70 columns; the old 23- and 25-column lines are gone; the 38-column §7a line is gone. One new short line remains: see N-5. |
| N-3 ("a build change, status") | Fixed | 12675-12676: "a build change (status), the build at `91a1ec2` still leading with `walletcreatefundedpsbt`)". |
| N-4 (tense) | Fixed | Status entry: "is to lead with `sendall`, then name `walletcreatefundedpsbt`: a build change"; heading now "reviewed at r97 and on" with the r97 record and counts. |

## Word-by-word check of the re-wraps

- **§7a (12667-12685).** Every removed fact survives: the printed step (3), prose, `sendall` as the simpler no-change sweep, the per-path ready command with `inputs` (above), "the only spend it prints as a command", every UTXO an input, `"add_inputs": false`, one output with `"subtractFeeFromOutputs": [0]`, a `"fee_rate"`, lock fields passed explicitly, "Core defaults `locktime` to 0", the v24 / v25-v26 floor sentence, and the fee-rate rationale through "-fallbackfee defaulting to 0" and the `walletcreatefundedpsbt` / r90 N-6 / §9 Q42 tail. Nothing is lost or duplicated. "which of the two should lead is open (§9 Q42)" is intentionally removed. The sentence from "Unlike the general recipe above" through "-fallbackfee" reads grammatically: the "`sendall`, the simpler no-change sweep, whose ready command ... is the only spend it prints as a command, and then names `walletcreatefundedpsbt` as the manual alternative (...)" construction parses, and the parenthetical closes properly after "`walletcreatefundedpsbt`)".
- **Prefixes.** All §7a lines carry the two-space indent, the status entry `> `, and §9 four-space indent; none missing or doubled.
- **§9 Q42 (13502-13517).** The removed text is preserved with moved line breaks; "Fee rate closed" becomes "Closed ... and **lead with `sendall`**", and the old "Still open: ..." becomes the "Its other half ..." clause with the ruling. Facts (14:47 note, 15:04 pick, manual alternative, build change) match the status entry.
- **No new contradiction.** The only remaining "stays open" wording is the 14:47 rulings entry (3267-3268), which the new entry names as superseded. No model names in the diff.

## New findings

### N-5 (Nit) One ragged line left by the reflow

12679, "  with no fee estimates, such as one just" (41 columns), is followed by "synced" (6 more characters), which would fit. Fix: join it with 12680 and refill the rest of the paragraph.
