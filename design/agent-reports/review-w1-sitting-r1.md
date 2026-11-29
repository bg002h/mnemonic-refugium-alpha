**⚠** r1: 0C/11I/16M/3N

# Review: W1 spec SITTING loop, round r1

Reviewer: Claude Opus 5.5 (claude-opus-5-5), effort medium (brief), agent type reviewer.
Artifact: design/SPEC_mr_sitting.md @ bd84900e6 (branch design/refugium-os). Read-only.
Brief: coordinator/briefs/review-w1-sitting-r1.md. Re-review count: n/a (round r1).

## Findings (appended as found)

### I-1 `PUBLISHED_TEST_SEEDS` membership is undefined and contradicts the fixtures [7909689c9, Opus 5.5 medium]
Location: SPEC_mr_sitting.md:552-553 (§9.5), :1417 (`ms_sit_published_drawn`), :1467 (`ms_fixtures_not_published`), :1593 (§21 item 2).
Failure: §9.5 defines the new list as "every 24-word vector the spec or TRACE prints". Read in this spec, "the spec" is
SPEC_mr_sitting.md and its §9.6 prints four 24-word vectors (drawn C `cash dog … swear`, root 1, brought K, brought B).
A Sonnet build that includes them makes `ms_sit_drawn_coins` (and every row using "the C answers") refuse with
ST-D-17, while `ms_fixtures_not_published` asserts the opposite. The note's source sentence (DESIGN_refugium_os.md:314)
means SPEC_refugium_mr1 and TRACE_mr_v0_1, but §9.5 names neither file, nor a commit, nor how to extract a "vector",
nor what `PUBLISHED_TEST_SEEDS[0]` (row :1417) is. The list's content is an implementer choice.
Fix: §9.5 reads "… or entropy bits 4-255 equal to those of a seed in the new list `bip85::PUBLISHED_TEST_SEEDS`: every
24-word English mnemonic in `design/SPEC_refugium_mr1.md@4e927cc7` and `design/TRACE_mr_v0_1.md@4e927cc7` (the build
extracts them with a committed script and lists them in source order; no string of this spec's §9.6 is in it)". Pin
row :1417 to a named entry (its first words), not `[0]` of an unordered list.

### I-2 A root's draws screens in `sit` are undecided and two are wrong for a root [7909689c9]
Location: :475-478 (§8.3 names ST-D-01, ST-D-09, ST-D-11, ST-D-13a as "the draws screen"), :515-546 (§9.1-§9.4 "Root:
mr root's"), :1079 (ST-D-09 "at least 98"), :1081 (ST-D-11 "your 252 coin flips"), :1083-1085 (ST-D-13a/c 7 and 3
flips), :1082 (ST-D-12 252).
Failure: For `root <n>` with method 3, §8.3 shows ST-D-11, which tells the holder to flip 252 coins; §9.1 then counts
against N = 237 with Q7's text, so a holder who follows the screen is refused. For method 4, §8.3 shows ST-D-13a (7
flips, then 22 words, then 3 flips) but §9.4 says a root takes `mr root`'s pill input (22 words, the first 237 bits,
root.rs@4e927cc7 `Source::Pills`): the two readings give different entropy from the same holder actions; Sonnet must
pick one. Method 2 shows "at least 98" while the root accepts 92 (`DICE_MIN`). No ST id exists for a root's prompts.
Fix: add to §8.3: "For a root the draws screens are `mr root`'s prompts (crates/mr-cli/src/root.rs@4e927cc7 L64-74,
new quote rows Q35-Q37): coins `type your 237 coin flips (H or T), …`, hashed dice `type your dice rolls (1 to 6; at
least 92, 99 recommended), …`, pills TOSS_RULE then `type the 22 words that landed face up, …` (no flips); dice
hand-checkable ST-D-01 with N = 237. ST-D-09, ST-D-11, ST-D-12, ST-D-13a-c and ST-D-14 are a drawn seed's only."

### I-3 `mr-sitting root --from dice-hand` cannot "call `mr_cli::root::run` with the same arguments" [7909689c9]
Location: :86-87, :663-666 (§13.1), :1460-1461.
Failure: `mr_cli::root::RootArgs.from` is the `ValueEnum` `From {Coins, Dice, Pills}` (root.rs@4e927cc7 L26-36) and
`run` matches on it for prompt and `Source`; there is no dice-hand value and `root_from_draws` takes a `Source`.
Adding `DiceHand` to `From` changes `mr root --help` and lets `mr root --from dice-hand` run (violates §2.1 "No printed
byte of `mr` changes"); not adding it leaves Sonnet to invent: its own clap enum, its own run body (which texts: the
none warning, HISTORY_OFF_LINE, the passphrase, K12's line, the words print, `destroy_line`?), and how the 237 bits
enter `root_from_draws` (as a coins string "H/T"? then the published-input check compares against coins inputs) or a
new codec fn. Output of a dice-hand root is therefore undecided beyond ST-R-01.
Fix: §13.1 adds: "`mr-sitting root` has its own `From` enum (`coins|dice|pills|dice-hand`); for the first three it
builds `mr_cli::root::RootArgs` and calls `run`. For `dice-hand` it prints ST-R-01, reads the rolls (§9.2), converts
the 237 bits to a coins string (`1`->`H`, `0`->`T`) and calls `mr_cli::root::run_with_input(Coins, <that string>)`, a
new `pub fn` split out of `run` after its prompt read, so every later line is `mr root --from coins`'s" (and add the
split to §21 item 3 and a row pinning the dice-hand run's stderr equal to a coins run of the same bits after ST-R-01).

### I-4 Closing check: the I8 words cannot be parsed by "`mr_cli`'s `verify` arguments" [7909689c9]
Location: :58-60 (§2.1), :415-424 (§7.1), :508-510 (§8.7), :1599 (§21 item 8).
Failure: K14's form (hotrun.rs@4e927cc7 L1305) is `mr verify MR1_CARD --network <net> --seeds … --keys … --hot-record
… [SIBLING_CARDS]`. `--network` is not a `VerifyArgs` flag: it is `Cli`'s `global = true` flag (main.rs@4e927cc7 L59).
`mr` also pre-processes argv (`card_out_of_variadics`, `SEAT_CHECK_POSITIONS`) and calls `VerifyArgs::record_order` with
the `ArgMatches` (main.rs L198-246), all in `parse_cli`, a private fn of `main.rs`, which §2.1's lib split does not move
("`lib.rs` holds the `mod` lines"). A Sonnet build that parses the words with a wrapper around `VerifyArgs` refuses
every real I8 with ST-CI-05 (`unexpected argument '--network'`), so the closing check can never pass; one that drops
`--network` silently ignores a mismatch. Nothing says what an I8 whose `--network` differs from the plan's does.
Fix: §2.1: "`parse_cli` and `card_out_of_variadics` move to `lib.rs` as `pub fn`"; §7.1: "`sit` parses
`["mr", "verify", <arg>…]` with `mr_cli::parse_cli` (the full `Cli`, argv pre-processing and `record_order`
included); a `--network` other than the plan's is ST-CI-02 (`network`); a verb other than `verify` cannot occur."
Add a row: I8 from K14's line verbatim (with `--network signet`) parses; with `--network main` gives ST-CI-02.

### I-5 ST-CL-01 / ST-CL-02 send the holder to a plate that does not exist [7909689c9]
Location: :1125 (ST-CL-01 "run this check later from plate SEED <L>"), :1126 (ST-CL-02 "typing seed <L>'s plate where
it says SEEDS_YOU_HOLD"); reached from :597-601 (§11.1) and the fixture plan-full (:288-293, :313).
Failure: (a) When the phone wallet's parent is a grown key whose role is `creator`, §11.1 makes no plate of its own
(ST-PL-13: root's plate stands in). plan-full.txt is exactly that case (`hot B`, key B alice creator grown root 1), so
`ms_sit_closing_later` prints "from plate SEED B" and there is no SEED B plate. (b) A brought parent answered `n` at
ST-PL-12 has no SEED plate either (its own backup). (c) K14's gloss (hotrun.rs L1339) makes SEEDS_YOU_HOLD "seed L
and every other seed your role lists that has no passphrase of its own"; ST-CL-02 tells the holder to type only seed
L's, so a holder with a second no-passphrase seed runs a form other than the one `sit` runs (§7.1).
Fix: ST-CL-01 "… type later:" with "run this check later from seed <L>'s backup, type later:"; ST-CL-02 reads "… run the
parentage check create's closing checklist prints, typing where it says SEEDS_YOU_HOLD seed <L>'s words and those of
every other seed of <person>'s that has no passphrase of its own, as its gloss says; <source>" with `<source>` =
`seed <L>'s words are on plate SEED <L>` | `seed <L> has no plate of its own: regrow its words from root <n>'s plate
with mr-sitting child --network <net> --letters <L> first` | `seed <L>'s words are on its own backup`. Add a row on plan-full with
`later` pinning the second form. (Run as printed via the shared body, §13.2: `mr child --network signet --letters B` on the §9.6 root 1 words and two empty passphrases exits 0 and prints B's 24 words.)

### I-6 `verify` cannot identify a phone wallet seed of letter A [7909689c9]
Location: :637-640 (§12.2), :1143 (ST-V-07), :1386 (`ms_payload_titles_fit` lists `HOT SEED A`).
Failure: §8.5's taken set is `hot-taken` ∪ plan key letters ∪ read letters; it never holds A (roots are not keys) and
`history::search_above` excludes only the parent's own letter (history.rs@4e927cc7 L666-680), so 1 in 16 hot children
has letter A and gets plate `HOT SEED A`. §12.2's letter-A branch lists roots and `key A` only; `hot` is listed only for
"another letter". `mr-sitting verify` on that plate prints ST-V-06 "this plate's letter, A, is on no plate of this plan"
(exit 1), or tries a `letters none` root and prints ST-V-04's root form, a false "does not restore root <n>'s seeds".
Fix: §12.2 "letter A: every `root n` whose `letters` equal the plate's mask, then `key A`, then `hot` when the hot
child's letter is A; another letter: …". ST-V-07's hint names `--hot` when it is a candidate (see M list). Add row
`ms_verify_hot_letter_a` (a plan whose hot child at the computed index has letter A, chosen in the test).

### I-7 Hardening order vs the 64 MiB worker: `mr-sitting` aborts, or every run warns and parity fails [7909689c9]
Location: :61-62 (§2.1 "spawns one worker thread of that size"), :106-109 (§3.3 step 1 `mlockall(MCL_CURRENT |
MCL_FUTURE)`), :678-680 (§13.3 byte-equal stderr), :1389.
Failure (run, this host, `ulimit -l` = 8192 KiB, the systemd default): a C probe of both orders, also inside
`unshare -rnm`: (a) `mlockall(MCL_CURRENT|MCL_FUTURE)` first succeeds, then `pthread_create` with a 64 MiB stack
fails `EAGAIN` and `malloc(16 MiB)` returns NULL: Rust's `thread::spawn` panics and any later allocation past the limit
aborts, so every subcommand dies; (b) worker first, then `mlockall` on it fails `ENOMEM` (64 MiB stack > limit), so
ST-HARD-01 prints on every run, and `mr-sitting root`/`child` stderr is never byte-equal to `mr root`/`mr child`'s
(`mr` does no hardening: no `mlockall` in crates/ at 4e927cc7), so `ms_parity_*` fail on such a host. The spec does not
pick an order, and `ms_start_hardening_warning` uses a seam, so neither failure is pinned.
Fix: §2.1/§3.3: "`main` spawns the worker first; step 1 runs on the worker, after the spawn." §13.3: "before comparing,
the suite removes ST-HARD-01 lines from `mr-sitting`'s stderr (secret-handling warnings, RS Q5; `mr` has none)". Add a
row `ms_start_hardening_real`: the binary under `prlimit --memlock=8388608` runs `root` to exit 0 with ST-HARD-01
`lock its memory in RAM` once. (Command form checked: `prlimit --memlock=8388608 true` exits 0 here.)

### I-8 `root` and `child` with a terminal: TUI or line mode undecided; TUI breaks `mr_cli`'s line reads [7909689c9]
Location: :104-120 (§3.3 "Start of every subcommand", step 7 Mode), :183-201 (§3.7), :663-674 (§13.1-§13.2).
Failure: §3.3 applies step 7 to all four subcommands, so `mr-sitting root` run by a holder at a terminal enters TUI
(termios raw, no canonical input, alternate screen) and then calls `mr_cli::root::run`, which reads lines with
`ask_until_empty` and prints its prompts to stderr as plain lines; with ICANON off and a raw-mode Enter giving `\r`,
the draws read never sees an empty line, and every prompt is drawn into an alternate screen that is cleared on exit
(the words print is lost with it). In line mode with a terminal on stdin, step 7 prints ST-START-05 (K17) and
`mr root` prints the same `HISTORY_OFF_LINE` again (root.rs@4e927cc7 L63). Parity runs pipes only, so neither is caught.
Fix: §3.3 step 7 reads "`sit` and `verify` only: Mode (§3.7) …"; §13.1/§13.2 add "`root` and `child` never use the TUI
and print no ST-START-05: `mr_cli`'s run prints the history line and reads stdin as `mr` does."

### I-9 ST-V-07's hint names a selector that refuses, in its own TRACE row [7909689c9]
Location: :1143 (ST-V-07), :1456 (`ms_verify_ambiguous`, plan-none2.txt), :1342-1343.
Failure: plan-none2 has roots 1 and 2 (`letters none`) and no key A. ST-V-07 prints "this plate could be root 1 (…) or
root 2 (…): run again with --root <n> or --key A to say which": `--key A` is ST-V-08 (exit 2) as printed, and the one
`<n>` fill cannot name both roots; both root plates are titled `KEEP; DO NOT LOAD`, so the holder cannot tell which
`n` the plate is. Three candidates (two roots and key A) do not fit "<block> or <block>".
Fix: ST-V-07 reads `mr-sitting: this plate could be <each candidate block, joined by ", " and a final " or ">: run again
with one of <the selector of each candidate: --root <n> | --key A | --hot, joined by ", ">; the one that exits 0 is this
plate's`. Row `ms_verify_ambiguous` expects `run again with one of --root 1, --root 2;` and a second run
`--root 1` with root 1's words exits 0.

### I-10 A plan with `key A` grown from a `letters none` root passes every check, then fails mid-session [7909689c9]
Location: :259 (`key <L>` A-P), :264-270 (§4.3 items 2 and 4), :480-483 (§8.4).
Failure: §4.3 item 2's letter checks apply only "for a root with letters"; a `letters none` root needs only one key. So
`root 1 / letters none` + `key A / make grown root 1` parses, prints ST-PLAN-W1 and starts. After the root's draws and
passphrase, §8.4 calls `bip85::grown(root, coin, 0)`, which returns `Error::Bip85("a grown letter is B to P …")`
(bip85.rs@4e927cc7 `grown_probe`). The spec has no text, exit code or wipe rule for that error: the holder has
drawn and passphrased a root the session then cannot finish (and §3.2 promises plan refusals before any secret).
Fix: §4.3 item 2 adds "a `grown root <n>` key's letter is B-P (ST-PLAN-27, exit 2)"; §15 adds
`ST-PLAN-27 | E | mr-sitting: plan <path> line <n>: key A cannot grow from a root: a root's children are B to P`; row
`ms_plan_grown_letter_a`: plan-none2.txt with key B changed to `key A` gives ST-PLAN-27, exit 2.

### I-11 A phone wallet seed with its own passphrase (B29) always fails the closing check [7909689c9]
Location: :369-371 (§5 `hot-key` fingerprint "with the child's own passphrase"), :494 (§8.5 "its own passphrase"),
:586-587 (§10), :506-511 (§8.7), :415-421 (§7.1).
Failure: B29 lets hot children carry their own passphrase, and the spec writes I2's `hot-key` records with it. The
closing check runs K14's parentage form through `api::verify`, whose parentage step derives the child bare:
`let child = parent.bip85_child(ce.length, ce.index)?; let cfp = child.master_fingerprint();` and compares `cfp` and
the four account xpubs with the record (app/verify/parentage.rs@4e927cc7 L456-503). `VerifyRequest` has no field for a
child passphrase (request.rs L306-366). So with any non-empty phone-wallet passphrase, `sit` prints ST-CL-04 "closing
check failed: make no deposit to this card", writes I9 `result fail`, and the shipped text tells the holder to "make
child … again on seed L's signer, mint again and engrave again", which fails the same way; the create closing
checklist's own parentage line fails identically. No row covers a hot passphrase (`ms_sit_hot_basic` uses empty).
This is an undecided point the build cannot settle: Sonnet must either extend `mr verify` or drop the prompt.
Fix: add STOP-11 to §22: "B29 × B44: the parentage check derives the hot child bare. Options: (a) a phase-0 item:
`mr verify`'s parentage form asks, after seed L's passphrase, `the hot child's own passphrase, if it was given one
(empty for none; not shown):` when the bare child's fingerprint differs from the record's, as B48 did for `mr child`
(new `VerifyRequest` field, `sit` answers it from RAM); (b) the phone wallet seed is asked no passphrase in W1." Until
ruled, add row `ms_sit_hot_passphrase_closing`: plan-full, phone wallet passphrase `h`, `ready` -> I9 `result pass`.

## Minor (one line each; all fail closed or need two or more unusual conditions)
- M1 :86-89 `root`/`child` `--network`: required, or `mr`'s default `main`? Undecided (parity always passes it).
- M2 :80-83 only one of `--closing-in`/`--closing-out` given: no text or exit code decided (suggest clap `requires`).
- M3 :102 vs :640 exit 2 "always before any secret is read", but ST-V-07 is decided after the plate is typed.
- M4 :1004 "`mr-sitting: ` starts every refusal that ends a run", but ST-V-04/05/06 (exit 1) lack it.
- M5 :126-131 stick test: `/proc/modules` names use `_` where `modules.dep` files use `-`, plus `.ko.zst`/`.ko.xz`; matching rule unstated (a literal match fails (b), so the stick reads as off-stick; the net test then finds only `lo`).
- M6 :160-170 the lock file is unlinked at wipe; a second `sit` blocked on the old inode's `flock` then runs beside a third that creates a new file (needs two concurrent starts).
- M7 :522 coins "ASCII case folded" for a root too, but K3 `root_from_draws` accepts only upper-case `HT10`: the fold before the call is unstated.
- M8 :539-540 drawn hashed dice: whitespace stripped before SHA-256? (root strips; unstated for drawn).
- M9 :1400, :1402 network rows need an extra line for ST-UI-01 before "the C answers"; plan-full rows (:1429, :1441-1448) name no stdin.
- M10 :1444 expected cell is conditional ("when child 15 at 24 words is free, else ST-HOT-03"); the fixture is deterministic, pin the branch.
- M11 :1058/:1384 ST-HB-02 when more than one of plan-id, plan-sha256, network differ: which one it names is undecided.
- M12 :1105-1106 ST-PL-05/06 name the other plate by title; two roots both `KEEP; DO NOT LOAD` are indistinguishable.
- M13 :1140 ST-V-04 grown form "regrows … with mr-sitting child (with seed <L>'s own passphrase, if it has one)": `mr child` without a card never asks it and the words carry none; the parenthesis misleads.
- M14 no rule for an unexpected `mr_codec` error mid-session (T3g, derivation errors): text, exit code, wipe.
- M15 :681 parity matrix: dice and pills root inputs not named (§9.6 gives only the 237 coins).
- M16 :150 a re-test refusal (ST-NET-06): which end line follows (ST-END-03 or ST-END-04, by I2 written or not) is unstated.

## Nit
- N1 :1586 "items 1b-15 and 17-18": §21 has no item 1b and no item 18.
- N2 :17 sources say rulings "B1-B48"; the spec cites B49 (:19-20, §22).
- N3 :71 the prefix "plan <path> line <n>: " also serves `hand-back` and `closing file` (ST-FILE `<file>`).

## Seam
None found in §5's field definitions as read by the sitting side.

## Checks run
- `python3 -I design/refugium-os-tools/sitting_vectors.py`: rc 0, output equals §9.6 (:559-577) byte for byte.
- `verify_code` vectors (:1388) recomputed in Python: `D787-A81C`, `8DA4-EB7F` (match).
- BIP-93 raw text (bitcoin/bips master): threshold "0" requires share index "s" (L73-74): §6 correct.
- `mr` built at bd84900e6 (no crates diff vs 4e927cc7), own CARGO_TARGET_DIR, `--locked`, cargo 1.85.0 (pin): `mr root
  --help`, `mr child --help`, `mr verify --help` read for §3.1/§13; `mr child --network signet --letters B` run on
  the §9.6 root words: exit 0.
- `unshare -rnm sh -c 'mount -t sysfs sysfs /sys && exec ls /sys/class/net'`: prints `lo`, rc 0; `unshare -rnm true` rc 0.
- C probes of `mlockall` order vs a 64 MiB thread (I-7), on host and inside `unshare -rnm`.
- dice-hand mapping: unbiased (each roll's bits uniform given its class); counts 142/151 = 237/(5/3), 252/(5/3).

## Design concern (ungraded)
- `verify` could try every candidate block (asking each one's passphrases) instead of ST-V-07's selector, since root
  plates carry no number.

Re-review: n/a (round r1; no prior fix commit).
Reviewer: Claude Opus 5.5 (claude-opus-5-5).
C / I / M / N: 0 / 11 / 16 / 3
