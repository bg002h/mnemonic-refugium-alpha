# REVIEW mr1 r94: fold of the owner rulings of 2026-10-04 (Q40, Q41, Q42)

Scope: uncommitted diff on `claude/project-thread-4lxmv5` against
`origin/master` 9b261b51, touching `design/SPEC_refugium_mr1.md` (new
status entry; §2 "mk1 binding"; §5c "What option A gives up"; §7
`upgrade`; §7a "Sweep on stock Core"; §9 Q40 to Q42) and
`design/DRAFT_refugium_rotation.md` (one split note). Line numbers are
those of the working tree.

Critical / Important / Minor / Nit: 0 / 1 / 5 / 6

## Bitcoin Core facts (checked against source)

Fetched `src/wallet/rpc/spend.cpp` at tags `v25.0` and `v26.0` from
bitcoin/bitcoin:

- `sendall`: `options.fee_rate` is "Specify a fee rate in sat/vB"
  (`CURRENCY_ATOM + "/vB"`, also positional) in both versions. The
  handler throws only for `inputs` with `send_max`, or `inputs` with
  `minconf`/`maxconf`; `fee_rate` conflicts only with `conf_target` or
  `estimate_mode` (and with a positional `fee_rate` given as well).
  `inputs`, `locktime`, `psbt` and `fee_rate` therefore combine as the
  recipe prints. With a fee rate set, `GetMinimumFeeRate` uses it and
  the "Fee estimation failed. Fallbackfee is disabled. Wait a few
  blocks or enable -fallbackfee." throw (which the spec quotes
  correctly) is not reached; a rate below the wallet's minimum is
  refused instead ("Fee rate (…) is lower than the minimum fee rate
  setting (…)").
- `walletcreatefundedpsbt`: `options.fee_rate` "Specify a fee rate in
  sat/vB" (beside `feeRate` in BTC/kvB; both together are refused) in
  both versions.
- An unfilled `FEE_RATE` is not valid JSON, so the pasted line fails
  at parse, consistent with the capitals rule (§7).

Verified; no finding.

## Important

**I-1. The Build impact says the build already does Q40; it does not
(lines 3264-3265, 13450-13452).** The new entry's "**Build impact**:
Q40 and Q41, none (the build already does both)" is true for Q41
(E50 option A is at `8ee5c19` and on) but not for Q40. At the build
head `65f45c0` (`origin/claude/project-thread-o0042a`),
`crates/mr-codec/src/plates.rs` `card_stub` returns the
`WalletPolicyId` alone on a keyed card and `check_stubs_on` tests
`stubs.contains(&expected)` against that one stub. The spec says the
same elsewhere: §2 (lines 3648-3650, "a build change after
`65f45c0`"), the E50 to E52 entry's Build impact (3) (lines
3215-3219, "is not at `65f45c0` … both being built after
`65f45c0`"), the journeys round 3 Build impact (2) (lines 3045-3047),
and §9 Q40 itself (lines 13444-13446). §9 Q40's closing "Built after
`65f45c0`" (line 13450) also reads as "already built".
*Fix:* "**Build impact** (at `65f45c0`): Q41, none (the build does
option A); Q40, unchanged by the ruling: the keyed-card stub check and
the message naming both stubs remain build changes, the journeys
round 3 fold's Build impact (2) and the E50 to E52 fold's (3); Q42,
…". In Q40, "Built after `65f45c0`" → "Not at `65f45c0`; a build
change (status, …)".

## Minor

**M-1. Q42's prose half claims more than the card offered (lines
3260-3262, 12648-12650, 13477-13478).** The option the owner accepted
was "Add a fee-rate placeholder: the printed command carries
"fee_rate":FEE_RATE for you to fill in". That the
`walletcreatefundedpsbt` route in prose also names `fee_rate` is a
sensible extension, but it was not on the card, and the spec records
it as part of the ruling ("owner, 2026-10-04, §9 Q42"; "Ruled …: … and
the prose route names the same option").
*Fix:* keep the printed `sendall` half as the owner's and mark the
prose half *default* ("the `walletcreatefundedpsbt` route in prose
names the same option, *default*, following the ruling").

**M-2. Q41: "its residual now shown to the owner" overstates what was
shown, and the residual text loses its *default* mark (lines
3257-3258, 7082-7084, 13454, 13463-13467).** The options as shown read
"Keep A (current): wrong seeds are warned of, never refused, unless no
seed checks out" vs option B. That states the residual qualitatively;
nothing in the record given says the 13-in-16 measurement or the
`verify --seeds A,<D>,C` example was shown. §5c's "What option A
gives up" parenthetical also dropped *default* text; under the status
header's convention ("Decisions are the operator's unless marked
*default*") an unmarked passage now reads as the owner's, though its
wording is the build review's measurement.
*Fix:* status entry "Q41 keeps E50 option A, re-shown as 'wrong seeds
are warned of, never refused, unless no seed checks out' beside option
B"; §5c "(the cost of the 10:28 ruling as the build's review r2 m2
measured it, *default* text recorded after that ruling; option A
re-confirmed by the owner on 2026-10-04 beside option B, §9 Q41)";
Q41's header "**keep option A**" without "the residual shown", unless
the thread message did show the figure (then cite it).

**M-3. Earlier status entries still read Q40/Q41/Q42 as open, with no
supersession pointer (lines 3022, 3179-3184, 3233-3238).** The
journeys round 3 entry ("(b) awaits the owner's confirmation (§9
Q40)"), the E50 to E52 entry ("*default* text, not part of the ruling
(§5c, §9 Q41)", "its fee rate is open (§7a, §9 Q42)") and its Build
impact (9) ("the printed `sendall` … names no fee rate", listed among
"build follow-ups the spec leaves open") are dated history and may keep
their wording, but a top-down reader meets them first. The E50 to E52
entry set the precedent of naming what it superseded in an earlier
entry ("the dated journeys round 3 entry above, whose (e) … is
superseded here").
*Fix:* add to the new entry: "Superseded here: the journeys round 3
entry's '(b) awaits the owner's confirmation', and the E50 to E52
entry's 'its fee rate is open' and its Build impact (9)'s fee-rate
follow-up, now a decided build change."

**M-4. §9 Q42's body still says the printed commands name no fee rate,
in the present tense (lines 13471-13474).** "Its printed `sendall`
commands, and the `walletcreatefundedpsbt` route in prose, name no fee
rate (r90 N-6), so … Core refuses them" now contradicts §7a, which
says they name it.
*Fix:* "As built at `65f45c0`, its printed `sendall` commands … named
no fee rate (r90 N-6), so … Core refused them".

**M-5. §7a's general "Spend on stock Core" steps still build both
spends with no fee rate (lines 12564-12570, 12588-12590).** The
manual recipe's step (3) (`walletcreatefundedpsbt` with
`add_inputs`, `subtractFeeFromOutputs` and the lock fields) and the
`sendall` sentence after it fail the same way on a node with no fee
estimates, and that is the text a reader follows when not pasting
`member --for-spend`'s output.
*Fix:* add to step (3) "and a `"fee_rate"` in sat/vB (§9 Q42: a node
with no fee estimates refuses the call without one)".

## Nit

**N-1. Doubled blank blockquote line (lines 3249-3250).** Two `>`
lines separate the new entry from the E50 to E52 entry; every other
entry in the status block is separated by one. *Fix:* delete one.

**N-2. Entry header (line 3251).** "Owner rulings of 2026-10-04 on
Q40, Q41 and Q42** (2026-10-04)." repeats the date, and unlike its
siblings the header carries no review state. *Fix:* "**Owner rulings
on Q40, Q41 and Q42, reviewed at r94** (2026-10-04; …)".

**N-3. Line wraps.** Line 12627 is 93 columns ("reader fills in; owner,
2026-10-04, §9 Q42): without `inputs`, `sendall` sweeps every UTXO");
lines 3624-3625 were shortened to 57 and 51 columns without reflowing
the paragraph (line 3623 above them is long, from before). Reflow at
~72. The draft's line 142 is 105 columns (acceptable as briefed; a
reflow of lines 141-145 fixes it).

**N-4. §9 Q40's cost sentence (lines 13446-13449).** "The cost: on an
unkeyed seat of / a keyed card, … card, the cost the decision card
named" repeats "cost" and keeps a ragged break after "seat of".
*Fix:* "The cost, as the decision card named it: on an unkeyed seat of
a keyed card, a template-id plate is checked only as on a keyless
card."

**N-5. Time zones.** The new rulings carry "14:43 UTC" and "14:47 UTC";
the earlier ones ("2026-10-01 10:28", "14:28") carry no zone. Confirm
they are the same clock, or tag the earlier ones, so no reader
compares a UTC time with a local one.

**N-6. The M15 signet rehearsal check was dropped with the open
question (old lines at 12627-12628 and Q42's header).** The old text
had the fee-rate fix "to be confirmed on the M15 signet rehearsal".
The source check above confirms that Core accepts the option, but the
rehearsal still exercises the printed line end to end, including a
`FEE_RATE` below the node's minimum (refused). *Fix (optional):* keep
"checked on the M15 signet rehearsal" in §7a's sentence or Q42.

## Checked, no finding

- Q40 is recorded faithfully: "accept both", the printed stub staying
  the `WalletPolicyId` ("new plates still get the policy id"), the cost
  as the card put it, and both rejected options named. The
  stub-mismatch message naming both stubs stays *default* everywhere
  (status entry, §2 lines 3648-3650, §9 Q40).
- Q42's second half (which command step (3)'s prose leads with) stays
  open in the status entry, §7a (line 12643) and §9 Q42.
- §7 `upgrade` (lines 10760-10761), §2 "mk1 binding" (lines 3624,
  3640, 3648) and the draft's split note now cite the owner.
- No `re-shown`/"to be re-shown", "pending the owner's confirmation"
  or "owner to confirm/re-see" tag remains on Q40 to Q42 outside dated
  history (lines 559, 1400, 1771, 1792, 1833 and 4388 concern other
  points).
- Dates (2026-10-04) and times (14:43 for Q40, 14:47 for Q41 and Q42)
  agree between the status entry and §9.
- The status entry's blockquote prefixes are all present; its lines are
  at most 72 columns.
- No model names in either file's diff.
