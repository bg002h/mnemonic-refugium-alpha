# REVIEW mr1 r96: re-check of the r95 fold

Scope: uncommitted diff of `design/SPEC_refugium_mr1.md` and
`design/DRAFT_refugium_rotation.md` on `claude/project-thread-4lxmv5`,
read with `design/agent-reports/REVIEW-mr1-r95.md` and the "r95
dispositions" of `design/agent-reports/FOLD-rulings-q40-q42.md`. Line
numbers are those of the working tree. Neither file was edited.

Critical / Important / Minor / Nit: 0 / 0 / 0 / 2

## r95 findings verified

| r95 | Re-check |
|---|---|
| M-1 two-stub message built at `8617ef9` | Fixed. §2 (3655-3661): "accepting both is the owner's, 2026-10-04, §9 Q40; the message naming both is *default*, journeys r3 R2-X4, built on the build branch at `8617ef9`, status". Q40 (13459-13466): "built at `8617ef9`" and "Built on the build branch at `8617ef9`, after `65f45c0`". Status entry (3268-3275): Build impact names `card_stubs` and `CardStubs::shown`, and closes the E50 to E52 Build impact (3) and journeys r3 Build impact (2). The older entries at 3022, 3169 and 3179 are named as superseded. |
| N-1 header | Fixed. 3250-3254 "r94 ... folded or dispositioned in `FOLD-rulings-q40-q42.md`; r95 ... 0 / 0 / 1 / 5, folded". |
| N-2 wraps | Fixed, except two new 73-column lines (new N-1) and a few short ragged lines (new N-2). The 88-column line is gone; the `mr member` command wraps cleanly (12642-12646); Q41 and Q42 text joined. |
| N-3 §5c parenthetical | Fixed (7092-7096): "the cost of the owner's ruling as the build's review r2 m2 measured it, recorded after the 10:28 ruling; the owner, shown it with the 13-in-16 figure on 2026-10-04, kept option A, §9 Q41". Reads grammatically. |
| N-4 `sendall` sentence | Fixed (12600-12602): the regtest clause is intact ("which the spec's regtest run used for migration (r26 N2)") and a separate clause, "it too takes a `fee_rate` (*default*, r94 M-5)", carries the mark. No implication that the r26 run passed one. |
| N-5 printed prose parenthetical | Fixed (12651-12653): `"fee_rate"` listed in the `walletcreatefundedpsbt` parenthetical; the clause at 12662-12665 has its verbs ("the `sendall` option is the owner's, 2026-10-04, the prose route's is *default*, §9 Q42"). |

Mechanical re-wraps checked word by word against the removed lines:
no words lost or duplicated in the status entry (every line keeps the
`> ` prefix; one blank `>` line on each side), §2, §5c, §7a (indent of
2, `-` list continuation intact) or §9 Q40 to Q42 (indent of 4). All
read grammatically across the new breaks. The draft's one-line split
note edit (line 142, 106+ columns) is the accepted pre-existing style.
No model names in either diff. No new contradiction near any hunk:
§2, §5c, §7 `upgrade` (10771), §7a, the status entry and Q40 to Q42
agree on who ruled what (owner: both stubs, option A, `sendall`
`fee_rate`; *default*: prose route's `fee_rate`; open: which command
leads).

## New findings

**N-1. Two added lines are 73 columns (limit 72).** Line 3276
(`> Q41, none; Q42, the printed `sendall` lines carry
`"fee_rate":FEE_RATE``, 73 including `> `) and line 7093
(`    review r2 m2 measured it, recorded after the 10:28 ruling; the
owner,`, 73). *Fix:* move "`"fee_rate":FEE_RATE`" (or "carry") to the
next line at 3276; move "the owner," to the next line at 7093.

**N-2. Ragged short lines left by the re-wrap.** 13485 ("printed
`sendall`", 18 columns, after the 13484 bold title), 12654 ("the
simpler no-change", 20 columns), 12647 ("--as policy --height <h>", 26
columns, a literal line of the printed command that now precedes
"--time <t> ..."). Harmless; the last may stay. *Fix:* join 13485 into
13484/13486 and 12652-12655 at about 72 columns.
