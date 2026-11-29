# REVIEW-mr1-r68 — adversarial review of the E48 fold (M13b `upgrade`, uncommitted)

Scope: `git diff` of `design/SPEC_refugium_mr1.md` against `8db2fe2`
(271 insertions, 22 deletions); `design/agent-reports/FOLD-e48.md`;
source `origin/claude/project-thread-o0042a:design/SPEC_ERRATA_mr_v0_1.md`
§E48; build `ac195bd` (`crates/mr-cli/src/create/uprun.rs`,
`create/sibling.rs`, `create.rs`, `crates/mr-codec/src/upgrade.rs`,
`crates/mr-cli/tests/m13b_*`). Line numbers are the working tree's.

**Counts: 0 Critical, 1 Important, 6 Minor, 4 Nit.**

## Checked and found right

- **(a) The sweep trigger at the tip, checked against Core itself, not
  the draft.** Bitcoin Core `IsFinalTx(tx, nBlockHeight, nBlockTime)`
  (`src/consensus/tx_verify.cpp`) returns final when `nLockTime == 0`,
  or when `(int64_t)tx.nLockTime < ((int64_t)tx.nLockTime <
  LOCKTIME_THRESHOLD ? (int64_t)nBlockHeight : nBlockTime)`, or when
  every input's `nSequence` is final. `ContextualCheckBlock`
  (`validation.cpp`) calls it with `nHeight = pindexPrev->nHeight + 1`,
  and with `nLockTimeCutoff = pindexPrev->GetMedianTimePast()` when
  `LOCKTIME_MEDIAN_TIME_PAST` is set. That flag is set from the BIP 113
  (CSV) deployment on. BIP 113 says the same: lock-time is compared with
  "the median-time-past … of the previous block". Mempool
  `CheckFinalTxAtTip` uses tip height + 1 and the tip's MTP.
  - So a height lock n is final in the next block exactly when n ≤ tip
    height.
  - A time lock t is final exactly when t < the tip's MTP.
  - `after(n)` also needs `nLockTime ≥ n` (CLTV), so the earliest spend
    is at `nLockTime = n`, which confirms the thresholds.

  The fold's §6 "The trigger at the tip" (L7797-7812), §6 *Ranges and
  bounds* (L8118-8127) and §7a (L10471-10472) state this correctly, and
  §7 (L8239) makes `--time` the tip's median time past.
- **Build texts quoted.** Each quoted text matches the build verbatim:
  - `--no-fingerprints` (`create.rs:997`);
  - the two set-aside notes (`sibling.rs:228`, `:234`);
  - the collision advice (`sibling.rs:337`);
  - the hot-seat refusals (`uprun.rs:302`, `:310`);
  - the proof lines (`uprun.rs:352`, `:359`);
  - the missing-witness head (`m13b_upgrade_core.rs:155`);
  - the keyed-seat refusal (`uprun.rs:188-193`);
  - the sweep lines (`uprun.rs:405-433`).
- **Keys.** The hot seat skips the md1-keyed check (`uprun.rs:182`) and
  is compared by E48 (14) instead. The fold words both correctly.
- **(b) E45's closed list**: still a named post-parse check, exit 2;
  `verify` already takes keys and seeds optionally. **`--as policy`**:
  r35 I-1 / r43 M-3 refuse a policy when no carried seat comes from a
  seed or plate with a known fingerprint (L9573-9578), so "still needs
  one seat from a seed or plate" is right.
- **(c)**: §7a step (4) sweeps through "Sweep on stock Core", which
  imports `--as descriptor`'s JSON, so the printed `--as descriptor` is
  right. §7a step (3) keeps both forms.
- **(d)**: §4 (L4336-4338), the §7 `upgrade` text (L9234-9238) and the
  refusal list (L9305-9306) agree, and the build refuses the same
  (`m13b_upgrade_core.rs:155`, `:163`).
- **(14) in §4**: "can then arise only on an `upgrade`, where the rule
  also runs over the hot seat" is consistent with `create` having one
  convention path per seat.
- **(16)**: the `hot` rerun at epoch 0 and the first receivable epoch
  agrees with the r39 I-1 upgrade vector's outcome, which is already
  stated (L5802-5810).
- **Status entry and Build impact**: readings (a)-(t) map onto E48
  (1)-(17), "What `upgrade` is", and answers (a)-(d). Build impact
  items (1)-(7) cover every letter. (3), (4) and (5) say "differs" for
  the three answers that change the build; (3) matches `sweep_00`'s
  `v < now` on both axes.
- **Removed lines**: all 22 '-' lines checked. 17 are insertion points
  with every word kept. 5 are intended replacements:
  - the `upgrade` synopsis's `--keys` and `--sibling`;
  - the refusal list's "keyless" (2 lines);
  - E45's "given no keys or seeds".

  No vector or requirement is lost. The r24 M1 vector keeps every flag
  and adds the witness, the TLV keying and `--first-hot-child C`.

## Critical

None.

## Important

### I-1: "no mainnet card is minted while Pr is unregistered" is stated as a *default* for one vector, and leaves "the card above" and the other mainnet vectors inconsistent

L7078-7080 (§5c r24 M1) and L9371-9373 (§7 `upgrade` bullet).

- **A new rule where the spec has none.** §5c now says "(*default*,
  E48: no mainnet card is minted while Pr is unregistered, §9 Q35)".
  The spec has no such minting refusal. §9 Q35 (L11186) says no mainnet
  card may be *engraved*, and the minting refusal is the build's plan
  D7 (`check_mint_allowed`). The E47 fold withdrew exactly this claim
  from "Order of the run" at r66 m-3 / r67, because "the spec states no
  such refusal". Stated here as a *default*, it becomes a rule that
  every other mainnet vector breaks:
  - §3's vectors "on mainnet and on signet";
  - the r39 I-1 upgrade vector (L5779 ff.), on the default network,
    mainnet;
  - above all the r21 I2 vector (L5315): "a funded BIP 48 2-of-3 at
    `m/48'/0'/0'/2'` … upgraded with …".
- **"The card above" no longer matches.** The r24 M1 vector names "the
  shared-letter BIP 48 card above (A, C1, C2), on testnet at
  `m/48'/1'/0'/2'`", but "the card above" is r21 I2's card at
  `m/48'/0'/0'/2'`. The build runs r21 I2 on testnet too
  (`m13b_upgrade_kits.rs:28`: "C1 and C2 share letter C (testnet's
  `m/48'/1'/0'/2'`: `upgrade` …"), and all its `upgrade` vectors
  (`m13b_common` default network, `r21_tip()` with
  `anchor(Network::Testnet)`). The fold moved one vector and left its
  source vector on mainnet.
- **A mismatch with the build.** A port that reads the new *default*
  refuses the r21 I2 and r39 I-1 vectors as written. A port that does
  not read it runs vectors the build cannot run.

Fix:
1. In §5c r24 M1 replace the parenthesis with "(as the build runs it:
   the build refuses mainnet minting while Pr is unregistered, plan D7,
   §9 Q35; the spec states no such refusal)".
2. In r21 I2 (L5315) write "at `m/48'/0'/0'/2'` (the build runs it on
   testnet at `m/48'/1'/0'/2'`)".
3. Add one sentence where §7 introduces the vectors, or in the E48
   status entry: "the build runs every `create` and `upgrade` vector off
   mainnet (plan D7); a vector's network changes no outcome but its
   paths' coin type".
4. Keep the §7 bullet's "and the build refuses to mint one", which is
   already attributed to the build.

## Minor

### m-1: the r39 I-1 vector's new "refused before the proof" holds only if its md1 keys or fingerprints `@1`, which the vector does not say

L5783-5785. E48 (14) compares the hot seat with the md1 before the
proof only by its xpub or declared fingerprint. "A seat the md1
neither keys nor fingerprints is left to the witness", which is
checked in the proof. The vector does not say whether its md1 carries
a Fingerprints TLV or a Pubkeys TLV. If it is keyless (as its "the
md1's `@1` key is child A/24/i" allows), it also needs a witness,
which the vector does not give either. The build's vector uses an md1
with a Fingerprints TLV, nothing keyed, and the wallet's descriptor as
witness (`m13b_common` defaults, `m13b_upgrade_vec_r21i3_hot_rerun`).

Fix: "…`upgrade` of this template's md1 card (with a Fingerprints TLV
and no Pubkeys TLV, and the wallet's descriptor as its seating witness,
E48), …; since any other `@1` fails the (0, 0) decode check (refused
before the proof by the declared fingerprint, §7 `upgrade`, E48)".

### m-2: §2 still says every receiving address derives from mk1 cards or confirmed seeds

L3118-3121: "`member` and `address` require mk1 cards, or seeds seated
by the card's seat map and confirmed as §5c requires, so every address
that receives funds is derived from mk1 cards or from confirmed seeds."
Under (b) a fully keyed card's addresses derive from its Pubkeys TLV
alone. FOLD-e48 says the sentence "concerns the seats a card does not
key", but it does not say so. Fix: "`member` and `address` require, for
every seat the card's Pubkeys TLV does not key, mk1 cards or seeds …,
so every address that receives funds is derived from the card's own
xpubs, mk1 cards or confirmed seeds."

### m-3: `export` still requires keys or seeds on a fully keyed card, with no reason given

§7 `export` synopsis (L9832): "`(--keys … | --seeds …`". After (b),
`member` and `address` run on the card alone, but the heir's scan does
not. That is defensible: E46 ties `export`'s seating and child discovery
to seeds. But a reader will take it as an oversight. FOLD-e48 flags it.
Fix: one sentence in §7 `export`: "Unlike `member` and `address` (E48),
`export` requires `--keys` or `--seeds` on a fully keyed card too: …
<the reason, e.g. child discovery and the bundle's seeds>", or extend
(b) to `export` if the spec thread prefers.

### m-4: Build impact (3) describes the change as if the build already had it

L2727-2731: "(3) (l) the sweep trigger: differs; `upgrade::sweep_00`
counts a height lock at the tip as past (`v <= now` for heights, `v <
now` for times kept)". The build has `if v < now` for both axes
(`upgrade.rs:559`). The sentence reads as a description of the build.
Fix: "differs: `upgrade::sweep_00` has `v < now` on both axes and must
use `v <= now` for heights (`v < now` kept for times), so …".

### m-5: the sweep message and the deadline guardrail now disagree about a height lock at the tip, and the spec says the guardrail is unchanged without saying why

L7810-7812 with L8112-8116. Under `--min-lead 0` a member whose height
lock equals the tip passes the guardrail ("a lock exactly at the tip
passes", E36). Yet the spec now says, a few lines away, that such a
lock "spends in the next block". The guardrail exists to stop handing
out a member whose heir path opens at once. The fold's reason ("it
guards a new deposit, not coins already there") does not cover that:
a new deposit to such a member is spendable by the heir in the next
block. It is a *default* (E36), so no ruling is at stake. The spec
should either say why the tie is kept or align it.

Fix, either:
- align: "…a height lock at or before `--height` is already past (it
  is final in the next block, §7a), a time lock at `--time` is not"
  (E36 amended, *default*, E48);
- or keep it, adding to the §6 "The trigger at the tip" sentence:
  "the guardrail keeps its tie rule under `--min-lead 0`, which an
  owner choosing lead 0 accepts: a deposit to a member whose height
  lock equals the tip is spendable by that path in the next block".

### m-6: the r24 M1 vector's two new inputs are not tied to its outcome

L7078-7082 adds `--first-hot-child C` and "a seating witness". The
vector's result is still "refused although only C1 is given". The
refusal is the shared-parent-letter check, which (15) places "after
the parent lookup", in the hot-child run. The history check comes
later, so `--first-hot-child C` does not change the result, while the
witness is needed to get past admission. Say so, so a port does not
think the history input is what refuses. Fix: "…`--first-hot-child C`
(the CLI replay rule; the refusal comes before the history check)…".

## Nit

### n-1: "`member --for-spend`'s print" cites a text the spec does not give

L7803: "(§7a, "final at the next block: …", and `member
--for-spend`'s print)". The spec never quotes that print, as FOLD-e48
admits. Fix: drop "and `member --for-spend`'s print".

### n-2: the `upgrade` synopsis nests `--sibling-keys` under `--sibling` but not under `--bundle-card`

L9201 `[--bundle-card …]`. `create`'s synopsis has `[--bundle-card
<mr1|md1> [--sibling-keys …] …]`, and E48 (6) recognises a keyed copy
given as a bundle card. Fix: the same nesting.

### n-3: the sweep's "a card with a seat its Pubkeys TLV does not key" does not say which card

L7820-7822. The commands run on the minted `mr1` card. Say "on a
minted card with a seat its Pubkeys TLV does not key (that is, an md1
that was not fully keyed)".

### n-4: `member`'s synopsis still shows the key-or-seed group as mandatory

L9466. The prose (L9479-9481) says it may be left out. Mark it
`[(--keys … | --seeds …)]` in the synopsis for `member` and `address`,
or leave the prose as the only statement.
