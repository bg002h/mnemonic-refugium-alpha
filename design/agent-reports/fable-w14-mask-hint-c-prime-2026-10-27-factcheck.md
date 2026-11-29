# Fact-check: fable-w14-mask-hint-c-prime-2026-10-27.md

Checked at mnemonic-refugium `98f46f31`, branch `claude/project-thread-91j40f`; tracked files unmodified (`git status --short` shows only untracked files). Paths relative to `/scratch/code/shibboleth/mnemonic-refugium`; `spec` = `design/SPEC_refugium_mr1.md`. "Report loc" is the report's own line number. Design merit not judged. The report was not edited.

Standard used for cites: a cited range is OK if it contains the claimed text and is loose by at most 2 lines at either end; a cite that points 3 or more lines off, or at a different thing, is WRONG (slip). Estimates marked "≈" are checked only for internal consistency; forward-looking effort estimates with no checkable basis are UNVERIFIABLE. `maskcheck.py` was re-run as `python3 -I`; it reproduces the report's table digit for digit.

| # | Claim | Report loc | Verdict | Evidence |
|---|---|---|---|---|
| 1 | Branch `claude/project-thread-91j40f`, head 98f46f31 | L3 | OK | `git branch --show-current`; `git rev-parse --short HEAD` = 98f46f31 |
| 2 | "Nothing outside this report was edited. Nothing is committed." | L3 | OK | `git status --short`: only untracked (the report, `refugium-testing.txt`, the restart file, a stray file `8`); no tracked diff |
| 3 | Scratchpad `maskcheck.py` exists and reproduces fps e99e4776 / 35086045 / 919d98ca for masks 0x5000 / 0x7f00 / 0x7fff | L8, L44-50 | OK | file present; re-run output: `{B,D} anxiety abandon fp e99e4776`, `{B..H} avocado abandon fp 35086045`, `{B..P} avocado yellow fp 919d98ca` |
| 4 | Words 1-2 per mask: anxiety abandon / avocado abandon / avocado yellow | L48-50 | OK | re-run output; spec L13700-13709 (`anxiety abandon ×22 actual`, `avocado abandon ×22 awful`, `avocado yellow abandon ×21 apart`) |
| 5 | "first B >= 270,028" 270081 / 270059 / 270058, equal to what the spec says | L48-50 | OK | re-run output; spec L13701-13710 mainnet B 270081, 270059, 270058 |
| 6 | "first B >= 278,220" 278230 / 278233 / 278220; child at 278,220 `dcb416ff`..N, `d2da17bd`..N, `128a1331`..B | L48-50 | OK | re-run output (letter 13 = N, letter 1 = B). The script does not test the chain's third miss rule (child master valid); that cannot change the first-hit index here beyond ~2^-127 odds and the report does not rely on it |
| 7 | A different mask gives different children at every index (index 278,220 differs across the three masks) | L9, L36, L52 | OK | the three child entropies at 278,220 differ (re-run); mechanism confirmed by rows 22-25 |
| 8 | Pill vectors: same 22 pills, mask {B,D}: fp 7a39df0e, B 270037; with `--letters B..H`: fp 128017c0, B 270043 (spec L13799-13809) | L52 | OK | spec L13801 (`7a39df0e`, B 270037), L13804-13805 (`128017c0`, B 270043); cited range runs 3 lines past the facts (into the "The root" bullet) |
| 9 | `root.rs:132-138` `set(3 + l)` places mask bits; `seeds.rs:1664-1667` `mask_of` | L16 | OK | root.rs L134-138 loop, `set(3 + l)` L136; seeds.rs `mask_of` L1664-1667 |
| 10 | `root.rs:40` `TAIL_BITS` = 237 | L16 | OK | L40 `pub const TAIL_BITS: usize = 237` |
| 11 | Layout block spec L13680-13687; mask bit = entropy bit 3 + L; word 1 index = mask >> 8; word 2 = ((mask & 0xFF) << 3) + r | L16, L34 | OK | spec L13680-13687 verbatim |
| 12 | Spec L13688-13689 "letters not in the mask are never searched"; T4m at L13689-13690; "19 chosen bits, 237 random" at L13690 | L16, L20, L32 | OK | spec L13688-13691 |
| 13 | Cap text "at most 128 chosen bits ... at least 128 bits stay random" (spec L13532-13534) | L16 | OK | spec L13532-13534 |
| 14 | 19 chosen + 237 random = 256; 3 + 231 + 3 = 237; 21 pills x 11 = 231; pick-by-eye word 24 adds 3 chosen bits, 22 <= 128 | L16, L34 | OK | arithmetic re-run: 256, 237, 231, 22 |
| 15 | Verb change from "makes" (spec L13694-13696 "the root plate alone tells `mr child` which children to re-derive") | L18 | OK | spec L13694-13696 |
| 16 | `child.rs:132` prints "this root makes letters" | L18 | OK | child.rs L132 |
| 17 | Chain spec L13614-13669; `bip85.rs:160-263` `chain`/`chain_probe` = 104 lines | L20, L86 | OK | spec chain bullet starts L13614, vectors end L13669; `chain` L160, `chain_probe` ends L263; 263-160+1 = 104 |
| 18 | BASE2 = 278,220 + 4096·coin, coins 0 and 1 (Q5); root window 270,028 ... 278,219 released; §1a L9826-9831 reserves one range | L20 | OK | 270028 + 8192 = 278220; rulings file Q5 RULED coins 0/1 only; spec L9826-9829 states the current reserved range |
| 19 | `grown(P, coin, L)` is the wire report's §1.3 function; T3g refusal; recovery matches by fingerprint and xpub (wire §1.4) | L20, L29 | OK | wire report L27-45 (`grown`, `refuse T3g`), L47-56 (fingerprint then xpub); wire loops "L in A ... P", the report's "B...P" is the same function for non-parent letters |
| 20 | Index line quote at spec L21842-21848; today only "the first card's kit notes" carry it | L25 | OK | spec L21842-21848 |
| 21 | `mr child` spec L24076-24141 (66 lines); `mr root` spec L24018-24075 (58 lines); stdin grammar, exit codes 0/1/2 | L27, L85 | OK | 24141-24076+1 = 66; 24075-24018+1 = 58; exit codes spec L24132-24135 |
| 22 | `--check`, `--letters`, `MR1_CARD` as `child.rs:33-50` | L27 | OK | child.rs L33-50 `ChildArgs` |
| 23 | Per-seat lines text and spec L24101-24108 | L29 | OK | spec L24100-24104 per-seat lines, L24104-24108 matched rule; range loose by 1 |
| 24 | Usage refusal "this root's mask does not list <L>" at `child.rs:106-110`, spec L24096, procedures spec L18994 | L29 | OK | child.rs L106-110; spec L24096; spec L18994 "If it exits 2" |
| 25 | T17 "letter <L> is on no seat of this card" exists | L29 | OK | spec L24108 |
| 26 | No-card heading at spec L24119-24123 | L30 | OK | the "not checked against any card" heading is spec L24121-24125; cited range 2 lines early, contains its start |
| 27 | Spec L21743-21769 (27 lines) is the T11m mask-checks block; remedy sentence at L21758-21760 | L32, L85 | OK | 21769-21743+1 = 27; remedy sentence L21759-21761 |
| 28 | T4m refusal at `root.rs:193-195` | L32, L99 | OK | root.rs L193-195 `if mask_of(entropy) == 0 { return Err(Error::RootMaskEmpty(n)) }` |
| 29 | `rootrun.rs` has 15 mask lines | L32, L86 | OK | `grep -ciw mask crates/mr-cli/src/create/rootrun.rs` = 15 |
| 30 | T-names cited (T3g, T4, T4m, T5, T11m, T17, T20c, T20r, T22, T23) exist | L29, L32 | OK | spec has each; T3g exists only as the wire report's proposal (report calls it "the same T3g refusal" of the proposed walk) |
| 31 | Word layout from BIP-39 at vendored `bip39/src/lib.rs:235-243`: word i = entropy bits 11i..11i+10 | L34, L39 | OK | lib.rs L235-243 |
| 32 | Word 1 = `0000` ‖ mask B..H (7 bits, index 0..127); word 2 = mask I..P (8 bits) ‖ 3 random; word 24 = 3 flips among 8 valid words | L34 | OK | 4+7 = 11, 8+3 = 11; 253 + 3 = 256 (rulings Q19: "word 24 carries 3 ENTROPY bits") |
| 33 | `root_from_draws` at `root.rs:50-70`; sources `root.rs:28-44` (237 flips, >= 92 dice, 22 pills) | L34 | OK | `root_from_draws` L50-68 (cite loose by 2); `Source` L28 ... `PILLS` L44 |
| 34 | Q13/Q19 ordinary seed: 7 flips for word 1, 22 pills, 3 flips | L34, L83 | OK | rulings file Q13 (7 flips), Q19 (3 flips); words 2-23 = 22 pills |
| 35 | Spec L13743-13747 hand procedure "not offered for a root ... `mr root` ... one way" | L34 | OK | sentence is spec L13741-13746; cite loose by 1 |
| 36 | BIP-39: words 1-2 are entropy bits 0-10 / 11-21; bits copied MSB first (`lib.rs:224-228`) | L39, L105 | OK | lib.rs L224-228 |
| 37 | Seed = PBKDF2 over the words, salt "mnemonic" ‖ passphrase (`lib.rs:551-557` `to_seed_normalized`) | L40, L105 | OK | lib.rs L551-557, `pbkdf2.rs` L3 `SALT_PREFIX = "mnemonic"`; BIP-39 text (saved `bip-0039.md` L95-96) |
| 38 | BIP-32 master = HMAC-SHA512("Bitcoin seed", seed), key I[..32], chain code I[32..] (`bip32.rs:578-590` `new_master`) | L41, L106 | OK | bip32.rs L578-591; BIP-32 text (`bip-0032.md` L149) |
| 39 | `ckd_priv` panics on invalid child (`bip32.rs:643-646`) | L106 | OK | `expect("statistically impossible to hit")` at L644 and L646; fn `ckd_priv` L621 |
| 40 | BIP-85 child = CKDpriv along `m/83696968'/39'/0'/24'/i'` then HMAC-SHA512("bip-entropy-from-k", k); `bip85.rs:65-79` `derive_entropy`; `bip85.rs:265-284` `ckd_hardened` | L42, L107 | OK | bip85.rs L65-79, L265-284 (doc L265-267, fn L268-284); BIP-85 text `bip-0085.md` L56, L117 |
| 41 | `bip85.rs:198-206, 228` are "the chain's prefix and per-index child" | L42 | WRONG | cite slip: the prefix loop is L198-209 (cite stops 3 short); L228 is the comment "A miss: k invalid"; the per-index `ckd_hardened(&key, &code, index)` call is L232 |
| 42 | `bip85.rs:4-11` quote of BIP-85 ("fully hardened derivation path ... HMAC-SHA512, where the key is "bip-entropy-from-k""); path format `bip85.rs:44-61` | L107 | OK | bip85.rs L4-11 quote verbatim; `bip39_path` L44-61 |
| 43 | No BIP-85 index is reserved for the BIP39 application (prior report §6, fact-check row 57) | L107 | OK | `bip-0085.md` BIP39 application section L113-225 has no reserved index; prior fact-check row 57 |
| 44 | Table "master fp (spec L13700-13712 says)" column | L46-50 | OK | spec L13700-13712 fps e99e4776, 35086045, 919d98ca |
| 45 | Pure Python machine check "PBKDF2, HMAC, secp256k1 point multiplication, the vendored English list" | L44 | OK | script uses `hashlib.pbkdf2_hmac`, `hmac`, its own point multiplication, `vendor/bip39/src/language/english.rs` (2048 words asserted) |
| 46 | Case-table cites: sheet step 3 `root_procedures.in:698-702`; block table L703-712; sheet L726 "index 270,028"; `child.rs:240-246` T23 line; remedy spec L21758-21760 | L63-69 | OK | step 3 is L695-700 (cite loose by 2); block table L703-708 (inside the cite); L726 "Signer menus do not reach index 270,028"; T23 if-block child.rs L242-246 (cite loose by 2) |
| 47 | Row 7: "≈ 16 asks per letter"; "|M|·16 vs 15·16 asks"; "≈ 240 tool asks by hand" | L66, L79 | OK | 1/16 per index (128 of 2048 words per block), 15·16 = 240 |
| 48 | Spec `mask` paragraph "L13670-13700 (17 mask lines)" | L85 | WRONG | cite slip: `sed -n 13670,13700p ... | grep -ciw mask` = 14; 17 is the count for L13670-13720, the range the report's own footer command (L92) uses |
| 49 | `grep -ciw mask`: root.rs 15, bip85.rs 15, rootrun.rs 15, child.rs 8; "≈ 50 mask lines touched" | L86 | OK | re-run 15, 15, 15, 8; sum 53 |
| 50 | `sed -n 5640,6000p TRACE \| grep -c "^|.*mask"` → 29, described as "(173 root-mode rows; 29 mention mask ...)" | L88, L92 | WRONG | the command does return 29, but one of the 29 is an FI-4 shape row ("set id and digest masked", `fi_verify_one_shape_card_output_byte_unchanged`), not a letter-mask row and not one of the 173 root-mode rows; 28 of the 173 contain "mask" (24 as a whole word) |
| 51 | The same filtered on `T4m\|T11m\|two roots\|is not root <n>'s child\|no seat of this card\|does not list` → 7, described as "7 mask refusals" that "become warning rows" | L88, L92, L11 | WRONG | the count 7 reproduces, but the characterisation is not: two of the 7 are the order-of-run row (`fi_create_root_order_of_the_run`) and the tail-bytes row (`fi_root_refusal_tail_byte_for_byte...`); the T4m row stays a refusal under the report's own strict C' (R6, L32); the `does not list` row is deleted, not demoted (R5, L29). Only the T11m, two-roots and seed-not-the-child rows are demoted |
| 52 | `sed -n 13670,13720p spec \| grep -ciw mask` → 17 | L92 | OK | re-run 17 |
| 53 | `grep -c "T4m\|T11m" spec` → 15 | L92 | OK | re-run 15 |
| 54 | `grep -o "Root[A-Z][A-Za-z]*" error.rs \| sort -u` → 16 variants | L92 | OK | re-run 16 |
| 55 | 173 root-mode TRACE rows (FI-2, 3, 6, 7, 8, 9, 10) | L88, L92 | OK | `grep -cE '\| FI-(2\|3\|6\|7\|8\|9\|10) \|' design/TRACE_mr_v0_1.md` = 173 (prior fact-check row 11 agrees) |
| 56 | TRACE L5716-5718 are 3 `mr child` mask rows | L88 | OK | L5716 (`--letters` defaults to every mask letter), L5717 (`--letters D` at B's successor, a §5c-labelled row about the same `mr child` run), L5718 (`does not list`) |
| 57 | 134 published root values retire (60 chain + 48 mask-reading + 26 sources) and "the 7 root entropies/word lists/master fps ... survive" | L87, L11 | OK | 2 roots x 2 coins x 15 = 60 (spec L13655-13669); (2+7+15) x 2 = 48 (spec L13700-13712); (2+2+2+7) x 2 = 26 (spec L13777-13806); 7 root fps in spec: e99e4776, 35086045, 919d98ca, 67db4865, 432124d8, 7a39df0e, 128017c0 |
| 58 | B's figures reused from the prior report: spec ≈ 300, code ≈ 600 deleted / ≈ 150 added, TRACE ≈ 45 / 55 / 35, 134 retire, ≈ 120 new | L85-88 | OK | prior report L12 states the same figures |
| 59 | C' code: "≈ 300 kept that B deletes (`root.rs:28-145` draws + `mr-cli/src/root.rs` 146 + `mask_of`)" | L86 | OK | 118 + 146 + 4 = 268, consistent with "≈ 300"; `mr-cli/src/root.rs` is 146 lines (`wc -l`); draws L28-145 |
| 60 | C' code: "≈ 300 deleted (`chain`/`chain_probe` 104, 9 → 2 `Root*` error variants ..., ≈ 60 lines of `rootrun.rs` refusals)" | L86 | WRONG | arithmetic: the named components sum to 104 + 60 = 164 plus a few variant lines, not ≈ 300 (unless unnamed components exist, which the cell does not list). The 9 matches prior fact-check row 53; the "2" is not identified (the cell names `RootChainExhausted` and "the mask refusals' texts") |
| 61 | "Within ±10 % of B in every count" | L11 | WRONG | the report's own §5 table contradicts it: code deleted ≈ 300 vs ≈ 600 (-50 %); code added ≈ 190 vs ≈ 150 (+27 %); TRACE deleted ≈ 35 vs ≈ 45 (-22 %), rewritten ≈ 65 vs ≈ 55 (+18 %), added ≈ 40 vs ≈ 35 (+14 %); spec "≈ 100 fewer deletions, ≈ 60 more rewrites" nets ≈ 260 vs ≈ 300 (-13 %). Only the TRACE total (≈ 140 vs ≈ 135) and spec nominal ≈ 300 are within 10 % |
| 62 | "≈ 6 new TRACE hint rows" and the list of what they are | L11, L88 | OK | the list names R5's two lines (2) + no-card sentence + row-9 heading + R4 notes line + `--letters` outside the mask (6) |
| 63 | Spec "chain → 2b rewrite (≈ 180 → ≈ 40)"; "mr root (58) kept with 2 sentences changed"; "mr child (66) rewritten"; ≈ 100 fewer deletions, ≈ 60 more rewrites | L85 | UNVERIFIABLE | the 180 and 58/66 are checkable (prior fact-check row 45: 183; rows 21); the ≈ 40, "2 sentences", ≈ 100 and ≈ 60 are forward-looking estimates |
| 64 | TRACE C' ≈ 35 deleted / ≈ 65 rewritten / ≈ 40 added | L88 | UNVERIFIABLE | forward-looking estimate with no counted basis beyond the rows in 56 and 62 |
| 65 | Root words begin `avocado` + one of `yellow ... zoo` for an all-15 mask; `mask >> 8 = 127`; `(0xFF << 3) + r = 2040 ... 2047` | L97 | OK | word list index 127 = `avocado`; indexes 2040-2047 = yellow, you, young, youth, zebra, zero, zone, zoo; 0x7fff >> 8 = 127; 0xFF·8 = 2040 |
| 66 | Hint on the label ruled out: "ambiguous label, spec L14013-14014" | L98 | OK | spec L14013-14014 is the default-label text; the "ambiguous" quote is L14011-14012 and "no ... letter" is L14016 (cite loose by 2) |
| 67 | Prior report's R2-R7 (keep "root", BASE2 and release, letter A warn both ways, Q14 closed, Guided heirs from a root, R7 "drop" dice form) | L114, L117 | OK | rulings file R1-R7 listing; prior report L20 (B row) and L78 (decision 4) |
| 68 | `mr child --parent -` form used in R4/R5 | L23-30 | OK | not an existing flag (`grep -- --parent crates/mr-cli/src` empty); the report takes it from the prior report's B and ruling Q6 ("extend `mr child --parent`"), as a proposed form, not as present code |
| 69 | Header sources: "the rulings file, the wire report §1.3-1.4" | L4 | OK | rulings file and `fable-w14-wire-derivation-cards-2026-10-26.md` §1.3 (L27) and §1.4 (L47) exist |

## Counts

69 rows: OK 61, WRONG 6, UNVERIFIABLE 2 (rows 63, 64).

WRONG rows: 41, 48, 50, 51, 60, 61.

## WRONG, by kind

Cite or count slips (3): row 41 (`bip85.rs:228` should be L232; prefix block ends L209), row 48 (14 mask lines in L13670-13700; 17 only for L13670-13720), row 50 (29 includes one non-letter-mask FI-4 row; 28 of the 173).

Content errors (3): row 51 ("7 mask refusals" are 5 refusal rows plus an ordering row and a tail-bytes row; T4m row stays a refusal, `does not list` row is deleted, only 3 rows are demoted), row 60 (named components of "≈ 300 deleted" sum to ≈ 165), row 61 (the "±10 % of B in every count" claim is contradicted by the report's own table).

Not affected: the central claim (a mask change moves every child) is reproduced exactly; every external protocol fact (BIP-39 entropy/checksum/PBKDF2 salt, BIP-32 master, BIP-85 path and HMAC key) matches the vendored crates and the saved BIP texts.
