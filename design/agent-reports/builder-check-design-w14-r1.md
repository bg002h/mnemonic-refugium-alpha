# Builder re-check r1: DESIGN_w14_refugium_roles_seeds.md (draft r1)

Checker: Sonnet (high). Machine-check only; no design-merit review; design not edited; nothing committed.

## Method and bases

- `mr` for command runs: `CARGO_TARGET_DIR=/scratch/code/shibboleth/w14-regtest-probe/target cargo build --locked -p mr-cli` from this branch (`design/w14-roles-seeds`, HEAD 9d91d495 plus the uncommitted r1 design; debug profile, never `--release`): `mr 0.1.0-dev (9d91d495-dirty)`. `git diff --stat origin/master HEAD -- design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md crates` prints nothing, so this binary, the spec and TRACE are origin/master 6b210222. Every command was also run with the installed `mr 0.1.0-dev (922027fe)`: identical stdout and stderr.
- Walk 2b vectors: pure-Python `grown2b.py` and the Rust `mr_codec::bip85::chain` (example built in the extracted master copy, target-master), both compared cell by cell with the §4.3 table by script.
- Other sources: toolkit `git archive origin/master` 4091d6f8 (`.../w14-regtest-probe/src-tk`), refugium-wallet main f081c7b (`.../src-gui`); both match the design's Bases.
- Cites: all `path:line` cites extracted by script (74 mentions) and printed; all 124 distinct spec lines/ranges from L7439 up printed (first and last line) and read, with every quoted phrase grepped; GUI-spec, DESIGN_fold_J.md and SPEC_mr_codec_api.md cites read. Numbers recomputed in Python or with `grep`/`wc`. The whole design (1,425 lines) was read, not only the diff.
- Scratch outputs: `/tmp/claude-1000/-scratch-code-shibboleth-mnemonic-refugium/176f0960-c3e5-435d-9791-96e833a91f8f/scratchpad/r1/`.
- Verdict words: OK; WRONG (a stated fact, cite, count or command is incorrect); MISSING (a required item is absent); CHOSEN (an undecided point stated as settled, not in §9); NIT (a range edge off by lines, no effect); INFO (an audit effect note with no design text, not a CP/CM row); WEAKENED / UNVERIFIABLE (none this round).

## Check 1: printed commands (not '(proposed)'), run against `mr` built from this branch

| # | Item | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 1.1 | `--role carol=executor:H` / `carol=gift:H` refusal | §2.2 | OK | exit 1, text identical to the design's; stdout before the refusal is the template echo only |
| 1.2 | `mnemonic final-word --from phrase=-` on abandon x23 | §3.1 | OK | art diesel false kite organ ready surface trouble; both warnings on stderr; exit 0; mnemonic 0.105.1 |
| 1.3 | `mr root --network signet --letters '' --from pills </dev/null` | §3.3 | OK | clap error text and `[possible values: B ... P]` identical; exit 2 (design omits clap's trailing 'For more information' line) |
| 1.4 | published-input root refusal (spec L14789-14792 draws) | §3.3 | OK | 22 words abandon ... actor: 'mr: root 1 is made from a published test vector's draws: ...'; exit 1 |
| 1.5 | `./mrc.sh <or_d template> --delta-blocks 52560` | §6.3 | OK | 'delta: 52,560 blocks', '1 epoch ≈ 328.5 days', 'suggested delta is 65,536 blocks (or 39,321,600 s)', 'horizon 10 years: epochs 0 … 12, 26 descriptors for 1 slot, about 65 s'; exit 0 |
| 1.6 | `--horizon 32` refusal; `--horizon 31` scan line | §6.4 | OK | '`--horizon 32`: the horizon field holds 11 … 31 years (§3)' exit 1; 'horizon 31 years: epochs 0 … 35, 72 descriptors for 1 slot, about 72 s' exit 0 |
| 1.7 | set id unchanged by today's horizon field | §6.4 (MD26) | OK | set id b544c2cf5cc2b75f with and without `--horizon 31`; card digest cf450b70799263ef vs 0ec917d8bab349ab |
| 1.8 | `mr current <card> --network regtest --height 998000 --time 1795800000 --lead 30d` | §6.5 | OK | 'slot 0: epoch 1', 'deadline height 1,052,560 (≈ 2027-11-03); lead achieved 341 days' (341.0 recomputed); design block omits 'tip =', 'shape 0', 'funds ... migrate' lines without an ellipsis (presentation only) |
| 1.9 | `mr address <card> ... --epoch 0 --slot 0 --index 0 ... --keys ...` | §6.5 | OK | 'mr: deadline: height 1,000,000 (≈ 2026-12-10): closer than --min-lead to the tip', 'override: --accept-deadline'; exit 1 |
| 1.10 | gift `wsh` form admitted | §6.7 | OK | exit 0; @0 path opens at 1,260,000 (≈ 2031-09-21); @1 path at 1,312,560 (≈ 2032-08-15); stderr year-9999 warning not shown in design |
| 1.11 | gift `tr` form admitted, Jade warning | §6.7 | OK | exit 0; 'warning: Jade cannot sign this set's tap leaves: use Jade only with a `wsh()` set' |
| 1.12 | `mr procedure adding-a-person-addendum` line 11 | §3.7 | OK | line 11 = '1. Make the new person's seed at a free letter: choose word 1 from a free letter's words, and dice or pills for the rest ...' |
| 1.13 | `mr procedure recovery-without-mr` window sentence | §4.6 | OK | 'Signer menus do not reach index 270,028; a tool that takes an index is needed.' |
| 1.14 | `mr procedure the-journal` exists | §4.6 | OK | listed; prints 29 lines |
| 1.15 | role-table lines 'from the §6.3 run (whose output §6.3 elides with …)' | §5.5 | OK | header and both @0/@1 lines appear verbatim in the §6.3 run (r0 row 1.15 closed) |
| 1.16 | walk 2b vector table: 60 values (15 letters x 2 parents x 2 coins) | §4.3 | OK | independent Python (`python3 -I grown2b.py art\|xprv`) 60/60 and Rust `mr_codec::bip85::chain(x, coin, 1<<(15-L))[0]` 60/60 equal to the design's index and fingerprint cells; parent fps 5436d724 and 627ef3a6 match |
| 1.17 | spec cross-check of first links (art B 270028 df53676e, C 270040 ec4b328e, signet B 274135 9a34e2e5; xprv B 270052, signet B 274141; chain D 270053) | §4.3 | OK | spec L14641-14653 gives exactly these; walk 2b D 270035 differs as stated |
| 1.18 | (proposed) names that already exist: `--grown`, `--grown-cosigner`, `--accept-grown-cosigner`, `--no-plate`, `--pin-epoch`, `--refugium-of`, `--root-added`, `mr child --parent`, `mr root --letters none`, shapes-file `name` and `fixed` lines, procedure page `making-a-lettered-seed`, `height_band`, `GrownWindowExhausted` | §2.2-§8.3 | OK | none in `create/child/root/current/address --help`, in the shapes-file KEYS list (`template, preset, slots, epochs, delta-blocks, delta-seconds, anchor-height, anchor-time, own-wallet`) or in `crates/`; `executor` already names a card MODE in `--heir-card <name=sealed\|executor:helper\|open>` (design §2.2 ties them) |
| 1.19 | `gift-solo` forms accepted by `create` | §6.7 | OK | one role/key/seed: `wsh(and_v(v:pk(@0/**),after(1260000)))` and `tr(UNSPENDABLE(liana),and_v(v:pk(@0/**),after(1260000)))` both exit 0 |
| 1.20 | names MD18 cites as precedent: `--accept-deadline`, `--accept-12-word` | §9 MD18 | OK | both in `mr create --help`; `--accept-deadline` also in `address` |
| 1.21 | master `mr child` already has chain mode `--card` and `--letters` values A … P | §4.4, MD25 | OK | `mr child --help`: `[MR1_CARD] [--card <mr1> …]`, `--letters` possible values A–P; child.rs 276 lines (`wc -l`) |
| 1.22 | installed `mr 0.1.0-dev (922027fe)` vs the branch build (`9d91d495-dirty`) | Bases | OK | 15 byte comparisons of stdout and stderr across the commands of rows 1.1, 1.4-1.6, 1.8-1.11, all identical |

## Check 2: path:line and spec-line cites, bases

| # | Item | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 2.1 | path:line cites into mnemonic-refugium crates (74 mentions, 68 distinct), incl. kits.rs 91-101/247-250/225-262/1878; hot.rs 426/438-444/551/596; codec root.rs 28-44/40/55-57/132-138/186-195/263-265; cli root.rs 29/124/126; bip85.rs 88-93/131-133/180-263/228-251/240; child.rs 118-132; rootrun.rs 332-464; paths.rs 595/603/809/1596-1615; guard.rs 59/63/66/69; policy.rs 241; header.rs 118/121; create.rs 82/1287/2270; tip.rs 39/292/333-336/349-357 | §2-§8 | OK | each printed and compared; bare-name cites resolved to the right crate (root.rs = codec for L28-L265, cli for L29/124/126); `TEMPLATE_PRESETS` has 6 entries; Rate 540/600/660; `PRESET_PRIVACY` carries 'a multiple of 65,536' |
| 2.2 | toolkit cites at origin/master 4091d6f8: final_word.rs (152 lines; L35, 47, 69, 77, 118, 152), cmd/final_word.rs (184 lines; L1-9), Cargo.toml:104, lib.rs:70, workspace Cargo.toml:1-3, manual path `40-cli-reference/45-mr.md` | §3.5, §8.9 | OK | all match; local checkout master 905cb905 is stale (2026-09-26) as stated |
| 2.3 | GUI code cites at main f081c7b: create/mod.rs 84-93/420/445/552/757-763/957-985; wizard/texts.rs:17; dashboard/format.rs 4/138-143/146-150; shell.slint 120-123; dashboard.slint 150/283/779; parts.slint 353-428 (editable `TextInput` L385) and read-only L83/142/494/529; round_fields.rs 43-60; field_guard.rs; Cargo.toml 42-45 | §3.6, §6.6, §7 | OK | all match; `parts.slint` is the only .slint with a TextInput; GuardedField is the only editable one (r0 row 2.11 closed); no hot-seed field exists in code today (design says 'unchanged') |
| 2.4 | GUI spec cites (SPEC_ui_refugium_wallet.md, 7,438 lines): D13 L1302, D14 L1303, D17 L1306, 1364-1511, 3069-3346, 3347-3502, 3398-3433, 3409-3416, 3414, 3432-3433, 3441-3446, 3078-3082, 2825-2830, 3895-3907, 4183-4208, 4290-5180, 4387-4432, 4433-4446, 5315, 5422-5440, 5422-5463 | §3.6, §7, §8.7 | OK | headings and quoted text at those lines ('A seed is never made on a computer. Word 1 is random' L3414; 'about 8.8 seeds' L3433; 'plan stick' L2827; 'Refugium Sitting' L3080) |
| 2.5 | mr spec cites, 121 of 124 distinct ranges/lines at or above L7439 (first and last line printed and read; quoted phrases grepped: T2, T4, 'seed A (your own seed, not a root)', E52 R2-3, 'Signer menus ...', bundle-list text, L27225 privacy note, L27453, L25034, L12630) | throughout | OK | includes the r1 additions L22203-22213, 22247-22303, 22333-22337, 22339-22376, 22428-22430, 22578, 22605-22676, 22680-22701, 22780, 20454-20470, 20603-20609, 23069-23073, 23129-23160, 11107-11124, 11222-11241, 11404-11415, 14761, 24158-24160; the r0 error 'L14566-14571' is now L14549-14554 (row 2.15 closed) |
| 2.6 | 'today's reason clause (equal master fingerprints) (spec L17584-17585)' | §2.5 | WRONG | still unfixed from r0 row 2.16: the phrase starts at L17583 ('hold one seed (equal master') and ends L17584 ('fingerprints), which alone ...'); L17585 is '[after <locks>]: ...' |
| 2.7 | range edge: `mr child` section 'L29180-29254' | §8.6 | NIT | the `mr child` bullet runs L29180-29253; L29254 is the first line of the next bullet (`mr procedure [<name>]`) |
| 2.8 | range edge: `create` synopsis 'L26620-26645' | §8.6 | NIT | the synopsis runs to about L26648 ('[--hot-cold-seed] [--heir-holds-hot-path]'); L26620 is a blank line; `--role` (L26631) is inside |
| 2.9 | DESIGN_fold_J.md cites: §3.1 L961-995 (heading at L961), 'May the SAME root make new letters ...' L1693 (calls 3 row, recommended no, 'R-Q9 root stays first card only') | §0, MD1, MD23 | OK | text matches (ordinary seeds R-Q3; 'A root cannot make the new person's seed'; 'Reserving spare mask letters at `mr root` (option B) was declined') |
| 2.10 | SPEC_mr_codec_api.md §1.3 rule 4 (no cargo feature, no `[features]` table) and test `fi_root_no_fixture_list_or_feature_in_src` in `crates/mr-cli/tests/fi2_scan.rs` | §7.1, MD13 | OK | L105-107 of SPEC_mr_codec_api.md; test at fi2_scan.rs:498; TRACE L5670 row; spec L14761 'no cargo feature'; no `[features]` table in any manifest on this branch |
| 2.11 | 'mr-codec has no `sitting` feature on master; refugium-wallet Cargo.toml:42-44 says it arrives with plan M0d' | §7.1, MD13 | OK | stated now as a fact with MD13 (r0 row 2.12 closed) |
| 2.12 | Bases: spec 33,468 / TRACE 13,912 / old-branch spec 28,145 lines; branch 768 commits behind (`git log claude/project-thread-91j40f..origin/master`); fork f46cd7d8 2026-10-11; master 6b210222 2026-10-25; +983 (14572 - 13589); 922027fe ancestor, only a33c4ddf touched `crates/` after it; GUI pin eddde265; refugium-wallet f081c7b; toolkit origin/master 4091d6f8 | Bases | OK | each reproduced; `git diff --stat origin/master HEAD -- design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md crates` prints nothing (the branch reads as master) |
| 2.13 | RF line numbers in the §0 trace (L44-L181) and the rows' L-ranges | §0 | OK | all 63 rows map to the right ruling lines; RF file has 181 lines; L181 rules nothing |
| 2.14 | r0 rows re-checked: 1.15, 2.11, 2.12, 2.15, 2.16, 3.13, 3.21, 3.23, 3.31, 3.32, Check 4 MISSING/WEAKENED, Check 5 | r0 | OK | 22 of the 23 r0 non-OK rows are closed (see r0 closure below); 2.16 is the one carried (row 2.6) |

## Check 3: numbers and counts

| # | Item | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 3.1 | window BASE(coin) = 270,028 + 4096·coin: 270,028 … 274,123; 274,124 … 278,219 | §4.1 | OK | 270028+4095=274123; +4096=274124; +8191=278219 |
| 3.2 | 52,560 blocks = 365 d at 10 min, 31,536,000 s, 328.5 d at 9 min, 346.75 / 383.25 d at 9.5 / 10.5 min; 1,312,560 = 1,260,000 + 52,560 | §6.3, §6.7, MD4, MD5 | OK | recomputed |
| 3.3 | date band table at tip 973,352 / 1,793,000,000 (2026-10-26) | §6.8 | OK | all nine dates recomputed (2027-04-10/20, 05-08; 2031-09-21, 12-30, 2032-07-16; 2058-04-18, 2060-01-17, 2063-07-18) |
| 3.4 | MD4: 18 days earlier per year; 18 years ≈ 328 days | MD4 | OK | 365 - 346.75 = 18.25; x18 = 328.5 |
| 3.5 | gift picker H = tip + ⌈(bday - t)/570⌉ (early edge on or after), ⌊·/630⌋ (late edge on or before) | §6.8 | OK | algebra |
| 3.6 | chosen-bit table 4 / 4 / 11 / 14 / 19 / 0 chosen; 252 / 252 / 245 / 242 / 237 / 256 random | §3.2 | OK | 7+22·11+3=252; +4=256; 4+7=11; +3=14; 4+15=19, 237 = TAIL_BITS |
| 3.7 | pill draws without replacement lose about 0.33 bits | §3.2 | OK | Σ log2(1024/(1024-j)), j<22 = 0.3278 |
| 3.8 | word-24 candidates art 102, diesel 492, false 658, kite 985, organ 1251, ready 1430, surface 1745, trouble 1864; top 3 bits 0 … 7 | §3.1 | OK | indexes from `vendor/bip39` English list; index>>8 = 0 … 7 |
| 3.9 | (15/16)^4096 ≈ 2^-381 | §4.1 | OK | 4096·log2(15/16) = -381.38 |
| 3.10 | cost: 15 letters ≈ 480 HMAC + 15 PBKDF2, under a second | §4.2 | OK | 15·16·2 = 480 |
| 3.11 | words 1-2 reading aid: anxiety = 80 = 1010000 → B, D; 0x5000 >> 8 = 0x50; mask-0 root begins abandon + one of abandon … abstract | §3.3, §3.4 | OK | word 1 index = mask >> 8, word 2 = ((mask & 0xFF) << 3) + r (spec L14670-14673); list indexes 0-7 |
| 3.12 | 'narrows a letter-A plate to 1 in 32,768 (word 1 is 1 of block A's 128 words, word 2 1 of 256 groups of 8: 2^-15)' | §3.3 | OK | 1/128 · 1/256 = 2^-15 (r0 row 3.13 closed) |
| 3.13 | seat-key path m/270028'/coin'/(32·r+i)'; c = 2·(S_total·e + σ); role-table path m/270028'/1'/0' | §2.4, §5.7 | OK | `mr create` role table prints m/270028'/1'/0' and /1'/ |
| 3.14 | older() caps 65,535 blocks (409.6 d at 9 min, 'about 13 months' = 13.5), 65,535 × 512 s = 388.4 d | §6.1, §7.6, §7.7 | OK | recomputed; spec L33382 says 'about 410 days' and 'about 388 days' |
| 3.15 | horizon 6 bits hold 11 … 63; 2Δ at 52,560 ≈ 1.8 y vs 2.2 y at 65,536 (9 min) | §6.4, §8.6 | OK | 2^6-1 = 63; 1.799 and 2.243 years |
| 3.16 | `TEMPLATE_PRESETS` 6 → 10 | §8.2 | OK | 6 today; +4 (`gift`, `gift-tr`, `gift-solo`, `gift-solo-tr`) |
| 3.17 | 'five new flags' in §8.9 vs §8.3 | §8.3, §8.9 | OK | `--grown`, G5 override, `--no-plate`, `--pin-epoch`, 'one of N' flag = 5 |
| 3.18 | root-mode TRACE rows FI-2/3/6/7/8/9/10 = 23/40/41/30/17/4/18 = 173 (data rows) | §8.8 | WRONG | the values are right (rows per section minus the header row), but the stated command `grep '^\| ' \| grep -v header` does not drop the header row (it has no 'header' word): it prints 24/41/42/31/18/5/19 = 180 |
| 3.19 | `fi_chain` 5; `fi_mask_reading_` 3; `fi_root_source_{coins,dice,pills}_` 3; `fi_root_t4m_empty_mask_refused` 1; t11m, disjoint-masks, seeds-letter-in-mask 1 each; 2 successor-filter rows; 1 default-letters row | §8.8 | OK | each counted in TRACE |
| 3.20 | `grep -c 'outside the mask\\|does not list'` = 4, 2 root rows (`fi_mr_child_letter_outside_mask_usage` L5718, `fj2_child_at20_text` L6632) | §8.8 | OK | 4 lines; the two named rows are among them |
| 3.21 | fold J root rows AT21 / AT28 / T25 / T10 / AT27 = 16 / 11 / 4 / 3 / 1 (`grep '^\| ' \| grep -cP '\b<id>\b'`) | §8.8, MD1 | OK | exactly 16 / 11 / 4 / 3 / 1 (r0 row 3.21 closed) |
| 3.22 | horizon range rows 13; horizon vector files 80 | §8.8 | OK | 13 and 80 |
| 3.23 | suggested-delta rows 14 / 11 (with `^\| ` filter); 25 test `.rs` and 9 snapshots mention 65,536 | §8.8 | OK | 14 / 11; 25 .rs; 9 of 46 snapshots (r0 row 3.23 closed) |
| 3.24 | printed-date rows 15 (`grep -c 'opens at\\|≈ 20\\|9 minutes'`) | §8.8 | WRONG | as stated (no row filter) the command prints 26; 15 needs `grep '^\| '` first. 30 of 46 snapshots and 15 test .rs files holding '≈ YYYY-MM-DD' are right |
| 3.25 | test files holding root-window indexes = 5 | §8.8 | OK | the stated `grep -rlP` lists fi2_root, m13b_upgrade, m13b_upgrade_hot, m9_ehi, m9_guard |
| 3.26 | '23 TRACE rows quote `helper`' | MD10 | OK | 23 table rows |
| 3.27 | new rows ≈ 60 | §8.8 | OK | 4+18+10+4+4+4+3+4+2+6 = 59 |
| 3.28 | G-ids G1 … G18 all defined; MD1 … MD28 all defined and all referenced in the body; no dangling MDn | §2.6, §9 | OK | scripted: 28 definitions, 28 body references, 0 undefined, 0 unreferenced; G10a/G10b both present |
| 3.29 | 8 shapes per chain, 16 bundle entries, 32 seats, 16 letters | §1, §5.1, §5.7 | OK | spec L22527, L26731, L11444, L27672-27674, L15347 |
| 3.30 | every other place the spec states the 65,536 default (r0 row 3.31) now in §8.6: L12630, L12637-12639, L25034, L27453; privacy note L27225 | §8.6 | OK | L12630, L25034, L27453 added; `create.rs:1287` added to §8.2 |
| 3.31 | spec M9 (L263) 'a preset writes `delta_blocks` = 65,536 unless ...' is a site RF D5 lists for the 52,560 change | §8.6 | MISSING | no §8.6 row covers L263 (a status-section quote like L205 and L1499; RF L88 'M9 L263'); the design neither lists it nor says to leave status quotes alone |
| 3.32 | MD26 scope: 'set ids unchanged then holds only for first cards and addenda'; 'every chain card's link-field offset shifts' | §6.4, MD26 (a) | WRONG | an addendum's set id covers `parent_set_id` (spec L11107-11114, L11234-11241): an addendum whose live base card is a successor of a horizon card also gets a new set id; the offset shifts only on cards that carry a horizon |

## Check 4: ruling trace (RF L44-L181; later lines supersede earlier)

| # | Item | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 4.1 | D1: fixed date keeps paying into that epoch; no sweep reminders | L81 | OK | §6.6 FIXED |
| 4.2 | D2: life dates past 2038 = heights with a range | L82 | OK | §6.2, §6.8 |
| 4.3 | D3: any seed a parent iff unambiguous per letter; no letter on card; full-key match; journal; ranges (revised by L177) | L83-84 | OK | §2.4 (G4), §4.1, §4.6; conflict on later cards disclosed as MD23 |
| 4.4 | D4 and detail: heirs grown, executor either (warn), gifts grown 'giver can take it back', grown co-signer overridable refusal, auto-detect, `--grown @i=P` fallback, grown ⇒ same signer | L85-86 | OK | §2.3-§2.6 (G5-G7, G2, G3), changed premise disclosed as MD24 |
| 4.5 | D5: one shared delta; default 1 year; 52,560 with no override; 65,536 → 52,560; 4-year delta = fund epochs 4, 8, 12 … | L87-88 | OK | §6.3 (no `--small-delta` needed, run 1.5), §7.7 (r0 MISSING closed) |
| 4.6 | D6: ETERNAL = GUI offers the sweep; FIXED = nobody moves funds; graduation left out | L89-90 | OK | §6.6, MD6 |
| 4.7 | D7: H3 both routes; Guided = heir's own plate (H2) + regrow line; device-only (H1) Advanced with loss warning | L91 | OK | §2.3, §4.6, §4.7 (G15), §7.2 row 8 |
| 4.8 | D8: pinned epoch below `--min-lead`, lead shown, GUI Advanced only | L92 | OK | §6.5 (flag spelling is a chosen point, row 5.1) |
| 4.9 | TERM refuge; NEW SCOPE (a) seed help and (b) @i map | L93-94 | OK | §1, §3, §5.4, §7.2 step 3 |
| 4.10 | D9: executor fallback on single-key gifts is a default, overridable | L95 | OK | §6.7 (`gift` default, `gift-solo` removes; MD21, MD3) |
| 4.11 | alone-spend table per person over the regrow closure, GUI and every kit | L96 | OK | §5.5, §5.6 |
| 4.12 | wire changes allowed; thorough design for both | L97 | OK | §8 |
| 4.13 | date band 9.5 / 10.5 on every printed block-height date | L98 | OK | §6.8 (future heights; 'reached' prints no date) |
| 4.14 | walk 2b; adding a seat never moves a child | L99 | OK | §4.1 verified by 60 values; premise conflict with R-Q9 disclosed as MD1 |
| 4.15 | Entropia pills; no mr final-word; toolkit has it; SEED HELP REVISED: no new mr verb, mr-gui reuses final-word as a library | L100-103 | OK | §3.1, §3.5, §3.7 (a `mr procedure` page is not a verb; MD20) |
| 4.16 | MULTI-SHAPE; TERMS; CLARITY RULE; 'spending path'; @i MAP columns Person \| Role \| Seed \| @i \| Spending paths | L104-108 | OK | §1, §5, §5.4, §7.5 |
| 4.17 | heirs usually BIP-85 from the creator; preloaded locked device never showing words | L47-50 | OK | §2.3 'The locked-device handover' (r0 MISSING closed) |
| 4.18 | users need help: people, roles, independent seeds, shapes, after() vs older(), values | L54-56 | OK | §7.7 table, one row per decision with default, help line and source (r0 WEAKENED closed) |
| 4.19 | older() ladder; after() round spans or life dates; FIXED/ETERNAL; birthday gifts; revocable and single-key gifts; race left out; no expiry | L57-63, L69-71 | OK | §6.1, §6.6, §6.7 (G16, G17), MD4 |
| 4.20 | Q1 shared card (K ≤ 8 chain); Q2 offline Sitting build + FILE I/O; Q3 final-word crate; Q6 `mr child --parent`, refuse `--no-fingerprints` | L132-135 | OK | §5.1, §3.6/§7.1, §3.5, §4.4 (G9); Q6 changed premise disclosed as MD25 |
| 4.21 | Q4 horizon 5 → 6 bits (11 … 63), set ids unchanged, vectors redone; Q5 coins 0/1 only | L136-138, L152, L161 | OK | §6.4, §4.1 (G18); changed premise disclosed as MD26 |
| 4.22 | Q7 GUI composes Refugium page; mr prints per-refuge @i + alone-spend + 'one of N'; Q8 `executor`, `gift`; Q9 31,536,000 s; Q10 cap 16; Q11 band, guardrails 9/10/11; Q12 shared key | L139-144 | OK | §5.6, §2.2, §6.3, §5.7, §6.8-§6.9 (MD14 for the flag) |
| 4.23 | Q13 word 1 by 7 flips (Guided), draw-until/pick Advanced; Q19 word 24 by 3 flips in list order; chosen-bit check | L145-146, L151 | OK | §3.1, §3.2 |
| 4.24 | Q14 closed; Q15 `--no-plate <L>`; Q17 `name` line per `--shapes` block; Q18 no certainty words, 'estimated to open between … (block N)', gift picker early edge | L147-150 | OK | §4.5, §4.7, §5.2, §6.8 |
| 4.25 | C1: mask 0 allowed; `mr root --letters` accepts none; Sitting reuses `root_from_draws` | L171 | OK | §3.3, §7.3 S3; conflict with R-Q9/AT20/AT21/AT26 disclosed (MD1) |
| 4.26 | C2: mask-vs-card checks → warnings; T20c/T20r stay refusals | L172 | OK | §4.5; changed premise disclosed (MD27) |
| 4.27 | C3: `mr child --parent` walks card letters (mask = 2 info lines); `--letters` any B..P; 'mask does not list' refusal removed | L173 | OK | §4.4; J2's AT20 conflict disclosed (MD28) |
| 4.28 | C4 keep `mr root` with coins, dice, pills; C6 words 1-2 reading aid only | L174, L176 | OK | §3.3, §3.4 |
| 4.29 | C5: every sitting's kit notes re-print the full index line, each letter 'named on the plate' / 'added <date>' | L175 | OK | §4.6 prints 'added <date>' (source MD2 (b1)); the recommended path (MD2 (a) with MD1 (b)) prints no 'added' entry; the departure from C5's wording is disclosed in §0 and MD2 (r0 WEAKENED closed as a Must-decide) |
| 4.30 | R3 revised window 270,028 + 4096·coin; R2 keep 'root'; R4 letter A warn both ways; R5 Q14 closed; R6 Guided heirs from a root, seat-seed parent Advanced; C7 | L177 | OK | §4.1, §1, §2.7 (G10a/G10b), §2.3 (G13) |
| 4.31 | superseded-ruling handling (L84, L156, L125/131, L130, L160, L126/128, L154) | — | OK | design applies the later line in every case |
| 4.32 | any ruling the design contradicts | — | OK | none found; every place a ruling meets a master rule is stated as a Must-decide, not decided |

## Check 4b: stale-base audit CHANGED-PREMISE and CONFLICT rows carry a Must-decide

| # | Item | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 4b.1 | audit CHANGED-PREMISE: D4 detail (auto-detect needs the parent given) | → MD24 | OK | MD24 states both sides, options (a)-(c), recommendation; §2.4 ends with the pointer |
| 4b.2 | audit CHANGED-PREMISE: Q4 (set ids; link fields; successor set id) | → MD26 | OK | MD26 (a)/(b) with costs; §6.4 and §8.1 point to it (see row 3.32 for one imprecision) |
| 4b.3 | audit CHANGED-PREMISE: Q6 (`mr child --parent` over `--card`, AT27, AT20) | → MD25 | OK | MD25 (a)/(b); §4.4 points to it |
| 4b.4 | audit CHANGED-PREMISE: C2 (T10, AT27, step 10 read the mask) | → MD27 | OK | MD27 (a)-(g); §4.5 points to it |
| 4b.5 | audit CONFLICT: D3 vs R-Q3/R-Q9/O26 | → MD23 | OK | MD23 (a)-(c) |
| 4b.6 | audit CONFLICT: walk 2b 'adding a seat later' vs R-Q9 | → MD1 | OK | MD1 (a)/(b); §4.1 points to MD1 and MD23 |
| 4b.7 | audit CONFLICT: C1 (letters grown later) vs R-Q9/AT20/AT21/AT26 | → MD1 | OK | MD1; G14's 'later' clause is conditional on MD1 (a) |
| 4b.8 | audit CONFLICT: C3 vs J2's AT20 | → MD28 | OK | MD28 (a)-(c) |
| 4b.9 | audit CONFLICT: C5 vs master's 'root … made letters' input lines | → MD2 | OK | MD2 (a)/(b), with MD1 pairing |
| 4b.10 | audit §2 interaction 3: fresh letters AT15/AT16/AT17 bound walk 2b's per-letter identity and the Refugium-wide letter allocation (AT17 refuses when none is free) | info | INFO | design mentions AT15 (MD1) and AT16 (MD20) only; §2.7 and §7.2 step 3 allocate letters with no word on retired letters or AT17 |
| 4b.11 | audit §2 interactions 10 and 9: threat-table root-plate row; a stolen seat-seed parent compromises its grown children | info | INFO | MD23 notes the triage gap in one sentence; the threat table's root-plate row is not mentioned |
| 4b.12 | audit §2 interaction 13: AT47's letters step skips A for the root line and hands out letters with no notion of grown children | info | INFO | AT47 absent from the design |
| 4b.13 | audit §2 interaction 15 and Q7/Q8 rows: role-keyed fold J texts (AT22 'only a `cosigner` role', AT29 'a role `heir:`', AT52/AT72/AT73) need a decision for `executor` and `gift`; new kit lines must be ordered against AT52/AT72/AT73 | info | INFO | MD9 decides only the new roles' own checks; AT22/AT52/AT72/AT73 absent from the design |
| 4b.14 | audit §2 interaction 16 and Q2/D8 rows: mr-codec API takes secrets via `Io`/request fields (file I/O is not in the library), `heir_file` refused; `current` now takes `--card`, so `--pin-epoch` needs the chain or shape form | info | INFO | §3.6 puts the file layer in the GUI; §6.5's `current` example is the bare-card form |

## Check 5: choices made in the text instead of listed under Must-decide

| # | Item | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 5.1 | r0 chosen points 5.1-5.9 (`--refugium-of`, name limits, secret-file contract, GUI time locks, `--grown-cosigner` and `root` operand, undeclared roots and ties, procedure page, gift presets, GUI horizon rule) | §9 | OK | all nine are now MD14-MD22 with options and a recommendation; each body occurrence is labelled 'per MDn' or '(proposed)' |
| 5.2 | flag spelling `--pin-epoch` for `create` and `current`, its output lines and the 'pinned deposit epoch' line | §6.5, §7.2, §8.3 | CHOSEN | RF L92 rules only 'create/current honour a pinned deposit epoch below --min-lead, lead shown'; the flag name and texts are the author's and are not in §9 |
| 5.3 | spending-path numbering rule: 'numbered 1, 2, … in the order their first key appears in the template's stored numbering', and that a path is a slot-0 signer path at the epoch the kit names | §5.3, §5.5 | CHOSEN | RF L106-107 fix the words 'spending path' / 'refuge', not how paths are numbered or which epoch's paths a kit lists; not in §9 |
| 5.4 | Guided default for an executor's seed is 'independent' | §2.3, §7.7 | CHOSEN | RF L47/L85-86 rule 'Executor: either' and 'executor either (warn)'; which one Guided offers is not ruled and not in §9 (cosigner independent, heir grown, gift grown are ruled) |
| 5.5 | `--letters none` as the spelling of mask 0; `--parent -` (stdin) as the operand; crate name `mnemonic-final-word` | §3.3, §4.4, §3.5 | OK (borderline) | RF L171 says 'accept empty/none (design item)'; `-` follows `--root -`; Q3 rules the split, the name follows the toolkit's crate naming |
| 5.6 | undecided points decided in prose elsewhere: G-id message texts; `--no-plate` refusal text; `--grown` on the hot seat usage text; 'one month when both edges fall in it' | §2.6, §4.7, §6.8 | OK (borderline) | wording of refusals the spec PR fixes anyway; each follows a ruling that names the behaviour |
| 5.7 | 'A FOLLOWUPS item (status `deferred` …) records the hardening' of the file I/O layer | §3.6 | OK (note) | no such line exists yet in `design/FOLLOWUPS.md` (grep 'harden', 'W-14': none); it is filed with the spec PR, not defective |

## Counts (machine-counted from the verdict cells above)

Each row is one item or one group of same-kind items (groups cover well over 300 individual cites, values and numbers).

- Check 1: 22 rows: OK 22
- Check 2: 14 rows: OK 11, NIT 2, WRONG 1
- Check 3: 32 rows: OK 28, MISSING 1, WRONG 3
- Check 4: 32 rows: OK 32
- Check 4b: 14 rows: OK 9, INFO 5
- Check 5: 7 rows: OK 1, CHOSEN 3, OK (borderline) 2, OK (note) 1
- Totals: 121 rows: OK 103, CHOSEN 3, INFO 5, MISSING 1, NIT 2, OK (borderline) 2, OK (note) 1, WRONG 4

## r0 closure

r0 non-OK rows (16 WRONG, 4 MISSING, 2 WEAKENED, 1 UNVERIFIABLE = 23): 22 closed in the text (the nine chosen points moved to MD14-MD22). Not closed: r0 row 2.16 (cite L17584-17585, row 2.6 above). Closed by a different treatment: r0 WEAKENED L175 (C5 'added <date>') is now the disclosed Must-decide MD2.

## Stale-base audit coverage

All 9 CHANGED-PREMISE and CONFLICT-WITH-MASTER-RULE rows of `stale-base-audit-w14-2026-10-27.md` now have a Must-decide item (rows 4b.1-4b.9: D4 detail MD24, Q4 MD26, Q6 MD25, C2 MD27, D3 MD23, walk 2b MD1, C1 MD1, C3 MD28, C5 MD2). Rows 4b.10-4b.14 list audit effect notes (SH rows and 'rules never considered') that have no design text; they are not CP/CM rows and need no Must-decide unless Brian wants them carried.
