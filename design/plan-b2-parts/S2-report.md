# S2 report: item 4 (AT4's `--seeds` and passphrase clauses)

Branch `sec/b2-s2` (local), on `b37ba612`: `80137c8a` s2: tests,
`193c7894` s2: TRACE and lint lists, then this report. Measured with
toolchain 1.85.0, `CARGO_TARGET_DIR=/scratch/cache/batch2-sec-2-target`,
`MR_REQUIRE_TOOLS=1`. Logs: `/scratch/cache/batch2-sec-2-gate/`.

r3 I-1's PPC RED measured **as stated**: `--seeds ""` (KIT_SEEDS empty,
the flag kept) gives exit 1, and stderr's `mr:` line is exactly "mr: seed 1
is empty: a stray comma? remove it, or give the seed's words" (pinned with
`assert_eq!`). The plan-owned edit stands.

## (a) Rows and changed tests

| row | file | new/changed | (R)/(P) | RED at D (first failing assertion) | mutation | runs lint verdict |
|---|---|---|---|---|---|---|
| `p13s_at4_text` | `crates/mr-cli/tests/p13s_items.rs` | new | (R) | `assert_eq!` "A's AT4 line": today's line, not §5d's new text (p13s_items.rs:421) | S2.M1, S2.M3, S2.M4, S2.M5 | runs a printed command (owed line dropped) |
| `p13s_at4_seedless_runs` | same | new | (R) | `holds(line, "leaving `--seeds \"KIT_SEEDS\"` out when KIT_SEEDS is empty (this kit holds no seed, or only seeds with a passphrase, below)")` on AHE's AT4 line | S2.M3 | runs a printed command (owed line dropped) |
| `p13s_at4_passphrase_runs` | same | new | (R) | `holds(COA's AT4 line, "are @0 and @2")` | S2.M1, S2.M3, S2.M4 (a run: SH's step (1) exits 1 without `--card`), S2.M5 | runs a printed command (owed line dropped) |
| `p13s_at4_passphrase_unchecked_runs` | same | new | (R) | `holds(COnA's AT4 line, "where a record's passphrase is checked, are none;")` | S2.M2 | runs a printed command (owed line dropped) |
| `fj1_add_at4_runs` | `crates/mr-cli/tests/fj1_add.rs` | changed (r3 I-2) | — | passes at D by design: D's line holds no "HOT_RECORD" on shape 0 | S2.M6 (fails at a run of the AT4 command: "exit, in: …"); at C without the edit it fails (`lacks(&l0, "HOT_RECORD")`: "\"HOT_RECORD\" found") | — |
| `fj1_add_hot_parent_seat_unused` | same | changed (r3 I-2) | — | passes at D by design (same reason) | S2.M6 (`lacks(…, "\"HOT_RECORD\" ")` fails); at C without the edit it fails the same way | — |

Mutations, each one line of C's src, applied, the four rows run, reverted
(`git status --short crates/*/src` empty after each):
- S2.M1: `crates/mr-codec/src/chain_text.rs:216`: `format!("@{i}")` -> `format!("{i}")`; kills `p13s_at4_text`, `p13s_at4_passphrase_runs`.
- S2.M2: `crates/mr-codec/src/chain_text.rs:214`: `"none".to_owned()` -> `"no seat".to_owned()`; kills `p13s_at4_passphrase_unchecked_runs`.
- S2.M3: `crates/mr-codec/src/chain_text.rs:221`: `out when KIT_SEEDS is empty` -> `out when no seed is given`; kills `p13s_at4_text`, `p13s_at4_seedless_runs`, `p13s_at4_passphrase_runs`.
- S2.M4: `crates/mr-codec/src/chain_text.rs:221`: `` --network {net} {chain}` with this `` -> `` --network {net}` with this ``; kills `p13s_at4_text`, `p13s_at4_passphrase_runs` (at SH's step (1), a run).
- S2.M5: `crates/mr-codec/src/app/create/chainrun.rs:1836`: `f != bitcoin` -> `f == bitcoin`; kills `p13s_at4_text`, `p13s_at4_passphrase_runs`.
- S2.M6: `crates/mr-codec/src/chain_text.rs:209`: `None => ("", "", String::new()),` -> `None => ("\"HOT_RECORD\" ", "", String::new()),`; kills `fj1_add_at4_runs`, `fj1_add_hot_parent_seat_unused` (measured on those two alone).

`fj1_add_at4_text` and `fj1_succ_at4_at5` (their `fp_seats` argument added
in D) were left as they are: they take the expected line from
`chain_text::at4`, so they pass at D and at C by design.

## (b) STOPs

None. Every program text the rows pin matched the spec's text.

## (c) TRACE cell changes

- `p13s_at4_passphrase_runs`, Rule cell, CO2's RED: "(its stdout "no seat
  check printed: seat @1 has no key in this run, and a seat check covers
  every seat's key")" -> "(its stderr "no seat check printed: …")".
  Measured: that line is on stderr (stdout ends at "record 1 → seat @0");
  the test pins stderr. `batch-2-spec-r2.md` and `batch-2-spec-probe-a.md`
  already show it on stderr.

## (d) Added rows

None. Every input, order and disagreeing leg of item 4's rule has a leg:
the fingerprint guard (RB′, child 24/4), the seedless kit (AHE; PPC), the
"none" form (COnA), the one-, two- and three-seat <FP_SEATS> forms, the
shapes with and without the hot seat (HNQ1 1 and 0), and the stop where no
fingerprint is declared.

## (e) Candidate `B2-PLAN-OPEN`s

None.

Two notes for the plan (no choice of what a holder sees; both are test
structure):
- TRACE's **File** paragraph says `jf8_runprint.rs`' `kit_plates` is made
  `pub(crate)` and used, not copied. It takes a `&Output` and runs `mk`,
  while these fixtures are `Made`s. S2 instead adds `s2_kit_plates(&Made,
  name, new_to_set, rec_of)`, which reads the same "kit mk1 plate for seat"
  lines (and, for Erin at AHE, the "if new to this set" lines, XPUB filled
  from C1r0 and F2r0) and mints in process with `fj1_common::plate_of`. No
  other file was touched.
- Step (1)'s head is checked as a prefix: "verify: passed, but seat @0 is
  only filled: " (CO, OH, EX) and "verify: passed, but seats @0, @1 " (CO2)
  or "… seats @0, @2 " (SH, PPC, HNQ1, HNQC1), as TRACE gives them.

## (f) Deferred minors that name these rows or texts

- `mr-fold-j1-spec-r2-deferred-minors` **N-2** (`--seeds "KIT_SEEDS"`
  wraps several values in one pair of quotes): **stays Minor.** Measured
  at C: CO's AT4 at Alice's kit with `--seeds "<C> <F>"` as one value gives
  exit 1, "mr: seed 1: these words are not a valid BIP-39 phrase in any
  wordlist: 48 words, and a BIP-39 phrase has 12, 15, 18, 21 or 24". It
  fails closed, and the gloss "one quoted value each" gives the right
  reading. r3 I-1 did not change this text.
- `mr-fold-j1-spec-r4-deferred-minors` **r4 M-3** (KIT_SEEDS holding a seed
  the successor replaced): **stays Minor, and its text is stale.** Measured
  at C on S's shape-0 AT4 at Alice's kit with F (replaced at @2) added to
  `--seeds`: exit 0, "warning: seed 2 (letter F, fp c022b94b) fills no seat
  of this card: not checked here; verify it with its own card", and the
  same address as without F (`tb1qkh2aku5pyuzjrluugv8qeuna2lmk6mkryvwggtrq2ag0fnr0g4dspr46ru`).
  It is no longer refused (`SeedFillsNoSeat`), and the address is still right.
- `mr-batch-2-spec-r3-deferred-minors` M-1 (verify's caveat) is built
  as the plan's dispositions say: the rows check a line *beginning*
  "verify: passed". M-3 (the stop where there are no fingerprints) is built
  as written in `p13s_at4_passphrase_unchecked_runs`. M-2 (a seat that no
  shape uses) has no leg. All three stay Minor and stay parked for
  mr-batch-3. A related measurement: HNQ1's shape-0 line prints no
  "HOT_RECORD", yet the clause needs the hot seat's record there. Without
  it, step (1) exits 1, "mr: seat @2, letter N: no seed and no plate
  given: the hot seat is child 24/3 of seed B: …". That refusal fails
  closed, and TRACE already lists it as a RED.

## (g) Commands and results

- At C (HEAD src): `cargo nextest run --locked -p mr-cli -E 'test(/^fj1_add::/) | test(/(^|::)p13s_at4_/) | test(/(^|::)fj1_succ_at4_at5$/)'`: "40 tests run: 40 passed". Of those, the 35 `fj1_add` tests all pass with the r3 I-2 edit, and the four rows pass.
- At D (`git checkout 53b68195 -- crates/mr-codec/src crates/mr-cli/src`): the four rows, `fj1_add_at4_runs`, `fj1_add_hot_parent_seat_unused`, `fj1_add_at4_text` and `fj1_succ_at4_at5` gave "8 tests run: 4 passed, 4 failed". The four failures are the four rows (first assertions in (a)). The four passes are the two r3 I-2 tests and the two library-computed tests, as (a) says. Afterwards `git checkout HEAD -- crates/mr-codec/src crates/mr-cli/src` was run, and `git status --short crates/*/src` printed nothing.
- At C with `fj1_add.rs` unedited: `fj1_add_at4_runs` and `fj1_add_hot_parent_seat_unused` gave "2 tests run: 0 passed, 2 failed" ("\"HOT_RECORD\" found in: …").
- `python3 -I scripts/trace-runs-check.py`: exit 0, "796 printed-command rows (listed "printed"): 170 run a printed command, 600 run nothing printed, 26 name a test not found; 626 misses: 0 new, 626 allowlisted; 0 stale allowlist entries; …; 0 unparsed".
- `python3 -I scripts/trace-quote-check.py`: exit 0, "4254 rows with a Quote column: 3631 quote spec text, 623 cite none; 191 rows with a quote the spec does not hold (193 pieces: 0 new, 193 allowlisted); 0 stale allowlist entries; 0 unparsed".
- `cargo fmt --check`: exit 0. `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
