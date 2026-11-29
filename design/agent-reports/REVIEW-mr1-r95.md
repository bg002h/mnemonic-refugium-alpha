# REVIEW mr1 r95: re-check of the r94 fold (owner rulings on Q40, Q41, Q42)

Scope: uncommitted diff on `claude/project-thread-4lxmv5` against
`origin/master`, touching `design/SPEC_refugium_mr1.md` and
`design/DRAFT_refugium_rotation.md`, read with
`design/agent-reports/REVIEW-mr1-r94.md` and
`design/agent-reports/FOLD-rulings-q40-q42.md`. Line numbers are those
of the working tree.

Critical / Important / Minor / Nit: 0 / 0 / 1 / 5

## Build check (I-1)

Fetched `origin/claude/project-thread-o0042a` (head `91a1ec2c`).
`8617ef9` is an ancestor of that head and a descendant of `65f45c0`.
At `8617ef9`, `crates/mr-codec/src/plates.rs`:

- `card_stubs` (line 542) returns `CardStubs { printed: policy,
  template: Some(template) }` on a keyed card, and `CardStubs::accepts`
  (line 499) accepts either: Q40's ruling is built.
- `CardStubs::shown` (lines 509-523) prints "<p> (the
  `WalletPolicyId`) or <t> (the template id)", tested in
  `m11_verify.rs:674`, `m11_member.rs:1653`, `m11_address.rs:878`,
  `m12_export_keyed.rs:247`, `m13b_upgrade_guard.rs:665,673`: the
  message naming both stubs is built too (see M-1 below).
- The module doc (line 16) and `card_stubs`'s doc (line 537) still say
  "§9 Q40, *default*", as the status entry says.
- `handout.rs` `recipe_sendall` (lines 738-767) prints no `fee_rate`
  at `8617ef9` or at the head, so Q42's Build impact (a build change)
  is accurate.

## r94 findings

| r94 | Disposition | Re-check |
|---|---|---|
| I-1 Build impact for Q40 | fixed (built at `8617ef9`) | Fixed: verified above; status entry (3268-3269) and Q40 (13459-13460) say so. See M-1 for the stub message. |
| M-1 Q42 prose half | fixed | Fixed: status (3261-3262), §7a (12655-12658) and Q42 (13486-13487) mark the prose route *default*; only the printed `sendall` option is the owner's. |
| M-2 Q41 "shown" | partly (figure was in the reply) | Soundly dispositioned: the fold record says the reply carried the 13-in-16 figure; the spec now says only that the figure was shown (3258, 7087-7088, 13474), not the `verify` example. |
| M-3 supersession pointer | fixed | Fixed (3265-3267). |
| M-4 Q42 tense | fixed | Fixed (13479-13482, "named … refused"). |
| M-5 general recipe step (3) | fixed | Fixed (12573-12574, 12595-12597), *default*. See N-4. |
| N-1 doubled `>` line | fixed | Fixed: one blank `>` line before and after the entry. |
| N-2 header | fixed | Fixed ("reviewed at r94 and on"). See N-1 here. |
| N-3 line wraps | fixed | Partly: 3627-3628 and old 12627 reflowed; the reflow made a new 88-column line (N-2 here). Draft line 142 still 106 columns (r94 called it acceptable). |
| N-4 Q40 cost sentence | fixed | Fixed (13455-13456). |
| N-5 time zones | fixed (new times UTC; old left) | Acceptable. |
| N-6 M15 signet check | kept (not taken) | Acceptable as optional; note the rehearsal would test the printed line end to end, not the ruling. |

## Status entry check

Lines 3250-3272 of the blockquote (the entry, with one blank
`>` line on each side): every line carries `>`; widths 57-72 columns.
Claims checked against the fold record: Q40 "Accept both" on the card
(14:43 UTC); Q41 and Q42 "I accept your picks" (14:47 UTC) on the
options shown, Q41 with the 13-in-16 figure; Q42's printed `sendall`
`"fee_rate":FEE_RATE` the owner's, the prose route and §7a's general
recipe *default*; Q42's lead-command half not asked and still open.
Nothing beyond the owner's choice is attributed to the owner.

## Minor

**M-1. The stub-mismatch message naming both stubs is built at
`8617ef9`, but §2 and Q40 still call it a pending build change in the
present tense (lines 3653-3654, 13452-13454; status 3268-3269).**
§2: "the message naming both is *default*, journeys r3 R2-X4, a build
change after `65f45c0`, status"; Q40: "a build change after
`65f45c0`, whose `plates.rs` names only the expected stub, status",
then "Built on the build branch at `8617ef9`", which reads as covering
the accepted set only. The status entry's Build impact names only
`card_stubs`. At `8617ef9`, `CardStubs::shown` prints both forms and
six tests pin it. The E50 to E52 entry's Build impact (3) (3210-3213)
and the journeys round 3 entry's Build impact (2) are also now done,
and the new entry's supersession sentence does not name them.
*Fix:* status Build impact "Q40, none: built on the build branch at
`8617ef9` (`plates.rs` `card_stubs` and `CardStubs::shown`, the
message naming both stubs), whose doc comments still call it
*default*"; add to the supersession sentence "the E50 to E52 entry's
Build impact (3) and the journeys round 3 entry's Build impact (2),
both built at `8617ef9`"; Q40 "(*default*, build note of 2026-10-04 at
the E50 to E52 fold; not at `65f45c0`, whose `plates.rs` named only
the expected stub). … Both built on the build branch at `8617ef9`";
§2 "the message naming both is *default*, journeys r3 R2-X4, built at
`8617ef9`".

## Nit

**N-1. "all folded" (line 3252).** The fold record has M-2 folded in
part and N-6 not taken. *Fix:* "0 / 1 / 5 / 6, folded (M-2 in part,
N-6 not taken)".

**N-2. Wraps.** Line 12636 is 88 columns, made by the N-3 reflow ("the
`mr member <the card's strings> --network <net> --epoch <e> --slot
<s> --for-spend"); ragged short lines remain at 7089 ("A, §9 Q41): a",
followed by a 27-column line), 13478 (24), 13484 (50), 13487 (48).
*Fix:* reflow 12633-12642, 7086-7094 and 13476-13489 at ~72.

**N-3. §5c parenthetical (lines 7086-7089).** "shown to the owner with
the 13-in-16 figure on 2026-10-04, who kept option A" hangs "who" off
a date. *Fix:* "(the cost of the owner's ruling as the build's review
r2 m2 measured it, recorded after the 10:28 ruling; the owner, shown
it with the 13-in-16 figure on 2026-10-04, kept option A, §9 Q41)".

**N-4. §7a general recipe's `sendall` sentence (lines 12595-12597).**
Adding `fee_rate` to "`sendall` with `inputs` …, `locktime` and
`fee_rate` is a simpler no-change sweep, which the spec's regtest run
used for migration (r26 N2)" now implies that the r26 regtest sweep
passed a `fee_rate`, which is not recorded (regtest nodes usually run
with a fallback fee), and the *default* mark sits only in step (3)'s
parenthetical. *Fix:* "`sendall` with `inputs` (each with its
`sequence`), `locktime` and `fee_rate` (*default*, as above) is a
simpler no-change sweep; the spec's regtest run used `sendall` for
migration (r26 N2)."

**N-5. Printed recipe, prose route (lines 12643-12658).** The
parenthetical listing what the printed prose's `walletcreatefundedpsbt`
carries ("every UTXO … an input, `"add_inputs": false`, one output
with `"subtractFeeFromOutputs": [0]`, the chosen path's lock fields")
omits the `"fee_rate"` that line 12656 then says it names; and "(r90
N-6; the `sendall` option the owner's, 2026-10-04, the prose route's
*default*, §9 Q42)" drops its verbs. *Fix:* add "a `"fee_rate"`," to
the parenthetical; "(r90 N-6; the `sendall` option is the owner's,
2026-10-04, the prose route's *default*, §9 Q42)".

## Checked, no finding

- No new contradiction between the status entry, §2, §5c, §7
  `upgrade`, §7a and §9 Q40 to Q42 beyond M-1; older dated entries
  (3022, 3179-3184, 3233-3238) keep their wording and are named as
  superseded.
- §7a step (3) reads grammatically ("Build the spend with …, naming …
  and paying …, so there is no change (…), with a `"fee_rate"` in
  sat/vB (…), and with the lock fields … **passed explicitly**"); its
  "below" points at the printed recipe's Fee estimation sentence.
- Q42's open half reads the same in the status entry ("*default*: as
  built"), §7a (12649-12650) and §9 Q42 (13487-13489).
- The draft's split note cites the owner's ruling; no other Q40 to Q42
  reference in the draft.
- No model names in either file's diff.
