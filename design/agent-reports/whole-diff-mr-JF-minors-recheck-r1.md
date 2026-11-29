# Whole-diff re-check r1: the fold of the remaining Minors and Nits (JF)

Branch `claude/project-thread-o0042a`, HEAD `49b474c`. Scope: RED `1b4567d`,
GREEN `b5d98a8`, docs `49b474c`, toolkit `09fce41` (`45-mr.md`). Spec
`design/SPEC_refugium_mr1.md` normative. Source untouched; nothing committed.

## Verdict: GREEN

0 Critical, 0 Important, 0 Minor, 5 Nit. Every finding of the three source
reports is fixed. I found no regression.

## Gate (one run)

`cargo test --locked --workspace --no-fail-fast` at HEAD, captured once to a
file: **1,828 passed, 0 failed, 30 ignored** (102 result lines), the same
count TRACE records. nextest is not installed on this host, so I used
`cargo test`. fish and zsh are not installed; only `sh` (dash) and `bash` ran.

## Per finding: fixed? regression?

| Finding | Fixed | Regression | Evidence |
|---|---|---|---|
| 3-5 r4-M-1 (calls note) | yes | none found | `CALLS_AS_SCRIPT` names `grep '^printf ' FILE > calls.sh` and "do not run the heir file itself". The row's `want` comes from `call_lines` (prefix `CALL_FEED`), a different predicate from the printed `^printf `, so the row is not circular. It runs the printed grep through every installed shell on a real `--heir-file --history` file and on saved stdout. The heir file is joined with `\n` only. The single-quoted pattern is one literal word in POSIX shells and, per fish's quoting rules, in fish. `fish calls.sh` is plain script execution. |
| 3-5 r4-M-2, test half | yes | none | `MR_REQUIRE_SHELLS` is checked by `jf4_shells_required_by_env`, which hits both panic paths (missing required shell; name that is no row shell). The CI half is deliberately untouched: `.github`, `scripts` and `ci` are absent from the diff. FOLLOWUPS `mr-ci-shells-fish-zsh` is open. |
| 3-5 r4-N-1 | yes | none | Toolkit `45-mr.md:1008` says "usually takes it whole". The source comment (`export.rs:199`) agrees. |
| 3-5 r4-N-2 | yes | none | `pick_shells` skips only on `ErrorKind::NotFound`. Other spawn errors and a non-zero `-c true` panic. `false` stands in for a broken shell in `jf4_shells_skip_only_not_found`; both branches are exercised. |
| 9-10-11 r2-M-1 | yes | none found | `check_card_network_while` refuses every card first when `!given && Main && provisional`. See "NetworkNotGiven sweep" below. |
| 9-10-11 r2-N-1 | yes | none | `jf10_check_card_network_cases` calls the library check on a path-convention card and an explicit coin-0 card. |
| 9-10-11 r2-N-2 | yes (pin) | none | `jf9_export_card_after_try_seatings_k`. See rc-N-4 for how tight its refusal leg is. |
| 9-10-11 r2-N-3 | yes | none | `deadline_lines` prints `--network {net}` always. `main` is unreachable under D7. |
| 12-15-16 r2-M-1 | yes | none | `--keys MK1_PLATES` in `uprun.rs`. `jf9_printed_commands_capital_placeholders` now covers `upgrade`'s unkeyed sweep. `m13b_fold_sweep_exact_commands` still executes step (1) and step (3) with plates. |
| 12-15-16 r2-M-2 | yes | none | `swappable` requires one path, the same declared fingerprint, and neither seat md1-keyed. `rebindable` asks it of every moved seat, so every seat of the permutation is covered, since a permutation moves both ends of each move. |
| 12-15-16 r2-N-1 | yes | none found | See "heir_run lead" below. |
| 12-15-16 r2-N-2 | yes | none | `any_swappable` gates the bindings hint past 6 seats; `(None,_) if searched \|\| !bindings` gives `NEW_ACCOUNT`. The pin row keeps the hint on the shared-path shape; the changed row loses it on per-seat paths with fingerprints. |
| 12-15-16 r2-N-3 | partly, see rc-N-3 | none | `GIVEN_SEED_n` is used in stems and `SEED_B` stays for letters. `--seeds THESE_SEEDS --keys RECORDS_OR_PLATES` and `--keys THEIR_KIT_PLATES` are in. The remedy-fragment conversions are in, with the gaps in rc-N-3. |
| 12-15-16 r2-N-4 | yes | none | Stems print `--network {network}`. The snapshot and `jf9_export_stems_network_given_seeds` pin it. |
| 12-15-16 r2-N-5 | yes | none | E51 item 16 "Reading" carries "superseded by review r1-M-3 / r1-N-4" markers. Item 10's first bullet points to the new section. |

### NetworkNotGiven sweep

- `read_card` is the only call site of the check. Its callers are `decode`,
  `verify`, `member`, `address`, `current` and `export`. `units`, `repair` and
  `create`'s `--sibling` use `read_card_any_network` or `decode_strings` and are
  not refused.
- **m14 Core rows.** Every `mr` call in `m14_regtest.rs` goes through
  `m14_common::mr_rt`, which appends `--network regtest`. `RtCard::run` and
  `m14_decode_seat_fingerprints` do the same. The only direct `Command` is the
  `sh` that runs a printed `bitcoin-cli` call, not `mr`. No Core row
  omits `--network`, and the `scripts/regtest-spend` and `ci` scripts invoke no
  `mr`. These rows are `#[ignore]`d and could not be run here; this is a
  reading result.
- **Printed commands.** All carry `--network`: `repair` (`{net}`),
  `sibling.rs`, `policy.rs`, `kits.rs`, `guard.rs`, `seating.rs`, the `uprun`
  sweep and the export stem. `mr export SAME_ARGUMENTS ...` inherits the user's
  `--network`, which is now mandatory anyway.
- **Full suite.** 0 failures, so no existing row omits it.
- **Manual.** The synopses and the worked example (`mr export ... --network
  testnet`) are fine. Two illustrative prose commands are not (rc-N-1).

### heir_run lead

The floor is `max(lead, 2,017 blocks)` and `max(lead, 2,016 x 660 + 1 s)`,
falling back to the lead given when no epoch is receivable at the floor.
`within_threshold` is `<= 2,016 x rate`, so a path whose opening is at least
the floor lead away is never "now", which gives the intended independence from
`--min-lead`.

- No co-signer can newly get the line. A co-signer of a k-of-n (k >= 2) is
  in the immediate quorum, which carries no lock. Slot 0 is "the whole
  template", so that quorum is present in every epoch, the later one the
  floor selects included.
- The floor can only move `e` later, which only moves absolute heir deadlines
  later and so away from "now". Relative `older` locks do not depend on `e`.
- Overflow and error paths use `.ok().flatten()` and fall back to `Ok(false)`,
  as before.
- The row covers the heir at leads 0, 10 and 30. Its "never" leg uses the
  owner's full seed set, not a bare co-signer (rc-N-5).

### rebindable

The md1-keyed rule is correct and complete for permutations, as above. The hot
seat is treated like any other. `seat_keys` does let `--keys @h=` bind the hot
seat (`hot_key = given`), so the E51 sentence "a seat like any other here"
holds.

### Placeholder conversions

- A grep of backquoted spans shows no remaining `<...>` in a printed
  pasteable command that the E51 rule calls convertible, except the rc-N-3
  items.
- The names are consistent in role: `N`/`I`/`E` are numbers, `GIVEN_SEED_n`,
  `SEED_B`, `PLATE_n`, `MK1_PLATES`, `THEIR_KIT_PLATES` are values.
- The new library row asserts over six texts. The `create` and `uprun` `@j=KEY`
  and `--accept-12-word N` conversions are pinned only through the changed
  exact-text rows, which is enough.

### New rows not vacuous; changed rows not weakened

- `jf4_export_note_grep_extracts_calls`: `want` is non-empty and checked per
  shell; `ran >= 2`; the note is asserted to appear before the calls.
- `jf10_default_network_refuses_explicit_path_card`: asserts exit 1, the exact
  text, and empty stdout, for both a coin-0 and a coin-1 card, on `decode` and
  `address`.
- `jf16_upgrade_unsearched_seatings_said` was strengthened: it now has a `lacks`
  for the bindings hint, and the descriptor leg pins the full text.
- `jf10_card_coin_type_contradicts_network` moved the default leg to a refusal
  and kept the given-network warning legs.
- TRACE: every one of the 11 new row names exists in the source exactly once
  and appears in TRACE.

### CRLF

The heir file and stdout are `\n` only (`f.out.join("\n")` plus a final
`\n`). The test normalises `\r\n`; see rc-N-2 for the weak spot.

## Findings

### rc-N-1 (Nit): two manual prose commands omit `--network` and now refuse

`mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md:30` and `:35`.

Line 30 says `mr verify --keys mk1... mk1... mr1...` and `mr verify --seeds
ms1... --keys mk1... mr1...` "work". Line 35 shows `mr decode ... | head -1`.
With the new rule each is refused (exit 1) unless `--network` is given. The
lines illustrate argument order and pipe closing, so the harm is small, but
"work" is literally false now.

Fix: add `--network testnet` to the three illustrative commands.

### rc-N-2 (Nit): the grep row's comparison strips CR

`crates/mr-cli/tests/jf_items.rs`, the `got.lines()` comparison in
`jf4_export_note_grep_extracts_calls` (the `got` and `want` normalisation).

Rust's `lines()` drops a trailing `\r`, and the text is normalised first. A
future CRLF heir file would pass the row while the real `calls.sh` kept `\r`
at the end of the `importdescriptors` token.

Fix: compare `got` to the raw file bytes and assert `!calls.contains('\r')`.

### rc-N-3 (Nit): the remedy-fragment rule is not applied to three pasteable fragments

- `crates/mr-codec/src/error.rs:923` has `` `--try-seatings <K>` ``.
- `crates/mr-cli/src/create.rs:551` and `:558` have `` `--round <r>` ``.
- `crates/mr-codec/src/seeds.rs:1231` has `` `--seeds <plate> --seed-language <n>=... --accept-seed-language <n>` ``.
  Its doc comment says "*default*", and it is printed into a kit note.

E51 converts "a remedy's flag fragment when every placeholder is one value to
fill in" and lists the kept classes (grammar, seat variable, usage hints). None
of the three is in those classes: each is a single value. A user who pastes
one gets `<` read as a redirection.

Fix: convert them (`--try-seatings K`, `--round R`, `--seeds PLATE
--seed-language N=LANGUAGE --accept-seed-language N`), or add them to E51's
kept list with the reason (for example, the kit-note text is spec-quoted).

### rc-N-4 (Nit): the "x3" refusal leg is loose

`jf9_export_card_after_try_seatings_k`, last block.

It asserts only a non-zero exit and `lacks "seatings: "`. It passes if the run
fails for any reason, so a regression that treats `x3` as K would still be
caught only by the lack of the `seatings: ` line.

Fix: assert the refusal text for a non-card positional (the actual message
`mr` prints for it) and that the run produced no stdout.

### rc-N-5 (Nit): doc threshold figure and one untested co-signer leg

- `handout.rs` `heir_run`'s doc comment, and toolkit `45-mr.md:255`, say "(2,016
  blocks)". The code uses 2,017 blocks / 2,016 x 660 + 1 s, as E51 states.
- `jf15_member_forspend_heir_line_any_min_lead` checks the heir and the
  owner's full seed set, not a bare co-signer of a k-of-n whose deadline is
  within the floor window of the tip at `--min-lead 0`. By my reading above no
  co-signer gets the line, but nothing pins it.

Fix: write "2,017 blocks, one past the 2,016 threshold" in both places. Add a
2-of-3 co-signer leg at `--min-lead 0` with a deadline 1,000 blocks out
(expecting no heir line).

## Not verified here

- fish and zsh were never executed (not installed). The fish claim rests on
  fish's documentation and the single-quote rule, as E51 says openly; CI
  still skips them until the owner approves FOLLOWUPS `mr-ci-shells-fish-zsh`.
- The `#[ignore]`d Bitcoin Core rows were read, not run; the cloud cannot
  fetch Core.
- I did not mutate the source to re-confirm the RED to GREEN transitions; I
  rely on TRACE's record that 9 of the 11 new rows failed at RED and 2 are
  pins.
