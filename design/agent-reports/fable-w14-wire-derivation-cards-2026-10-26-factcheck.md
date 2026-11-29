# Fact-check: fable-w14-wire-derivation-cards-2026-10-26.md

Checked at mnemonic-refugium `4eb04410` (working tree unmodified for tracked files), refugium-wallet `f081c7b`, mnemonic-toolkit as present. Paths are relative to `/scratch/code/shibboleth/mnemonic-refugium` unless stated; `codec` = `crates/mr-codec/src`, `cli` = `crates/mr-cli/src`; `spec` = `design/SPEC_refugium_mr1.md`. BIP texts re-fetched from bitcoin/bips master (bip-0085, bip-0032, bip-0039) and grepped. Design merit not judged. "Report" line numbers are the report file's own.

| # | Claim | Report loc | Verdict | Evidence |
|---|---|---|---|---|
| 1 | Spec is 28,145 lines | L3 | OK | `wc -l spec` = 28145 |
| 2 | Repos at mnemonic-refugium 4eb04410, refugium-wallet f081c7b | L3 | OK | `git log --oneline -1` in each |
| 3 | Toolkit `final_word.rs` and `cmd/final_word.rs` exist | L3 | OK | `ls` both under mnemonic-toolkit/crates/mnemonic-toolkit/src |
| 4 | `scripts/factcheck/sources/` holds only BIP 65, 68, 379, 388, 389, SLIP-173 | L3 | OK | `ls` shows exactly those six files |
| 5 | No local BIP-85/32/39 text under /scratch/code/shibboleth | L3 | OK | `find` for bip-0085/0032/0039 names: only Go `bip85/` code dirs, no BIP text |
| 6 | BIP-85 path `m/83696968'/39'/{language}'/{words}'/{index}'` | L3 | OK | bip-0085 L117 |
| 7 | HMAC-SHA512 key `bip-entropy-from-k`, message k | L3 | OK | bip-0085 L56 |
| 8 | BIP-85 states no bound on the index | L3 | OK | grep of bip-0085: no index range stated |
| 9 | 256 bits kept for 24 words; every level hardened | L3 | OK | bip-0085 L115 ("256 bits for 24 words"), L56 ("fully hardened derivation path") |
| 10 | BIP-32 hardened indexes 2^31 … 2^32-1 | L3 | OK | bip-0032 L66 |
| 11 | Invalid child key (parse256(IL) >= n or ki = 0) skipped, probability below 2^-127 | L3 | OK | bip-0032 L81 |
| 12 | Invalid master key (IL = 0 or >= n) | L3 | OK | bip-0032 L152 |
| 13 | Fingerprint = first 32 bits of Hash160 of the public key | L3 | OK | bip-0032 L124-126 |
| 14 | BIP-39: 256 + 8 = 264 bits = 24 words, 11-bit groups | L3 | OK | bip-0039 L47, L65 |
| 15 | `HOT_RESERVED = 16` at `bip85.rs:38-40`; indexes 0 … 15 hot | L11 | OK | `codec/bip85.rs:38-40` |
| 16 | Spec L9818-9831 reserves 270,028 … 278,219 for root chains; "16 … 270,027 or above 278,219" | L11, L116 | OK | spec L9818-9831 |
| 17 | `BASE(coin) = 270028 + 4096·coin` at `bip85.rs:129-133` | L11 | OK | `codec/bip85.rs:129-133` |
| 18 | `root.rs:144-151` holds `coin()` (0 mainnet, 1 otherwise) and `base()` | L11 | WRONG | `coin()` is `codec/root.rs:263`, `base()` `codec/root.rs:268`; `cli/root.rs:144-151` is the end of a different function |
| 19 | Coin 0 = 270,028 … 274,123, coin 1 = 274,124 … 278,219 | L11 | OK | 270028+4095 = 274123; 270028+4096 = 274124; +4095 = 278219 |
| 20 | Chain walks one shared index counter over the mask letters (`bip85.rs:211-259`) | L12 | OK | `codec/bip85.rs:211-260` (`let mut i = base;` L211, `i += 1` L226) |
| 21 | ... and spec L13608-13624 states it | L12 | WRONG | L13608-13624 is the recommended-route prose and the start of the chain intro; the chain pseudocode is spec L13624-13638, the prose L13641-13647 |
| 22 | Letter D on mask {B, D} found after B's link, never at D's first index (spec L13626-13629) | L12, L43 | WRONG | content true but at spec L13644-13647; L13626-13629 is the `BASE`/`chain` pseudocode header |
| 23 | Letter test `ent[0] >> 4 == L` at `bip85.rs:240` | L12 | OK | `codec/bip85.rs:240` |
| 24 | Letter test in spec L13602-13606, from BIP-39 word 1 = top 11 bits | L12 | WRONG | spec L13619-13621 ("letter = `hmac[0] >> 4`"); L13602-13606 is root-mode prose |
| 25 | Walk skips invalid k and invalid child master (`bip85.rs:228-251`) | L12 | OK | `codec/bip85.rs:228-251` |
| 26 | Grown child depends on the parent's passphrase (`seeds.rs:841-856`; spec L13505-13511) | L13 | OK | `codec/seeds.rs:841-854` derives from `self.seed`; spec L13509-13511 |
| 27 | `mr child` accepts a letter-A root only via `read_root` (`child.rs:97-131`) | L14 | OK | `cli/child.rs:97` `read_root(1,&text)` |
| 28 | `read_root` → `check_root` at `root.rs:64-78` | L14 | WRONG | `codec/root.rs:152-156` (`read_root`), `codec/root.rs:185` (`check_root`); L64-78 is `tail_published`/`draws_entropy` |
| 29 | `child.rs:155-200` matches each seat by fingerprint against the card's Fingerprints TLV | L14 | OK | `cli/child.rs:155-200` |
| 30 | `child.rs:242-246` card-level refusal when nothing matches | L14 | OK | `cli/child.rs:242-246` |
| 31 | `create --root` checks root-child seat `--keys` by fingerprint and xpub (spec L21685-21700, T20c/T20r) | L15 | OK | spec L21683-21700 |
| 32 | `rootrun.rs:336-351` refuses a `--seeds` seed whose letter a mask lists but is not that child | L15 | OK | `cli/create/rootrun.rs:335-352` |
| 33 | `rootrun.rs:501-515` joins children into the seed set; same-seed guard sees them (spec L16563-16565) | L15 | OK | `rootrun.rs:501-514`; spec L16564-16565 |
| 34 | W1 windows 278,220 … 282,315 and 282,316 … 286,411; "above 286,411" | L21 | OK | 278220+4095 = 282315; 278220+4096 = 282316; +4095 = 286411 |
| 35 | 270,028 + 2·4096 = 278,220 | L21 | OK | 270028+8192 = 278220 |
| 36 | `root::coin` yields only 0 or 1 | L21 | OK | `codec/root.rs:263` → `network.rs:40-45` returns 0 or 1 |
| 37 | `chain_probe` bound `base + window <= 2^31` (`bip85.rs:192-196`) | L21 | OK | `codec/bip85.rs:192-196` |
| 38 | W2: BASE(2) = 278,220 = BASE2(0) | L22 | OK | 270028+2·4096 = 278220 |
| 39 | Interleaving "moves ... every signet root vector (spec L13651-13667, L13700-13717: 40 published indexes)" | L22 | WRONG | explicit signet indexes in those ranges: 15+2 (chain vectors) + 2+7+2 (mask vectors) = 28; all networks 58; with elided "…" lists 54 signet. No reading gives 40 |
| 40 | T5 refuses a seated root (spec L13697-13699) | L23 | OK | spec L13697-13698 |
| 41 | `mr`'s `Network` has no third coin (`root.rs:144-147`) | L25 | WRONG | citation: `Network` is `codec/network.rs:10-20`, `coin_type` L40-45; the fact itself is true (Main, Signet, Testnet, Regtest → 0 or 1) |
| 42 | Property (ii): letter taken, two seats with one letter are one seed (spec L14358-14359) | L43 | WRONG | spec L14360-14361; L14358-14359 is the A, C, B, D seat-map vector |
| 43 | 12-word refusal (spec L13540-13549) | L43 | OK | spec L13540-13549 |
| 44 | Cost: 16 tries/letter; 15 letters ≈ 480 HMACs + 15 PBKDF2 ≈ 31,000 HMAC-SHA512 | L45 | OK | 15·16·2 = 480; 15·2048 = 30,720; total 31,200 |
| 45 | (15/16)^4096 = e^-264.4 ≈ 2^-381 | L45 | OK | 4096·ln(15/16) = -264.35; /ln2 = -381.4 |
| 46 | Code's own bound "below 2^-380" at `bip85.rs:88-93` | L45 | OK | `codec/bip85.rs:88-92` |
| 47 | Over 15 letters still below 2^-377 | L45 | OK | 15·2^-381.4 = 2^-377.5 |
| 48 | Expected last index ≈ 16·(ln 15 + 0.58) ≈ 53 | L45 | OK | 16·(2.708+0.58) = 52.6 |
| 49 | Fingerprints TLV written on every card (spec L146) | L51 | OK | spec L146-147 |
| 50 | T2 refuses `--no-fingerprints` on a root card (spec L10300-10303) | L51, L130 | OK | spec L10299-10303 |
| 51 | Child xpub path `m/270028'/coin'/(32·r+i)'` (`layout.rs:262`, spec L10702-10716); rounds field spec L10848-10857 | L53 | OK | `codec/layout.rs:262` `PURPOSE_NUMBER = 270_028`; spec L10702, L10848-10857 |
| 52 | Card carries the network through the path's coin (spec L10709-10711) | L56 | OK | spec L10707-10711 |
| 53 | `child.rs:134-151` prints words on the seed-print channel | L54 | OK | `cli/child.rs:134-151` |
| 54 | `child.rs:33-50` has `--check`, `--letters`, card argument | L58 | OK | `cli/child.rs:33-50` |
| 55 | Letters must be distinct across every seed one person holds (spec L14395-14402) | L62 | WRONG | spec L14422-14425; L14395-14402 is the `--seeds`/`--word1` letter check |
| 56 | `export` takes at most 16 seeds (spec L10522-10524) | L62 | OK | spec L10522-10524 |
| 57 | `create` cannot see other cards' seeds and only prints the rule (spec L14400-14402) | L62 | WRONG | spec L14424-14425 |
| 58 | Fold I: "one card per seed set", K <= 8, one seat list/map/bundle/set id, m <= 32, spec L10172-10190 | L5, L68 | OK | spec L10171-10190 (quote at L10171 and L74) |
| 59 | Shape k uses chain c = 2·(S_total·e + σ); S_total <= 256; hot seat in exactly one shape | L68 | OK | spec L10181-10187 |
| 60 | Tests `fi_card_chain_formula_s_total`, `fi_card_create_epoch1_chain_moves_by_room` both in `crates/mr-codec/tests/` | L68 | WRONG | first: `crates/mr-codec/tests/fi1_layout.rs:1203`; second: `crates/mr-cli/tests/fi1_cards.rs:359` |
| 61 | Bundle kind-0 = another card by 32 bits of set id (spec L10473-10476; `header.rs:357-363`); at most 16 entries (`header.rs:138-140`) | L69 | OK | spec L10473-10476; `codec/header.rs:138-140, 357-363` |
| 62 | Sibling check spec L22350-22380 | L69 | OK | spec L22354-22382 |
| 63 | Seeds reused across cards at different seats (spec L13512-13516) | L69 | OK | spec L13512-13516 |
| 64 | 15 bits per seat at round 1 (spec L10857) | L69 | OK | spec L10856-10857 |
| 65 | GUI models a profile as several setups sharing a bundle; "bundle list on the card names sibling cards" (GUI L5424-5440) | L69 | OK | refugium-wallet `design/SPEC_ui_refugium_wallet.md` L5438-5439 |
| 66 | TERMS ruling: refuge = "one shape, one descriptor, one mr1 card" | L71 | OK | refugium-coordinator `status/design-q-cold-seat-derivation.md` L105 |
| 67 | `export` scans every shape (spec L10309-10311) | L76 | OK | spec L10309-10310 |
| 68 | One plate stub set per seat (spec L10276-10286) | L78 | OK | spec L10280-10289 |
| 69 | GUI profile = one encrypted file per profile (GUI L5317-5320) | L89 | OK | GUI spec L5317-5320 |
| 70 | Kind 3 reserved "for a later version" (spec L10495-10496) | L90 | WRONG | spec L10501-10502 |
| 71 | All 8 card flags assigned (`header.rs:73-90`) | L91 | OK | `codec/header.rs:73-90` |
| 72 | `"mr1/shape"` display id (spec L10269-10274) | L94 | WRONG | spec L10275-10279 |
| 73 | `build_kits` at `kits.rs:1729`; roles creator/heir/cosigner/helper at `kits.rs:90-100`; executor only a kit mode (spec L9516) | L94, L100 | OK | `codec/kits.rs:90-100, 1729`; spec L9516 |
| 74 | Both `after()`s move by e·Δ, anchor is the smaller (spec L12424-12430) | L100 | OK | spec L12424-12430 |
| 75 | `TEMPLATE_PRESETS` at `create.rs:379`; spec L22070-22075 | L100 | OK | `cli/create.rs:379`; spec L22070-22075 |
| 76 | `current.rs:88-109` has `--slot`, `--min-lead`, `--beyond-horizon`, no epoch | L101 | OK | `cli/current.rs:84-110` |
| 77 | First-receivable rule (spec L12509-12516, L22062-22066) | L101 | OK | spec L12509-12516; L22062-22065 |
| 78 | Six shape flags all assigned (`header.rs:95-108`) | L102 | OK | `codec/header.rs:95-108` |
| 79 | `guard.rs:66` 65,536 and `guard.rs:69` 39,321,600; floor 16,384 at `guard.rs:59` | L103 | OK | `codec/guard.rs:59, 66, 69` |
| 80 | Spec L11666-11668, L22053-22057, L22350 carry the 65,536 default | L103 | OK | spec L11666-11668, L22052-22057, L22350 |
| 81 | 52,560 blocks = 365 d; 31,536,000 s | L103 | OK | 365·144 = 52,560; 52,560·600 = 31,536,000 |
| 82 | Varint carries <= 2^29 - 1 (`header.rs:167`) | L103 | OK | `codec/header.rs:167` |
| 83 | Heights already default (spec L12458-12466) | L104 | OK | spec L12463-12466 |
| 84 | `anchor_height` < 500,000,000 (`header.rs:169`) | L104 | OK | `codec/header.rs:169` |
| 85 | `tip.rs:39` `DATE_SECONDS_PER_BLOCK` (540); `tip.rs:349-357` `height_when` | L104 | OK | `codec/tip.rs:39, 349-357` |
| 86 | Guardrail `Rate` 540/600/660 (`paths.rs:1504-1520`) | L104 | OK | `codec/paths.rs:1504-1522` |
| 87 | 570 s and 630 s per block for the 9.5/10.5 minute band | L104 | OK | 9.5·60 = 570; 10.5·60 = 630 |
| 88 | 15 spec lines say "9 minutes per block" | L104 | OK | `grep -c "9 minutes per block" spec` = 15 |
| 89 | Horizon 5 bits, 11 … 31 years (`header.rs:117-121`, spec L10419-10428, L27516) | L105 | OK | `codec/header.rs:117-121`; spec L10422-10428, L27515-27516 (range covers) |
| 90 | e_hi from horizon + 180 days (spec L20709) | L105 | OK | spec L20708-20710 |
| 91 | 6 bits give 11 … 63 | L105, L115 | OK | 2^6 - 1 = 63 |
| 92 | A newborn-age heir: 35-year gift falls beyond a 31-year cap for any heir under four | L5 | OK | 35 - 31 = 4 |
| 93 | `HORIZON_BITS = 5` at `header.rs:118` | L115 | OK | `codec/header.rs:118` |
| 94 | Horizon rule at spec L10419-10421 | L115 | WRONG | spec L10422-10428; L10419-10421 is the no-epoch-axis flag combination |
| 95 | Grammar line `horizon 5 bits + floor flag(0)` at spec L10197 | L115 | WRONG | spec L10205 (L10197 is prose before the grammar block) |
| 96 | Set-id preimage omits the horizon (spec L10260-10264) | L115 | WRONG | content true but at spec L10268-10273; L10260-10264 is text 30 |
| 97 | 79 vector files mention "horizon", 3 are named for it | L115 | OK | `grep -li horizon crates/mr-codec/tests/vectors/*` = 79; `ls | grep -i horizon` = 3 |
| 98 | `m4_hdr_*` horizon rows in TRACE | L115 | OK | `design/TRACE_mr_v0_1.md` L343 `m4_hdr_horizon_field`, L366 `m4_hdr_horizon_le10_refused` |
| 99 | GUI `EpochData` horizon wording at GUI L3895-3907 | L115 | WRONG | GUI L3895-3907 is "5.4 Numbers, dates and epochs"; `EpochData` occurs nowhere in the GUI spec |
| 100 | `ROOT_CHAIN_BASE` at `bip85.rs` L129-133; `chain_probe` L180-263 | L116 | OK | `codec/bip85.rs:131, 180-263` |
| 101 | Vectors with BIP-85 test xprv and `abandon ×23 art` (spec L13651-13667) | L116 | OK | spec L13655-13667 |
| 102 | 7th shape flag location, spec L10218-10220 | L122 | WRONG | spec L10218-10220 is the signet-test-cards note; the shape-flag list is spec L10203-10207 / `header.rs:95-108` |
| 103 | `fold_i_identity.json` exists; `m4_hdr_*` rows | L122 | OK | `crates/mr-codec/tests/vectors/fold_i_identity.json` |
| 104 | Reserved successor/addendum flags are fold J's (spec L10429-10445) | L123 | OK | spec L10430-10446 |
| 105 | `BUNDLE_COUNT_BITS` 4 → 5 gives 32 entries (`header.rs:138`, spec L10474) | L125 | OK | `codec/header.rs:138`; spec L10474; 2^5 = 32 |
| 106 | 116 vector files mention "bundle" | L125 | OK | `grep -li bundle crates/mr-codec/tests/vectors/*` = 116 |
| 107 | Set id omits the bundle list (L10262-10263) | L125 | WRONG | spec L10270-10272 |
| 108 | Kind-2 index 4 → 19 bits (`header.rs:146-148`, spec L10484-10486); 2^19 covers the grown windows | L126 | WRONG | `header.rs:146-148` OK, 2^19 = 524,288 > 286,411 OK; spec lines wrong: the 4-bit index is spec L10487-10488 |
| 109 | `m4_hdr_vec_bundle_child_*` vectors exist | L126 | OK | `vectors/m4_hdr_vec_bundle_child_eq_parent_refused.json` |
| 110 | Kind-2 entry without child flag covers its seed only (spec L10510-10514) | L126 | OK | spec L10508-10514 |
| 111 | "44 test files and 9 snapshots mention 65,536" | L127 | WRONG | files under `crates/` containing 65,536/65536/65_536 = 44 in total, including src, vectors and snapshots; under `tests/` excluding snapshots = 29; snapshots = 9 |
| 112 | 11 TRACE rows quote 65,536 | L127 | OK | `grep -c "65,536" design/TRACE_mr_v0_1.md` = 11 |
| 113 | Preset privacy note spec L22119-22126 | L127 | OK | spec L22121-22126 |
| 114 | "12 test files ... that print dates" | L128 | UNVERIFIABLE | no criterion stated; test files mentioning 540 / "9 min": 6 (mr-cli) + 5 (mr-codec) = 11 |
| 115 | "46 CLI snapshots that print dates" | L128 | WRONG | 46 = all files in `crates/mr-cli/tests/snapshots`; 31 contain a date |
| 116 | md-codec `canonicalize.rs:348` Fingerprints TLV, 4-byte master fingerprint | L130 | OK | `vendor/md-codec/src/canonicalize.rs:348-349` |
| 117 | `Evaluator::member_count` `paths.rs:717`; `Count::value` L503-505; `reading` L508-520; `in_quorum` L642 | L136 | OK | `codec/paths.rs:503-505, 511, 642, 717` |
| 118 | `hot_cold_guard` uses this per seat (`hot.rs:711-760`) | L136 | OK | `codec/hot.rs:711-762` |
| 119 | `RoleDecl` at `kits.rs:163`; letters mandatory for creator/heir/cosigner | L138 | OK | `codec/kits.rs:91-97, 163` |
| 120 | `same_seed` = equal fingerprints, else equal letters (`hot.rs:433-439`; spec L16565-16572) | L146 | OK | `codec/hot.rs:433-439`; spec L16565-16571 |
| 121 | `same_seed_guard` refuses unless `--same-seed` (`hot.rs:546-580`) | L146 | OK | `codec/hot.rs:546-581` |
| 122 | `child_on_cold_seat` refuses with no override (`hot.rs:584-600`; spec L16585-16595); prints "cannot be detected" without seeds | L146, L154 | OK | `codec/hot.rs:583-600`; spec L16585-16595 |
| 123 | ... and `create.rs:1549-1559` is where `create` does this refusal | L146 | WRONG | `cli/create.rs:1549-1559` is `unnamed_seed_check`; `create` calls `hot::child_on_cold_seat` at `cli/create.rs:3083` |
| 124 | Same-seed text to change at spec L16561-16572 and L16585-16595; quorum named at L16572-16580 | L154 | OK | spec L16561-16595 |
| 125 | TERMS/D3: no parent letter on the card; BASE2 ruling 278220+4096c | L5, L21 | OK | `design-q-cold-seat-derivation.md` L84, L99 |
| 126 | D5 default 65,536 → 52,560 allowed with no override; floor 16,384 | L103 | OK | `design-q-cold-seat-derivation.md` L88; `guard.rs:59` |

## Counts

OK 102, WRONG 23, UNVERIFIABLE 1 (126 rows).

Pattern: every WRONG is a mislocated citation or a miscounted figure; no WRONG row contradicts a BIP fact, a bit cost, an index range or a code behaviour. Where the line is off, the quoted content was found elsewhere in the same file (location given in the row). The two figure errors are #111 (44 files) and #115 (46 snapshots); #39 (40 indexes) is not reproducible.
