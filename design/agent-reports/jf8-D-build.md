# JF8-D build report (journeys round 8, code-only items spec PR 64 does not cover)

Implementer: JF8-D. Worktrees: `/scratch/code/shibboleth/mnemonic-refugium-jf8d`
(branch `jf8d`, base `9b0460ca`) and
`/scratch/code/shibboleth/tk-worktrees/jf8d` (base `6ad8c2b2`). Nothing pushed.

## Shas

| Repo | Commit | Sha |
|---|---|---|
| refugium | RED (rows only) | `c61e3fa5` |
| refugium | GREEN (code, re-pins, vector) | `ae3288e9` |
| refugium | docs (TRACE, errata E58 Part D, FOLLOWUPS) | `a6c79d32` |
| refugium | this report | (the commit that adds this file; `git log -1 -- design/agent-reports/jf8-D-build.md`) |
| toolkit | manual `45-mr.md` | `b950216a` |

## Gate and Core

- `mr-gate`, once, on `ae3288e9`: fmt 0, nextest 0 (3,247 run, 3,247 passed,
  31 skipped: the `#[ignore]`d Core rows), doctest 0, clippy 0, rustdoc 0,
  vendor 0. Before the box-the-field fix clippy failed (`result_large_err`:
  `SeedPlateDisagree` at 154 bytes); fixed, re-gated.
- TRACE exact-name count, `-E 'test(/(^|::)jf8_d_r8_/)'`: 21 run, 21 passed
  (TRACE: 21 rows).
- Core rows, `scripts/regtest-spend/run.sh` with bitcoind 31.1: 31 run, 31 passed, 0 skipped (2 slow).
- Toolkit `make lint` from `docs/manual` with the given binaries: exit 0.
- Vectors: `mr vectors --out DIR` and `diff -r` against
  `crates/mr-codec/tests/vectors`: one file differs,
  `m10a_refuse_record_in_export.json` (its `refusal` is the new
  `RecordNotAKey` text); re-pinned, then identical.

## Item table

Source: `design/agent-reports/journeys-r8/FIXLIST-r8.md` (R8-1 to R8-30; the
Nits are R8-20 to R8-30) against `spec-pr64-build-impact.md` items (1) to
(16). "Covered" = not mine.

| Item | Disposition |
|---|---|
| R8-1, R8-11, R8-13 | not mine (Part A, Part B; R8-11 also PR 64 (7), (16)) |
| R8-2 | covered, PR 64 (2), (11) |
| R8-4 | covered, PR 64 (3) |
| R8-5 | covered, PR 64 (4) |
| R8-6 | covered, PR 64 (5) |
| R8-7 | covered, PR 64 (6) |
| R8-12 | covered, PR 64 (8) |
| R8-14, R8-15 | covered, PR 64 (14) |
| R8-19 | covered, PR 64 (10) |
| **R8-3** | built: the `--for-spend` recipe keeps the run's `--seat-check` values |
| **R8-8** | built: record refusal names `member`/`address`, compare clause on the offer, `--privacy-preserving` on a no-fingerprints card, "drop record k" when a given seed fills the seat (new `RecordSeedFills`) |
| **R8-9** | built: `verify --seat-lines` names a wrong letter when a given seed has the line's fingerprint and derives its xpub (new `SeatLineWrongLetter`) |
| **R8-10** | built: a given hot parent whose child's fingerprint is not the card's leads the missing-seat refusal |
| **R8-16** | built: `--hot-on` compromised / no hot seat refused before any passphrase prompt. (PR 64 (12)(b) is J6 section 4's own-card question, a different item.) |
| **R8-17** | built: `--keys-file` groups of 1 or 2 characters per line |
| **R8-18** | built: a message naming the flag (`--seat-check` extra values in any verb, any repeatable one-value flag via clap's grammar), not `num_args(1..)` |
| **R8-20** | built: fingerprint parenthesis appended to the spec's seed/plate text |
| **R8-21** | built: "confirmed by seed 2 (plate 2 agrees)" |
| **R8-22** | built: duplicate key refused on a keyed card |
| **R8-23** | built: `--for-spend` names its own run with `--as policy` |
| **R8-24** | built: `--for-spend` open refusal adds the `--open-slot` line |
| **R8-25** | built: `RecordNotAKey`'s 499' note names seat and path, no "(§3)". (PR 64 (15) cites `pre_release_tail`, the set-aside tail, already built; `off_seat_note` was unchanged at the base.) |
| **R8-26** | built: the typed clause names records and "not the number the line leads with". (The sheet's `00000000` half was already built by PR 63 (3), Part B.) |
| **R8-27** | built: `--seat-lines` and `--keys-file` placeholders. (PR 64's new placeholders for R7-11's list are JF8-C's.) |
| **R8-29** | built: chunk clause on the checksum, length and `repair` refusals |
| **R8-28** | **spec choice, not built**: accepting spaces and trimming in a `--seat-check` value widens a grammar §7 pins ("exactly 32 hex digits ... eight groups of four, or with no `-`"; any other value a usage error) |
| **R8-30** | **spec choice, not built**: folding the per-slot hot lines changes text §5c and §6 pin per slot ("at slot s ...", "for each such row") |

## Spec choices and safer choices recorded

Spec choices (listed, not decided): R8-28, R8-30 (above). Also left for the
spec thread: R8-9's addition to `NOFP_LETTER_NOTE` (a spec-pinned kit note);
R8-8's other offer (take a record that equals a given seed's key as a
confirmation in `export` and `member --for-spend`).

Where the fix list offered a choice I took the safer one:
R8-8 refuse and say "drop record k" (no change to what the verbs take);
R8-18 a message, not `num_args(1..)` (no grammar change to every such flag);
R8-23 name the run with the flag added, not print a policy number;
R8-9, R8-10, R8-20 keep the spec's refusal text and exit code and add the
specific fact (the refusal still refuses); R8-22 refuse a duplicate (as the
fix list expects, and as every other card already does).

The new texts are not in the spec; E58 "Part D: spec-thread items" lists them.

## RED evidence

RED commit `c61e3fa5` holds the 21 rows and no code. Run against the base
before any code change: 20 of 21 failed, each on its own item (the old text,
the old exit, or the old refusal order; for example R8-3 "a recipe command
without the run's value: mr member ... > import.json", R8-22 exit 0 where 1
is wanted, R8-17 "this value looks like seed words (1 word)", R8-10 "no seed
and no plate given"). The 21st,
`jf8_d_r8_16_hot_on_a_compromised_card_is_refused_before_the_prompt`, passed
until its fixture gave the parent seed a `--passphrase` (the thing that makes
`create` ask); then it failed on the prompt coming before the refusal
("seed A, the hot child's parent, fills no seat ... type it again:" then the
history refusal). Two fixture errors were corrected before RED was committed
(R8-27's `--seat-lines` call took a card; R8-24's hand-out run had no seeds).
The follow-the-advice assertions in the R8-9, R8-10, R8-23, R8-26 and R8-27
rows were added at GREEN.

## Advice texts followed literally

Each text I added or changed that tells the user to run something, run as
printed:

- R8-3, the recipe steps: `member ... --for-spend ... --seat-check` run; step
  (1) of the recipe, run as printed with `GIVEN_SEED_1` filled in, prints
  "seat @1: filled by plate 1, tied by `--seat-check`" (by hand, and 2 of the
  2 printed `mr member` commands carry the value in the row).
- R8-8 offer on a no-fingerprints card: the printed `mk encode --xpub ...
  --privacy-preserving --origin-path "m/270028'/1'/1'" --policy-id-stub
  0aeaa2ea` run under mk 0.13.0 (`sh -c`) gave a plate that `mr verify` seats
  ("seat @1: filled by plate 1"); "drop record 1": `export` without the record
  exits 0 (row and by hand).
- R8-9: the unaltered line (what the re-minted card gives) passes `verify
  --seat-lines` (row). The wrong-letter line is a test fixture made by editing
  the letter of a real line, not a card minted with a wrong `--seat-map`.
- R8-10: the hot child's own words in `--seeds` fill the seat, exit 0 (row).
- R8-18: `--seat-check` written before each value passes (row).
- R8-23: the same run with `--as policy` prints "policy key @..." (row).
- R8-24: the same run with `--open-slot` exits 0 (row).
- R8-26: each record bound by its typed number mints the same card; bound by
  the leading stored number it is refused (row).
- R8-27: a file named in place of the placeholder reads (row).
- R8-25 and R8-29 give pointers, not commands; R8-25's new text points at `mr
  create`'s kit line and the typed `mk encode` offer, followed above for R8-8.

## Not done

- R8-28 and R8-30 (spec choices).
- R8-9's `NOFP_LETTER_NOTE` addition; R8-8's "accept as confirmation".
- No whole-diff review dispatched (the controller's gate).
- The toolkit manual lists the changed texts in `45-mr.md`; the manual's
  walkthrough pages were not otherwise touched.
- Merge notes for JF8-C: `crates/mr-cli/tests/all.rs` (one new `jf8_d_items`
  line), the TRACE JF8 row and Total, and E58 Part D are the likely conflict
  places; the code overlaps are `seating.rs`, `error.rs` (`seat_missing_text`,
  `SeedPlateDisagree`), `kits.rs` `REMINT_TYPED_KEYS`, `member.rs` and
  `create.rs`'s early `--hot-on` call.
