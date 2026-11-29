r2: 0C/1I/1M/3N

# FIX fold r1 scoped review (r2): `a4daa40d` vs `ea04a1d1`

Reviewer: Sonnet xhigh, scoped to the fold diff of `design/FIX_w14_stage2_fixed_shape.md`. Signet, published seeds only.

**The one question: yes for the 15 texts and both fix wordings, no for one RED command.** Both fixes were applied faithfully at all 15 places. Followed literally, the new texts lead to the right refuge in all four cases. One printed RED command (the `member` command in the I-1 case) fails as written in step 2.

## What was run

- `mr-base`: built from the review worktree. `mr 0.1.0-dev (0700e0d9)`, production equal to `11b851a6`. Rust 1.85.0, `--locked`, no `--release`.
- `mr-new`: scratch detached worktree at `a4daa40d`. I applied the five production edits of FIX section 3 (3.1 to 3.5) with the fold's new texts, then built. The worktree and both binaries are removed. It printed `mr 0.1.0-dev (a4daa40d-dirty)`.
- Kits (deterministic, `kits/` in `/scratch/code/shibboleth/review-fixshape-r2-tools/`, kept):
  - two-fixed parent, digest `40b9ffa2912f3e45`;
  - one-shape card;
  - renumbering successor `b5601993c819effb`, built as `room_successor` does. Live shape 0 replaces old 1 and live 1 replaces old 0; `export` and the create summary print the matching shape ids;
  - a one-shape parent with a successor whose replacing shape is live 1 (`872ae871deb48363`);
  - a dropping successor (`65653fc522db2a13`).
- The `kits/cases.sh` script runs 27 commands on each binary. The outputs are in `out-base/` and `out-new/`.

## Check 1: faithful transcription, 15 places plus the added paragraphs

Method: the old and new FIX docs were whitespace-normalised (line wraps, `> ` and list prefixes undone, `\<` and `\>` unescaped). The two report "Exact fix" strings, read from the report's lines 81/85 and 152/156, were applied to the old doc. A word-level diff against the new doc then showed only the four intended additions:

- the two RED paragraphs;
- Build impact item 6;
- the section 9 observation 1 sentence;
- the FOLLOWUPS entry.

The old text of I-1 and I-2 remains nowhere (counts 8 / 7 in the new doc, 0 old). Line numbers below are from the new doc.

| # | Fix | Place | New-doc lines | Result |
|---|---|---|---|---|
| 1 | I-1 | 2.1.4 blockquote | 97 | PASS |
| 2 | I-1 | 2.2.1 wrapped block, prefix two spaces, longest line 80 = longest unchanged | 122-125 | PASS |
| 3 | I-1 | 3.1 replace-prose | 232 | PASS |
| 4 | I-1 | 3.1 Rust new line | 243 | PASS |
| 5 | I-1 | 4.4 wrapped block, prefix `> `, 88 columns | 451-453 | PASS |
| 6 | I-1 | R3 expected line | 574 | PASS |
| 7 | I-1 | R3 "On `11b851a6`" sentence | 577 | PASS |
| 8 | I-1 | rule C | 641 | PASS |
| 9 | I-2 | 2.1.1 blockquote | 55 | PASS |
| 10 | I-2 | 2.2.2 wrapped block, prefix two spaces, longest line 84 = longest unchanged | 147-151 | PASS |
| 11 | I-2 | 3.4 replace-prose | 274 | PASS |
| 12 | I-2 | 3.4 Rust new line | 285 | PASS |
| 13 | I-2 | 4.1 wrapped block, prefix `> `, 88 columns | 376-379 | PASS |
| 14 | I-2 | R1 expected choice line | 500 | PASS |
| 15 | I-2 | rule A | 639 | PASS |
| P1 | I-1 RED | paragraph, lines 521-531 | | PASS: byte-identical to report lines 89-99, plus the brief's header and its one trailing sentence |
| P2 | I-2 RED | paragraph, lines 533-538 | | PASS: byte-identical to report lines 160-165, plus the brief's header and its one trailing sentence |

Other fold edits checked against `briefs/w14-stage2-fixed-shape-fix-fold-r1.md`:
- Build impact item 6 matches the brief.
- The section 9 sentence matches the brief.
- The FOLLOWUPS entry matches the brief, plus a `Tier` line copied from the sibling entry.
- `~~~` fences: 110 before and 110 after, even.
- `git diff --check`: clean.

## Check 2: advice lens, executed

For each case the command the text leads to is given, then its output, then whether it is the intended refuge.

1. **One-shape card, owner, epoch 1 (`A1`).**
   - Choice line on `mr-new`: "...FIXED keeps epoch 1, slot 0, this run's shape (...give `mr address` this run's `--shape` on this card; without it, `mr address` gives shape 0; on a live card that replaces...) and the same spending policy...".
   - Step (1) and (4) reruns carry no `--shape`.
   - The text leads to `mr address CARD --epoch 1 --slot 0 --index 0 ...` with no `--shape`, which is shape 0, the only shape. That is the intended refuge.
   - At the tip of the test (1,312,560) the address refuses on the deadline (exit 1). The deadline line (A2, A2n, A2m) reads "check that this run's `--shape` (shape 0 without it) is the source member's shape...", which is true for shape 0. `--accept-deadline` then retries the same member.
   - The step (3) DESTINATION text is R2's expected text exactly (checked as a substring). `.; the wallet` is absent from all new outputs (0) and present 5 times on base.
2. **R1 two-shape card, shape-1 owner, tip 1.1M (`B1`).**
   - The member line is `shape 1 (id b24ac52a)`. The choice line equals R1's expected `choice_line(0, 0)` byte for byte. Reruns carry `--shape 1`.
   - With `--shape 1`, the text leads to `address (receive, index 0, shape 1 (id b24ac52a)): tb1qzp3htpmp8feyyd898rtn2d8erhjjg9vq9f3p5mqkxhn4ulwr4umsgp2h39`. The change address is `tb1q4qv4hm76ehtkqpdc3v76lvnsegly08fcsytcff24wntww46qw2mszs2emg`. Both equal R1's expected values. This is the intended refuge.
   - Without `--shape`, `mr address` gives shape 0: `tb1qu6m7mz9r...ch8k` (change `tb1qflshlery...6l6y`), equal to R1's values. The text says exactly this, so it is not a silent error.
   - The unknown holder (`B3u`) gets the same line and the same reruns.
3. **R1 card at the deadline, tip 1,265,000 (`C1a`, `C1m`, `C2a`, `C2m`, `C3m`).**
   - Without `--shape`, `address` and `member --as descriptor` both exit 1 and stderr holds the new line. The `address` stdout shows the shape-0 member line but no `address (`. The `member` stdout is empty, so no member line exists on that reach. The new wording does not need one.
   - Following the check ("shape 0 without it" is not the source's shape 1) leads to `--shape 1`. Both commands then exit 0 with no consent, giving `tb1qzp3h...2h39` and `after(1280000)` descriptors. That is the intended refuge.
   - A shapeless `--accept-deadline` retry of `member` (`C3m`) gives shape 0 (`after(1260000)`). The check tells the holder not to do this.
   - On base, the same commands print the old line (`keep the intended epoch and policy; `, 1 occurrence). On `mr-new` the new line is present once and the old line is absent. The R3 expected line, with `CURRENT_COMMAND` substituted, appears on `mr-new` for the one-shape card (`A2`) and the two-shape card (`C1a`), and not on base.
4. **Retired source card, renumbering live card (the FIX doc's `retired_chain`).**
   - Owner run `member PARENT --card SUCC --shape 1 ...` (`D1`) prints the new choice line, equal to R1's expected `choice_line(0, 0)`. The member line is `shape 1 (id b24ac52a)`.
   - Following clause 3 ("the live card's shape that replaces this run's, whatever its number"): `export` and the create summary show the matching id on live shape 0. `mr address SUCC --card PARENT --shape 0 ... --kits-updated b5601993c819effb` gives `tb1qcasdwv05u9tq7fmw4cmxz7ycptuesth7rgaqfmqrugh7yg768n7snvcz4p`, with `H after height 1,280,000`. That is the intended refuge.
   - Live `--shape 1` (the retired run's number), with `--accept-deadline`, gives a different address, `tb1q4877ck8vpynhnmfmh0szw0r766tpwnn4kwkepel2ntk89aeue5esr3jmat`, with `H after height 1,260,000` and "key @1 alone spends now". That is the wrong refuge that I-2 describes; the new choice line steers away from it.
   - At tip 1,265,000 the live card with `--shape 1` refuses on the deadline (`D3live1`, exit 1) and the new deadline line is printed. Live `--shape 0` has no refusal.
   - On the retired card itself, `mr address PARENT --card SUCC --shape 1` refuses and names the successor (`D2ret`). It fails closed.
   - **Extra case.** A one-shape retired source whose live card has two shapes, where the replacing shape is live 1 (`E1`, `E2`). Clause 3 leads to `--shape 1`, giving `tb1q4877...` (id `c34ab4d0`, the source's id). A shapeless `mr address` would give the wrong live shape 0 (`tb1qcasdw...`, id `b24ac52a`). Literally followed, clause 3 gives the right refuge.

## Check 3: RED rows runnable

**I-1 case (`C1a`, `C1m`, `C2a`, `C2m`).**
- Step 1, `address` and `member` without `--shape`: both exit 1.
  - On base, stderr holds R3's old line and not the new one, so the fail-now claim holds.
  - On `mr-new`, stderr holds the new line.
  - Stdout has 0 `address (` and 0 `receive: `.
- Step 2, with `--shape 1`:
  - `address` exits 0 and prints exactly the stated line, `address (receive, index 0, shape 1 (id b24ac52a)): tb1qzp3htpmp8feyyd898rtn2d8erhjjg9vq9f3p5mqkxhn4ulwr4umsgp2h39`.
  - `member` exits 0 only with `--seat-check` (see I-1 below). It then prints 4 `after(1280000)` and the stated member line `member (0, 0): chain 2, keys at /2/* (receive) and /3/* (change); shape 1 (id b24ac52a)`.

**I-2 assertions.**
- Assertion 1: base `D1.err` holds the old choice line (1) and `mr-new` holds 0, so it fails on base as stated.
- Assertion 2: the existing shape-0 addresses are unchanged. The existing `check_mapped_live_destination` loop is not changed by the fold, and base and new stdout are identical on live shape 0.
- Assertion 3: live `--shape 1` gives a different address, as above.

## Findings

### I-1 [fold] The `member` command of the I-1 RED case fails as written in step 2

**Location.** Fold paragraph "Fold r1 (FIX review r1 I-1)", lines 521-531: item 1 prints `member … --epoch 0 --slot 0 --as descriptor`, and item 2 says "the same two commands with `--shape 1` ... each exit 0". The text is the r1 report's, verbatim. In the same paragraph `address` spells out `--seat-check SEATCHECK_1` and `member` does not.

**Failure.** The owner holds seat 1 by plate (`--seeds Q_A --keys PLATE_1`). A non-`--for-spend` `member` on a plate-filled seat needs `--seat-check`. Executed on both binaries:

```
member CARD --network signet --epoch 0 --slot 0 --shape 1 --height 1265000 --time 1930000000 --accept-tip --seeds Q_A --keys PLATE_1 --as descriptor
exit 1, stdout 0 bytes
mr: seat @1: filled by plate 1, but nothing on this card ties this key to this wallet: give the `--seat-check` value your kit notes give for set 91f9278f2c814052, seat @1 ...
```

With `--seat-check SEATCHECK_1` the same command exits 0 with the stated output. Step 1's `member` is unaffected, because the deadline refusal comes before the seat error. The existing `held_args` helper adds no seat check for `member`, so a builder who follows the paragraph gets a RED→GREEN case that never turns green. It is also a printed command that fails as printed, so it is not Minor.

**Exact fix.**
- In the fold paragraph, item 1, replace `` `member … --epoch 0 --slot 0 --as descriptor` `` with `` `member … --epoch 0 --slot 0 --as descriptor --seat-check SEATCHECK_1` ``.
- In item 2, after "The same two commands with `--shape 1`", insert " (the `member` command keeps its `--seat-check SEATCHECK_1`)".

### M-1 [fold] I-2 assertion 3 gives no argv, tip or expected address

**Location.** Fold paragraph "Fold r1 (FIX review r1 I-2)", item 3: "The live card at `--shape 1` (the retired run's number), in the same call, gives a different address."

**What is undecided.**
- "In the same call" is the caller (`check_mapped_live_destination`), not a command.
- A fresh `address` at the helper's tip (1,280,000) needs both `--accept-deadline` and `--kits-updated`, or it exits 1. Live shape 1's deadline (1,260,000) is past: the refusal is "already past".
- Executed values the assertion could pin:
  - live shape 1, receive: `tb1q4877ck8vpynhnmfmh0szw0r766tpwnn4kwkepel2ntk89aeue5esr3jmat`;
  - live shape 1, change: `tb1q2fwt4gjlqhjj9h5ejgn695y32ddu0zpz5re4k8av8gxr4eqfaqdq24gmed`;
  - against live shape 0, receive: `tb1qcasdwv05u9tq7fmw4cmxz7ycptuesth7rgaqfmqrugh7yg768n7snvcz4p`;
  - against live shape 0, change: `tb1qy522py5l9clctwm4c56srvjasfghqcldckgz5sn0gafawa0tmrgq9vxyhp`.

**Why Minor.**
- The tool fails closed: a wrong argv gives a red test with the refusal naming `--accept-deadline` and `--kits-updated`.
- No printed command fails.
- The path needs two unusual conditions: the builder writes a fresh call instead of reusing the loop's args, and the tip is at the shape-0 deadline.

### Nits

- N-1 [fold]. The trailing sentence "On `11b851a6` each command of step 1 exits 1 with R3's old line in stderr, so the assertion that stderr holds R3's new line fails." sits at the end of item 2's `member` bullet, but it describes step 1. This is the placement the brief prescribed.
- N-2 [fold]. Section 9 observation 1 keeps its old reasoning ("there is no member line above; the only shape cue there is the refusal's own `--shape 0` line ... left as decided") and then says the wording was replaced. It now reads as self-contradicting.
- N-3 [fold]. The new texts put single backticks around `--shape` inside code spans that already exist (lines 232, 274, 574, 577, 639, 641). Rendered markdown closes those spans early. The fold report noted this itself. The strings are byte-exact, so only the rendering is affected.

## Check 4: deferred minors in touched text

- **PR127 executed-review M-1** (retired-card page's ordinary branch gives no live-card epoch or shape for FIXED funds): improved. The retired owner and unknown runs now print the live-shape rule in the choice line, and the epoch and slot are already in it. The page text itself is unchanged. Not C or I.
- **FIX r1 M-1** (mixed card, epoch-less refuge at k ≥ 1): the fold does not touch the cause. The choice line still prints only with an epoch axis. Still Minor, documentation only. Not C or I.

## Ungraded design concerns

- **Clause 3 reading.** In the choice line, clause 3 ("on a live card that replaces a retired source card, give the live card's shape that replaces this run's") sits inside the parenthetical that opens "on a card of two or more shapes". Read literally and independently it gives the right refuge, including the one-shape retired source case above. A reader who attaches the whole parenthetical to the retired card's shape count would skip it, and clause 1's "on this card" can be misread as the card `mr address` runs on.
- **Dropped shapes.** For a shape the successor drops (create prints "dropped by this card: sweep its funds into a shape of this card"), no live shape replaces it. The new clause then names nothing. This is no worse than before, and the successor kit's step 3 covers it.
