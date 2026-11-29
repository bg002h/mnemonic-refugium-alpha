**⚠** r3: 0C/1I/7M/2N

# Review: W1 spec SITTING loop, round r3 (FINAL)

Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), effort medium, agent type reviewer. Read-only on the spec at
ebe8f6875 (head 86e539b25). Commands run against a built `mr` (a prebuilt debug binary from a checkout of the
shipped code, scratch dir; `--help` of `child`, `root`, `verify` read), in `unshare -rnm`, and the vectors script.

Fold accounting: 1 I and M-1..M-7, N-1, N-2 are all `pre-fold` text or rows (the B51 fold a78c38620/a005aa08f left the
row of I-1; M-1 is original). From ebe8f6875 (Claude Haiku 5.5, medium): 0 findings. From 7d36adfaa (Haiku 5.5): 0.
From 47d6f68e3, a005aa08f, a78c38620 (Sonnet 5.5 medium): I-1 (a78c38620 narrowed §10 but left rows 1473 and 1493), M-4.

## 1. Resolution (r1 I-1..I-11, r2 I-1, B51, B52)
- r1 I-1..I-11, B51 sitting scope: RESOLVED as in r2's table; text unchanged since except ebe8f6875. One B51 survivor is new: I-1 below (rows).
- r2 I-1: RESOLVED. §2.1 :57 now says "moves to `pub fn mr_cli::finish(result: Result<u8, Failure>, report: Report) -> u8` ... `mr: <message>` line"; row :1503 "stderr exactly `` mr: `--letters none` names no letter: give it alone ``, exit 2". Ran `mr root --network signet --letters none,B --from coins` inside `unshare -rnm sh -c 'mount -t sysfs sysfs /sys && …'`: stdout empty, stderr exactly that line, exit 2. `preamble` = root.rs L54-64 order (refusal, none warning, history line): verified in the source. B52 STOP-A kept by the split.

## 2. Create-input table (commands the sitting scope prints)
| command | result |
|---|---|
| `mr root --network signet --letters none,B --from coins` | exit 2, `mr: ` line above |
| `mr --network signet root --letters B --from coins` | accepted (`--network` also before the verb; §13.1 "mr takes it before the verb" is only half true: the verb flag exists, default `main`; filed r1s-m1) |
| `mr root --from dice-hand` | clap refuses (possible values coins, dice, pills): so `mr-sitting`'s own enum is needed, as §13.1 says |
| `mr child --network signet --letters B,D --card x` | accepted by clap, then the card-shape refusal (so ST-CL-02 (b)'s `mr-sitting child --network <net> --letters <L>` form is valid) |
| `mr verify` flags of K14 (`--seeds`, `--hot-record`, `--hot-key`, `--hot-parent-passphrase`, `--hot-parent-fp`, `--passphrase`) | all in `mr verify --help` |
| `unshare -rnm sh -c 'mount -t sysfs sysfs /sys && ls /sys/class/net …'` | prints `lo` only; works unprivileged |
| `prlimit --memlock=8388608 true` | runs |
| row :1428 `ms_start_hardening_real` "runs `root` (`--network signet --letters B,D`, the §9.6 root coins)" | printed as is it has no `--from`: clap exit 2 (M-2) |
| `python3 -I design/refugium-os-tools/sitting_vectors.py` | exit 0, output equals §9.6 :569-586 line for line; `mr root` on the §9.6 root coins prints the §9.6 root words (H = 1 confirmed); dice-hand: 118 rolls = 236 bits, 119 = 238 (237 after the drop), 120 = 240, 125 = 250, 126 = 252: rows :1449, :1450, :1501, :1504 hold; `verify_code` rows :1426 recomputed: D787-A81C, 8DA4-EB7F |

## 3. Findings

### I-1 Two rows still give a heir's grown seed (seed D, carol) a passphrase, against B51 (§10, §8.4) [pre-fold, left by a005aa08f/a78c38620]
Location: SPEC_mr_sitting.md :1473 `ms_sit_plate_wrong_passphrase` ("plan-root, D passphrase `x`; at the root check, type `y` for D | ST-PL-08 naming `Seed D (carol, heir), grown from root 1`"); :1493 `ms_verify_grown_mismatch` ("plan-root I2, D's words, wrong passphrase"); with §11.2 step 3 :619 ("a key: ST-PL-15 for that key") and §12.3 :654 ("Passphrases as §11.2 step 3").
Failure: plan-root.txt (:1373-1375) has D = carol, heir, grown from root 1. §8.4 :492 and §10 :596 say such a seed is asked no passphrase and has none, so the first row cannot be run (nothing sets D's passphrase `x`). A Sonnet that makes it pass must add a D passphrase prompt, which B51 forbids (a wrong seed's fingerprint in I2 with a passphrase no card records). The second row only runs because step 3 asks ST-PL-15 for every key, including D, the opposite of §10 (r2s-m5 filed the step-3 half as "harmless"; the rows make it a decided behaviour that contradicts §10, so it is no longer harmless).
Fix (text; a RED-row and a text fix, not a must-decide):
- §11.2 step 3 :619 reads: "ST-PL-03, then its passphrase(s): a key that §10 asks a passphrase (a drawn key, a brought key, a creator's own grown key): ST-PL-15 for that key; a grown key §10 gives none and the phone wallet seed: no passphrase prompt; a root: ST-PL-15 for the root, then ST-PL-16 for each of its grown keys that §10 asks a passphrase, plan order (AW 12). Each asked once."
- Row :1473: "plan-root, key B (alice, creator) passphrase `x` at sit; at the root check, root passphrase empty, type `y` for B | ST-PL-08 naming `Seed B (alice, creator), grown from root 1`".
- Row :1493: "plan-root I2 (key B passphrase `x`), B's words, passphrase `y` | ST-V-04 grown form for key B; no ST-V-03; exit 1".
Not run (the commands do not exist at 4e927cc7); the row follows plan-root.txt's own B block, which is the creator's own grown key by §8.4's test (role creator, person alice = root 1's person).

### Minor
- M-1 :1487 `ms_sit_closing_ready_pass`: "the test runs `mr create` from I2 (keys file, seat map, roles, the hot record route)" names no command or fixture; the create inputs (md1 card, role flags, hot flags) are left to the build. Name a journey or write the argument list.
- M-2 :1428 `ms_start_hardening_real` omits `--from coins`; as printed it exits 2 before any hardening line. Add `--from coins`.
- M-3 ST-PL-09 (:1141) has three answers `a`, `e`, `s`; the other answer is undecided (ST-UI-02 says "answer y or n"). Say: "any other answer: ST-PL-09 again".
- M-4 :1140 ST-PL-08 names "the first key whose keys differ"; with a wrong root passphrase the first grown key is named (ST-NAME-04 of B) and the advice "type that passphrase again" points at B's, not the root's. Recovered by `a` (step 3 asks them all), so Minor; say "a passphrase of root <n> or of this key".
- M-5 :423 and ST-CL-02 :1158 say "every other seed of <person>'s that has no passphrase"; the shipped gloss (hotrun.rs@4e927cc7 L1337-1339) says "every other seed your role lists that has no passphrase of its own". A person with two roles would put another role's seed in `--seeds`. Match the gloss: "every other plan key of hot-holder's role of seed L".
- M-6 §13.1 :673-676 runs the network test first, and ST-NET-01's ST-UI-01 reads one stdin line in line mode; piped draws on a networked test computer lose their first line (fails closed: count refusal). §13.1's "their stdin ... are mr_cli's run's" disagrees. Say ST-UI-01 is read from the same stdin, or that `root`/`child` print ST-NET-01 without the Enter.
- M-7 §13.1 :675 "(`mr` takes it before the verb)": shipped also takes `--network` after the verb with default `main` (r1s-m1 open); say "mr accepts it in both places".

### Nits
- N-1 ST-PP-01 :1121 ("to check this seed's plate") on a creator's grown key (no plate); ST-PL-15 for a root says "as <person> types it to sign". Wording.
- N-2 §13.1 last paragraph still duplicated in §13.2 (:686-687, :697-698; filed r2s n1); dice-hand with all rolls one digit prints the coins all-equal text naming coin flips (§9.5).

## 4. Other checks
- Case table (rules of §3-§13): every input case has a decided output except M-3's. §12.2: no candidate beats selector (ST-V-06 before ST-V-05), decided. §8.7 form selector (a)/(b)/(c): labels are self-describing (r2s-m2 filed, stays Minor).
- Advice lens: ST-CL-02 (b) `mr-sitting child --network <net> --letters <L>` runs; ST-V-07 selectors exist in `verify` (`--root`, `--key`, `--hot`); ST-V-04 regrow advice filed (r1s-m13). No wrong seat binding found.
- Run what you print: rows that only pin text: ms_closing_i8_parse names its input; M-1's row names none.
- Not run: the spec gate (coordinator PASS), the vectors beyond the script.
- Design concern (ungraded): I2 is public and carries the phone wallet seed's word 1 (11 of 128 bits for a 12-word seed); ruled for letter identification, but say so in §5.

0C / 1I / 7M / 2N
