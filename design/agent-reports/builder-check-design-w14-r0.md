# Builder check: DESIGN_w14_refugium_roles_seeds.md (draft r0)

Checker: Sonnet (high). Machine-check only; no design-merit review; design not edited; nothing committed.

## Method and bases

- `mr` for command runs: built `cargo build --locked -p mr-cli` from a `git archive` of mnemonic-refugium
  **origin/master 6b210222** at `/scratch/code/shibboleth/w14-regtest-probe/src-master`, target dir
  `/scratch/code/shibboleth/w14-regtest-probe/target-master` (debug, never `--release`). Reason: the working branch
  `claude/project-thread-91j40f` is 768 commits behind master (verified) and the design's own Bases table says every
  cite is read from master. Every run was also made with the installed `mr 0.1.0-dev (922027fe)`: outputs identical
  (stdout and stderr) for every command below. The checker's only added file is
  `src-master/crates/mr-codec/examples/grown_check.rs` (in the extracted copy, not the repo).
- Other sources: toolkit `git archive origin/master` (4091d6f8) at `.../src-tk`; refugium-wallet `origin/main`
  (f081c7b) at `.../src-gui`. Both match the design's Bases.
- Cites: the cited line (first and last of each range) was printed and read; ranges the design builds an argument on
  were read in full.
- Scratch outputs: `/tmp/claude-1000/-scratch-code-shibboleth-mnemonic-refugium/176f0960-c3e5-435d-9791-96e833a91f8f/scratchpad/bc/`.

## Check 1: printed commands (not "(proposed)")

| # | Item | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 1.1 | `./mrc.sh ... --role carol=executor:H` and `carol=gift:H` refusal | §2.2 | OK | exit 1, text "`--role` value 3: unknown role (creator, heir, cosigner or helper); write `--role NAME=ROLE[:LETTERS]`" for both |
| 1.2 | `mnemonic final-word --from phrase=-` on abandon x23 | §3.1 | OK | stdout art, diesel, false, kite, organ, ready, surface, trouble; both warnings on stderr; exit 0; `mnemonic 0.105.1` |
| 1.3 | `mr root --network signet --letters '' --from pills </dev/null` | §3.3 | OK | clap error text and `[possible values: B ... P]` identical, exit 2 (design omits clap's trailing "For more information" line) |
| 1.4 | published-input root refusal | §3.3 | OK | with the spec's pills draws (SPEC L14789-14792, 22 words abandon ... actor): "mr: root 1 is made from a published test vector's draws: its words are guessable from the spec; make a new root from new draws", exit 1 |
| 1.5 | `./mrc.sh <or_d template> --delta-blocks 52560` | §6.3 | OK | lines "delta: 52,560 blocks", "1 epoch ≈ 328.5 days", "the suggested delta is 65,536 blocks (or 39,321,600 s)", "the heir's default scan (horizon 10 years): epochs 0 … 12, 26 descriptors for 1 slot, about 65 s", exit 0 |
| 1.6 | `--horizon 32` refusal; `--horizon 31` scan line | §6.4 | OK | "mr: `--horizon 32`: the horizon field holds 11 … 31 years (§3)" exit 1; "the heir's default scan (horizon 31 years): epochs 0 … 35, 72 descriptors for 1 slot, about 72 s" |
| 1.7 | set id unchanged by the horizon, card digest changed | §6.4 | OK | same template with and without `--horizon 31`: set id b544c2cf5cc2b75f both; digest cf450b70799263ef vs 0ec917d8bab349ab (supports the claim for today's field; the 6-bit change itself is proposed) |
| 1.8 | `mr current <card> --network regtest --height 998000 --time 1795800000 --lead 30d` | §6.5 | OK | "slot 0: epoch 1", "slot 0 at epoch 1: deadline height 1,052,560 (≈ 2027-11-03); lead achieved 341 days". The design block omits the "tip =", "shape 0", "funds ... migrate" and "this set may have addenda" lines without an ellipsis (presentation only) |
| 1.9 | `mr address <card> ... --epoch 0 --slot 0 --index 0 --height 998000 --time 1795800000 --keys ...` | §6.5 | OK | run with the mrc keys: "mr: deadline: height 1,000,000 (≈ 2026-12-10): closer than --min-lead to the tip" ... "override: --accept-deadline", exit 1 |
| 1.10 | gift `wsh` form admitted | §6.7 | OK | exit 0; "slot 0: the @0 path opens at height 1,260,000 (≈ 2031-09-21)"; "slot 0: the @1 path opens at height 1,312,560 (≈ 2032-08-15)". Design omits stderr "warning: slot 0 ends at epoch 9,487 (height 499,896,720, ≈ after the year 9999)" |
| 1.11 | gift `tr` form admitted with Jade warning | §6.7 | OK | exit 0; "warning: Jade cannot sign this set's tap leaves: use Jade only with a `wsh()` set" (plus the same year-9999 warning, not shown in the design) |
| 1.12 | `mr procedure adding-a-person-addendum`, line 11 step 1 | §3.7 | OK | line 11 is "1. Make the new person's seed at a free letter: choose word 1 from a free letter's words, and dice or pills for the rest ..." |
| 1.13 | `mr procedure recovery-without-mr` window sentence | §4.6 | OK | line 67 "Signer menus do not reach index 270,028; a tool that takes an index is needed." |
| 1.14 | `mr procedure the-journal` exists | §4.6 | OK | page listed and prints (29 lines) |
| 1.15 | "Today mr prints only the per-seat form ... run below in §6.7" | §5.5 | WRONG | the text itself is right (role table: "spending paths at (0, 0): alone / alone after `after(1000000)`"), but §6.7 shows no such run; the line comes from the §6.3 run, whose output the design elides with "…". The pointer "run below in §6.7" is wrong |
| 1.16 | `python3 -I grown2b.py art|xprv` vectors | §4.3 | OK | independent second implementation: Rust `mr_codec::bip85::chain(x, coin, 1 << (15-L))[0]` for all 15 letters x 2 parents x 2 coins = 60 values: 60/60 equal to the design's index and fingerprint table. Parent fingerprints 5436d724 and 627ef3a6 also match. Also confirms "grown(P,c,L) = chain(P,c,1<<(15-L))[0]" (§4.1) |
| 1.17 | spec cross-check: art B 270028 df53676e, C 270040 ec4b328e, signet B 274135 9a34e2e5, xprv B 270052, signet B 274141, chain D 270053 | §4.3 | OK | SPEC L14641-14653 gives exactly these; walk 2b table agrees on the first links and differs on later letters as stated |
| 1.18 | (proposed) verbs/flags that already exist with another meaning | §2.2, §2.4, §3.3, §4.4, §4.7, §5.2, §5.6, §6.5, §8.3 | OK | no collision: `--grown`, `--grown-cosigner`, `--no-plate`, `--pin-epoch`, `--refugium-of`, `mr child --parent`, `mr root --letters none`, `name` line, procedure `making-a-lettered-seed` are all absent from `mr create/child/root/current --help` and from the source. Note only: `--heir-card <name=sealed\|executor:helper\|open>` already uses "executor" as a card MODE naming a helper; the proposed `executor` ROLE is the same person but the word now has two grammar slots (design §2.2 already ties them together) |
| 1.19 | extra: `gift-solo` templates accepted by `create` | §6.7 | OK (beyond the design) | `wsh(and_v(v:pk(@0/**),after(1260000)))` and `tr(UNSPENDABLE(liana),and_v(v:pk(@0/**),after(1260000)))` both exit 0 with one role/key/seed; the design defers this to the spec PR |

## Check 2: path:line cites

Method: printed each cited line (range ends) and compared with the design's statement.

| # | Group | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 2.1 | kits.rs 91-101 `Role`, 247-250 parser, 225 `parse_role`, 1878 `build_kits` | §2.2, §8.2 | OK | lines match; `Role` has Creator, Heir, Cosigner, Helper |
| 2.2 | hot.rs 426 `SeatKey`, 438-444 `same_seed`, 551 `same_seed_guard`, 596 `child_on_cold_seat` | §2.5, §8.2 | OK | all four at the cited lines |
| 2.3 | codec root.rs 28-44, 40 `TAIL_BITS`, 55-57 T4m, 186-195 T4/T4m in `check_root`, 263-265 `coin`, 132-138 mask bits | §3.2, §3.3, §4.1, §2.7 | OK | all match (132-138 is the `for l in 1..=15 { set(3 + l) }` block; bits 0-3 stay 0) |
| 2.4 | cli root.rs 29 `TOSS_RULE`, 124 `Seed::from_entropy`, 126 "this root makes letters" | §3.1, §3.3, §3.5 | OK | match |
| 2.5 | bip85.rs 88-93, 131-133, 180-263 `chain_probe`, 228-251, 240 | §4.1, §8.1 | OK | match; letter test at L240 |
| 2.6 | child.rs 118-132 AT20 refusal | §4.4 | OK | match |
| 2.7 | rootrun.rs 332-460 `mask_checks` | §4.5, §8.2 | OK | function starts L332, closes L464 (cite says 460; immaterial) |
| 2.8 | guard.rs 59, 63, 66, 69; policy.rs 241; header.rs 118, 121; create.rs 82, 2270; tip.rs 39, 292, 333-336, 349-357; paths.rs 595, 603, 809, 1596-1615 | §6.3-§6.9, §5.5 | OK | all match (create.rs:82 has 6 presets; Rate = 540/600/660 s) |
| 2.9 | toolkit final_word.rs 152 lines, 35-47, 69-77, 118-152; cmd/final_word.rs 184 lines, 1-9; Cargo.toml:104; lib.rs:70; workspace Cargo.toml:1-3 | §3.5 | OK | all match at origin/master 4091d6f8 |
| 2.10 | GUI create/mod.rs 84-93, 420, 445, 552, 757-763, 957-985; wizard/texts.rs:17; dashboard/format.rs 4, 138-143, 146-150; shell.slint 120-123; dashboard.slint 150, 283, 779; Cargo.toml 42-45 | §3.6, §7.2, §7.4, §6.6 | OK | all match (dashboard.slint:150 is a comment that mentions "Plan the move"; the button text is built elsewhere) |
| 2.11 | "the online build has no field that takes a word (today it has none: its only `TextInput`s are read-only `SelectableText`, `mr-gui/ui/round/parts.slint:57-81`)", repeated in §7.4 "Word entry: none (only read-only SelectableText)" | §3.6, §7.4 | WRONG | `parts.slint` has an editable `TextInput`: `GuardedField` (L353 onward; `input := TextInput` at L385 with `text <=> root.text`, `enabled`, not read-only). Read-only inputs are only at L83, L142, L494, L529. `SelectableText` (L69) is read-only, but it is not the only TextInput |
| 2.12 | mr-codec `sitting` feature ("It enables mr-codec's `sitting` feature") | §7.1 | UNVERIFIABLE | `crates/mr-codec/Cargo.toml` on master has no `sitting` feature; refugium-wallet `Cargo.toml:42-44` says it "arrives with plan M0d". Not labelled (proposed) in §7.1 (MD13 only decides what it gates) |
| 2.13 | GUI spec cites: D13 L1302, D14 L1303, D17 L1306, 4.1.1 L1364-1511, 4.6.2 L3069-3346, 4.6.3 L3347-3502, L3398-3433, L3409-3416, L3414, L3432-3433, L3441-3446, L3078-3082, L2825-2830, 5.4 L3895-3907, 8 L4183-4208, 8.3 L4290-5180, L4387-4432, L4433-4446, 10.3 L5315, 12 L5422-5463, L5422-5440 | §3.6, §7, §8.7 | OK | headings and quoted text sit at those lines in `SPEC_ui_refugium_wallet.md` (7,438 lines). L3441-3446 is the device-assignment bullet inside the export-phase region that starts L3434 (loose but inside) |
| 2.14 | mr spec cites for terms/grammar/seat map/T5/BIP-85 convention/letters/cap/entropy/chain/AT20/AT27/T10/T20/T21/T25/kits/presets/dates/synopsis/`mr root`/`mr child`/horizon (about 60 distinct ranges, listed by script) | throughout | OK | each range's first and last line read; all say what the design says. Deep-read: L14510-14520 (128 chosen bits, 121-bit 11-word cap), L14612-14653 (walk), L10716-10734, L26660-26669 (E52 R2-3 text), L15626-15640, L22205-22212, L25250-25253 |
| 2.15 | "The signer completes word 24 route stays documented (spec L14566-14571)" | §3.1 | WRONG | L14566-14571 is about BIP-85 children (conventional child fills only the hot seat; root chain child). The signer-completes-word-24 text is L14547-14553 (and L14562) |
| 2.16 | "today's reason clause '(equal master fingerprints)' (spec L17584-17585)" | §2.5 | WRONG (minor) | the phrase starts at L17583 ("hold one seed (equal master") and ends L17584 ("fingerprints), which alone ..."); cite is off by one line |
| 2.17 | Bases: spec 33,468 lines, TRACE 13,912, branch spec 28,145, 768 commits behind, fork f46cd7d8 (2026-10-11), master 6b210222 (2026-10-25), root mode +983, §5d-§5f only on master | Bases | OK | `wc -l` and `git log` reproduce each; 14572 - 13589 = 983; branch §5d is "Successor sets and rotation (deferred)", master §5d/§5e/§5f are fold J |
| 2.18 | `mr` 922027fe is an ancestor of master; only a33c4ddf touched `crates/` after it | Bases | OK | `git merge-base --is-ancestor` true; `git log 922027fe..origin/master -- crates` lists only a33c4ddf |
| 2.19 | GUI pin eddde265 at Cargo.toml:45; refugium-wallet main f081c7b; toolkit master 905cb905 stale (2026-09-26) vs origin 4091d6f8 | Bases | OK | all reproduce |
| 2.20 | RF line numbers in the §0 trace (L44-L180, each row's L-range) | §0 | OK | all rows map to the right lines of the ruling file (180 lines) |

## Check 3: numbers

| # | Item | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 3.1 | window: BASE(coin) = 270,028 + 4096·coin; coin 0 270,028 … 274,123; coin 1 274,124 … 278,219 | §4.1, §0 | OK | 270028+4095 = 274123; +4096 = 274124; +8191 = 278219. SPEC L10722-10728 already reserves 270,028 … 278,219; `ROOT_CHAIN_BASE`/`ROOT_WINDOW` have these values |
| 3.2 | 52,560 blocks = 365 days at 10 min; 31,536,000 s; 328.5 days at 9 min; 346.75 and 383.25 days at 9.5/10.5; 1,312,560 = 1,260,000 + 52,560 | §6.3, §6.7, MD4, MD5 | OK | 52560·600/86400 = 365.0; ·540 = 328.5; ·570 = 346.75; ·630 = 383.25 |
| 3.3 | date band table at tip 973,352 / 1,793,000,000 (2026-10-26) | §6.8 | OK | recomputed: 1,000,000 → 2027-04-10 / 04-20 / 05-08; 1,260,000 → 2031-09-21 / 12-30 / 2032-07-16; 2,812,952 → 2058-04-18 / 2060-01-17 / 2063-07-18 (all nine match) |
| 3.4 | MD4: 18 days earlier per year; 18 years ≈ 328 days | MD4 | OK | 365 − 346.75 = 18.25; ×18 = 328.5 |
| 3.5 | gift picker formulas H = tip + ⌈(bday − t)/570⌉ (early edge on/after) and ⌊·/630⌋ (late edge on/before) | §6.8 | OK | algebra from tip time + (H − tip)·570/630 |
| 3.6 | chosen-bit table (4 / 4 / 11 / 14 / 19 / 0 chosen; 252 / 252 / 245 / 242 / 237 / 256 random) | §3.2 | OK | 7 + 22·11 + 3 = 252; 252 + 4 = 256; 4+7 = 11; 4+7+3 = 14; 4+15 = 19 with 237 tail; all ≤ 128 chosen |
| 3.7 | pill draws without replacement lose about 0.33 bits | §3.2 | OK | Σ log2(1024/(1024−j)), j < 22 = 0.3278 |
| 3.8 | word-24 candidates: art 102, diesel 492, false 658, kite 985, organ 1251, ready 1430, surface 1745, trouble 1864; top 3 bits 0 … 7; flips = entropy bits 253-255 | §3.1 | OK | indexes from the vendored English list match; index>>8 = 0..7 |
| 3.9 | (15/16)^4096 ≈ 2^−381 | §4.1 | OK | 4096·log2(15/16) = −381.38 |
| 3.10 | cost: 15 letters ≈ 480 HMAC + 15 PBKDF2, well under a second | §4.2 | OK | 15 × 16 × 2 = 480; the Rust check of all 60 walks (15 letters x 4) took 0.11 s total |
| 3.11 | words 1-2 reading aid: anxiety = 80 = 1010000 → B, D; mask 0x5000 >> 8 = 0x50 | §3.4 | OK | `anxiety` is index 80; B = 0x4000, D = 0x1000, sum 0x5000 |
| 3.12 | mask-0 root begins `abandon` + one of abandon ability able about above absent absorb abstract | §3.3 | OK | English list indexes 0-7 |
| 3.13 | "this narrows a letter-A plate to 1 in 256 of letter-A seeds" | §3.3 | WRONG | mask 0 fixes word 1 (1 of the 128 block-A words) and the top 8 bits of word 2 (8 of 2048 words): 1/128 · 8/2048 = 1 in 32,768 (2^−15, the 15 mask bits), not 1 in 256 |
| 3.14 | seat-key path formula m/270028'/coin'/(32·r + i)' and c = 2·(S_total·e + σ) | §2.4, §5.7 | OK | SPEC L11672, L12408 area; `mr create` output shows m/270028'/1'/0' and /1'/ |
| 3.15 | older() caps: 65,535 blocks, "about 13 months", 65,535 × 512 s, 388 days | §6.1, §7.6 | OK | 65,535 × 9 min = 409.6 days (SPEC L33382 says "about 410 days"); 65,535 × 512 s = 388.4 days |
| 3.16 | horizon: 6 bits hold 11 … 63; 7 horizon cites in the spec | §6.4, §8.1 | OK | 2^6 − 1 = 63. L11107, L11305, L14377, L27660, L32552, L32602, L32834 each carry "5 bits" or "11 … 31" (L235 is a historic status quote) |
| 3.17 | `TEMPLATE_PRESETS` 6 → 10 | §8.2 | OK | 6 today (owner-heir, 2of3-heir, 3of5-2heirs, each with -tr); +4 |
| 3.18 | root-mode TRACE rows FI-2/3/6/7/8/9/10 = 23/40/41/30/17/4/18 = 173 | §8.8 | OK | table rows per section minus header: 23, 40, 41, 30, 17, 4, 18; sum 173 |
| 3.19 | `fi_chain` 5; `fi_mask_reading_` 3; `fi_root_source_{coins,dice,pills}_` 3; `fi_root_t4m_empty_mask_refused` 1; the 3 mask-refusal rows; `fi_chain_letters_filter_d_at_b_successor_index` + `fi_mr_child_letters_filter_...` 2; `fi_mr_child_letters_default_every_mask_letter` 1 | §8.8 | OK | each counted in the 173 rows (or the whole TRACE) |
| 3.20 | `grep -c 'outside the mask\|does not list'` = 4, 2 root rows (`fi_mr_child_letter_outside_mask_usage`, `fj2_child_at20_text`) | §8.8 | OK | 4 lines in TRACE; the two named rows are among them |
| 3.21 | fold J root rows AT21 / AT28 / T25 / T10 / AT27 = 16 / 11 / 4 / 7 / 1 | §8.8 | WRONG (as stated) | the command given, `grep -cP` on the TRACE file, returns 19 / 11 / 4 / 4 / 2 (`\bT10\b`); 16 / 11 / 4 / 7 / 1 reproduces only when counting table rows (`grep '^| '` first) and `T10` without word boundaries. The numbers are right under a row filter the design does not state |
| 3.22 | horizon range rows 13; horizon vector files 80 | §8.8 | OK | `grep -c '31 years\|11 …\|… 31\|horizon_32\|horizon 32\|5 bits'` = 13; `grep -rli horizon crates/mr-codec/tests/vectors` = 80 |
| 3.23 | suggested-delta rows: `grep -c 'suggest'` 14 and `grep -c '65,536\|39,321,600'` 13 | §8.8 | WRONG (as stated) | on table rows (`^\| `): 14 and 11; on the whole file: 24 and 12. 13 appears only if `65536` is added to the pattern |
| 3.24 | 25 test `.rs` files and 9 snapshots mention 65,536 | §8.8 | OK | 25 `.rs` under `crates/*/tests` with `65,536\|65536\|65_536\|39,321,600\|39321600`; 9 of the 46 files in `crates/mr-cli/tests/snapshots` |
| 3.25 | printed-date rows 15; "30 of 46 CLI snapshots and 15 test .rs files hold ≈ YYYY-MM-DD" | §8.8 | OK | rows 15 (`^\| ` filter); 30 of 46 snapshot files; 15 `.rs` |
| 3.26 | test files holding root-window indexes = 5 (`fi2_root.rs`) | §8.8 | OK | the stated `grep -rlP` lists fi2_root.rs, m13b_upgrade_hot.rs, m9_ehi.rs, m13b_upgrade.rs, m9_guard.rs |
| 3.27 | "23 TRACE rows quote `helper`" | MD10 | OK | 23 table rows |
| 3.28 | new rows ≈ 60 | §8.8 | OK | 4 + 18 + 10 + 4 + 4 + 4 + 3 + 4 + 2 + 6 = 59 |
| 3.29 | G-ids G1 … G18 all defined; "G1-G18" | §2.6, §8.8 | OK | G1-G13 in §2.6, G14 §3.3, G15 §4.7, G16 and G17 §6.7, G18 §4.1 |
| 3.30 | 8 shapes per chain, 16 bundle entries, 32 seats, 16 letters | §1, §5.1, §5.7 | OK | SPEC L22527, L26731, L11444, L27672-27674, L15347; `--room` help |
| 3.31 | spec still states the suggested/default 65,536 outside the §8.6 ranges | §8.6 | MISSING | §8.6 lists §4 L12637-12639 and §7 presets L27144-27240, but SPEC also says 65,536 at L12630 ("Most sets will use 65,536 blocks or more"), L25034 ("suggested Δ of 65,536 blocks (2Δ is about 2.2 years)"), L27453 (§7 `create`: "`delta_blocks` defaults to 65,536 and is printed"). L15811, L15821, L16515 are explicit-value examples, L32600 a status record; the first three are not listed |
| 3.32 | code sites of the old default | §8.2 | MISSING (minor) | `crates/mr-codec/src/app/create.rs:1287` `PRESET_PRIVACY` also hard-codes "a multiple of 65,536"; §8.2 lists guard.rs:66,69 and policy.rs:241 but not this string (§6.3 does name the privacy note, but only by spec line) |

## Check 4: ruling trace (RF L80 to the end; later lines supersede earlier ones)

Superseded as the design correctly treats them: D3's index ranges (RF L84, 156) by L177; Q13/Q19 first drafts (L125, 131) by L145-146, L151; Q18 draft (L130) by L150; R7 (L160) by C4 (L174); Q14/Q16 (L126, 128) by R5/R4 (L177); R1 (L154) by C1 (L171).

| RF line(s) | Ruling | Verdict | Evidence |
|---|---|---|---|
| L81 D1 | fixed date keeps paying into that epoch; no sweep reminders | OK | §6.6 FIXED |
| L82 D2 | life dates past 2038 = heights with a range | OK | §6.2, §6.8 |
| L83-84 D3 | parent iff unambiguous per letter; no letter on card; full-key match; journal; ranges (revised by L177) | OK | §2.4 (G4), §8.1, §4.6 journal, §4.1 |
| L85-86 D4 | heirs grown; executor either (warn); gifts "giver can take it back"; grown co-signer overridable refusal; auto-detect, `--grown @i=P` fallback; grown ⇒ same signer | OK | §2.3-§2.6 (G5-G7, §2.5) |
| L87-88 D5 | one shared delta; default 1 year; 52,560 with no override; 65,536 → 52,560 | OK | §6.3 (verified: no `--small-delta` needed) |
| L87 D5 | "Users wanting a functional 4-year delta fund epochs 4, 8, 12 ..." | MISSING | no sentence, kit text or GUI screen carries the multiple-epoch funding advice (grep: no "4-year", "epochs 4") |
| L89-90 D6 | ETERNAL = GUI offers the sweep; FIXED = nobody moves funds; graduation left out | OK | §6.6 |
| L91 D7 | H3 both routes in the kit; Guided = heir's own plate (H2) + regrow line; device-only (H1) Advanced with loss warning | OK | §2.3, §4.6 regrow line, §4.7 G15, §7.2 row 8 |
| L92 D8 | pinned epoch below `--min-lead`, lead shown, GUI Advanced only | OK | §6.5 |
| L93 TERM | "refuge" | OK | §1 |
| L94 NEW SCOPE | (a) seed-making help with letters/children in mind; (b) show which @i each key fills | OK | §3, §5.4, §7.2 step 3 |
| L95 D9 | executor fallback on single-key gifts: default, overridable | OK | §6.7 (`gift` default, `gift-solo` removes), §2.3 |
| L96 | alone-spend table per person over the regrow closure, GUI and every kit | OK | §5.5, §5.6 |
| L97 | thorough design, wire changes allowed | OK | §8 |
| L98 | 9.5/10.5 band on every printed block-height date | OK | §6.8 (future heights; "reached" prints no date) |
| L99 | walk 2b; adding a seat never moves a child | OK | §4.1 (verified by 60 values) |
| L100 | Entropia pills 1024 / 2048 words; no mr final-word; toolkit has it | OK | §3.1, §3.5 |
| L101-103 | SEED HELP revised: no new mr verb; GUI reuses final-word as a library | OK | §3.5, §3.7 (a `mr procedure` page is added, not a verb) |
| L104 | many shapes per Refugium; @i table spans them; backup strategy per seed | OK | §5, §7.2 step 3 |
| L105-108 | TERMS; CLARITY RULE; "spending path"; @i map columns | OK | §1, §5.3, §5.4 (columns Person, Role, Seed, @i, Spending paths), §7.5 |
| L47-50 | heirs usually BIP-85 from the creator; "may hand heir a HW wallet preloaded/locked, never showing words" | MISSING (weak) | the trace row cites §2.1, §2.3; §2.3 only carries "device only (H1, `--no-plate`)". No text describes the handover of a preloaded locked device or a kit line for it |
| L54-56 | users need help choosing people, roles, how many independent seeds, shapes, after() vs older() and values | WEAKENED | §7.2 and §7.6 specify screens and controls, but no advice or choosing-help content (what to recommend when) for those decisions is specified anywhere |
| L132 Q1 | refuge = one shape on a K ≤ 8 card chain; amend TERMS | OK | §1, §5.1 |
| L133 Q2 | offline Sitting build now; hardening later; FILE input/output | OK | §3.6, §7.1, §7.3, FOLLOWUPS item |
| L134 Q3 | bip39-only final-word crate split | OK | §3.5 |
| L135 Q6 | extend `mr child --parent`; refuse `--no-fingerprints` on grown cards | OK | §4.4, G9 |
| L136-137, 152, 161 Q4 | horizon 5 → 6 bits (11 … 63); set ids unchanged; vectors redone | OK | §6.4 (set-id claim supported by run 1.7), §8.8 |
| L138 Q5 | coins 0/1 only, refuse others | OK | §4.1 G18 |
| L139 Q7 | GUI composes the Refugium page; mr prints per-refuge @i + alone-spend + "one of N" | OK | §5.6 |
| L140 Q8 | `executor` and `gift` role tokens | OK | §2.2 |
| L141 Q9 | 31,536,000 s beside 52,560 blocks | OK | §6.3 |
| L142 Q10 | bundle cap 16; past 17 cards rely on the Refugium page | OK | §5.7 |
| L143 Q11 | band in printed dates only; guardrails 9/10/11 | OK | §6.8, §6.9 (Rate 540/600/660 confirmed) |
| L144 Q12 | one seed at seat @i shares its key across shapes | OK | §5.7 |
| L145-146 Q13 | word 1 by 7 coin flips Guided; draw-until and pick-by-eye Advanced | OK | §3.1 |
| L147, 158 Q14/R5 | Q14 closed | OK | §4.5 |
| L148 Q15 | `--no-plate <L>` in mr; other strategies GUI only | OK | §4.7 |
| L149 Q17 | `name` line per `--shapes` block; notes and T14 only | OK | §5.2 |
| L150 Q18 | no certainty words; "estimated to open between <early> and <late> (block N)"; gift picker early edge on the birthday, "likely after the birthday" | OK | §6.8 |
| L151 Q19 | word 24 by 3 coin flips (list order); pick in Advanced; chosen-bit check | OK | §3.1, §3.2 |
| L171 C1 | mask 0 allowed; `mr root --letters` accepts none; Sitting reuses `root_from_draws` | OK | §3.3, §7.3 S3 |
| L172 C2 | mask-vs-card checks → warnings; T20c/T20r stay refusals | OK | §4.5 |
| L173 C3 | `mr child --parent` walks card letters; mask = 2 info lines; `--letters` any B..P; "mask does not list" refusal removed | OK | §4.4 (AT20 deleted; two hint lines) |
| L174 C4 | keep `mr root` with coins, dice, pills | OK | §3.3 |
| L175 C5 | every sitting's notes re-print the full index line, each letter "named on the plate" / "added <date>" | WEAKENED | §4.6 prints "added <stamp>"; MD2's Rec (a) is "added on card <digest>", which is not a date. The ruling's literal "<date>" is left open by MD2 (disclosed, but the design's recommendation departs from the wording) |
| L176 C6 | words 1-2 layout as a reading aid only | OK | §3.4 |
| L177 R3 revised, R2, R4, R5, R6, C7 | window 270,028 + 4096·coin; keep "root"; letter A warn both ways; Q14 closed; Guided heirs from a root, seat-seed parent Advanced | OK | §4.1, §1, §2.7 (G10a/b), §2.3 (G13) |
| L178-180 | process | OK | design says so |
| contradictions | any ruling the design contradicts | none found | |

## Check 5: choices made in the text instead of listed under Must-decide

Each is a point the rulings leave open, stated as settled (not in §9).

| # | Choice | Design location | Verdict | Evidence |
|---|---|---|---|---|
| 5.1 | flag name and rules of `--refugium-of <N>` (N ≥ 2; refusal text; the one-line notice) | §5.6 | WRONG (undecided point chosen) | RF L139 rules only "one of N"; the flag, its minimum and wording are invented, not in §9 |
| 5.2 | refuge name limits: 1 … 40 printable characters, no edge spaces, unique per chain | §5.2 | WRONG (chosen) | RF L149 rules only a `name` line; 40, uniqueness and the refusal text are invented |
| 5.3 | secret-file contract: directory `/run/refugium-sitting/`, mode 0700, the file names and formats | §3.6 | WRONG (chosen; labelled "author's design") | RF L133 rules "use file input and output"; layout is a design decision not listed in §9 |
| 5.4 | GUI offers time locks only before 2038-01-19 and only in Advanced | §6.2 | WRONG (chosen) | RF L82 rules heights for life dates; the GUI restriction is not ruled |
| 5.5 | `--grown-cosigner` as the override name and the `root` token in `--grown @i=root` | §2.4, §2.6 | WRONG (chosen) | RF L85-86 rules "overridable refusal" and `--grown @i=P`; names and the `root` operand are new |
| 5.6 | shared regrower `root` for several roots not given ("conservative") and the tie-break "ties by `--role` order" in the alone-spend closure | §2.4 step 4, §5.5 | WRONG (chosen) | rulings do not say how undeclared roots or ties are handled |
| 5.7 | a new `mr procedure` page `making-a-lettered-seed` | §3.7 | WRONG (chosen) | RF L103 rules "no new mr verb"; adding a procedure page is not ruled or listed |
| 5.8 | gift preset names, template shapes (`or_i`, `v:pkh` for the executor, fixed 1,312,560) and the `gift-solo` pair | §6.7 | WRONG (chosen; only the lag j is MD3) | RF L95 rules the fallback is default and overridable; the template forms are the author's |
| 5.9 | GUI rule that sets `--horizon` ("whole years from the tip to the latest funded deadline of any refuge, plus one, at least 11") | §6.4 | WRONG (chosen) | not in any ruling |
| 5.10 | a birthday series is ONE refuge with Δ = one year (epoch e = birthday e) | §6.7 | OK (borderline) | RF L61 says "a set of fixed age-based refugiums, one per year"; RF L87 says "one epoch per birthday on the same card". The design follows L87 and lists the one-refuge-per-birthday alternative as MD4 (c), so the point is covered |
| 5.11 | `--no-plate` refusal for a non-grown letter ("a seed with no parent needs its own plate") | §4.7 | OK | consistent with RF L148 (other strategies are GUI-only); fully specified |

## Counts (machine-counted from the verdict cells above)

Rows per verdict (each row is one item or one group of same-kind items; groups cover well over 300 individual cites and numbers):

- Check 1: 19 rows: OK 18, WRONG 1
- Check 2: 20 rows: OK 16, WRONG 3, UNVERIFIABLE 1
- Check 3: 32 rows: OK 27, WRONG 3, MISSING 2
- Check 4: 48 verdict rows: OK 44, MISSING 2, WEAKENED 2, CONTRADICTED 0 (one extra "contradictions: none found" line)
- Check 5: 11 rows: OK 2, WRONG (undecided point chosen) 9
- Totals: OK 107, WRONG 16 (7 factual + 9 chosen-points), MISSING 4, WEAKENED 2, UNVERIFIABLE 1
