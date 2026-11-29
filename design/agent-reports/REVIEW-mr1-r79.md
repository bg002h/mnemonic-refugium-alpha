# REVIEW-mr1-r79: build erratum E49 fold (M14, §7a on regtest Core)

**Scope.** The working tree against `e0fad4c` (PR 20's head), via
`git diff -- design/SPEC_refugium_mr1.md`: 89 '+' lines and 10 '-'
lines. Only E49 is touched.

**Sources checked against:**
- the build branch head `45ae7a2`;
- errata E49 in `design/SPEC_ERRATA_mr_v0_1.md`, and build FOLLOWUPS
  `mr-spec-errata-e49`;
- in `crates/mr-cli/src/decode.rs`: `fingerprints_line` and where it is
  called;
- in `crates/mr-codec/src/handout.rs`: L566–578;
- `crates/mr-cli/tests/m14_regtest.rs`: `m14_regtest_core_split_chain`
  and `m14_regtest_i1_lockup_window_longest_lead`;
- `crates/mr-cli/tests/m11_address.rs` L231;
- `scripts/regtest-spend/README.md` and `run.sh`.

**External facts.** I fetched these from `raw.githubusercontent.com/bitcoin/bitcoin`:
- the release notes for 24.0.1, 25.0, 26.0, 27.0, 28.0, 29.0 and 30.0;
- `src/script/descriptor.cpp` at tags `v25.0`, `v27.0`, `v28.0` and
  `v29.0`;
- `src/wallet/rpc/backup.cpp` at `v29.0`.

I also used the Optech newsletter of 2024-09-06 and the
`bitcoin/bitcoin#22838` page.

The fold report is `design/agent-reports/FOLD-e49.md`.

**Counts: 0 Critical / 0 Important / 1 Minor / 3 Nit.**

## Verified

### (a) `decode` prints the seat fingerprints
- The text matches `fingerprints_line` word for word:
  - "seat fingerprints (the Fingerprints TLV): @0 <8 hex>, …"
  - "@i none"
  - "@i none (00000000)"
  - "seat fingerprints: none (the card has no Fingerprints TLV)"
- The build prints it directly after the seat-map line (`decode.rs:61–62`)
  and counts seats by stored seat (`card.seat_letters.len()`), as the
  spec says.
- The display shows the bytes and labels them "none". This agrees with
  §2's ruling (2) as scoped (a display, not a test) and with the Q38
  ruling.
- The edit to the §7a lost-device recipe ("which `mr decode` prints") is
  consistent.
- Build impact (1) is accurate: the tests named exist.

### (b) The rerun at the longest lead (§7a step (2))
- It matches E49 (2) and the driver: the refusal's L', else the lead
  achieved rounded down to whole 365.25-day days, else the horizon.
- The statement "e_hi lies 180 days past the horizon" restates the
  build's reading.
- The test exists. See m-1 for the one sentence that over-reaches.

### (c) "This slot ends within the heir's scan" (§7 `current`)
- It matches E49 (3): `shift:-196`, M = 30 days, and M = 11 years in the
  test.
- The condition is unchanged.
- It is consistent with §7a step (1)'s "has ended" test, which already
  covers this refusal.

### (d) Core multipath (§7a "Rehearse", §9 Q4)
- **Core 25.0's error text.** "A function is needed within P2WSH" is
  Core 25.0's own text (`descriptor.cpp:1547` at `v25.0`), and the
  build's test asserts it.
- **v29.0 is the first release with multipath.** This is confirmed from
  source:
  - `descriptor.cpp` at `v27.0` and `v28.0` has no multipath parsing.
  - At `v29.0` it has `ParseKeyPath(…, allow_multipath)`.
  - At `v29.0`, miniscript `KeyParser` expands multipath keys
    (`num_multipath`).
  - `backup.cpp` at `v29.0` splits a two-path import into receive and
    change, the second marked internal. It refuses `internal` set
    together with a multipath descriptor.
  - Optech #319 (2024-09-06) reports #22838 as merged, after the v28
    feature freeze.
  - The release notes for 26.0 to 30.0 have no multipath entry, which
    confirms the fold's check.
  - md's table ("24.2–28.4 refusing") agrees with the source.

  The build's "from 29.0" is therefore correct, and calling it the
  build's reading is accurate (see n-3).
- **What the spec claims.** It claims descriptor import only, not
  signers, and §9 Q4 and Q5 stay open. The test's assertions are exactly
  that: `getdescriptorinfo` succeeds, and `importdescriptors` gives two
  descriptors that derive the split-chain addresses.

### (e) The `address` migrating line
- The build still prints "keeps {k}' path locked or `off`"
  (`handout.rs:578`, `m11_address.rs:231`), so Build impact (4)
  ("differs; the build must change, the toolkit manual in lockstep") is
  accurate.
- The new text matches the line's first clause and §7a's "keeps that
  path locked or `off`".
- No other spec occurrence of the old wording remains outside the status
  quote.

### (f) Core versions for `wsh()` miniscript
- Both quotes are exact substrings of the release notes:
  - 24.0.1: "You can import Miniscript descriptors for P2WSH in a
    watchonly wallet to track coins, but you can't spend from them…
    (#24148)".
  - 25.0: "Descriptor wallets can now spend coins sent to P2WSH
    Miniscript descriptors. (#24149)".
- "24.0.1" is right, since 24.0 was never released.
- The block-filter rescan is also a 25.0 note.
- Build impact (5) is accurate: the README and `run.sh` say v25 is the
  minimum for spending.

### (g) Help text, status and '-' lines
- (g) is help text only, with no spec change. That is correct.
- The status block and Build impact (1)–(6) agree with the build at
  `45ae7a2`.
- Every '-' line was read (10). Each is an insertion point or a line
  split with its words kept. The one intended text change is
  "<keys>' path" becoming "the path of <keys>". No requirement or vector
  was lost, and no added line is over 83 columns.

## Minor

### m-1. §7a step (2) presents a test fixture as a consequence

**Where.** §7a step (2), L10919–10921: "The lead-achieved case arises on
a row whose `after()`s move earlier, so on a marked row with its
open-consent bit, which keeps S' = S."

**Problem.** The "so" turns a choice the build made for its test into a
claim about all rows. `m14_regtest_i1_lockup_window_longest_lead` marks
its rows with the consent bit by choice ("so S' = S however early their
heir opens"). Nothing in the spec derives that every row reaching this
case is such a marked row. An unmarked row whose `after()`s move earlier
is often found open, and its open refusal comes first (S' = 0). The text
also reads as if marked rows were the ones that keep S' = S. In fact
every non-open row does (L10880–10887, and L10928 "every other refusal
keeps S' = S").

**Fix.** Replace the sentence with: "The lead-achieved case arises on a
row whose `after()`s move earlier; an unmarked such row is usually found
open first (its open refusal, below), so in practice it is a marked row
with its open-consent bit (the build's run)."

## Nit

### n-1. The status and "Rehearse" credit a Core 25.0 run that used a fork

**Where.** The status line "regtest Core v31.1.0, v30.99 and v25.0" and
§7a "Rehearse" ("Core v25.0 refuses the spelling").

**Problem.** E49 and the build's README say the 25.0 run was Bitcoin
Satellite v0.2.4, a Core v25.0 fork. §9 Q4 and SPENDTEST already set the
precedent of writing "Core 25.0", but this fact is cited for Core
behaviour.

**Fix.** Write "v25.0 (as Bitcoin Satellite v0.2.4)" once, in the
status line.

### n-2. The `export` prerequisites parenthetical now reads awkwardly

**Where.** L10666–10669: "…as run in §9 Q4; Core's release notes: …,
#24149; and for the fast block-filter rescan…".

**Problem.** The inserted citations separate "v25 or later … and for
the fast block-filter rescan" from its verb. The rescan clause now reads
as part of the release-note list.

**Fix.** Move the citations to the end: "(v25 or later to spend from
it, as run in §9 Q4, and for the fast block-filter rescan the repeated
passes rely on, r25 N1; Core's release notes: 24.0.1's …, #24148, and
25.0's …, #24149)".

### n-3. "From 29.0" can now be stated as a source fact

**Where.** §7a "Rehearse" (L11204–11206), status (d).

**Problem.** "From 29.0" is written as the build's reading. It can be
checked in Core's source: multipath parsing (including in miniscript)
and the split `importdescriptors` first appear at tag `v29.0`, and
`descriptor.cpp` at `v28.0` has neither. The current wording is not
wrong, only weaker than it needs to be.

**Fix (optional).** "…by its reading, which Core's source bears out
(multipath parsing and the split import first appear at tag v29.0; the
release notes do not mention it), but only 30.99 and 31.1 were run."
