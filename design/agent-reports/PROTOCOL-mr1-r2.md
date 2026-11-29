# PROTOCOL-mr1-r2 — Protocol-facts fact-check of design/SPEC_refugium_mr1.md @ 5522c0d

Lens: PROTOCOL FACTS, round 2. Scope: claims added/changed since `454cfb1`
(`git diff 454cfb1 5522c0d -- design/SPEC_refugium_mr1.md`) about BIP
32/65/68/87/379/388/389, miniscript semantics, Bitcoin Core/Satellite RPC
behaviour, md-codec/md-cli behaviour, and signer realities. Does not redo
`FACTCHECK-mr1.md` or `PROTOCOL-mr1-r1.md`'s already-verified list, and does
not re-derive `ENCODING-PROTOCOL-mr1-r2.md`'s per-`Tag`-variant walk-totality
finding (EP2-1/EP2-2) — those are that report's own new findings, referenced
here only where this review independently re-confirmed the underlying wire
facts (`Tag::TapTree = 0x05`, no `AndN` tag) from the same source files.

Sources used: `scripts/factcheck/sources/{bip-0068.mediawiki,
bip-0379.md, bip-0388.mediawiki, bip-0389.mediawiki}`; BIP 87 and BIP 48
fetched from `raw.githubusercontent.com/bitcoin/bips/master/`; Bitcoin Core
source at `/scratch/code/bitcoin` (`src/rpc/util.cpp`,
`src/rpc/blockchain.cpp`); `bitcoin-cli getblockchaininfo` (read-only) for
the block-time-average sanity check; md-codec source at
`/scratch/code/shibboleth/descriptor-mnemonic/crates/md-codec/src`
(`identity.rs`, `tag.rs`, `varint.rs`) and md-cli source at
`crates/md-cli/src/seat/{satisfy.rs,directive.rs}`.

## Counts

0 / 0 / 1 / 0

(NC / NI / NM / NN — 0 Critical, 0 Important, 1 Minor, 0 Nit)

## Claims checked

| # | Claim (section) | Verdict | Source quote / evidence |
|---|---|---|---|
| 1 | Duplicate keys are refused (BIP 388) (§4 seating) | CORRECT | `bip-0388.mediawiki:193`: "The public keys obtained by deserializing elements of the key information vector must be pairwise distinct." |
| 2 | Role-distinct account example `m/48'/0'/i'/2'` or BIP 87 `m/87'/0'/i'` (§4) | CORRECT | BIP 48: `m / purpose' / coin_type' / account' / script_type' / change / address_index`, purpose=48', script_type 2'="Native Segwit (p2wsh) `m/48'/0'/0'/2'`" — `i'` sits at the `account'` slot exactly as the spec's example places it. BIP 87: `m / purpose' / coin_type' / account' / change / address_index`, purpose=87' — same placement of `i'` at `account'`. |
| 3 | `[fingerprint/path]xpub` "satisfies" test: origin path equality, plus fingerprint match only if the slot declares one (§4 heir seating rule, "md's own test") | CORRECT | `md-cli/src/seat/satisfy.rs:111-119`: `fn satisfies` returns `false` if `card.card.origin_path != decl.path`; else matches on `(decl.fingerprint, card.card.origin_fingerprint)`: `(Some(want), Some(have)) => want==have`, `(Some(_), None) => false`, `(None, _) => true`. Exactly the rule as stated. |
| 4 | `@i` numbering is the card's stored (first-occurrence-renumbered) numbering, not what the user typed (§4) | CORRECT | `md-codec/src/identity.rs` — `compute_wallet_policy_id`/`compute_wallet_descriptor_template_id` both call `canonicalize_placeholder_indices` on a clone before hashing (lines 194-195, 83-84), and the `compute_wallet_policy_id_canonicalizes_first` / `wdt_id_invariant_to_placeholder_ordering` tests confirm two differently-typed placeholder orderings (`@1,@0` vs `@0,@1`) collapse to the same id — i.e. the *stored*, canonicalized numbering is what's checked, not the input order. |
| 5 | The (0, 0) `WalletPolicyId` covers fingerprint presence/bytes, not just the xpub (§2, §4: "the stub binds the (0, 0) policy id... a card minted from a wrong record still passes the stub check" only because the id is xpub-based, but a fingerprint mismatch changes it) | CORRECT | `identity.rs:263-278`: `compute_wallet_policy_id`'s per-`@N` record includes a `presence_byte` (fp bit + xpub bit) and appends the raw fingerprint/xpub bytes when present; test `walletpolicyid_partial_keys_distinct` confirms adding/removing an `fp` changes the id. |
| 6 | `md`'s `--seat` directive grammar `@i=<chunk-set-id>[#k]` (§4, "Seating reaches stock `md` as printed `md … --seat '@i=<chunk-set-id>[#k]'` directives... with md's `#k` ordinal where chunk-set ids collide") | CORRECT | `md-cli/src/seat/directive.rs:1,39,51`: "`--seat '@i=<chunk-set-id>'`, defined"; `SeatDirective` parses `@i=<chunk-set-id>` or `@i=<chunk-set-id>#<k>` — 1-based ordinal, `None` for the bare form — matching the spec's `[#k]` optional-suffix notation exactly. |
| 7 | `Tag::TapTree` is wire tag `0x05`; `and_n(X,Y)` "has no tag of its own... arrives as `andor(X,Y,0)`" (§5) | CORRECT (independently re-confirmed) | `md-codec/src/tag.rs:105,169`: `Tag::TapTree => (0x05, None)` / `0x05 => Ok(Tag::TapTree)`. Grep of `tag.rs`/`descriptor_route.rs`/`to_miniscript.rs` for `AndN` returns no arm — no wire tag by that name exists. (Same underlying facts `ENCODING-PROTOCOL-mr1-r2.md`'s EP2-1/EP2-2 already flagged a *walk-totality* gap around; this entry only re-confirms the wire facts themselves, not that finding.) |
| 8 | md1 varint payload cap is exactly 2²⁹ − 1, giving chain-value cap `<536870910;536870911>` at epoch 8,388,607 slot 31 (§5 Branch) | CORRECT (recomputed independently) | `md-codec/src/varint.rs:13,103-105,140`: "payload range (max `2^29 - 1`)"; "(1 << 29) - 1 needs exactly 29 payload bits." Recomputed: `c = 2·(32·8388607+31) = 536,870,910`; `c+1 = 536,870,911 = 2²⁹−1` exactly, and `e=8,388,608` would push `c+1` over the cap. Matches the spec's stated bound and example exactly. |
| 9 | `scantxoutset`/`importdescriptors` per-descriptor `range` is capped at 1,000,000 ("also Core's per-descriptor range limit," §7 `export` batching) | CORRECT | `src/rpc/util.cpp:1322-1323`: `if (high >= low + 1000000) { throw JSONRPCError(RPC_INVALID_PARAMETER, "Range is too large"); }` — this is `ParseRange`, shared by both `scantxoutset` descriptor objects and `importdescriptors` range parsing. |
| 10 | Only one `scantxoutset` scan runs at a time (implicit in the batching/timing discussion, §7) | CORRECT | `src/rpc/blockchain.cpp:2201,2212`: `static std::atomic<bool> g_scan_in_progress;` ... `if (g_scan_in_progress.exchange(true)) { throw JSONRPCError(RPC_INVALID_PARAMETER, "Scan already in progress"...); }` (re-confirmed; unchanged since round 1's related finding). |
| 11 | Historical Bitcoin block time is "just under 10" minutes, used to justify the 9-min/block date-estimation constant erring early (§6 "Dates are estimates") | CORRECT (order of magnitude, live-node spot check) | `bitcoin-cli getblockchaininfo` (read-only): height 968,798, mediantime 1,790,489,655; genesis time 1,231,006,505 (2009-01-03T18:15:05Z). Mean interval = (1,790,489,655 − 1,231,006,505) / 968,798 ≈ 577.5 s ≈ 9.63 min — "just under 10," and the spec's 9-min constant is below it, consistent with "errs early." |
| 12 | `mr create`/`upgrade` suggested default delta 65,536 blocks = 39,321,600 s (§4) | CORRECT (arithmetic) | 65,536 × 600 s/block (10 min/block) = 39,321,600 exactly. |
| 13 | Minimum delta 16,384 blocks ≈ 114 days at 10 min/block; time-lock floor 9,830,400 s "the same span" (§4) | CORRECT (arithmetic) | 16,384 × 600 = 9,830,400 s = 113.78 days ≈ 114 days. |
| 14 | "At the floor, a 10-year horizon is 37 epochs from the anchor (2,368 descriptors...)" (§4, Δ=16,384) | CORRECT (recomputed) | 10-year horizon in blocks (per spec's own §7 formula, 9 min/block, 365.25-day years) = 584,400. With anchor H=0, Δ=16,384: first e with `e·16384 > 584,400` is e=36 (35.67→36); scanned epochs 0…36 = 37 epochs × 64 (32 slots × 2 chains) = 2,368 descriptors. Matches exactly. |

## Findings

### PF2-1 — Minor — §4, minimum-delta bullet ("the exhaustive scan of a height set to 500,000,000 is 30,460 epochs, 1.95 B scripts")

**What's imprecise:** Unlike the immediately preceding clause in the same
sentence (the 37-epoch/2,368-descriptor figure, which is anchored at H=0 and
reproduces exactly, see table row 14), this clause gives no anchor height H
for the height-cap calculation, so "30,460 epochs" cannot be checked by a
reader against the stated inputs (Δ=16,384, cap=500,000,000). Recomputing
`e_max` = the largest e with `H + e·16384 < 500,000,000` for the two most
natural candidate anchors gives:

- H = 0 (matching the anchor used two clauses earlier): 30,518 epochs (0…30,517) — off by 58 (+0.19%).
- H = 900,000 (the tip value the spec's own §7 Recovery worked example uses): 30,463 epochs (0…30,462) — off by 3 (+0.01%).

Neither reproduces 30,460 exactly; H ≈ 943,360 is the value that does, but
that number appears nowhere else in the spec. The downstream figures
derived from the epoch count (1.95 B scripts, ~4 days) are internally
consistent with *whichever* of these nearby epoch counts is used (all give
1.94–1.95 B scripts and the same "about 4 days" at the measured 145 µs/script
+ 30 s/batch rate), so nothing here changes a guardrail, a refusal, or a
guarantee — this is a reproducibility/precision gap in an illustrative
number, not a wrong or funds-relevant fact.

**Fix:** State the anchor height (or "H=0, worst case") the 500,000,000-cap
exhaustive-scan example uses, matching the style of the 37-epoch clause
right before it in the same sentence.

## Notes for the fold

- All items newly added since `454cfb1` that touch BIP 388 (duplicate-key
  refusal), BIP 87/48 (account-path examples), md-codec's `WalletPolicyId`/
  `WalletDescriptorTemplateId`/varint internals, md-cli's `satisfies()` test
  and `--seat` grammar, and Bitcoin Core's `scantxoutset`/`importdescriptors`
  range cap and single-scan-at-a-time behaviour check out exactly against
  the cited source lines.
- The §5 locked-branch walk's `Tag::TapTree`/`and_n` wire facts were
  independently re-confirmed (table row 7) rather than re-derived; the
  walk-totality gap around them is `ENCODING-PROTOCOL-mr1-r2.md`'s finding
  (EP2-1/EP2-2), not duplicated here.
- No Critical or Important protocol-fact defect found in the round-2 diff.
