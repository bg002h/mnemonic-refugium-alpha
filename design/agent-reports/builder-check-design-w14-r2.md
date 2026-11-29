# Builder re-check r2: DESIGN_w14_refugium_roles_seeds.md (draft r2)

Checker: Sonnet (high). Machine-check only; no design-merit review; design not edited; nothing committed.

## Method and bases

- `mr` for command runs: `CARGO_TARGET_DIR=/scratch/code/shibboleth/w14-regtest-probe/target cargo build --locked -p mr-cli` from this branch (`design/w14-roles-seeds`, HEAD 760cc06e plus the uncommitted r2 design; debug profile, never `--release`): `mr 0.1.0-dev (760cc06e-dirty)`. `git diff --stat origin/master HEAD -- design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md crates` prints nothing, so this binary, the spec and TRACE are origin/master 6b210222. Twelve command lines were also run with the installed `mr 0.1.0-dev (922027fe)`: stdout, stderr and exit status identical.
- Walk 2b vectors: pure-Python `grown2b.py` and the Rust `mr_codec::bip85::chain(x, coin, 1<<(15-L))[0]` (example `grown_check.rs` copied into `crates/mr-codec/examples/`, run, removed; `git status` shows only the design file modified), both compared cell by cell with the §4.3 table by script.
- Other sources: toolkit `git archive origin/master` 4091d6f8 (`.../scratchpad/tk`), refugium-wallet `git archive origin/main` f081c7b (`.../scratchpad/gui`); both match the design's Bases. Old branch spec read with `git show claude/project-thread-91j40f:design/SPEC_refugium_mr1.md`.
- Cites: 89 code-cite mentions (83 distinct) extracted by script and printed with the cited first and last line, plus the continuation cites (`:247-250`, `:1885`, `:1897`, `:2021`, `:2053`, `:290`, `:339`, `:63`, `:69`, `:121`, `:779`) read by hand; 174 distinct spec ranges at or above L1000 printed (first and last line) and read; every quoted master phrase grepped (script `quotechk.py`, then by hand for the 128 hits that were new texts or line-wrapped); GUI-spec, DESIGN_fold_J.md, SPEC_mr_codec_api.md, FOLLOWUPS and stale-base-audit cites read. Numbers recomputed in Python or with `grep`/`wc`; the 29 §8.8 commands were extracted from the design's own table cells (`\|` turned into `|`) and run by script, not by `counts.py`. The whole design (1,790 lines) was read.
- Ruling trace: every line of `/scratch/code/shibboleth/refugium-coordinator/coordinator/status/design-q-cold-seat-derivation.md` from L80 ("Rulings on Fable's 9 decisions") to L208 read with its line number; the first 180 lines hash `45aec0070270` at all of the file's last 8 commits (201 to 208 lines) and now; the r1 design (`git show 8ad7d480:design/DESIGN_w14_refugium_roles_seeds.md`) read for the Must-decide options that L184 accepts by recommendation.
- Scratch outputs: `/tmp/claude-1000/-scratch-code-shibboleth-mnemonic-refugium/f601bfbf-6ba1-4301-8a06-f7e206877268/scratchpad/` (`r2/`, `ex/`).
- Verdict words: OK; WRONG (a stated fact, cite, count or command is incorrect); MISSING (a required item is absent); CHOSEN (an undecided point stated as settled, not in §9); WEAKENED (a ruling carried out less strongly than it reads); NIT (no effect on any result); INFO (note, no design text needed); UNVERIFIABLE (none this round).

## Check 1: printed commands (not '(proposed)'), run against `mr` built from this branch

| # | Item | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 1.1 | `--role carol=executor:H` / `carol=gift:H` refusal | §2.2 | OK | exit 1; "`--role` value 3: unknown role (creator, heir, cosigner or helper); write `--role NAME=ROLE[:LETTERS]`" identical |
| 1.2 | `mnemonic final-word --from phrase=-` on abandon x23 | §3.1 | OK | art diesel false kite organ ready surface trouble; both warnings on stderr; exit 0; mnemonic 0.105.1 |
| 1.3 | `mr root --network signet --letters '' --from pills </dev/null` | §3.3 | OK | clap text and `[possible values: B … P]` identical; exit 2 (design omits clap's trailing "For more information" line) |
| 1.4 | published-input root refusal (22 draws = the list's first 22 words) | §3.3 | OK | "mr: root 1 is made from a published test vector's draws: its words are guessable from the spec; make a new root from new draws"; exit 1; prompt lines as pasted |
| 1.5 | `./mrc.sh <or_d template> --delta-blocks 52560` | §6.3 | OK | "delta: 52,560 blocks", "1 epoch ≈ 328.5 days", "the suggested delta is 65,536 blocks (or 39,321,600 s)", "horizon 10 years: epochs 0 … 12, 26 descriptors for 1 slot, about 65 s"; exit 0 |
| 1.6 | `--horizon 32` refusal; `--horizon 31` scan line | §6.4 | OK | "the horizon field holds 11 … 31 years (§3)" exit 1; "horizon 31 years: epochs 0 … 35, 72 descriptors for 1 slot, about 72 s" exit 0 |
| 1.7 | set id unchanged by today's horizon field (basis of MD26 (b)) | §6.4 | OK | set id b544c2cf5cc2b75f with and without `--horizon 31`; `--digest` cf450b70799263ef vs 0ec917d8bab349ab |
| 1.8 | `mr current <card> --network regtest --height 998000 --time 1795800000 --lead 30d` | §6.5 | OK | "slot 0: epoch 1", "deadline height 1,052,560 (≈ 2027-11-03); lead achieved 341 days"; design omits the `tip =`, `shape 0` and `funds … migrate` lines (presentation) |
| 1.9 | `mr address <card> … --epoch 0 --slot 0 --index 0 … --keys …` refusal | §6.5 | OK | "member (0, 0) …", "mr: deadline: height 1,000,000 (≈ 2026-12-10): closer than --min-lead to the tip", "override: --accept-deadline"; exit 1 |
| 1.10 | gift `wsh` form admitted | §6.7 | OK | exit 0; @0 path opens at 1,260,000 (≈ 2031-09-21); @1 at 1,312,560 (≈ 2032-08-15); year-9999 slot-end warning on stderr not shown in design |
| 1.11 | gift `tr` form admitted, Jade warning | §6.7 | OK | exit 0; "warning: Jade cannot sign this set's tap leaves: use Jade only with a `wsh()` set" |
| 1.12 | `gift-solo` forms (design: "checked in the spec PR") | §6.7 | OK | one role/key/seed: `wsh(and_v(v:pk(@0/**),after(1260000)))` and `tr(UNSPENDABLE(liana),and_v(v:pk(@0/**),after(1260000)))` both exit 0 today |
| 1.13 | `mr procedure adding-a-person-addendum` step 1 | §3.7 | OK | line 11 = "1. Make the new person's seed at a free letter: choose word 1 from a free letter's words, and dice or pills for the rest" (wrapped over lines 11-12) |
| 1.14 | `mr procedure recovery-without-mr` window sentence | §4.6 | OK | "Signer menus do not reach index 270,028; a tool that takes an index is needed." |
| 1.15 | `mr procedure the-journal` exists | §4.6 | OK | listed; prints 29 lines |
| 1.16 | `mr current --help` quoted `--shape` and `--card` lines | §6.5 | OK | both lines identical |
| 1.17 | role-table lines pasted from the §6.3 run | §5.5 | OK | both `@0`/`@1` lines and the header appear verbatim in the §6.3 run's stdout |
| 1.18 | walk 2b vector table: 60 values (15 letters x 2 parents x 2 coins) | §4.3 | OK | independent Python (`python3 -I grown2b.py art\|xprv`) 60/60 and Rust `bip85::chain(x, coin, 1<<(15-L))[0]` 60/60 equal to the design's index and fingerprint cells; parent fps 5436d724 and 627ef3a6 match |
| 1.19 | spec cross-check of first links (art B 270028 df53676e, C 270040 ec4b328e, signet B 274135 9a34e2e5; xprv B 270052, signet B 274141; chain D 270053 vs walk-2b D 270035) | §4.3 | OK | spec L14641-14653 gives exactly these |
| 1.20 | `grep '^\| ' design/TRACE_mr_v0_1.md \| grep -c 'helper'` = 23 | §2.2 | OK | 23 |
| 1.21 | (proposed) names that must not exist already: `--grown`, `--accept-grown-cosigner`, `--no-plate`, `--pin-epoch`, `--refugium-of`, `--root-added`, `making-a-lettered-seed`, `height_band`, `GrownWindowExhausted`, `GROWN_BASE`, `regrower`, `letters none`, `mnemonic-final-word`, `executor` as a `--role` token | §2.2-§8.3 | OK | none in `crates/` (`grown` matches only unrelated locals in `export.rs`/`jf_items.rs`); `mr procedure making-a-lettered-seed` → "no procedure page is named"; `executor` exists only as a `--heir-card` mode and in kit code |
| 1.22 | master `mr child` already has chain mode `--card` and `--letters` values A … P | §4.4 | OK | `mr child --help` lines 11-12; `child.rs` 276 lines (`wc -l`) |
| 1.23 | installed `mr 0.1.0-dev (922027fe)` vs the branch build | Bases | OK | 12 command lines compared (stdout, stderr, exit): identical |
| 1.24 | `crates/mr-cli/src/child.rs:118-132`, `root.rs` T4/T4m lines behave as §3.3/§4.4 say | §3.3, §4.4 | OK | `child.rs:118-132` is the AT20 branch (also refuses letter A); codec `root.rs:55-57` T4m in `root_from_draws`, `:186-192` T4 and `:193-195` T4m in `check_root` |

## Check 2: cites, bases and coverage

| # | Item | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 2.1 | code cites into mnemonic-refugium crates (89 mentions, 83 distinct): kits.rs 91-101/225-262/247-250/1878; hot.rs 426/438-444/551/596; codec root.rs 28-44/40/50/55-57/132-138/186-195/263-265; cli root.rs 29/124/126; bip85.rs 88-93/131-133/180-263; child.rs 118-132; chain_text.rs 1864/1885/1897/2005/2021/2041/2053/2066-2068; rootrun.rs 174/332-464/833; error.rs 656-667; fold_j_pages.in 198/290/339/399; shapes.rs 62/117-118/124-126; paths.rs 595/603/809/1596-1615; guard.rs 59/63/66/69/2654-2669; policy.rs 241; header.rs 118/121; create.rs 82/1287/2270/3927-3937; tip.rs 39/292/333-336/349-357 | §2-§8 | OK | each printed with first and last line and compared; bare `root.rs` resolved to the codec file for L28-L265 and the cli file for L29/124/126; `TEMPLATE_PRESETS` has 6 entries; `Rate` 540/600/660 |
| 2.2 | toolkit cites at origin/master 4091d6f8: final_word.rs 152 lines (L35-47, 69-77, 118-152), cmd/final_word.rs 184 lines (L1-9 `Zeroizing`), `Cargo.toml:104`, `lib.rs:70`, workspace `Cargo.toml:1-3`, manual `40-cli-reference/45-mr.md` | §3.5, §8.5, §8.9 | OK | all match; `bip39` 2.2.2 in the GUI lock, `=2.2.2` in the mr workspace |
| 2.3 | GUI code cites at main f081c7b: create/mod.rs 84-93/420/445/552/757-763/957-985; wizard/texts.rs:17; dashboard/format.rs 4/138-143/146-150; shell.slint 120-123; dashboard.slint 150/283/779; parts.slint 353-428 (`TextInput` L385) and read-only L83/142/494/529; round_fields.rs 43-60; field_guard.rs (`SEED_RUN` = 6); Cargo.toml 42-45 | §3.6, §6.6, §7 | OK | all match; bare `mod.rs` cites resolve to `refugium-view/src/create/mod.rs` (`offered_presets`, `Glance`, `letter_table`, `FirstWordCheck`, `toggle_kit_letter`) |
| 2.4 | GUI spec cites (7,438 lines): D13 L1302, D14 L1303, D17 L1306, 1364-1511, 3069-3346, 3347-3502 (items 1-9), 3398-3433, 3409-3416, 3441-3446, 3078-3082, 2825-2830, 3895-3907, 4183-4208, 4290-5180, 4387-4446, 5315, 5422-5463; §4.6.1 "No other field takes a seed" (L3044) | §3.6, §7, §8.7 | OK | headings and quoted text at those lines ("A seed is never made on a computer. Word 1 is random" L3414; "about 8.8 seeds" L3433; "Refugium Sitting" L3080) |
| 2.5 | mr spec cites: 174 distinct ranges at or above L1000 (first and last line read) | throughout | OK | includes the r2 additions: L17583-17584 (r1 2.6 closed), L29180-29253 and L26621-26647 (r1 2.7, 2.8 closed), L22205-22212, 22240-22241, 22261-22266, 22295-22296, 22308-22332, 22333-22337, 22441-22571, 22572-22603, 22642-22656, 23031-23041, 23040, 23053-23073, 23079-23085, 23365-23393, 23597-23624, 23700-23830, 23726-23745, 23823, 23944/23980/24042 ff., 24179-24198, 21506-21560, 21895-21902 |
| 2.6 | quoted master phrases grepped | throughout | OK | E52 R2-3 text (L26662-26668), "a letter that a role `heir:`" (L22647), "has now made letters" (L22334, L26885), "reserved for root chains" (L10724-10725, wrapped), "each filled by an **ordinary seed**: own entropy and its own ms1 plate (R-Q3, R-Q9)" (L20454), "an addendum's new seats are ordinary seeds (R-Q3)" (L20600-20601), AT23 sentence (L22319-22322), T3 text (L14636-14637), AT22 parts (L22584-22598), "equal master fingerprints" (L17583-17584), "Signer menus …" (L20167), the `--root-letters` help lines |
| 2.7 | DESIGN_fold_J.md §3.1 (heading L961, text to L1000); SPEC_mr_codec_api.md §1.3 rules 3-4, §3.3, §3.6, `NO_HEIR_FILE` L265-266/L271-272; `fi_root_no_fixture_list_or_feature_in_src` at `fi2_scan.rs:498`; FOLLOWUPS `w14-deep-nesting` at L5240-5245; stale-base audit §2 items 9, 10, 13, 16; Fable journey report fact 1, wire report §1.3, recon §3, probe report §2-§3 | §2.8, §3.6, §4.9, §6 | OK | each resolves; FOLLOWUPS entry has status `deferred`, owning phase "a future brainstorm" |
| 2.8 | Bases: spec 33,468 / TRACE 13,912 / old-branch spec 28,145 lines; branch 768 commits behind (`git log claude/project-thread-91j40f..origin/master`); fork f46cd7d8 2026-10-11; master 6b210222 2026-10-25; +983 (14513 − 13530, "Making a lettered seed"); 922027fe ancestor, only a33c4ddf touched `crates/` after it; GUI pin eddde265; refugium-wallet f081c7b; toolkit origin/master 4091d6f8 | Bases | OK | each reproduced |
| 2.9 | RF Bases claim "first 180 lines hash the same at each of the file's last 8 commits, 201 to 208 lines"; L181, L182, L208 status | Bases | OK | `head -180 \| sha256sum` = 45aec0070270 at 7bfd6cce, 1cca7696, 99027e46, 93a95ef0, 508d212e, 9fdc3028, c517dfaf, ffa9970d (208 … 201 lines) and in the worktree; unchanged since 049efa98 (L180) |
| 2.10 | Bases sentence "768 commits behind (`git log HEAD..origin/master \| wc -l`)" | Bases | NIT | the command as written prints 0 on `design/w14-roles-seeds` (HEAD is a descendant of master); 768 needs `claude/project-thread-91j40f..origin/master` (r1's form) |
| 2.11 | refuge-name refusals "in the `--shapes` file's own refusal form" | §5.2, MD31 item 1 | NIT | the file's own form is "`--shapes` line {n} (block {k}): {why}" (`shapes.rs:118-126`); the three texts are "`--shapes` block <k>: …" with no line number (the duplicate text is the ruled L200 wording) |
| 2.12 | §4.8 and §8.6 on texts that L188 makes false: the root plate's printed "first card only / never give it to `create` after its first card's sitting" | §4.8, §8.6 | MISSING | spec L15016-15022 (default-label root-plate note), L15040-15042 (the `--root-label-set-id` plain label printed on the plate), L19930 (procedure text); code `error.rs:630` `plain_label` ("first card only … never give this to `create` again"), `root_procedures.in:508`; none is in §8.6's ranges or named in §4.8 (which handles AT21, T10, AT23, AT26 only); with the own-root form a root is given to `create` on later cards |
| 2.13 | §8.6 on other master sites that quote the old index line or the mask refusals | §8.6 | MISSING | outside every §8.6 range: spec L15096-15103 (T6 no-role/mask form, only the §4.5 bullet covers it), L19694-19730 ("When create refuses a root" rows "the mask refusal"), L19992, L20140 (kit text quoting "root N made letters …"), L23183-23190, L23301-23305, L23349-23353, L23561-23564 (`lost-or-stolen` `--root-letters` description, AT34 and other texts quoting "every line \"root … made letters …\""), L27098 |
| 2.14 | §8.6 on other master sites that call 65,536 the suggested Δ | §8.6 | MISSING | spec L16515 "`--delta-blocks 65536` (the suggested Δ, above the 16,384-block minimum, …)" is not in the table (L15811/L15821 pass 65536 explicitly and stay valid); every other non-status 65,536 site (L12630, L12638-12639, L25034, L27156-27157, L27225, L27453, L32600) is listed |
| 2.15 | §8.6 on the §7 root-mode day-0 section | §8.6 | MISSING | the row "§7 Root mode: keys, mask checks, report, kits" stops at L27013; *Root mode: day-0 checks* (L27014-27129, the T8 line L27094-27098) and *Root mode: order of the run* (L27130-27140, which names T4m and "the mask checks") are listed nowhere (see Check 6) |

## Check 3: numbers and counts

| # | Item | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 3.1 | window BASE(coin) = 270,028 + 4096·coin: 270,028 … 274,123; 274,124 … 278,219 | §4.1 | OK | 270028+4095=274123; +4096=274124; +8191=278219 |
| 3.2 | 52,560 blocks: 365 d at 10 min, 328.5 d at 9 min, 346.75 / 383.25 d at 9.5 / 10.5 min ("347 … 383 days" half up), 31,536,000 s; 1,312,560 = 1,260,000 + 52,560 | §6.3, §6.7 | OK | recomputed |
| 3.3 | date table at tip 973,352 / 1,793,000,000 (2026-10-26): 1,000,000 → 2027-04-10 / 04-20 / 05-08; 1,260,000 → 2031-09-21 / 12-30 / 2032-07-16; 2,812,952 → 2058-04-18 / 2060-01-17 / 2063-07-18 | §6.8 | OK | all nine dates recomputed; 1,312,560 → 2032-08-15 at 9 min |
| 3.4 | gift-series block: H₀ 1,028,631 and the six rows e = 0, 1, 2, 5, 10, 17 (early, late, ±days) | §6.8 | OK | `giftband.py` output equals the design's block; independently recomputed in a second script, every cell equal |
| 3.5 | "early edge about 18 days earlier per year, late edge about 18 days later; from e = 1 on the birthday lies inside the range" (the correction to r1's MD4 text) | header, §6.8, MD32 | OK | 365.25 − 346.75 = 18.5; 383.25 − 365.25 = 18.0; early −20, −38, −94, −186, −316 d; late +55 … +343 d; the late edge is after the birthday at every e |
| 3.6 | chosen-bit table: 4 / 4 / 11 / 14 / 19 chosen; 252 / 252 / 245 / 242 / 237 random | §3.2 | OK | 7+22·11+3=252; 4+7=11; +3=14; 4+15=19; 256−19=237 = `TAIL_BITS` |
| 3.7 | pill draws without replacement lose about 0.33 bits | §3.2 | OK | Σ log2(1024/(1024−j)), j<22 = 0.3278 |
| 3.8 | word-24 candidates art 102, diesel 492, false 658, kite 985, organ 1251, ready 1430, surface 1745, trouble 1864; top 3 bits 0 … 7 | §3.1 | OK | indexes from `vendor/bip39/src/language/english.rs`; index>>8 = 0 … 7 |
| 3.9 | (15/16)^4096 ≈ 2^-381 | §4.1 | OK | 4096·log2(15/16) = −381.38 |
| 3.10 | cost: 15 letters ≈ 480 HMAC + 15 PBKDF2 | §4.2 | OK | 15·16·2 = 480 |
| 3.11 | words 1-2 reading aid: anxiety = 80 = 1010000 → B, D; mask-0 root begins abandon + one of abandon … abstract; 1 in 32,768 (2^−15) | §3.3, §3.4 | OK | `anxiety` index 80, `abandon` 0; words 0-7 are abandon ability able about above absent absorb abstract |
| 3.12 | older() caps: 65,535 blocks = 409.6 d at 9 min ("about 13 months" = 13.5), 65,535 × 512 s = 388.4 d | §6.1, §7.6, §7.7 | OK | 409.59, 388.36 |
| 3.13 | 2Δ at 52,560 ≈ 1.8 y vs 2.2 y at 65,536 (9 min); horizon 6 bits hold 11 … 63 | §6.4, §8.6 | OK | 1.799 and 2.243 years; 2^6−1 = 63 |
| 3.14 | `TEMPLATE_PRESETS` 6 → 10; create's new flags: six in §8.3, six in §8.9, six `CreateRequest` fields | §8.2, §8.3, §8.9 | OK | `--grown`, `--accept-grown-cosigner`, `--no-plate`, `--pin-epoch`, `--refugium-of`, `--root-added` = 6 each place |
| 3.15 | G-ids: G1 … G26 with G10a/G10b = 27 definitions, all referenced; MD1 … MD32 all referenced; MD29-MD32 defined in §9 and referenced in the body (5 / 7 / 3 / 5 times) | §2.6, §9 | OK | scripted: 0 undefined, 0 unreferenced |
| 3.16 | self-references: every `§n.m` that names a design section resolves | throughout | OK | 68 headings; the 7 other `§` forms are GUI-spec or codec-API sections |
| 3.17 | §8.8: 29 count commands (root-mode rows 23/40/41/30/17/4/18; `fi_chain` 5; `fi_mask_reading_` 3; sources 3; T4m 1; t11m etc. 3; AT20 2; filter 2; default-letters 1; AT21 16; T25/AT26/AT22 4/6/10; T10/AT27 3/1; AT28/AT29 11/3; "root … made letters" 17; "it makes no other card" 2; test files "made letters" 12; AT15/16/17 3/3/5; AT41-42/AT47 15/38; AT52/72/73 9/11/13; horizon rows 13; horizon vector files 80; floor flag 5; suggest 14 / 65,536 11; 25 test `.rs`; 9 of 46 snapshots; "1 epoch ≈" 1; printed-date rows 15; 30 / 15 date files; 5 root-window files) | §8.8 | OK | each command taken from the table cell and run from the repo root: 29 of 29 equal the stated count (r1 3.18 and 3.24 closed) |
| 3.18 | "new rows about 99" | §8.8 | OK | 4+27+10+4+4+6+4+4+4+2+2+6+6+6+4+6 = 99 |
| 3.19 | §0 trace: 89 rows; RF lines 44 … 208 named by some row except 44-46, 48-50, 79-80, 111-112 (headers, blank lines and the continuation of L47) | §0 | OK | scripted over the first column |
| 3.20 | MD26 scope sentence (r1 3.32): "every successor of a horizon card gets a new set id; so does every addendum whose parent set id is such a successor's" for the rejected in-place widening | §6.4 | OK | spec L11234-11241 (B keeps `pred_digest` and `parent_set_id`; the digest covers the horizon); the offset claim needs only the link fields being read straight after the horizon (L11107-11114, L11123) |

## Check 4: ruling trace (RF L80-L208; later lines supersede earlier)

| # | Ruling (RF line) | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 4.1 | D1 fixed date keeps paying, no sweep reminders (L81); D2 heights with a range (L82); D6 ETERNAL/FIXED, graduation out (L89-90) | §6.2, §6.6, §6.8 | OK | §6.6 names the removed statuses and "Plan the move" |
| 4.2 | D3 any seed a parent iff unambiguous per letter; no letter on card; full-key match; journal; ranges (revised by L177) (L83-84) | §2.4, §4.1, §4.6 | OK | G4, step 2, journal entry kind, window 270,028 … 278,219 |
| 4.3 | D4 heirs grown, executor either (warn), gifts "giver can take it back", grown co-signer overridable refusal; auto-detect, `--grown` fallback; grown ⇒ same signer (L85-86) | §2.3-§2.6 | OK | G5-G7, §2.5; the GUI-passes-`--grown` point is row 5.2 |
| 4.4 | D5 one shared delta, default 1 year, 52,560 allowed, 4-year delta = fund 4, 8, 12 (L87-88) | §6.3, §7.7 | OK | one Δ written into every shape block; funding line in §7.2 row 4 |
| 4.5 | D5's list of spec sites to change: "L11666-11668, L22053, L22350, M9 L263" (L88) | §8.6 | WEAKENED | master equivalents L12637-12639, L27155-27158, L27453 are changed; L263 (and L32600) are kept as status text with a pointer note "(W-14 later: 52,560, §4)" instead of changed (disclosed as MD31 item 11, recommendation (a)) |
| 4.6 | D7 H3 both routes, Guided = heir's own plate + regrow line, device-only Advanced with loss warning (L91); D8 pinned epoch (L92) | §2.3, §4.6, §4.7, §6.5 | OK | regrow line names plate P and the heir's own plate; G15; `--pin-epoch` ruled by L207 |
| 4.7 | TERM (L93); NEW SCOPE (a)(b) (L94); D9 (L95); alone-spend (L96); SCOPE (L97); date band (L98); walk 2b (L99) | §1, §3, §5.4-§5.5, §6.7-§6.8, §4.1, §8 | OK | band applies to future heights; "reached" prints no date |
| 4.8 | Entropia, SEED HELP revised, MULTI-SHAPE, TERMS, CLARITY, "spending path", @i map (L100-108) | §3.1, §3.5, §3.7, §5, §7.5 | OK | table header person / role / seed / @i / spending paths matches L108 |
| 4.9 | Q1 shared card (L132); Q2 offline Sitting, file I/O, hardening later (L133); Q3 final-word crate (L134); Q6 `mr child --parent`, refuse `--no-fingerprints` (L135) | §5.1, §3.6, §3.5, §4.4, G9 | OK | FOLLOWUPS line for the hardening is "filed with the spec PR" (no line exists yet; not defective) |
| 4.10 | Q4 horizon 5 → 6 bits (11 … 63), set ids unchanged, "horizon vectors redone" (L161) | §6.4, §8.1, §8.8 | OK | L184 accepts MD26 (b) (floor-flag bit becomes the high bit): the 80 horizon vector files keep their bytes, one decode vector changes meaning; the later line governs, disclosed in §6.4 and MD26 |
| 4.11 | Q5 coins 0/1 only (L138); Q7 Refugium page (L139); Q8 `executor`, `gift` (L140); Q9 31,536,000 s (L141); Q10 cap 16 (L142); Q11 band, guardrails 9/10/11 (L143); Q12 shared key (L144) | §4.1, §5.6, §2.2, §6.3, §5.7, §6.8-§6.9 | OK | G18; `--refugium-of` per MD14 |
| 4.12 | Q13 7 flips, Advanced draw-until/pick (L145-146); Q15 `--no-plate` (L148); Q17 `name` line (L149); Q18 no certainty words, early edge, "likely after the birthday" (L150); Q19 3 flips, chosen-bit check (L151) | §3.1-§3.2, §4.7, §5.2, §6.8 | OK | |
| 4.13 | R1-R7 / C1-C7 / L177: C'-0 (L171), warnings with T20c/T20r refusal (L172), `mr child` walks card letters (L173), keep `mr root` (L174), C5 re-print (L175), C6 reading aid (L176), R3 revised, R2, R4, R5, R6 (L177) | §3.3-§3.4, §4.4-§4.6, §2.7, §2.3 | OK | G10a/G10b warn both ways; Q14 and Q16 closed |
| 4.14 | MD1 (b) (L183) superseded by NESTED Q2 / MD1 (a) (L188) | §4.8 | OK | design applies (a); AT21 deleted |
| 4.15 | MD block by recommendation (L184): MD2 (b1 under L188), MD5 (b), MD11 (a), MD12 (a), MD13 (c), MD14 (a), MD16 (a), MD18 (b)+(c), MD19 (a)+(c), MD20 (a), MD24 (a), MD25 (a), MD26 (b), MD27 (a)(d)(f), MD28 (a) | §4.5-§4.8, §2.4, §3.6, §3.7, §5.5-§5.6, §6.3-§6.4, §7.1 | OK | each compared with the r1 design's §9 option text and recommendation |
| 4.16 | NESTED: Q1 (c) (L186) superseded by L191; Q2 (a) (L188); mask facts (L189, L190); Q5 transitive, no per-heir choice or family root (L191); depth limited to grandchildren, FOLLOWUP (L192) | §2.8, §4.8, FOLLOWUPS | OK | "There is no per-heir choice and no family root"; G19; how depth is counted is the new MD29 |
| 4.17 | MD3 (c) (L193); MD6 (a) (L195); MD7 (a) (L196); MD8 (a) (L197); MD9 (a) (L198); MD10 (a) (L199); MD15 (a) (L200); MD17 (a) (L201); MD21 (a) (L202); MD22 (a) + editable field (L203-L204); MD23 (c) (L205); CHOSEN-3 (L206); CHOSEN 1-2 (L207) | §6.7, §6.6, §2.3, §3.1, §2.2, §5.2, §6.2, §6.4, §4.8-§4.9, §6.5, §5.3 | OK | |
| 4.18 | MD4 (a) (L194): "later epochs say 'likely before the birthday' where that holds" | §6.8, header, MD32 | INFO | the design recomputes: the premise never holds (the late edge moves later), so the ruling's condition is empty; the aim stays (first birthday's early edge) and the label is the new Must-decide MD32; no ruling is reopened |
| 4.19 | any ruling missing from the design | — | OK | none: every ruling line 80-207 is carried or marked superseded |
| 4.20 | any ruling contradicted | — | OK | none (row 4.5 is a weakening, rows 5.2 and 5.3 are choices) |

## Check 5: points chosen in the text that no ruling decides and §9 does not list

| # | Item | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 5.1 | `gift` requires letters (the recipient's seed); `executor` without letters is exactly `helper`, with letters a co-signer-style kit | §2.2 | CHOSEN | L140/L198/L199 add the tokens and say which heir checks apply; the letters rule and the executor kit split are the author's |
| 5.2 | the GUI passes one `--grown` for every grown seat it plans, including where the parent is given in the run | §2.4 step 3 | CHOSEN | L86: "`--grown @i=P` only as fallback when the parent seed is absent"; the design makes it also a cross-check (G3) |
| 5.3 | parentage is recorded in a separate "parentage line" and `lost-or-stolen --grown` takes it | §4.6, §4.9 | CHOSEN | L192 and L205 say the notes' *index line* records "D grown from P" and `mr lost-or-stolen` reads it; MD31 item 5 settles only where the new line prints, not that it is a separate line and a typed flag |
| 5.4 | the word "parentage" for the grown-from record | §1, §4.6 | NIT | master already uses "parentage form" / "parentage check" for `mr verify`'s hot-child check (`app/verify/parentage.rs`, spec §7 `verify`); two meanings in one kit |
| 5.5 | `--letters none` as the spelling of mask 0 (an empty value stays a clap error) | §3.3 | OK (borderline) | L171 "accept empty/none (design item)" |
| 5.6 | "two siblings are one signer" for the guardrail and the closure | §2.5, §5.5 | OK (borderline) | follows from "grown ⇒ same signer" with the regrower rule; not stated by a ruling |
| 5.7 | message texts G1 … G26, refuse/warn split of G20, new kit lines | §2.6 | OK (borderline) | wording the spec PR fixes; each follows a ruled behaviour |
| 5.8 | the r2 Must-decide items MD29-MD32 (depth counting, walk levels, 15 mechanisms, later-gift label) | §9 | OK | each has options and a recommendation; the body writes the recommendation "per MDn" |

## Check 6: printed commands that change meaning (run what you print; advice lens)

| # | Item | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 6.1 | printed `mr child --check --network NET MR1_CARD` with no `--letters`, whose pass/fail rule MD12 (a) weakens | §4.4, MD12, §8.6 | MISSING | MD12 (a) makes the exit 0 when at least one walked card letter matched and unmatched letters are information; §4.4/§4.8 add `--letters` only to AT28, AT29 and the successor rehearsal line. Still printed bare: the first card's day-0 root check (`error.rs:679-684` `t8_line`, spec L27094-27098, "exits 0 only when every letter the plate's mask lists matches its seat", a text that also reads the mask), its yearly rehearsal line (`error.rs:776-780` `root_rehearsal_line`), "The first sitting" step 7 and the "Rehearsing the root" page (`root_procedures.in:53-54, 161`). A root-made seat that is miscut, with another letter matching, then passes where today it fails |

## Counts (machine-counted from the verdict cells above)

- Check 1: 24 rows: OK 24
- Check 2: 15 rows: OK 9, MISSING 4, NIT 2
- Check 3: 20 rows: OK 20
- Check 4: 20 rows: OK 18, WEAKENED 1, INFO 1
- Check 5: 8 rows: CHOSEN 3, OK (borderline) 3, NIT 1, OK 1
- Check 6: 1 rows: MISSING 1
- Totals: 88 rows: OK 72, MISSING 5, NIT 3, CHOSEN 3, OK (borderline) 3, WEAKENED 1, INFO 1

Each row is one item or one group of same-kind items (groups cover well over 600 individual cites, values, commands and rulings).

## Closure of r1

r1 non-OK rows (4 WRONG, 1 MISSING, 2 NIT, 3 CHOSEN, 5 INFO = 15): all closed in the text. 2.6 (L17583-17584), 2.7 (L29180-29253), 2.8 (L26621-26647), 3.18 and 3.24 (the commands now print 23/40/41/30/17/4/18 and 15), 3.31 (L263 in §8.6), 3.32 (§6.4 restated) are confirmed by Checks 2 and 3; the three CHOSEN (5.2-5.4) are ruled by L206-L207; the five INFO rows (4b.10-4b.14) have design text in §2.7, §4.9, §2.9, §3.6/§8.2 and §6.5, each read and found as described in the r2 maps.

## Stale-base audit coverage

The 9 CHANGED-PREMISE and CONFLICT-WITH-MASTER-RULE rows of `stale-base-audit-w14-2026-10-27.md` (D4 detail, Q4, Q6, C2, D3, walk 2b, C1, C3, C5) all have a ruled Must-decide (MD24, MD26, MD25, MD27, MD23, MD1, MD1, MD28, MD2) carried as body text. The later rulings (L188, L205) extend the audit's reach to texts the rulings now change (rows 2.12, 2.13, 6.1).
