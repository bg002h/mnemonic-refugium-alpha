# Fact-check: fable-w14-root-vs-grown-architecture-2026-10-27.md

Checked at mnemonic-refugium `b52a5ac7` (tracked files unmodified), refugium-wallet `f081c7b`. Paths relative to `/scratch/code/shibboleth/mnemonic-refugium`; `spec` = `design/SPEC_refugium_mr1.md`; `codec` = `crates/mr-codec/src`; `cli` = `crates/mr-cli/src`. Report locations are the report's own line numbers. Design merit not judged. Estimates marked "≈" in the report are checked for internal consistency only; those with no measurable basis are UNVERIFIABLE. The report was not edited.

| # | Claim | Report loc | Verdict | Evidence |
|---|---|---|---|---|
| 1 | Branch `claude/project-thread-91j40f`, head b52a5ac7 | L3 | OK | `git log -1` b52a5ac7; branch per gitStatus |
| 2 | `wc -l` of nine files: 331, 390, 146, 252, 773, 433, 820, 1106, 722 | L25 | OK | re-run: codec/root.rs 331, bip85.rs 390, cli/root.rs 146, child.rs 252, rootrun.rs 773, kitrun.rs 433, root_procedures.in 820, PROCEDURES md 1106, root_fixtures/mod.rs 722 |
| 3 | `grep -ciw root` spec = 912 | L26 | OK | re-run |
| 4 | `grep -ci -e "--root" -e "mr root" -e "root mode"` = 191 | L26 | OK | re-run |
| 5 | `grep -ciw mask` spec = 97; 45 in L13589-14330; 16 in L21642-22100 | L26 | OK | 97; sed range counts 45 and 16 |
| 6 | `grep -rciw mask crates/*/src` summed = 116; TRACE = 31 | L26 | OK | 116; 31 |
| 7 | 16 distinct `Root*` variants in error.rs | L27 | OK | listed 16 |
| 8 | `grep -c "PublishedTail {" bip85.rs` = 14 | L27 | OK | grep gives 14 (13 entries + the `pub struct PublishedTail {` line) |
| 9 | "14 `PUBLISHED_TEST_TAILS`" regenerate (the list has 14 entries) | L20 | WRONG | content error: the list has 13 entries (L305-L388, `awk` count 13); the 14th grep hit is the struct definition L288; bip85.rs doc comment says "the spec's eight, and the five" = 13 |
| 10 | `FIXTURE_ROOTS: [&FixtureRoot; 8]` L124, `FIXTURE_INPUTS` 3 L151, `TEST_FIXTURE_TAILS` 11 L155 | L27 | OK | root_fixtures/mod.rs L124, L151, L155 |
| 11 | TRACE "Counts per phase" at L6005; FI-2 23, FI-3 40, FI-6 41, FI-7 30, FI-8 17, FI-9 4, FI-10 18 = 173 | L28 | OK | table L6005, rows L6035-6043; sum 173 |
| 12 | `#[test]` counts: fi2_root 20, fi2_scan 3, fi3 40, fi6 41, fi7 30, fi8 17, fi9 2, fi10 18 = 171 | L28 | OK | re-counted; sum 171 |
| 13 | FI-1 31, FI-4 29, FI-5 7, FI-final 10 | L28 | OK | L6034, 6037, 6038, 6044 |
| 14 | Published values: chain() 60 = 2 roots x 2 coins x 15 letters (L13651-13667) | L29 | OK | vectors at L13655-13667 (range starts 4 lines early, inside T3 text): BIP-85 xprv 15+15, abandon x23 art 15+15 |
| 15 | mask-reading (2+7+15) x 2 = 48 (L13700-13712) | L29 | OK | masks {B,D}, {B..H}, {B..P}; mainnet+signet each |
| 16 | sources (2+2+2+7) x 2 = 26 (L13775-13809); total 134 | L29 | OK | vectors L13777-13806 (coins, dice, pills B/D; pills B..H = 7); 60+48+26 = 134 |
| 17 | manifest has 431 `"name"`; its 15 "root" hits are the miniscript tree root, none fold I | L29 | OK | grep 431, JSON `vectors` len 431; 15 hits are m3_/m5_ names (`root_locks`, `scriptless_root`, `partial_root_refused`...) |
| 18 | GUI: `grep -ciw root` SPEC_ui = 7, "all the empty `root` field of `api::create`, D13, L1397, L4299, L6248" | L30 | WRONG | content error: count 7 is right, but only 4 hits are the `root` field (L1397, L4299, L4812, L6248); L3090 ("long-lived root"), L3092 ("root of trust"), L3310 ("as root") are unrelated; L4812 is omitted from the list |
| 19 | `grep -rn -i root mr-gui/src` only "crate root" and `taproot` | L30 | OK | 6 taproot lines + lib.rs:3 "crate root" |
| 20 | Toolkit manual has no `mr` chapter | L30 | OK | `find mnemonic-toolkit/docs -path '*cli-reference*' -name '*mr*'` empty; dir holds 41-mnemonic, 42-md, 43-ms, 44-mk-cli |
| 21 | FOLLOWUPS `mr-root-procedures-doc` and `mr-published-roots-manual-lint` exist | L30 | OK | FOLLOWUPS L2340, L2295 |
| 22 | `PROCEDURES_refugium_root_mode.md` is "not yet in the spec: FOLLOWUPS `mr-root-procedures-doc`" | L20 | WRONG | content error: that entry's Status says this repo's half is `resolved` (spec §5c `279fd69b` "the thirteen procedure sections into spec §5c"; `mr --help` `214ea649`); spec L13866, L14281 name the procedures. Only the toolkit manual half is `owed-to-build` |
| 23 | 13 mask lines, 3 "base index" lines in `root_procedures.in` | L20 | OK | 13; 3 (L248, L258, L652). Note the md has 12 mask lines, 3 base-index |
| 24 | 13 procedures / thirteen names | L10, L20, L66 | OK | 13 `("Title", r####"` entries in root_procedures.in |
| 25 | §5c *Root mode* block is 742 lines (L13589-14330) | L12 | OK | starts L13589, next block "Seat map" L14332; 14330-13589+1 = 742 |
| 26 | §7 *Root mode* block is 399 lines | L12 | OK | L21642-22040 (ends at "Template presets" L22041) = 399 |
| 27 | `mr root` is 58 lines (L24018-24075); `mr child` 66 (L24076-24141) | L12, L20, L52 | OK | 58 and 66 |
| 28 | Mask lives in words 1-2 (spec L13678-13686) | L11 | OK | mask layout L13680-13687 (L13678 is blank; range one line short at the end) |
| 29 | Mask lives in words 1-2 (`root.rs:146-150`) | L11 | WRONG | cite slip: codec root.rs L146-150 is the `read_root` doc comment; the mask `set(3 + l)` loop is L132-138 (L136) |
| 30 | Mask at entropy bits 4-18 = low 7 bits of word 1, top 8 of word 2; `root.rs:146-150`, `set(3 + l)` | L84 | WRONG | cite slip, same as #29 (claim itself correct: spec L13680-13682; BIP-39 11-bit words) |
| 31 | `seeds.rs:1664-1667` `mask_of`; `seeds.rs:1413-1415` `letter_of` | L38, L84 | OK | exact |
| 32 | Mask 15 bits chosen, 237 random (spec L13679-13686); `root.rs:38` `TAIL_BITS = 237` | L40 | WRONG | cite slip: `TAIL_BITS` is codec root.rs L40 (not L38). Spec range OK (L13683) |
| 33 | `plate alone names its letters ... no card and no notes (spec L13687-13690)` | L38 | WRONG | cite slip: L13687-13690 is the word-2 index formula, chain() use and T4m; the "root plate alone tells `mr child` which children" text is L13694-13696 |
| 34 | T4m/T11m check mask vs card (spec L21743-21769) | L39 | OK | "Root mode: mask checks" L21743-21769 (T11m there; T4m at L13689-13690) |
| 35 | T20c/T20r match the key by fingerprint and xpub (spec L21683-21700; `rootrun.rs:336-351`) | L39 | WRONG | cite slip (wrong function): spec range OK; rootrun.rs L336-351 is the `--seeds` seed-vs-mask-child check (`seed_not_the_child`); the T20c/T20r matcher is `signer_check`, L371-~460 (`derives(...) && fp_agrees(...)`) |
| 36 | Order dependence: D after B's link (spec L13626-13629; `bip85.rs:211-259`) | L41 | WRONG | cite slip: L13626-13629 is BASE/prefix/`i = BASE`; the `for L in B, C...` loop is L13630 and the prose L13641-13647. `bip85.rs:211-259` is correct |
| 37 | `mr root` draws: coins 237, dice >= 92 hashed, 22 pills; `root.rs:28-46`, `draws_entropy` L76-153 | L42 | WRONG | cite slip: codec root.rs `draws_entropy` is L74-145 (L146-151 is the next doc comment, L152 `read_root`); `Source`/consts L28-44 OK |
| 38 | "ONE DRAW = ONE PILL TOSSED" at `mr-cli/src/root.rs:25` | L52 | OK | `TOSS_RULE` L25 |
| 39 | T5 spec L13992-13997 ("root fills no seat", letter A T4) | L43 | OK | T5 text L13997-14001, adjacent letter-A text L13990-13997; T4 at L13810 |
| 40 | Root plate label quoted (spec L14012-14016) | L45 | OK | L14013-14014 |
| 41 | Index line quote (spec L21842-21848) | L45 | OK | L21842-21848 |
| 42 | "Recovery without mr" sheet at `root_procedures.in:662 ff.`; step 3 gives "English, 24 words, index I" per letter; sheet mentions the window number | L45 | OK | L662; step 3 L698-702; L726 "index 270,028" |
| 43 | `create --root -` stdin grammar spec L21661-21682 | L53 | OK | exact |
| 44 | §1a one range spec L9826-9831 | L56 | OK | exact; T2 wording L10300-10303 OK; seat map written L10304-10305 OK |
| 45 | Spec "≈ L13608-13790, ≈ 180 lines" to delete | L20 | OK | 13790-13608+1 = 183 (approximate by design; ends mid-vector) |
| 46 | chain/chain_probe at `bip85.rs` L160-263 = 104 lines | L12, L20 | OK | fn chain L160, chain_probe ends L263; 104 |
| 47 | `bip85.rs:192-196` bounds `base + window <= 2^31` | L83 | OK | L192-196 |
| 48 | `bip85.rs:228-251` invalid k and invalid child master are misses | L85 | OK | exact |
| 49 | `ckd_hardened` `bip85.rs:265-284` returns `None` on invalid key | L57, L85 | OK | L265-284; BIP-32 quote in doc comment |
| 50 | `bip85.rs:1-13` quotes BIP-85; `bip85.rs:37` `HMAC_KEY` | L83 | OK | exact |
| 51 | "beside `hot_child`'s free-letter search (`bip85.rs:101-127`)" | L57 | WRONG | name slip: no fn `hot_child` in bip85.rs; the function is `first_free_from_16`, L102-127 (range correct) |
| 52 | Published-tail list "already holds the five m10a letter-A seeds, `bip85.rs:303-306`" | L57 | WRONG | cite slip: L303-306 is the const head and the `abandon x23 art` spec entry; the m10a entries are L358-388 (doc comment L297-300). Five is correct |
| 53 | 9 of 16 `Root*` variants go | L12, L20 | OK | variants tied to chain/mask/draws: ChainExhausted, MaskEmpty, Coins x2, Dice x2, DrawsNotMixed, Pills x2 = 9; 7 remain |
| 54 | `mr-cli/src/root.rs` is 146 lines; `root.rs` draws "≈ 150 of 331"; `rootrun.rs` mask checks "≈ 150 of 773" | L12, L20 | OK | file sizes exact; Source+consts+root_from_draws+draws_entropy+canonical ≈ 140; mask code in rootrun approximate |
| 55 | `read_root`, `check_root`, `root_plate_string`, `root_master`, `coin`, `base` stay (`root.rs:155-262`) | L57 | WRONG | cite slip: read_root L152, check_root L185, root_plate_string L236, root_master L253, coin L263, base L268-272; the range omits `coin` and `base` |
| 56 | BIP-85 quotes: path format, HMAC key "bip-entropy-from-k", truncate trailing bytes, "fully hardened derivation path" | L83 | OK | bitcoin/bips master `bip-0085.mediawiki` fetched today (saved in scratchpad): L56, L115, L117 |
| 57 | BIP-85 reserves no BIP39 index; only Nostr application reserves 0' | L83 | OK | only reservation is Nostr identity/account 0' (L435); 286,411 < 2^31-1 trivially |
| 58 | BIP-39 `from_entropy_in` vendor lib.rs:207-245; word i = bits i*11..i*11+10 MSB first | L84 | OK | L207-249 (range ends 4 lines short); L235-243 |
| 59 | "Checksum = top `len/3` bits of SHA-256(entropy) (`lib.rs:222-226`)" | L84 | WRONG | cite slip: SHA-256 is L222, checksum bits are copied L229-231 (`nb_bytes/4` bits = 8 for 24 words; "len/3" is right only if len = word count, otherwise ambiguous) |
| 60 | 8 of 2048 24th words valid | L84 | OK | 3 entropy bits + 8 checksum bits |
| 61 | BIP-32 `new_master` Err via `SecretKey::from_slice` at L589 | L85 | WRONG | cite slip: vendor/bitcoin/src/bip32.rs L588 |
| 62 | `ckd_priv` panics (`expect("statistically impossible to hit")`, L646-649) | L85 | WRONG | cite slip: the two `expect`s are L643-646 (L647-649 is `Ok(Xpriv {`). Content correct |
| 63 | Rulings: D3 ranges 270028+4096c / 278220+4096c; D4 auto-detect + `--grown @i=P`; Q3 final-word crate; Q5 coins 0/1; Q6 `mr child --parent`; Q14 warn; Q16 letter A skipped | L9-13, L53-56, L67-69, L77-79 | OK | `refugium-coordinator/coordinator/status/design-q-cold-seat-derivation.md` rulings and queue |
| 64 | Owner's premise "mr1 string + ms1 string" (rulings file "The question") | L38 | OK | file reads "discoverable from mr1 string with ms1 string" (near-verbatim) |
| 65 | "(§5, Q3 below)" for releasing 270,028 ... 278,219 | L56 | WRONG | cross-reference slip: §5 holds Q14/Q16; the windows question is §4 decision 3. Rulings-file Q3 is the final-word crate |
| 66 | Wire report §1.3 (T3g text, pseudo-code), §1.4 recovery, §5 closure and `--grown`; journey report step 4 (b) | L38, L47, L53, L77, L85 | OK | wire report L27-58, L132-142 and journey report L57 match |
| 67 | Toolkit `mnemonic final-word` exists | L42 | OK | `mnemonic-toolkit/crates/mnemonic-toolkit/src/cmd/final_word.rs` |
| 68 | Spec T-names cited (T3, T4, T4m, T5, T6, T7, T11m, T13, T14, T16, T20c, T20r, T22-T24) exist; T3g is a proposal | L53 | OK | spec has each; T3g only in wire report L40 (report says "the wire report's §1.3") |
| 69 | Option B TRACE split "≈ 45 deleted, ≈ 55 rewritten, ≈ 70 re-quoted only" of 173 | L20 | OK (approx) | sums to ≈ 170, 3 short of 173; "≈" |
| 70 | Option B: ≈ 120 new values = 60 + 60 | L12, L20 | OK | arithmetic |
| 71 | Spec/code/TRACE size for A, C, D (e.g. D "spec ≈ 900", "code ≈ 2,500", "TRACE ≈ 150 deleted"); B "spec ≈ 300 lines", "≈ 600 deleted", "≈ 150 added"; "≈ 800 lines of renames" | L12, L19-22, L66 | UNVERIFIABLE | forward-looking estimates; only checkable part: D's named files sum ≈ 1,809 lines (773 + 433/2 + 820), below 2,500, with other files unnamed |
| 72 | Wire report's G/H claims about BIP-32 L81/L152, Core RPC etc. | n/a | n/a | not asserted in this report |

## Counts

72 table rows (row 72 is a "not asserted" note, excluded): 71 verdicts. OK 53 (one "OK (approx)"), WRONG 17, UNVERIFIABLE 1.

WRONG rows: 9, 18, 22, 29, 30, 32, 33, 35, 36, 37, 51, 52, 55, 59, 61, 62, 65. Rows 29 and 30 are one slip cited twice, so 16 distinct defects.

## WRONG, by kind

Content errors (3): rows 9 (13 published tails, not 14), 18 (3 of 7 GUI "root" hits are unrelated; L4812 omitted), 22 (procedures are already in the spec; repo half resolved).

Cite or name slips (14 rows): rows 29/30 (`root.rs:146-150` should be L132-138), 32 (`TAIL_BITS` L40), 33 (spec L13694-13696), 35 (`rootrun.rs:336-351` should be `signer_check` L371+), 36 (spec L13630/L13641-13647), 37 (`draws_entropy` L74-145), 51 (name `first_free_from_16`), 52 (m10a entries L358-388), 55 (`coin`/`base` L263-272), 59 (checksum L229-231), 61 (L588), 62 (L643-646), 65 (cross-ref §4 not §5).
