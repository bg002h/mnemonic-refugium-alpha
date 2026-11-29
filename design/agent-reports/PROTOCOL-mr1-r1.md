# PROTOCOL-mr1-r1 — Protocol-facts fact-check of design/SPEC_refugium_mr1.md @ 454cfb1

Lens: PROTOCOL FACTS. Scope: consensus/standardness facts (BIP 65/68/112),
BIP 388/389 wallet-policy facts, BIP 379 miniscript semantics, Bitcoin Core
RPC behaviour (`scantxoutset`, `importdescriptors`), and claims added in the
2026-09-26 fold. Design opinions, funds-safety and encoding are out of scope.

Sources used: `scripts/factcheck/sources/{bip-0065.mediawiki,
bip-0068.mediawiki, bip-0379.md, bip-0388.mediawiki, bip-0389.mediawiki,
slip-0173.md}`; Bitcoin Core source at `/scratch/code/bitcoin`
(HEAD `64a7c7cbb975cb3c3f25a3f784779f32cd95ebaa`, 2025-10-13, tags up to
v30.0 fetched); rust-miniscript `ff4732e` results already captured in
`scripts/factcheck/factcheck-output.txt` (rerun not repeated; unchanged
since it is a committed, byte-identical gate artifact per the fold commit).

## Counts

0 / 1 / 0 / 0

(NC / NI / NM / NN — 0 Critical, 1 Important, 0 Minor, 0 Nit)

## Claims checked

| # | Claim (section) | Verdict | Source quote / evidence |
|---|---|---|---|
| 1 | `older(1)` still needs one confirmation, i.e. spendable in the block after funds confirm (§5) | CORRECT | BIP 68 code: `nMinHeight = nCoinHeight + (nSequence & MASK) - 1`; for value 1, `nMinHeight = nCoinHeight`. The earliest actual next block is `nCoinHeight+1` (a block cannot be re-mined), and `scantxoutset`'s own confirmations formula (`tip - coin.nHeight + 1`, `src/rpc/blockchain.cpp:2408`) shows the coin already has 1 confirmation once tip==nCoinHeight. So `older(1)` is satisfied starting the block after the funding tx confirms, exactly as stated. |
| 2 | Minimum of each kind: height `after`→`after(1)`; time `after`→`after(500000000)`; block `older`→`older(1)`; time `older`→ one 512-s unit (§5) | CORRECT | BIP 65 / rust-miniscript: absolute locktimes have "a minimum value of 1" (factcheck-output.txt, CHECK PASS); `LOCK_TIME_THRESHOLD = 500,000,000` is the height/time discriminator (BIP 65, factcheck-output.txt CHECK PASS); BIP 68 mediawiki line 36: time-based relative locktime granularity is 512 s, so the minimum nonzero time-based value is one 512-s unit. |
| 3 | Time-based `after()` bound is 2³¹−1, giving 2038-01-19 (§5) | CORRECT | `bip-0379.md:135`: "`older(n)`, `after(n)` — 1 ≤ n < 2³¹". 2³¹−1 = 2,147,483,647 s since epoch = 2038-01-19T03:14:07 UTC (already machine-verified per the settled list). |
| 4 | `--time` for `mr current` is median time past (MTP), unix seconds (§7) | CORRECT | Bitcoin Core `src/validation.cpp:160-165`: "BIP113 requires that time-locked transactions have nLockTime set to..." checked against `active_chain_tip.GetMedianTimePast()`; `ContextualCheckBlock` (`src/validation.cpp:4237-4238`) uses `pindexPrev->GetMedianTimePast()` as the locktime cutoff once BIP113 is enforced (long since activated on mainnet). |
| 5 | `--lead` duration converted to blocks "at 600 s per block" for height locks (§7) | CORRECT (approximation, not a hard consensus constant) | 600 s (10 min) is Bitcoin's difficulty-retarget target interval, the standard estimator; not a consensus-enforced constant, but the only reasonable one and consistently used elsewhere in the spec's own Δ-per-year math (`52,560` = 144 blocks/day × 365). No defect. |
| 6 | `importdescriptors` JSON emitted with `"active": false` on every entry (§7 `export`) | CORRECT / consistent with Core's own default | Core source `src/wallet/rpc/backup.cpp:151`: `const bool active = data.exists("active") ? data["active"].get_bool() : false;` and `:310`: `RPCArg::Default{false}`. Setting it explicitly to `false` matches Core's own default (non-active, watch-only import) — appropriate for a recovery scan that must not start generating change addresses. |
| 7 | `scantxoutset` documented as "one pass over the UTXO set" for the default (1,280-descriptor) export (§7 `export`) | CORRECT | Core `src/rpc/blockchain.cpp:2266-2420` (`scantxoutset`, action "start"): a single `CCoinsViewCursor` is obtained once and `FindScriptPubKey` walks it once against a `std::set<CScript> needles` built from *all* scan objects; descriptor count changes only the needle-set size, not the number of cursor passes. |
| 8 | `--exhaustive` is described only as "slow" for ~1,215,360 descriptors / ~1.2×10⁸ scripts at range 100 (§7 `export`) | **QUALIFIED — see PF-2** | See finding below: Core's HTTP RPC layer caps request bodies at `MAX_SIZE = 0x02000000` (32 MiB) (`src/serialize.h:32`, enforced via `evhttp_set_max_body_size(http, MAX_SIZE)` at `src/httpserver.cpp:471`, which applies to every RPC call including `scantxoutset`). A ~1.2M-descriptor JSON array of xpub-bearing descriptor strings is on the order of hundreds of MB to over a GB — the call cannot even be submitted as a single `scantxoutset` invocation, regardless of how much scan time is tolerated. |
| 9 | Scan-size arithmetic: `after(952560)`, Δ=26,280, tip 900,000 → e_hi = 19; 20 epochs × 32 × 2 = 1,280 descriptors; exhaustive = 18,990 epochs, 1,215,360 descriptors, ≈1.2×10⁸ scripts at range 100 (§7) | CORRECT (recomputed independently) | e_hi: deadline(18) = 952,560+18×26,280 = 1,425,600 = tip+horizon exactly (not beyond) → first epoch strictly beyond is e=19, deadline 1,451,880. Max exhaustive epoch: deadline(18,989)=499,998,480 < 500,000,000 (admitted); deadline(18,990)=500,024,760 ≥ 500,000,000 (refused) → 18,990 epochs (0…18,989). 18,990×64=1,215,360; ×100=121,536,000 ≈ 1.2×10⁸. All match the spec exactly. |
| 10 | Bitcoin Core 24.2–28.4 refuses the `<0;1>` multipath descriptor spelling (§7a) | CORRECT (as far as verifiable) | Bitcoin Core git history: multipath descriptor support (`<0;1>`) landed via PR #22838, merged as `f93d5553d1`, present starting with tag `v29.0` — no `v28.x` tag contains it. So "24.2–28.4 refuse it" is consistent with the actual merge point. |
| 11 | Bitcoin Core 29.4–31.1 "unproven" for `<0;1>` (§7a, citing "md's coordinator table") | NOT INDEPENDENTLY VERIFIABLE HERE | This is a citation of another project's (`md`) own compatibility-testing table, not a Bitcoin Core or BIP fact this repo's sources can confirm or deny; the local Core checkout's newest fetched tag is `v30.0`, so `v31.x` version numbers cannot be checked against local tags. Flagged as out of reach of the primary sources in scope, not as an error. |
| 12 | `mr` prefix unregistered; `md`/`mk`/`ms` registered in SLIP-0173 (§3) | CORRECT (settled, re-confirmed) | `slip-0173.md` lists `md`, `mk`, `ms`; no `mr` or `mt` entry. |
| 13 | Locked-branch splitting uses BIP 379 combinators `or_b`, `or_c`, `or_d`, `or_i`, `andor` (§5) | CORRECT (names/semantics match) | `bip-0379.md:93-96,89`: exactly these five combinator names and forms are defined, including `andor(X,Y,Z)` = "(X and Y) or Z" — consistent with the spec's `[X∧Y, Z]` split. (The choice to split this way is a design decision, not itself a sourced protocol fact, and is out of this lens's scope.) |

## Findings

### PF-1 — Important — §7 `mr export --exhaustive` / §9 Q3

**What is wrong:** The spec presents `--exhaustive` (~1,215,360 descriptors,
~1.2×10⁸ scripts at range 100) as merely "slow," implying it is a single
`scantxoutset` call that simply takes longer than the default case. It does
not account for Bitcoin Core's HTTP RPC request-body cap.

**Correct fact, with source:** Bitcoin Core's RPC HTTP server rejects any
request body larger than `MAX_SIZE = 0x02000000` (32 MiB) —
`src/serialize.h:32`, wired in via `evhttp_set_max_body_size(http, MAX_SIZE)`
at `src/httpserver.cpp:471`, applied to all RPC calls including
`scantxoutset`. A JSON array of ~1.2M descriptor strings, each containing at
least one xpub (111 base58 chars) plus key-origin and multipath/derivation
syntax, is at minimum on the order of 150–300+ bytes per descriptor even for
a minimal single-key template — i.e. roughly 180 MB–360 MB minimum, and
correspondingly larger for any multisig template (the spec's own worked
example templates in FACTCHECK §3/§4 run 2-of-3 and 3-of-14-key trees). This
is 6–30× over the 32 MiB ceiling regardless of the (unspecified, still-open
per §9 Q3) default template's exact size. The RPC call itself is refused by
Core's HTTP layer before `scantxoutset`'s scanning logic ever runs — this is
a hard block, not merely slowness.

**Fix:** State the RPC body-size ceiling explicitly and either (a) document
that `--exhaustive` must be split into multiple `scantxoutset` calls (batches
of scan objects, each under ~32 MiB), each still a full pass over the UTXO
set — meaning the "one pass" framing that legitimately holds for the default
case does not extend to `--exhaustive`, which costs one pass *per batch* —
or (b) cap `--exhaustive` output at whatever batch size Core will accept and
tell the heir it is `N` sequential scans, not one.

## Notes for the fold

- All arithmetic claims recomputed in the "Claims checked" table (e_hi=19,
  18,990 epochs, 1,215,360 descriptors, 1.2×10⁸ scripts) check out exactly;
  no defect there.
- The BIP 65/68/112/379/388/389 and SLIP-0173 claims already covered by the
  "Settled" list in the dispatch brief were re-spot-checked (items 1-4,
  12-13 above) rather than re-derived from scratch, and all hold.
- Item 11 (Core 29.4–31.1 "unproven") is a citation of another project's
  (`md`) internal compatibility table, not verifiable against the primary
  sources available to this review; not counted as a finding either way.
