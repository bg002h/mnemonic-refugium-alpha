**⚠ r1 s2: 0C/4I/12M/1N**

# Review r1, slice s2 (rows and printed commands)

Review of W14S2 S2 spec §16, slice s2 (rows and printed commands), head 3d9ab320.

## Findings

### I1 [pre-existing in 1fa65282, kept by folds 4/4b] Build impact (4) and FOLLOWUPS (4) cannot pass `trace-runs-check`: every row "printed", no allowlist line, no (P) mark

Location: `design/SPEC_refugium_mr1.md:37760-37763` (Build impact (4)), `design/FOLLOWUPS.md` `w14s2-s2-build-impact` item (4).

Failure. (4) lists all thirty-one `mr` rows "printed" in `scripts/trace-runs-rows.txt` and adds no allowlist entry. Two kinds of row then fail definition 2 with no permitted way out:
- the 23 rows whose text holds no command (the order warnings and note, item 3's warnings, every silence row, `w14s2s2_older_cap_refused`): their tests type their own `create`/`upgrade`/`current` command, so they "run nothing printed";
- the 8 rows whose text holds the partial-command advice "pass `--epoch 1` to `mr address`" (the six `w14s2s2_boundary_*` rows and the two `w14s2s2_current_*_warns` rows): a test that follows the advice puts `--epoch 1`, taken from the line, into an `mr address` command it types itself. Definition 2 cannot judge that ("partial-command advice ... stays allowlisted"). CLAUDE.md lets the build add a "runs nothing printed" line **only** for a row the FOLLOWUP marks as partial-command advice. The FOLLOWUP marks none, and (4) says "no allowlist entry is added".

So Sonnet has to choose: break (4), add allowlist lines CLAUDE.md forbids, or write tests that run some unrelated printed command to game "any printed command counts". I ran this in scratch (`/tmp/.../scratchpad/trdemo`): a TRACE section with `w14s2s2_boundary_create_line` (its test follows the advice as above) and `w14s2s2_order_vault_defaults_silent`, both listed "printed", with an empty allowlist. `python3 -I scripts/trace-runs-check.py --trace TRACE.md --tests-root . --rows rows.txt --allowlist allow.txt` gave `NEW: ... w14s2s2_boundary_create_line: runs nothing printed`, `NEW: ... w14s2s2_order_vault_defaults_silent: runs nothing printed`, rc 1.

Fix wording, Build impact (4): "4. TRACE: the thirty-one `mr` rows above and the typed row in a new TRACE section "W-14 stage 2 S2: unlock order". The rows about a command `mr` prints are listed "printed" in `scripts/trace-runs-rows.txt`: the six `w14s2s2_boundary_*` rows, `w14s2s2_current_no_seats_warns`, `w14s2s2_current_creator_after_no_seats_warns` (and the advice-run row(s) of I3). Each is partial-command advice ("pass `--epoch <n>` to `mr address`"): its test puts the printed epoch into the row's own `mr address` command and runs it, and the commit that writes the test adds its "runs nothing printed" line in a commented block naming this FOLLOWUP. No other row is listed, except as "not printed" when the advisory check flags it. No other allowlist entry is added." Mirror this in the FOLLOWUPS item (4), with each of those rows marked (P) (the `w14s1-runs-owed` / `mr-batch-3-runs-owed` pattern). Verified in the same scratch: with only the boundary row listed "printed" and its line `["w14s2s2_boundary_create_line", "runs nothing printed"]` allowlisted, the check gives rc 0 with nothing new, stale or unlisted.

### I2 [fold4b] Item 4's ending "pass `--epoch <e+1>`" names an epoch whose order has already flipped when B(e+1) is at or below the tip, and it disagrees with item 5's `<e'>` on the same card

Location: `design/SPEC_refugium_mr1.md:37243` (line text), `:37252-37256` (*Ending*), `:37267-37270`; FOLLOWUPS (5), (7).

Failure (following the advice literally). The `create`/`upgrade` line always prints `e+1`. Item 5's warning, for the same card at the same tip, skips every later epoch whose boundary the tip has also reached (`<e'>`, L37295-37297). Card VX = V with Bob `older(65535)` and Carol `after(330000)`:
`wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(26280)),or_i(and_v(v:pkh(@2),older(65535)),and_v(v:pkh(@3),after(330000))))))`.
`mr create VX TIP INPUTS` admits it today: exit 0, "earliest epoch the tool will hand out (≥ 30 days): 0", Δ 52,560, no override. Its boundaries are B(0) = 330,000 − 65,535 = 264,465, B(1) = 382,560 − 65,535 = 317,025 (≤ tip 323,000) and B(2) = 435,120 − 65,535 = 369,585.
- Item 4 has `create` print "... from block 264,465 (≈ 2025-10-25, reached by this run's tip), ... pass `--epoch 1` to `mr address`".
- The advised run, `mr address CARD_VX TIP --epoch 1 --slot 0 --index 0 --seeds MS1_A MS1_H MS1_I MS1_P`, exits 0 and hands out member (1, 0) with deadline 382,560. A coin deposited at 323,000 then opens path 3 (bob) at 388,535 and path 4 (carol) at 382,561: the order has flipped, which is exactly what the line claims to avoid.
- Item 5's `mr current CARD_VX TIP --lead 30d` (answers "slot 0: epoch 0", lead achieved 43 days) prints `--epoch 2`. The two printed remedies disagree.

The same staleness reaches every card with time alone. On VL the kit line says "from then on pass `--epoch 1`", yet a coin of epoch 1 flips too once the tip passes B(1) = 423,740, and the kit notes never change. The only conditions needed are an epoch-0 deadline near the tip or, for the time case, none at all. This is a wrong printed epoch, so the grade stays Important.

Fix wording (STOP: product wording, coordinator's fold-4b decision; reported, not decided here). *Ending*: "The line ends ", so for a coin deposited from then on pass `--epoch <e'>` to `mr address`", <e'> being item 5's: the smallest epoch of slot 0 greater than e, up to slot 0's last valid epoch, whose boundary the run's tip has not reached or that has none. When no such epoch exists it ends instead ", and slot 0 has no later epoch". From B(e') on, `mr current`'s warning (item 5) names the next one." The fixtures' texts do not change (e' = 1 on V, VL, VEB, VS9 (B(1) = 368,620), VC60 and VC65 (B(1) = 371,180)). Add the RED row below, which I ran: today it fails on its `stdout-has` and passes nothing it should not; the gate on a spec copy with it gives 0 not as expected, and in `--built` mode it fails only on its own line.
```text
fixture: VX = wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(26280)),or_i(and_v(v:pkh(@2),older(65535)),and_v(v:pkh(@3),after(330000))))))

row: w14s2s2_boundary_create_line_skips_passed_epochs
today: red
cmd: create VX TIP INPUTS
exit: 0
stdout-has:       epoch move: from block 264,465 (≈ 2025-10-25, reached by this run's tip), a coin deposited in epoch 0 opens spending path 3 no earlier than spending path 4's after() date, so for a coin deposited from then on pass `--epoch 2` to `mr address`
```
(The date is `height_date` at 540 s per block from the tip: 1,793,000,000 − 58,535 · 540 s, 2025-10-25 UTC. The same formula gives the spec's 2026-09-12 for 316,060.)

### I3 [fold4/fold4b] No row runs the advice it prints: `mr address ... --epoch <n>` (item 4's line, item 5's warning) is pinned as text only

Location: `design/SPEC_refugium_mr1.md:37457-37521` (the six `w14s2s2_boundary_*` rows), `:37465-37481` (the two `current_*_warns` rows); gate header L37-38 ("a printed command with no placeholder ... not covered").

Failure. Eight RED rows pin the line "... pass `--epoch 1` to `mr address`" as text. No row runs `mr address` at the advised epoch: `w14s2s2_address_epoch_override_silent` runs the override (`--epoch 0`), not the advice. Since W103 the gate's printed-command check matches only `mr current` with a placeholder, so it checks nothing. A build could print an epoch `mr address` refuses (one past e_hi, one whose deadline is under `--min-lead`, so that `--accept-deadline` is needed) and every row would still pass. This breaks the "run what you print" rule (RULES: "a RED row runs the printed command, not a text pin"). Rows that pin text only: all 15 RED rows.

I ran the advised commands by hand at head (all exit 0, no `mr:` line): `address CARD_V AT_B --epoch 1 --slot 0 --index 0 [--change] --seeds MS1_A MS1_H MS1_I MS1_P` gives member (1, 0), deadline 480,680; `address CARD_VCR TIP --epoch 1 ...` gives member (1, 0); `address CARD_VS9 TIP --epoch 1 ...` gives member (1, 0), deadline 425,560. Without `--seeds`/`--keys` it exits 2 ("address needs the keys"), which the line does not say. That is partial advice, and the kit notes elsewhere carry the key flags, so it is not a finding.

Fix: add these GREEN rows after `w14s2s2_address_epoch_override_silent`. Each is the printed advice put into `mr address` (a (P) row under I1). I ran all three: today each passes, and in `--built` mode each passes.
```text
row: w14s2s2_boundary_advice_address_runs
today: green
cmd: address CARD_V AT_B --epoch 1 --slot 0 --index 0 --seeds MS1_A MS1_H MS1_I MS1_P
exit: 0
stdout-has: member (1, 0): chain 34, receive chain; shape 0 (id 03326a91)
stdout-has: deadline: height 480,680 (estimated between 2029-09-17 and 2029-12-02)
stderr-lacks-part: mr: 
stderr-lacks-part: boundary
```
```text
row: w14s2s2_current_advice_address_runs
today: green
cmd: address CARD_VCR TIP --epoch 1 --slot 0 --index 0 --seeds MS1_A MS1_H MS1_I MS1_P
exit: 0
stdout-has: member (1, 0): chain 34, receive chain; shape 0 (id e6ca3695)
stderr-lacks-part: mr: 
stderr-lacks-part: boundary
```
Also amend the gate header's "not covered" to name the `mr address --epoch` advice as covered by these rows, and change "sixteen guard rows" and "thirty-one" in Build impact (2)/(4), FOLLOWUPS (2)/(4) and L37675-37677 to the new counts.

### I4 [fold4] Item 5's `<e'>` search (skip later epochs whose boundary is also passed) is decided but neither rowed nor named unrowed

Location: `design/SPEC_refugium_mr1.md:37295-37297` (definition of <e'>), *Coverage* L37719-37722 and the "Not rowed" list L37724-37733.

Failure. Every fixture that warns has e' = e + 1, so a build that prints `e+1` passes every row. On VX (I2) it would print `--epoch 1` for an epoch whose order has flipped. The Coverage list maps "its warning with the remedy clause" to rows that cannot tell `e'` from `e+1`, and the Not-rowed list does not name the skip. So the coverage claim is false for this sentence, and a wrong printed epoch would go unseen.

Fix: add the fixture VX of I2, the fixture `CARD_VX = mr1lhf6dqsqzsppz7g65xgqps0rl40veqpqcgqpsfs2r9xd94cqqqv65x2v6tsaqpu3zg2k099a mr1lhf6dqs0qqqrll7nxj7mqqzsjyqvgs9gdkhy3pkf9pk5cwjvn5ujycfn6wgn5aduqfd2v4` (the card `create VX TIP INPUTS` prints at head), and the rows below. I ran both through the gate on a spec copy: the RED row fails today only on its `stderr-has`, the GREEN row passes, and the gate gives 0 not as expected. Map the RED row in Coverage as "its <e'> past an epoch whose boundary the tip also reached".
```text
row: w14s2s2_current_skips_passed_epochs
today: red
cmd: current CARD_VX TIP --lead 30d
exit: 0
stdout-has: slot 0: epoch 0
stderr-has: warning: if spending path 4 is an heir's: at slot 0, epoch 0 passed its boundary at block 264,465: a coin deposited now opens spending path 3 no earlier than spending path 4's after() date; to keep path 3 first, pass `--epoch 2` to `mr address`
```
```text
row: w14s2s2_current_skips_advice_address_runs
today: green
cmd: address CARD_VX TIP --epoch 2 --slot 0 --index 0 --seeds MS1_A MS1_H MS1_I MS1_P
exit: 0
stdout-has: member (2, 0): chain 68, receive chain; shape 0 (id f1d98888)
stderr-lacks-part: mr: 
stderr-lacks-part: boundary
```
Arithmetic: on VX the pairs with j = 4 are i = 2 (330,000 − 26,280 = 303,720) and i = 3 (264,465). The least is i = 3. B(1) = 317,025 ≤ 323,000 and B(2) = 369,585 > 323,000, so e' = 2.

(I2 addendum: E68 carries the same ending at `design/SPEC_ERRATA_mr_v0_1.md` E68 L35-37 and L99-101 of the entry, so the fix changes them too.)

## Create-input table: commands §16 prints or tells the holder to run

These are from the clap definitions at head (`mr address --help`, `mr current --help`, build 3d9ab320). `mr address` requires `<mr1>... --epoch --slot --index --height --time` and keys (`--seeds`/`--keys`); without them it exits 2 ("address needs the keys").

| Printed / advised | Where | Words the text supplies | Words the holder adds | Ran at head |
|---|---|---|---|---|
| "pass `--epoch <e+1>` to `mr address`" | item 4 line (create/upgrade kit notes, per refuge) | `--epoch` | card, `--slot 0`, `--index`, tip, `--network`, keys, `--shape k` for refuge k, `--change` | V AT_B e1, VCR TIP e1, VS9 TIP e1: exit 0. VX TIP e1: exit 0 but the epoch has flipped (I2) |
| "pass `--epoch <e'>` to `mr address`" | item 5 warning (`current`, stderr) | `--epoch`, slot in the text | as above, `--shape` as given to `current` | V AT_B e1, VCR TIP e1, VX TIP e2: exit 0 |
| "`address --epoch <n>` (with `--change`)" | item 5 override | `--epoch`, `--change` | as above | row `w14s2s2_address_epoch_override_silent` runs it (V AT_B e0 change): exit 0 |
| `mr current MR1_CARD --network signet --height HEIGHT --time TIME --lead LEAD` | create's choose line, unchanged (W103) | all but placeholders | card, tip, lead | not run by a §16 row; unchanged text, today's tests |
| `--delta-blocks 52560` (item 1) | spec only, not printed | n/a | n/a | in INPUTS, every create row |

Rows that pin a printed command as text only: the six `w14s2s2_boundary_*` rows and `w14s2s2_current_no_seats_warns` and `w14s2s2_current_creator_after_no_seats_warns` (I3). Every other RED row pins text holding no command.

## RED rows today

`bash scripts/w14s2-s2-spec-gate.sh` (MR = my build at head): 31 rows, 36 fixtures, 0 not as expected. `--built`: 15 not as expected, exactly the 15 RED rows. In each, the failing checks are only its new `stderr-has`/`stdout-has` lines (exit 0 and every `lacks-part` already pass today), so each RED row fails for the reason it names. Its GREEN text is the only change it needs, given the build adds the named line. The FOLLOWUPS (1)/(6)/(7)/(8) row lists equal the gate's 15 RED rows, and (2) equals its 16 GREEN rows (diffed by script). Every gate row is named in *Coverage*. Fixture claims checked: CARD_V and CARD_VCR equal `create V|VCR TIP INPUTS`'s mr1 card, and MD1_VL is the "(0, 0) md1 card" of `create VL TIP INPUTS`. Manual line anchors checked: `45-mr.md@bb1f924a` L2625 `## mr current`, L3597 `### Roles, refuges and timelocks (W-14 stage 2)` (under `## mr create` L2796), L4487 `## mr upgrade`. `mr current` is line 96 of `docs/manual/tests/cli-subcommands.list@bb1f924a`, and bb1f924a is on toolkit origin/master.

## Minor

- M1 [fold4] Fixture CARD_ONE (L37365) and its prose (L37375-37378) are used by no row since fold 4 removed the `--heir-seats @1` row. Drop both, or the gate's fixture count (36) counts a dead fixture.
- M2 [pre-existing, fold1 e9e5e1a6] L37216 "member (s, e)" and L37242 "member (0, E)" reverse the spec's "(e, s)" convention (15 uses) and `mr`'s own print ("member (1, 0)" = epoch 1, slot 0; "(0, 0) md1 card"). Read as the spec reads it, "member (0, E)" is epoch 0, slot E. Write "member (e, s)" / "member (E, 0)" and B_s(e) unchanged.
- M3 [pre-existing] Item 2 *Verbs* (L37148) and item 3 *Verbs* (L37206) decide that `address` (and, for item 3, `member`/`current`/`export`) print nothing. The Not-rowed list (L37727) names only item 2's `member`, `current`, `export`. Add `address` and item 3's verbs to it, or add `stderr-lacks-part: opens before spending path` to `w14s2s2_address_epoch_override_silent`.
- M4 [pre-existing] The `<q>` form ` "<name>"` (L37127) is reached by no fixture (none uses a named `--shapes` block), and it is not named unrowed.
- M5 [pre-existing] Item 4 "so in each kit that prints the block" (L37241): `create V` prints the refuge block three times (three kits). Rows check presence anywhere, so one printed line passes. The count is not named unrowed.
- M6 [fold4] Item 5 "Without `--slot`, each answered slot ... carries its own warning" (L37309-37310) is neither rowed nor named unrowed (no fixture has a marked row).
- M7 [fold4] Build impact (5) / FOLLOWUPS (5): the manual's `mr current` list names "item 5's warning with its remedy clause" but not its no-remedy form (L37298).
- M8 [known gap] Item 5's no-remedy form is unrowed. Minor: it needs every epoch up to the slot's last valid one to be past its boundary, and it prints no command.
- M9 [known gap] Item 4's slot-0 ending is unrowed. Minor: it needs e+1 past e_hi (9,506 epochs at Δ 52,560), and it prints no command. If I2's fix is taken, it ends when no <e'> exists.
- M10 [known gap] Since W103 the gate's printed-command check matches nothing and has no plant. Minor as a gate defect, since it claims nothing false (its header says so). The substance is I3.
- M11 [known gap] S16 (n ≤ 0) is unrowed. Minor: by its own reasoning no shape with a receivable epoch reaches it.
- M12 [known gap] Two-shape seat mapping is unrowed. Minor: the new texts name "spending path <j>" numbers, not `@i`, so `in_card_seats` (`crates/mr-codec/src/card.rs:1187`, applied to every `current` warning at `crates/mr-cli/src/current.rs:244-245`) leaves them unchanged. `current` answers one `--shape`, which the holder passes on to `address`.

## Nit

- N1 [pre-existing] L37732 calls `current_command_main` a test. It is a helper (`crates/mr-cli/tests/m11_address.rs:853`, `fn current_command_main(fx: &Fx) -> String`) that tests call.

## Design concern (ungraded)

In one `current` run the existing lines and warnings name paths by seat ("path @2 opens about 355 days", "if this is an heir's path: at slot 0, path @1 ..."), while item 5's new warning names the same paths by kit-note number ("spending path 3"). `current` prints no mapping between the two, so the holder must have the kit notes at hand to read the warning.

Scope note: round 1, not a re-review. Tags: [fold4] = Sonnet medium, [fold4b] = Haiku medium, as the brief says. Build: `cargo build --locked -p mr-cli` at 3d9ab320 (cargo 1.85.0), own target dir, removed after.

0 C / 4 I / 12 M / 1 N
