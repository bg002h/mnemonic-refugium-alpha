# Fact-check: fable-w14-creator-journey-gui-2026-10-26.md

Checker: Sonnet, high. Report not edited. "spec Ln" = `design/SPEC_refugium_mr1.md` at HEAD 4eb04410 (28,145 lines). "UI Ln" = `refugium-wallet/design/SPEC_ui_refugium_wallet.md`. Code in `refugium-wallet` is at f081c7b. Installed `mr 0.1.0-dev (922027fe)` and `mnemonic 0.105.1` were run. BIP-85 text was fetched from `bitcoin/bips` master today. BIP-39 comes from `vendor/bip39/src/lib.rs`.

Verdict rule: WRONG covers a false claim and also a citation whose cited lines do not contain the claimed text, even when the claim is true at other lines. In that case the evidence column gives the true location. UNVERIFIABLE is used only where no source can settle it.

| # | Claim | Report loc | Verdict | Evidence |
|---|---|---|---|---|
| 1 | 1024 pills x 2 sides: P(word) = 1/2048 | 0.1 | OK | arithmetic |
| 2 | Spec says "typing both sides of one pill gives ~10 bits for two words" at L13734-13736 | 0.1 | OK | spec L13734-13736 |
| 3 | No-replacement over 22 draws loses 0.33 bits | 0.1 | OK | python: sum log2(1024/(1024-j)), j<22 = 0.3278 |
| 4 | "Put the pill back" rule at spec L18532-18535 and `mr-cli/src/root.rs:25` `TOSS_RULE` | 0.1 | OK | spec L18532-18535; `root.rs:25` |
| 5 | Word 24: 8 completions for 23 words; 24 words = 264 bits = 256 + 8; last word's low 8 bits are the checksum; `vendor/bip39/src/lib.rs:638-645` `checksum()` mask `0xFF >> (8 - 24/3)` | 0.2 | OK | `lib.rs:638-644`; 2^(11-8) = 8 |
| 6 | Toolkit module doc table (`final_word.rs:10-16`, N = 24 -> 8) | 0.2 | OK | `final_word.rs:10-16` |
| 7 | Words 1-23 carry 253 entropy bits | 0.3 | OK | 23 x 11 |
| 8 | Word-1-in-block drawn: 252 random bits; picked by eye: 245 | 0.3 | OK | 256-4; 256-11 |
| 9 | Chosen-material cap <= 128 chosen bits for 24 words (spec L13529-13535) | 0.3 | OK | spec L13529-13535 ("at most 11 whole words (121 bits)") |
| 10 | 12-word chosen-letter seeds refused (spec L13537-13546); Guided never offers (UI L3418-3421) | 0.3 | OK | spec L13537-13546; UI L3418-3421 |
| 11 | The letter is the block of word 1, not its initial (spec L13420-13433) | 0.4 | OK | spec L13420-13433 |
| 12 | `letter_of` `seeds.rs:1413`, `block_bounds` `:1418`, `block_table` `:1426` | 0.4 | OK | `grep -n` of `crates/mr-codec/src/seeds.rs` |
| 13 | `refugium-view/src/create/mod.rs:552` `letter_table()` | 0.4 | OK | `mod.rs:552` |
| 14 | GUI shows mr's 16-line block table (UI L4483-4491) | 0.4 | WRONG | UI L4483-4491 is the letter-help text; the block table is at UI L4500-4501 |
| 15 | `pub fn final_word_candidates(partial_phrase: &str, language: FinalWordLanguage) -> Result<Vec<&'static str>, FinalWordError>` at `final_word.rs:107-110` | 0.5 | WRONG | signature is correct but sits at `final_word.rs:118-121` |
| 16 | `pub mod final_word` at `src/lib.rs:70` | 0.5 | OK | `lib.rs:70` |
| 17 | Errors `BadWordCount(usize)`, `UnknownWord { position }` at `final_word.rs:63-72` | 0.5 | WRONG | names are correct; the enum is at `final_word.rs:70-76` |
| 18 | `UnknownWord` names only the position, matching mr's quoting rule (spec L24046-24048) | 0.5 | OK | `final_word.rs:76`; spec L24046-24048 |
| 19 | Library depends only on `bip39` (`final_word.rs:118-133`) | 0.5 | OK | `final_word.rs:118-146` uses only `bip39` |
| 20 | `mnemonic-refugium/Cargo.toml:32` pins bip39 `=2.2.2`; toolkit asks "2" at `crates/mnemonic-toolkit/Cargo.toml:104` | 0.5 | OK | both lines |
| 21 | mr-gui has one bip39 copy in its graph | 0.5 | OK | `refugium-wallet/Cargo.lock`: one `bip39` 2.2.2 |
| 22 | Toolkit is lib+bin with ~30 deps | 0.5 | OK | 32 `[dependencies]` entries; `[[bin]]` at line 15; `src/lib.rs` |
| 23 | md-codec by git rev with patched miniscript at toolkit `Cargo.toml:31-58` | 0.5 | WRONG | root `Cargo.toml` has 41 lines (patch at :35). md-codec rev is at `crates/mnemonic-toolkit/Cargo.toml:72` |
| 24 | refugium-wallet patches miniscript ff4732e; toolkit md-codec rev is cf35d61 | 0.5, 6 | OK | `refugium-wallet/Cargo.toml:51-52`; `crates/mnemonic-toolkit/Cargo.toml:72` |
| 25 | "Toolkit's cf35d61 may want another miniscript rev"; "not built" | 0.5, 6 | UNVERIFIABLE | not built here. Toolkit workspace `Cargo.toml:35` patches the same ff4732e, but md-codec's own patch was not resolved |
| 26 | CLI wrapper `cmd/final_word.rs:52-114` has Zeroizing, mlock and the "candidate list is secret material" advisory at L104-108; also cited as 72-108 | 0.5, step 3 | OK | `cmd/final_word.rs:66-74` (Zeroizing, mlock), `:106` (advisory) |
| 27 | BIP-85 path `m/83696968'/39'/{language}'/{words}'/{index}'`; English = `0'`; HMAC-SHA512 key "bip-entropy-from-k"; 24 words = first 256 bits | 0.6 | OK | fetched `bip-0085.mediawiki` L56, 117, 127, 213-220 |
| 28 | `HOT_RESERVED = 16` at `bip85.rs:40`; `FREE_SEARCH_LIMIT` at `:93`; root chains 270,028 + 4096*coin at `:131-133`; other uses 16 ... 4,111 | 0.6 | OK | `bip85.rs:40, 93, 131-133`; 16+4096-1 = 4111 |
| 29 | The ruled window 278,220 + 4096*coin is not in code yet | 0.6 | OK | `grep 278_220\|278220\|BASE2` over both repos: none. 270,028 + 8,192 = 278,220 |
| 30 | `mr root --from pills`: 22 draws, rule printed first | 0.7 | OK | `mr root --help`; spec L24018-24054 |
| 31 | `Source::Pills` at `root.rs:34-36` | 0.7 | OK | `mr-codec/src/root.rs:36` (doc comment L33-35) |
| 32 | `PILLS = 22` at `root.rs:46` | 0.7 | WRONG | `mr-codec/src/root.rs:44` |
| 33 | Spec L13731-13736 and L24018-24054 describe pills; refusal texts ("draw <n> is not a word...", "give exactly 22 draws") | 0.7 | OK | spec L13731-13736; L24046-24054 |
| 34 | D13 "online app never accepts a cold seed, BIP-39 passphrase or ms1 string" (UI L1302); D17 (UI L1306); Sitting image ships with `mr-gui` (UI L3079-3081) | 0.8 | OK | UI L1302, L1306, L3079-3081 |
| 35 | No `sitting` feature in any Cargo.toml of either repo | 0.8 | OK | `grep sitting Cargo.toml`: only the comment at `refugium-wallet/Cargo.toml:42` |
| 36 | mr says "spending path" at spec L14642-14644 | 0.9 | WRONG | "A spending path here is a **signer path**" is at spec L14639-14640 |
| 37 | GUI writes "spending path" on step 1's cards (UI L4400-4402) | 0.9 | WRONG | UI L4400-4402 is Selected-chip styling. The text is at UI L4405 |
| 38 | "At today's tip (327,424, 2026-10-26)" | 0.10 | WRONG | 327,424 / 1,792,634,352 is a UI-spec walk fixture tip, whose time is 2026-10-22 01:59 UTC (UI L4425). Live mainnet tip today is 973,352 (mempool.space) |
| 39 | Block 1,260,000 is 2042-10-10 at 9 min; 2043-08-30 at 9.5; 2045-06-08 at 10.5 | 0.10 | WRONG | from the fixture tip's own time, the dates are 2042-10-06, 2043-08-26, 2045-06-04 (python). The report's dates are 4 days late because it used the wrong base date |
| 40 | Band ~21 months wide at 17 years out; 9-minute date lies outside the band on the early side | 0.10 | OK | 2043-08-30 to 2045-06-08 = 21.3 months. 932,576 blocks x 9.5 min = 16.9 y. The same widths hold with the fixture's own dates |
| 41 | One year of Delta = 52,560 blocks is 347-383 days across the band | 0.10 | OK | 52,560 x 9.5 / 1440 = 346.75; x 10.5 = 383.25 |
| 42 | `format::when` prints "about Oct 2042" (`format.rs:4,138`, UI L4415-4417) | 0.10 | WRONG | `format.rs:4` and `:138` are right. The "about Oct 2042" text is at UI L4424-4426 (and L4860) |
| 43 | Step 0: plan stick (UI L4204); existing-letters rule (UI L3414-3416); clash rule (UI L3370-3380); 16 letters (spec L14343-14345) | 1/0 | OK | UI L4204, L3414-3416, L3370-3380; spec L14343-14345 |
| 44 | "Letter chosen at word 1" (spec L13529) | 1/0 | OK | spec L13529-13531 |
| 45 | Word-1 block bounds via `block_bounds` (`seeds.rs:1418`); example "letter C, between cactus and copper" | 1/1 | OK | spec L13431; `seeds.rs:1418` |
| 46 | Expected 16 draws to land in a block | 1/1 | OK | 2048/128 = 16 |
| 47 | "dog" is E (spec L13424-13426); E = divorce-exit; D = copy-divide | 1/1a | OK | spec L13424-13433 |
| 48 | A 24-word seed of letter A "reads as a root with some mask" (spec L13688-13690) | 1/1b | WRONG | the sentence is at spec L13696-13698. L13688-13690 is the chain-loop text. The T5 refusal is OK there |
| 49 | Minting a wrong-letter card is caught only by each holder's own check before first deposit (UI L5164) | 1/1a | OK | UI L5164; UI L4489-4491 |
| 50 | Draw rule text printed verbatim (`root.rs:25`); stdin discipline (spec L24022-24030) | 1/2 | OK | `root.rs:25`; spec L24022-24030 |
| 51 | 22 equal draws refused with "this input is a test pattern or a mistake" (spec L13738-13741) | 1/2 | OK | spec L13738-13741 |
| 52 | `PUBLISHED_TEST_TAILS` idea at `bip85.rs:344-389` | 1/2 | WRONG | `bip85.rs:303-387` (the static starts at :303). The entries are 237-bit tails, not "23-word prefixes", so "the same idea" is loose but not checkable |
| 53 | `--word1` nearest words, up to three at least edit distance (spec L14365-14369) | 1/2e | WRONG | spec L14405-14407 |
| 54 | Candidates are shown in list order | 1/3 | OK | `final_word.rs` doc: "lexicographically sorted"; BIP-39 English list is sorted |
| 55 | `FinalWordLanguage` at `final_word.rs:33-44`; the library supports ten languages | 1/3b | WRONG | the enum has 10 variants (count OK) but sits at `final_word.rs:36-47` |
| 56 | Non-English refused in v1 Create (UI L3421-3422) | 1/3b | OK | UI L3421 |
| 57 | Signers that complete word 24: Coldcard, BitBox02, Jade, SeedSigner, Passport, Krux (spec L13566-13571) | 1/3c | OK | spec L13566-13571 |
| 58 | §4.6.3 item 4: "which letter did the SeedHammer show" | 1/3c | OK | UI L3398-3425 ("The SeedHammer shows its letter") |
| 59 | Hot children at 0 ... 15 (spec L9818-9824); root window reserved 270,028 ... 278,219 (spec L9826-9828) | 1/4 | OK | spec L9818-9830 |
| 60 | `create` refuses a BIP-85 child on a cold seat ("a BIP-85 child may fill only the hot seat"), cited spec L16654-16660 (also step 4 and §3 item 3) | 1/4a, 3 | WRONG | the quote is at spec L16590-16596 (also L8201). L16654-16660 is the hot-path warning |
| 61 | UI L3545-3548 backs the cold-seat BIP-85 refusal | 1/4a | OK | UI L3545-3548 (hot-child guardrail note) |
| 62 | Parent's own letter is taken on the card, so the walk never yields it (spec L14371-14378) | 1/4c | WRONG | spec L14371-14378 is the key-check removal. The rule is at spec L10551-10552 ("a seed's own letter is never free") |
| 63 | A passphrase makes every child depend on it (spec L13509-13511) | 1/4d | OK | spec L13509-13511 |
| 64 | T3-class refusal, probability <= 2.4 x 10^-92 (spec L13642-13645) | 1/4f | WRONG | the figure is quoted correctly but sits at spec L13651; L13642-13645 is the chain-walk text |
| 65 | Root-mode index line (spec L21842-21848) | 1/4d, 12 | OK | spec L21842-21848 |
| 66 | `RoleEnum` People rows at `mod.rs:84-127`; ticks `mod.rs:957-985`, `create_round.rs:757-762`; heir card `mod.rs:131-140, 986-1005` | 1/5 | OK | `mod.rs:84, 131, 957, 986`; `create_round.rs:757-762` |
| 67 | Gate texts UI L4585-4618 | 1/5 | OK | UI L4585-4618 |
| 68 | Mint waits for every creator-made seed's plate code (UI L4228-4232) | 1/5d | OK | UI L4228-4232 |
| 69 | Kit rule mints the plate into the creator's kit (spec L14600-14605) | 1/5a | WRONG | the one-rule sentence is at spec L14595-14600. L14600-14605 is the hot-seat clause |
| 70 | K <= 8 shapes, m <= 32 (spec L10169-10183); hot seat in exactly one shape (L10185-10187) | 1/6 | OK | spec L10171-10187 |
| 71 | `mr create --shapes <file>`, `--addendum-to`, `--room` exist | 1/6 | OK | `mr create --help` |
| 72 | Three presets at `mod.rs:757-765`; UI L4387-4432 | 1/6 | OK | `TEMPLATE_PRESETS` has 6 entries (3 x wsh/-tr); UI L4387-4432 |
| 73 | "New setup" from the bundle (UI L5424-5440) | 1/6 | OK | UI L5424 |
| 74 | Manual template deferred, `view.rs` A9a | 1/6e | OK | `refugium-view/src/wizard/view.rs:134, 194, 207` (plan A9a); `create.slint:297` |
| 75 | Glance `mod.rs:420`; UI L4460-4480; `seats.rs:31-66`; seat pills `mod.rs:1075-1110`, `create_round.rs:814-866` | 1/7 | OK | all present |
| 76 | Screens hide `@j` except in mr's text (UI L4580-4582) | 1/7 | OK | UI L4582-4583 |
| 77 | mr refuses an heir kit that spends today or holds every seat (spec L14607-14630) | 1/7a | OK | spec L14618-14633 |
| 78 | Same-seed guardrail (spec L16561-16575) | 1/7b | OK | spec L16561-16575 |
| 79 | Guided disables the pill (UI L4532-4540) | 1/7b | WRONG | UI L4532-4540 is heir-card mode text. The text is at UI L4550-4553 |
| 80 | T14 lists each shape's display id and seats (spec L10193-10197) | 1/8 | OK | spec L10190-10194 |
| 81 | One Delta per shape on the wire (spec L10221-10224) | 1/9 | OK | spec L10222-10223 ("Shape block k ... delta_blocks") |
| 82 | Epoch columns on dashboard (`dashboard.slint:63,282`); Epochs placeholder (`shell.slint:120-122`) | 1/9, 2 | OK | both |
| 83 | Wait cap 65,535 blocks / 388 days (spec L28050-28060) | 1/9 | OK | spec L28059-28060; 65,535 x 512 s / 86,400 = 388.4 d |
| 84 | Refusal wording "use a date in the next epoch instead" | 1/9a | UNVERIFIABLE | proposed wording, not a spec quote |
| 85 | `--small-delta` floor 16,384 (spec L11652-11653) | 1/9c | OK | spec L11652-11653 |
| 86 | Heir-kit alone-spend: "key @i alone spends" (spec L16670-16676) | 1/10 | OK | spec L16668-16678 |
| 87 | Today's "after N days" at 9 min rounded down (spec L20720-20732) | 1/11 | OK | spec L20720-20732 |
| 88 | Kit rule (spec L14586-14605); root-mode kits (L21801-21860) | 1/12 | OK | spec L14584-14634; L21801-21860 |
| 89 | `kits.rs:200` `read`; `KitCard` L35-60 | 1/12 | OK | `kits.rs:35, 200` |
| 90 | "Where each item is stored" pointer at spec L21831 | 1/12b | WRONG | spec L21839-21840 (L21831 is the offline-guessing note) |
| 91 | Executor-mode kit (UI L4524-4531); "you leave the room" (UI L3380-3386) | 1/13 | OK | UI L4524-4531; L3380-3386 |
| 92 | `--addendum-to` text, `--room` default 16, "never a new first card ... at round 0", "any later shape or seat needs a full move", "every kit keeps every later card", "this set may have addenda" | 1/14 | OK | `mr create --help` (`--room`, `--addendum-to`) |
| 93 | New independent letter must be free across every card the heir will hold together (spec L14379-14383) | 1/14 | WRONG | spec L14423 ("the heir will hold together"). L14379-14383 is the Admission rule |
| 94 | Section 2 table: `create_round.rs:737-813`; `mod.rs:855-956`; `kits.rs:12-80`; `mod.rs:445, 499`; `format.rs:4, 107, 138, 148`; UI L715-716 | 2 | OK | each line checked |
| 95 | "letters free: N of 16" is "not found in code", cited UI L4218 | 2, 6 | WRONG | the string is `LETTERS_FREE` at `refugium-view/src/wizard/texts.rs:17`. The UI text is at UI L3432, not L4218 |
| 96 | grep "signs for" in `refugium-view/src` finds none | 2 | OK | grep: no match |
| 97 | `mr` flags exist: `--shapes --room --addendum-to --role --heir-card --word1 --seat-map --same-seed --hot-child --hot --delta-blocks --horizon --small-delta`; `mr procedure`; `mr child --check`; `mr child --letters` | 3 | OK | `mr create --help`, `mr child --help`, `mr procedure` |
| 98 | `mnemonic final-word --from phrase=-` reads 23 words on stdin and prints 8 candidates | 3 | OK | `mnemonic final-word --help` |
| 99 | Items proposed as new (`mr child --parent`, `--grown`, `--no-plate`, `--pin-epoch`, `current --pin`) do not exist | 3 | OK | `--help` greps: absent |
| 100 | Default Delta change at spec L11666-11668, L22053, L22350 | 3 | OK | each line says 65,536 |
| 101 | Entropia facts are the owner's description (spec L13722-13724) | 6 | OK | spec L13722-13724 |
| 102 | Prior-report refs: "§5 item 4" (two controls), "§1 last row", "§3 kinds", "recon §6" | 1 | OK | options report §5 item 4, §1 last table row, §3; recon §6 |
| 103 | "prior report §1 fact 1" (deposits move, not the dates) | 1/9d | WRONG | options report §1 is "Seeds per role", with no "fact 1" on epochs. The point is in recon §1 or options §4 |
| 104 | Owner rulings D1-D9, TERMS, CLARITY RULE, @i MAP, walk 2b, date band, alone-spend table, ENTROPIA, SEED HELP REVISED, MULTI-SHAPE exist as described | header, 5 | OK | `refugium-coordinator/coordinator/status/design-q-cold-seat-derivation.md` L80-109 |
| 105 | Sources: spec head 4eb04410; mr-gui main f081c7b; installed mr 922027fe | header | OK | `git log -1`; `refugium-wallet git log -1`; `mr --version` |

## Counts

OK 80; WRONG 23; UNVERIFIABLE 2 (total 105 rows; counts by `grep -c`, below).

## WRONG list

Rows 14, 15, 17, 23, 32, 36, 37, 38, 39, 42, 48, 52, 53, 55, 60, 62, 64, 69, 79, 90, 93, 95 and 103.

False content (as opposed to a wrong cite):
- Row 38: the tip 327,424 is a walk fixture dated 2026-10-22, not today's tip. Mainnet is 973,352.
- Row 39: the three dates are 4 days late. They come out as 2042-10-06, 2043-08-26 and 2045-06-04 from the fixture tip's own time.
- Row 95: the "letters free: N of 16" string does exist in code, at `texts.rs:17`.
