r1: 0C/2I/1M/3N

# FIX review r1: FIXED shape destination (`design/FIX_w14_stage2_fixed_shape.md` @ 9f56175f)

Reviewer: independent, Opus, executed advice lens. FIX worktree read only (this file is the only write). Every
edit was applied in my own copy `/scratch/code/shibboleth/review-fixshape-r1` (detached 9f56175f,
`CARGO_TARGET_DIR` inside it), Rust 1.85.0, `--locked`, no `--release`, signet, published seeds only (Q_A
`abandon…about`, Q_H `legal…yellow`). Two binaries: `rev/mr-base` (9f56175f, crates equal to 11b851a6) and
`rev/mr-new` (3.1 to 3.5 applied). Kits, logs and scripts: `rev/`, `rev/kits/` and
`/scratch/code/shibboleth/review-fixshape-r1-tools/`. Nothing committed anywhere.

## What I re-ran (machine-checked, not reviewed)

- Every old text of 2.1, 2.2, 3.1 to 3.5 and 4.1 to 4.4 was parsed out of the document and replaced by a script
  asserting one occurrence each: 18 of 18 apply. Section 6 also applies with exactly the file table's counts:
  rules A, B, C and D1 to D3, the line 874 note, the four `fj1_guard` edits, the TSV, TRACE 7052 and R4. The R5
  patch applies with `git apply --check`. The six `rg` counts of section 6 reproduce: 14, 4, 5, 10, 6 and 4.
- Full workspace with every edit plus my own build of R1 (helpers as section 5 describes): `cargo nextest run
  --locked --workspace`: 4476 run, 4476 passed, 34 skipped. Production `cargo fmt --check` is clean.
- Static gates on the edited tree:
  - `test_w14s2_fixed_spec.py`: OK.
  - `check-w14s2-fixed-spec.py`: PASS (seven exact texts).
  - `trace-quote-check.py`: 0 new, 0 stale.
  - `trace-runs-check.py`: 0 new.
  - `w14s2-fixed-inventory.py`: PASS.
  - `ci/code-docs-check.sh`: ok.
  - `scripts/gate-w14s2-fixed-spec.sh`: PASS.
- RED, base production with every test edit. The section 6 selection (364 tests) gives 345 pass and 19 fail, and
  the 19 equal the document's list exactly. `w14s2_fixed_owner_destination_runs` fails at
  `w14s2_fixed_advice.rs:230` "complete independent choice text", as R1 states.
- R5, on the edited tree, each substitution alone:
  - G2: 25 run, 12 pass, 13 fail; all 13 at "recipe reruns, in step order", left `["policy", "policy"]`.
  - H2: 25 run, 12 pass, 13 fail; same 13 tests, left `["descriptor", "descriptor"]`.
  - Production was restored afterwards and checked by `cmp`.
- Composed strings, byte for byte. Four strings: the choice line, the owner and unknown DESTINATION, and the
  deadline line. Each is equal across:
  - `handout.rs` and the focused spec;
  - the normative spec (whitespace-normalised);
  - the edited manual (blockquotes joined, `\<` and `\>` unescaped);
  - the `w14s2_fixed_advice.rs` literals and TSV rows C021, C023, C025 and C030.

  The architect's `.;` sentence is in the normative spec verbatim. The binary prints 3.6's step (3) text (R2
  below). Heir and Compromised runs are byte-identical base vs new, stdout and stderr. On owner and unknown runs
  only the choice line and the step (3) prose line change; every `sendall` command is byte-identical.
- FOLLOWUPS:
  - All 13 deferred titles are verbatim substrings of their reports.
  - Entry A is verbatim; entry B is verbatim up to its status.
  - The 8 `owed-to-build` lines map one to one onto Build impact (1) to (8).
  - The four slugs are new.

## Important

### I-1 [source-text] (author's known gap 1): the deadline FIXED branch points at "the member line above", which `mr member`'s refusal never prints

Location: edit 3.1 (`deadline_current_line`), 2.1.4, 2.2.1, 4.4, rule C, TSV C030, R3. Source: executed review
I-1 "Exact correction" item 3.

The line has two reaches, named in the focused spec §5a, normative §7 `address` and the manual ("A hand-out
refused for its deadline (`address`, or `member` without `--for-spend`)"): `address` and non-spending `member`.
`jf4_22_deadline_refusal_names_mr_current` pins the line on both. Only `address` prints a member line above it.

Executed with `mr-new`. Card: two-fixed (shape 0 `after(1260000)` FIXED, shape 1 `after(1280000)` FIXED).
Owner: seeds Q_A and plate @1. Tip: 1,265,000 / 1,930,000,000.

- `mr address CARD --epoch 0 --slot 0 --index 0 …`, no `--shape`. In a pty, the stdout line `member (0, 0):
  chain 0, receive chain; shape 0 (id c34ab4d0)` prints above the refusal, so the check works here. The holder
  sees shape 0, reruns with `--shape 1` and gets `tb1qzp3h…2h39` with no consent.
- `mr member CARD --epoch 0 --slot 0 --as descriptor …`, no `--shape`: exit 1, stdout 0 bytes. The lines above
  the new sentence are `mr: deadline: …`, the `--for-spend` line, `why:` and `override: --accept-deadline`; there
  is no member line. On a one-shape card (tip 1,260,000) nothing in that refusal names any shape at all.
- The sentence itself permits a retry. `… --as descriptor --accept-deadline`, with the seat check, exits 0 with
  four `after(1260000)` descriptors: shape 0's refuge. The member line appears only after the retry, on stdout.
  This is the executed review's I-1 harm, on the very reach the new sentence was written to guard.

Not Minor. A wrong refuge is reachable, so the likelihood test's condition (1) fails. The reach is one the spec
names, not an unusual path. The sentence cannot be followed literally on `member`, which also leaves the builder
an undecided cell.

Exact fix. In 3.1, 2.1.4, 2.2.1 (reflowed), 4.4 (reflowed), rule C, TSV C030 and R3's expected line, replace

`check that the member line above names the source's shape; `

with

`check that this run's `--shape` (shape 0 without it) is the source member's shape, or, on a live card that replaces the source's card, the shape that replaces it; `

The live-card clause keeps this check consistent with I-2's fix.

Add a RED case to R1's block: the R1 two-shape card, tip `(1_265_000, 1_930_000_000)`, owner (`--seeds Q_A
--keys PLATE_1`). Both outputs below were executed here.

1. Without `--shape`, two commands: `address … --epoch 0 --slot 0 --index 0 --seat-check SEATCHECK_1` and
   `member … --epoch 0 --slot 0 --as descriptor`. Each exits 1, stderr holds the new line, and stdout holds no
   `address (` and no `receive: `.
2. The same two commands with `--shape 1` and no `--accept-deadline` each exit 0.
   - `address` prints
     `address (receive, index 0, shape 1 (id b24ac52a)): tb1qzp3htpmp8feyyd898rtn2d8erhjjg9vq9f3p5mqkxhn4ulwr4umsgp2h39`.
   - `member` prints only `after(1280000)` descriptors and the line `member (0, 0): chain 2, keys at /2/*
     (receive) and /3/* (change); shape 1 (id b24ac52a)`.

### I-2 [source-text]: on a retired source card, the new "give `mr address` this run's `--shape`" sends the holder to another refuge on the live card

Location: edit 3.4 (choice line), 2.1.1, 2.2.2, 4.1, rule A, TSV C021, R1's expected choice line. Source: executed
review I-1 "Exact correction" item 1.

This touches filed M-1 and N-2 but is not a re-report. M-1 says the page names no live shape. This finding is
that the new choice line names a wrong one.

How the choice line reaches the live card:

- It prints on the owner's and the unknown holder's run from a retired card. The FIX's own fixture does this
  (`source_choice(&retired, 0)` in both destination tests).
- Its last sentence sends the holder to §5f's live-card destination: "an address `mr address` gives on the live
  card".
- On a card of two or more shapes, the only shape instruction the holder has for that `mr address` is the new
  parenthetical, "give `mr address` this run's `--shape`".
- A successor numbers its shapes in its own shapes-file order and can drop shapes, so the retired run's number can
  name another refuge. `retired_chain()` is exactly such a successor: live 0 replaces old 1, live 1 replaces old 0.

Executed setup: parent is the two-fixed card (digest 40b9…). The successor is b560…, the PR127 review's kit for
the same deterministic parent. Owner Q_A, live plate @1. Results:

- The retired member run, `mr member PARENT --card SUCC --shape 1 --epoch 0 --slot 0 --for-spend …`, exits 0.
  It prints the new choice line, the member line `shape 1 (id b24ac52a)`, and a step (1) rerun with `--shape 1`.
- On the retired card, `mr address PARENT --card SUCC --shape 1 …` (with or without `--kits-updated`) refuses:
  "card 40b9… is retired … take addresses from the successor". It fails closed.
- On the live card with this run's `--shape`, the command is `mr address SUCC --card PARENT --shape 1 --epoch 0
  --slot 0 --index 0 --kits-updated b5601993c819effb …`.
  - At tip 1,265,000 it refuses (exit 1) on the deadline. Its member line is `shape 1 (id c34ab4d0)`. The new
    check, "check that the member line above names the source's shape", passes on the number: "shape 1", the
    same as the source's.
  - With `--accept-deadline` added, as that line permits, it exits 0 with
    `tb1q4877ck8vpynhnmfmh0szw0r766tpwnn4kwkepel2ntk89aeue5esr3jmat`. It prints `shape 1 (id c34ab4d0) spending
    paths at (0, 0): A now; H after height 1,260,000` and the warning "key @1 alone spends now". The source
    refuge's H path opens only at 1,280,000, so the gift recipient can take the swept funds at once.
- On the live card without `--shape`, the same command gives live shape 0: `id b24ac52a`, `H after height
  1,280,000`, `tb1qcasd…cz4p`. That is the source's replacement. In this fixture the base text, silent on the
  shape, landed here; the new text steers away from it.

Grade: Important, not Minor, because a wrong refuge is reachable. The conditions:

1. FIXED funds on a retired card.
2. A successor that numbers that refuge differently.
3. The holder gives the live card the `--shape` that the line tells them to give.

Not C, for the same reason as the source review's I-1: the member lines print the shape id (b24ac52a against
c34ab4d0), and the page points to `export`.

Exact fix. Make the replacement below in 3.4, 2.1.1, 2.2.2 (reflowed), 4.1 (reflowed), rule A, TSV C021, R1's
expected line and `choice_line`. Replace

`this run's shape (on a card of two or more shapes, give `mr address` this run's `--shape`; without it, `mr address` gives shape 0) and the same spending policy;`

with

`this run's shape (on a card of two or more shapes, give `mr address` this run's `--shape` on this card; without it, `mr address` gives shape 0; on a live card that replaces a retired source card, give the live card's shape that replaces this run's, whatever its number) and the same spending policy;`

The successor kit's own step 3 already uses this wording: "the shape of this card that replaces it".

Add RED assertions to the retired journey already in `w14s2_fixed_owner_destination_runs`:

1. The retired owner run's choice line equals the new `choice_line(0, 0)`.
2. `check_mapped_live_destination`'s live shape 0 addresses stay as expected.
3. The live card at `--shape 1` (the retired run's number), in the same call, gives a different address. This
   documents why the clause exists.

`source_choice`'s epoch/slot parse still works on the new text, because `split(',')` stops at "0".

## Minor

- **M-1 [fix-doc] (mixed card, epoch-less refuge at k ≥ 1).** Architect entry A ruled cards without epochs and
  excluded mixed cards.
  - On a card whose epoch-less refuge is at k ≥ 1, no choice line prints, and the new shape words in DESTINATION
    are scoped "with epochs". Nothing in the recipe gives that refuge's `--shape`.
  - Executed: shapes [`after(1260000)` FIXED axis, `older(52560)` FIXED epoch-less], owner `--shape 1
    --for-spend`. Exit 0, no choice line. A shapeless `mr address` gives shape 0, another refuge.
  - Minor, documentation only, as in entry A: the text names and prints no command, so following it literally
    gives no address.
  - The conditions:
    1. An epoch-less refuge at k ≥ 1 on a multi-shape card.
    2. The holder returns the swept funds to that same refuge rather than paying out.
    3. The holder runs `mr address` without `--shape`, though step (1)'s rerun and the member line both print
       shape k.
  - Worth an architect line extending entry A to mixed cards.

## Nits

- N-1 [fix-doc] R3 describes `CURRENT_COMMAND` as "card strings, `--shape 0 --network signet …`". On R3's
  one-shape card the printed command has no `--shape`, because `printed_shape` is `None` for one shape. Executed:
  `… --network signet --height 1260000 --time 1960000000 --lead L --slot 0 --accept-tip`. The tests read the
  command from the output, so nothing breaks; a pin hand-written from the document would.
- N-2 [fix-doc] R5's G2 and H2 cite lines 1223 and 1302. Those are 11b851a6's numbers. On the edited tree, where
  R5 says it measured, they are 1225 and 1304, because 3.5 inserts two lines. Each substitution is identified by
  content, so it is unambiguous.
- N-3 [fix-doc] Two omissions:
  - The TRACE row of `w14s2_fixed_owner_destination_runs` (line 7833) is not extended to say the test now runs a
    two-shape shape-1 source (R1).
  - Section 6's "Count" paragraph leaves `ci/toolkit-manual.rev` out of the files touched.

## Known gaps, graded

1. `member` has no member line above it: **I-1** above.
2. Coverage TSV, TRACE 7052 and the manual pin: not a finding. The edits are exact, apply with the stated counts,
   and the gates pass. The manual-mr CI job lints flags only (ci.yml says so), so the pin bump is lockstep hygiene
   and the merge order is stated.
3. FOLLOWUPS cites the branch, not a PR number: not a finding, since no number exists yet and the GREEN commit
   closes it.

## Create-input table (commands the changed texts print or name; `mr-new --help` and execution)

| Command | Required / accepted (clap) | As named | Executed |
| --- | --- | --- | --- |
| `mr address CARD --epoch E --slot S [--shape K] --index I --height H --time T [--seat-check …] [--change] [--accept-deadline]` (choice line, DESTINATION, deadline line) | `--epoch --slot --index --height --time` required; `--shape` optional, default 0; `--seat-check` for a plate-filled seat | "give `mr address` this run's `--shape`" | two-fixed s1, tip 1.1M: `--shape 1` gives receive `tb1qzp3h…2h39` and change `tb1q4qv4…2emg`, equal to R1 and to the run's descriptors. Shapeless gives shape 0, `tb1qu6m7…ch8k` / `tb1qflsh…c6l6y`. mixed4 s2: `--shape 2` gives `tb1qudxy…kq42`, the shape-2 address the PR127 review confirmed with Core |
| same with `--accept-deadline` (deadline line) | flag exists on `address` and `member` | "retries that same member" | `address`: same member. `member`, shapeless retry: shape 0 (I-1). Live card with a carried `--shape`: another refuge (I-2) |
| `mr member CARD … [--shape K] --as descriptor [--accept-deadline]` (the deadline line's second reach) | `--epoch --slot --height --time` required | refusal, then retry | refusal: exit 1, stdout empty. Retry: exit 0 with `--seat-check` |
| `mr current CARD [--shape K] --network N --height H --time T --lead L --slot S [--accept-tip]` (deadline line, argv unchanged) | `--height --time --lead` required | `L` placeholder, unchanged (filed) | carries `--shape k` on two shapes and none on one shape |
| Recipe steps (1) and (4), `mr member … [--shape K] … --for-spend --as descriptor/policy` (unchanged) | all present | carry this run's `--shape` on two or more shapes | executed by `execute_recipe` and `printed_members` in the full run |
| Step (3) `sendall` lines (Core) | unchanged | n/a | byte-identical base vs new |
| Live card `mr address LIVE --card RETIRED [--shape K] … --kits-updated D` (choice line via §5f) | `--kits-updated` required on a successor | shape from "this run's `--shape`" | I-2 |

## Case table (new or changed text, executed with `mr-new` unless noted)

| Case | Printed | Followed to | Verdict |
| --- | --- | --- | --- |
| one shape, FIXED axis, owner e1 tip 1,312,560 | choice e1/s0 with parenthetical; owner DESTINATION `… shape, epoch and policy … card. The wallet only watches` | `address --epoch 1` (shape 0 by default) is the source | OK (R2 text: new 1, base 0) |
| two shapes, shape-1 source, owner tip 1.1M | choice e0/s0; rerun carries `--shape 1` | `--shape 1` gives the source; shapeless gives shape 0, as the text warns | OK (R1 reproduced exactly) |
| two shapes, shape-0 source | same line | shapeless or `--shape 0` gives the source | OK |
| mixed4 s2 FIXED axis / s0 epoch-less FIXED | s2: choice; s0: none, DESTINATION scoped "with epochs" | s2 with `--shape 2` gives the source; s0 by default gives the source | OK |
| epoch-less refuge at k = 1 on a mixed card | no choice line; no shape cue | holder's choice; shapeless `address` gives shape 0 | M-1 |
| one-shape epoch-less FIXED | no choice line; join only | n/a | OK (architect A, filed) |
| ETERNAL refuge on two or more shapes | "ETERNAL may use the current epoch" replaces only the epoch; the deadline line's `mr current` carries `--shape k` | same refuge, current epoch | OK by the natural reading |
| deadline not passed (tip 1.1M) | no refusal, no deadline line | n/a | OK |
| deadline passed, `address`, two shapes, shapeless | member line (shape 0) above the new line | check fails; rerun with `--shape 1` gives the source, no consent | OK |
| deadline passed, non-spending `member` (one or two shapes) | new line, no member line | the retry gives shape 0 on two shapes | **I-1** |
| ended-slot branch | unchanged code path | n/a | unchanged |
| owner / co-signer (`SweepTo::Current`) | same text | as above | OK |
| unknown holder (plates only), one and two shapes | choice line + UNKNOWN `… card. The wallet` | same as owner | OK (4 diff lines vs base: choice and step (3)) |
| known heir | HEIR, no choice line | n/a | byte-identical stdout and stderr vs base |
| compromised | Compromised, no choice line | n/a | byte-identical stdout and stderr vs base |
| retired source card (owner/unknown), renumbering successor | choice line with "this run's `--shape`" (1) | retired card: refused. Live card with `--shape 1`: another refuge, H spends now | **I-2** |
| successor live card's own runs | its own `--shape` | same card | OK |

## Run what you print

- R1 runs `member` and `address`; the four addresses and member lines reproduce exactly. My build of R1 passes on
  the new binary in the full run and fails RED on base. It hard-codes `Some(1)` rather than parsing `--shape 1`
  from step (1)'s rerun. That is acceptable, since the line prints no command.
- R2: each of the two expected step (3) texts occurs once in the new output and 0 times in the base output. The
  base output has `.; the wallet` once in each run.
- R3: the expected line matches once on new and 0 times on base (once N-1's `CURRENT_COMMAND` is corrected). Its
  card has one shape, so the new check is vacuous there. No row exercises it on two shapes; I-1's fix adds one.
- R4 is a text-only pin (`!s.contains(".;")`). That is appropriate: the change is punctuation and there is no
  command to run.
- R5 is a control. G2 and H2 reproduce as stated (above).

## Design concern (ungraded)

The shape id is template-derived, so a successor that changes a replacing shape's template breaks id matching. The
`replaces shape <j> of card <digest>` mapping is printed only in the successor's create summary, not in any kit,
so FIXED across retirement has no holder-visible shape mapping (cf. filed M-1 and the executed review's design
line).
