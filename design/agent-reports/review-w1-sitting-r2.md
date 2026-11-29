**⚠** r2: 0C/1I/7M/2N

# Review: W1 spec SITTING loop, round r2

Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), effort medium, agent type reviewer. Read-only on the
spec at b42976bd2; mr built at 4e927cc7 in a scratch dir (own CARGO_TARGET_DIR) to run the commands below.
Fold accounting: of the findings, 1 I (pre-fold text that 7d36adfaa's new row now depends on), M-1..M-4
from a78c38620 (Sonnet 5.5 medium), M-5 from a005aa08f (Sonnet 5.5 medium), M-6, N-1 pre-fold, M-7 and N-2
from 7d36adfaa (Haiku 5.5 medium). 0 findings from 47d6f68e3.

## 1. Resolution table (r1 I-1..I-11, B51, B52)

| r1 | fold hunk | status | quoted line |
|---|---|---|---|
| I-1 PUBLISHED_TEST_SEEDS | a78c38620: §9.5, §21 item 2, row :1417 and :1467 | RESOLVED (by withdrawal; see M-6) | "2. (withdrawn: `bip85::PUBLISHED_TEST_SEEDS`; K10's `PUBLISHED_TEST_TAILS` covers every published vector, §9.5.)"; row: "drawn coins: 15 `T`, then the 237 flips of K10's `spec coins vector` input" (15+237 = 252; tail hex 0aaa… = 3 pad bits + 0101…, checked) |
| I-2 root draws screens | §8.3 new paragraph, Q35-Q37 | RESOLVED | "For a root the draws screens are `mr root`'s prompts (… L68-76 …): coins `type your 237 coin flips (H or T), …`, hashed dice … at least 92 …, pills TOSS_RULE then `type the 22 words …` (no flips)"; L68/L72/L76 match root.rs@4e927cc7 |
| I-3 dice-hand root | §13.1 + B52 (7d36adfaa) | RESOLVED, with I-1 below | "`run` is split … into `mr_cli::root::preamble` (… L54-64 …), the shipped prompt and read, and `mr_cli::root::run_with_input`"; L54 `let none`, L55 mixing refusal, L62 none warning, L64 HISTORY_OFF_LINE: verified |
| I-4 closing parse | §2.1, §7.1, row `ms_closing_i8_parse` | PARTIAL (M-1) | "`sit` parses `[\"mr\", \"verify\", <arg>…]` with `mr_cli::parse_cli` … a `--network` other than the plan's is ST-CI-02" |
| I-5 ST-CL-01/02 | §15 rows, row `ms_sit_closing_later_no_plate` | RESOLVED, selector rule unstated (M-2) | "run this check later from seed <L>'s backup"; ST-CL-02 forms (a)(b)(c) |
| I-6 hot letter A | §12.2 | RESOLVED | "then `key A`, then `hot` when the hot child's letter is A" + row `ms_verify_hot_letter_a` |
| I-7 hardening order | §2.1, §3.3 step 1, §13.3, row `ms_start_hardening_real` | RESOLVED | "`main` spawns the worker first, and §3.3's step 1 runs on the worker, after the spawn"; I ran a C probe under `prlimit --memlock=8388608` (worker with 64 MiB stack, then `mlockall(CURRENT\|FUTURE)`): mlockall fails ENOMEM once, a later 200 MiB malloc + memset succeeds, exit 0. So "ST-HARD-01 once, exit 0" holds and the filter in §13.3 is needed |
| I-8 TUI for root/child | §3.3 step 7, §13.1, §13.2 | RESOLVED | "7. `sit` and `verify` only: **Mode**"; "`root` and `child` never use the TUI … (`mr root` prints K17 itself; `mr child` prints none)": verified, child.rs has no HISTORY_OFF_LINE |
| I-9 ST-V-07 | §15 ST-V-07, row | RESOLVED | "run again with one of <the selector of each candidate …>; the one that exits 0 is this plate's"; `--hot` exists (ms_verify_selector_absent) |
| I-10 key A grown | §4.3 item 2, ST-PLAN-27, row | RESOLVED for plan-none2; case gap M-3 | "a `grown root <n>` key's letter is B-P (ST-PLAN-27, exit 2)" |
| I-11 hot passphrase | STOP-11 ruled B51; §5, §8.5, §10, §12.3 | RESOLVED | "The phone wallet seed is asked no passphrase and has none (B51)"; §5 "(the child has no passphrase, §8.5)"; §12.3 "Hot: the child gives `hot-key`'s fingerprint" |
| B51 sitting scope | §8.4, §8.5, §10, §11.2 step 3, §12.3, ST-PP-05, `ms_sit_grown_passphrase` | RESOLVED, one stale survivor (M-5) | "A grown key whose role is `creator` and whose person is its root's `person`: ST-PP-05, then its passphrase"; ST-PP-05 text now "regrown from root <n>'s plate" |
| B52 STOP-A | §13.1, rows `ms_root_dice_hand_equals_coins`, `ms_root_dice_hand_letters_none_mixed` | RESOLVED for the refusal; see I-1 | split keeps preamble first: "calls `preamble`, prints ST-R-01, …". Ran `mr root --network signet --letters none,B --from coins` at 4e927cc7: stderr "mr: `--letters none` names no letter: give it alone", exit 2 |

## 2. Create-input table (commands the fold adds)

| command | result run |
|---|---|
| `mr root --network signet --letters none,B --from coins` (the row's shipped twin) | exit 2, stderr `mr: \`--letters none\` names no letter: give it alone` (the row says "its shipped exit code" and omits the `mr: ` prefix, see I-1) |
| `mr child --network signet --letters B` (ST-CL-02 (b), shape) | accepted by clap (`--letters` B..P, `--network` after the verb); with empty stdin asks for root words, exit 1 |
| `prlimit --memlock=8388608 <bin> root …` | prlimit form runs; C probe above |
| K14 line through `mr_cli::parse_cli` | `parse_cli(args: &[String]) -> Result<Cli, clap::Error>` exists at main.rs L202 and uses `try_get_matches_from`, so ST-CI-05 can take clap's first line; `VerifyArgs` fields are `pub` |

## 3. Findings

### I-1 `mr-sitting root`/`child` cannot match `mr`'s refusal and exit rendering: the shared body stops short of it [pre-fold; 7d36adfaa's new row depends on it]
Location: SPEC_mr_sitting.md:56-60 (§2.1), :677-687 (§13.1), :1364 (`ms_root_dice_hand_letters_none_mixed`), §13.3 "byte-equal stdout and stderr".
Failure: `mr_cli::root::run` returns `Result<u8, Failure>` and writes into a `Report`. Everything that makes the
bytes `mr` prints is in `main.rs` `run_main`, which §2.1 does not move: the worker thread named `mr`, the
`out::panic` hook, `Report::drop_usage_quiet` for exit 2, `report.write()`, `eprintln "mr: {f.message}"`
(main.rs@4e927cc7 L428-431), the `WRITE_ERROR` rule (L433-445). §2.1 moves only `mod` lines, `parse_cli` and
`card_out_of_variadics`. A Sonnet build must either copy `run_main`'s tail or invent it. The prefix is the
visible case: the new row pins the refusal as "`--letters none` names no letter: give it alone" and "its
shipped exit code", but the shipped bytes are `mr: ` + message and exit 2 (run above); whether `mr-sitting`
prints `mr: ` or `mr-sitting: ` is undecided, and §13.3 demands byte-equal stderr (so it must be `mr: `).
Fix: §2.1 adds "`run_main`'s worker body (the `Report`, `drop_usage_quiet`, `Report::write`, the `mr: <message>`
line, the `WRITE_ERROR` rule and the `out::panic` hook install) moves to `mr_cli::finish(result: Result<u8, Failure>, report: Report) -> u8`
and `mr_cli::install_panic_hook()`; both mains call them, so `mr-sitting root` and `child` print `mr: ` exactly as `mr`
does (§13.3)". Row `ms_root_dice_hand_letters_none_mixed` expected cell: "stderr exactly
`mr: \`--letters none\` names no letter: give it alone`, exit 2; no ST-R-01".

### Minor
- M-1 [a78c38620] §2.1 :56-60 moves `parse_cli` to `lib.rs` but it returns `Cli` and matches on `Command` (main.rs L202-244), both private in `main.rs` with `parse_network` and the `after_help` derive; a `pub fn` returning a private type does not build. Add: "`Cli`, `Command` and `parse_network` move with them, `pub`".
- M-2 [a78c38620] §8.7 / ST-CL-02 :1158: the choice among forms (a), (b), (c) is not stated. Add to §8.7: "(b) iff seed L is a creator's grown key (ST-PL-13, no plate); (c) iff seed L is a brought seed answered `n` at ST-PL-12; (a) otherwise". Without it a Sonnet may print (a) for plan-full's B (the I-5 defect again).
- M-3 [a78c38620] §4.3 item 2: a root with letters plus `key A grown root 1` breaks ST-PLAN-12 (A not in letters) and ST-PLAN-27 at once; both exit 2, which text is undecided. Fix: "ST-PLAN-27 is checked before ST-PLAN-12" (or the reverse) and add the case to `ms_plan_grown_letter_a`.
- M-4 [a78c38620] row `ms_sit_published_drawn` (:1456) names no plan; it needs one whose draws key accepts letter A (or the refusal precedes the letter check: say so). Row `ms_start_hardening_real` fails when CI runs as a user with CAP_IPC_LOCK in the initial namespace (rlimit ignored, no ST-HARD-01): say "as an unprivileged user".
- M-5 [a005aa08f] §8.1 step 4 (:453) still reads "grown (derive, §8.4; passphrase)"; read with §8.4/§10 it is wrong for non-creator grown keys. Write "grown (derive, §8.4; a passphrase only for a creator's own key, §10)". Also §11.2 step 3 (:619) asks ST-PL-15 for every key, including a heir's grown key that B51 says has none; harmless (empty) but inconsistent with the root form two lines on.
- M-6 [a78c38620] I-1 was resolved by withdrawing `PUBLISHED_TEST_SEEDS`, which the frozen note (DESIGN_refugium_os.md:314) specifies and no B-ruling withdraws. The claim "K10's `PUBLISHED_TEST_TAILS` covers every published vector" is unchecked: I found no full 24-word mnemonic printed in SPEC_refugium_mr1.md or TRACE_mr_v0_1.md at 4e927cc7 by script, so the list would have been near-empty, but the architect should confirm the withdrawal (a design concern, one line).
- M-7 [7d36adfaa] §13.1 `preamble`/`run_with_input` signatures are not given (what `preamble` returns for the later `Sink`, what `RootArgs.from` is set to for `dice-hand`: only `Coins` fits). Add the two `pub fn` signatures; state `from: Coins`.

### Nits
- N-1 [pre-fold] §13.1's last paragraph is duplicated verbatim in §13.2 (:686-687, :697-698); keep one.
- N-2 [7d36adfaa] E79 (errata :15659) still says "a seed `mr-sitting` grows may carry its own (B29)"; B51 narrows it to the creator's own grown key. Add "(B51)".

## Other checks
- Consistency grep: `PUBLISHED_TEST_SEEDS` survives only at :1637 (withdrawn) and in the frozen note and FOLLOWUPS (as withdrawn). "from plate SEED <L>, type later" and the old ST-V-07 text: no survivors. "its own passphrase" for hot/phone: none left in sitting scope except ST-PL-16 (see M-5).
- Rows that only pin text (no fixture run): `ms_closing_i8_parse` names its input; all new rows name fixtures except M-4's plan.
- Not run: the spec gate (coordinator reports PASS); vectors script (no §9.6 hunk touched).

Design concern (ungraded): the TUI exclusion makes `mr-sitting root --from dice-hand` line-mode only, so §9.2's live ST-D-02 screen is reachable only from `sit`; fine, but say so in §9.2.

0C / 1I / 7M / 2N
