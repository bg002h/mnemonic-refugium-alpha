# Whole-diff review r2: M12 (`mr export`) review fold

- **Repo:** `/home/claude/refugium-build`, branch `claude/project-thread-o0042a`.
- **Reviewed:** `git diff 2e24ce3..ee25c04 -- . ':!.github'`. The spec file was skipped, but its E45 build follow-ups were checked. The parent's later `7375a75` touches only `.github/` and is out of scope. Also reviewed: mnemonic-toolkit `3d8bfd7` against its parent.
- **First review:** `agent-reports/whole-diff-mr-M12.md` (`2e24ce3`): 1 Critical, 4 Important, 7 Minor, 6 Nit.
- **Reviewer:** independent adversarial confirmation reviewer (r2), 2026-09-29.
- **Method:** no source file was modified.
  - The probes were throw-away integration tests (`crates/mr-cli/tests/zz_r2_*.rs`). Each was built on the M11/M12 fixture helpers, run once, and deleted. Their outputs are in the session scratchpad.
  - The C-1 RED rows were re-run against the RED commit's code in a detached worktree (`b6d3893`) that shared `target/`. The worktree was removed afterwards.
  - That shared build left `mr-cli`/`mr-codec` artifacts in `target/` that cargo judged fresh. I found this when `mr export --help` printed the pre-fold text. I ran `cargo clean -p mr-cli -p mr-codec` and rebuilt, and `--help` now matches the fold. The gates and probes below all ran before the worktree existed.
  - No `--release`, and nothing under `/tmp`.

## Verdict

**GREEN for the fold: C-1 and I-1 … I-4 are fixed, and so are the minors it took on.** One new Important finding, **r2-I-1**, should be routed before M12 closes. It is not introduced by the fold: it is pre-existing seating-rule behaviour. It is in C-1's class, a seed's seating that is not emitted, but it is loud rather than silent. The rest are 5 Minor and 6 Nit.

- **C-1 is fixed, verified with the binary.** The reviewer's card is `HOT`, no Fingerprints TLV, letters A, B, C, A. With all four correct plates, `--seeds <correct A>,<stranger A>` prints:
  - `seatings: 4: 8 descriptors`;
  - 4 labelled seatings, `seating 1 of 4: @0=plate 1, @1=plate 2, @2=plate 3, @3=plate 4` first.

  The plates-only run's 2 descriptors are a subset of the 8 emitted. The same holds under `--try-seatings` and `--try-seatings 6`, with the stranger alone, and with two strangers (`seatings: 9`, 18 descriptors, subset true). A 3-seat letter (`multi(2,@0,@1,@2)`, letters A, A, A) gives 8 of 8, subset true.
- **The C-1 rows are not a tautology.** Run against `b6d3893` (RED, before the fix), all three fail:

  | Row | Fails at |
  |---|---|
  | `m12_export_vec_two_seat_letter_plate_vs_seed` | `:65` (subset) |
  | `m12_export_seatings_emitted_equal_count` | `:97` (library count) |
  | `m12_export_seatings_property_plates_kept` | `:163` (subset) |

  The subset check compares against an independent plates-only run. The count check compares `enumerate`'s product with `count_with`, which is computed separately. I instrumented the library row's `let Ok(s) = seat(..) else { return }`: every one of its 17 cases reaches `enumerate` (counts 4, 4, 2, 2, 2, 2, 8, 1 ×7, 6, 24, 24), so none passes vacuously.
- **Coverage is a hand-picked grid, not the whole space** (see n-r2-6). My wider probe grid found no seating that the plates alone emit being dropped when all plates are given.

## Gates

Each gate ran once, with its output captured to a file. nextest is absent, so the test gate is the CLAUDE.md fallback.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0: **1,168 passed**, 0 failed, 1 ignored. This matches the fold's build log (1,153 + 15) |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | exit 0 |
| M12 rows and fold rows by exact name (`cargo test --locked --workspace -- --exact <124 names>`) | **124 matched, 124 ok**, 0 failed |

**How the 124 were counted.** The names are every `\| M12 \|` row in TRACE, including the two with an escaped `\|`: 109 build rows and 15 fold rows. Each name is defined exactly once as a `#[test]`, and none is `#[ignore]`. TRACE says 124, which is honest.

## Findings closed (evidence)

| Item | Status | Evidence |
|---|---|---|
| **C-1** | fixed | `seating.rs:583-597`: a rule-filled seat is never grouped, so it takes the single-seat branch (its fill, or each disagreeing seed). The per-seat product equals the "seat i: its plate or a seed" factors. There is a count check at `:742-751` (but see m-r2-4) |
| **I-1** | fixed | `--history --heir-file` on OH with `held:84:0` and seeds A, B has 256 `discovery:` labels. It holds main (`[0, 999]`) and probe (`[900, 999]`) objects, one address-index window and one `importdescriptors`. The import holds no discovery account (20 entries: 8 members and 2 accounts, 2 chains each). The file's only `mr` line is its title, so no `mr export` command leaks in. `export.rs:470-495` |
| **I-2** | fixed | `--history --next 0:0/0 --next 0:1/0` prints `… --history --next 1:0/0 --next 1:1/0`. A member and an entry mixed prints `--next 2:0/0 --next 2:held:84:0` in both modes. `m12_export_history_next_keeps_target` runs the continuation and gets indexes 20 … 39 of the discovery account |
| **I-3** | fixed | See "I-3 judged" below |
| **I-4** | fixed | `--next 1:0/0 --next 1:1/0` gives the union. A duplicate target is deduplicated (1 member). Two k exit 1. See m-r2-2 for the repeat without a target |
| **m-1** | fixed | See "m-1 bound" below |
| **m-2** | fixed | Refused with the card's bounds, for both an off-card slot and an off-card epoch. On an epoch-less card, `--next 1:1/0` gives "member (1, 0) is not on card 1: slots 0 … 0, epochs 0 … 0", exit 1 |
| **m-3** | fixed | See "m-3 skip" below |
| **m-4** | fixed | `m12_export_vec_time_axis_card` drives a `delta_time` card: dated epochs and member unlocks |
| **m-5** | fixed | `members == 0` returns before the K! bound (`export.rs:823-826`), and the row shows an entry target past K! exits 0 |
| **m-6** | fixed | The heir file's header carries the rule, the seat outcome and the count lines (seen in the probe). See n-r2-3 |
| **n-1, n-2, n-4, n-6** | fixed | n-2's heir paths are now under `CARGO_TARGET_TMPDIR` |
| **n-3** | recorded honestly | Not rewritten; the build log records it |

**I-3 judged against the spec.** The spec says `--heir-file` "writes the same output … headed by the … epoch range it covers" and "holds window 0's main and probe calls". It names no targeted form. A narrowed file under a whole-range header was the defect, and refusing the combination (exit 1, `export.rs:205-210`) removes it at no cost to the owner, who can drop the target. The refusal is a build addition, not a spec text. It is recorded as such in E46's `--heir-file` reading. It is not on §7's closed list, so exit 1 is right. An untargeted `--next 3` still writes window 0, which is consistent with "holds window 0's …". **Accepted.**

**m-1 bound.** 2,147,482 · 1000 + 999 = 2,147,482,999 ≤ 2³¹ − 1 = 2,147,483,647, and 2,147,483 · 1000 + 999 exceeds it, so the bound is the last whole window below 2³¹. `u64::MAX` and 2,147,483 now exit 2 at parse, with no panic. `--next 2147482:0/0` emits `[2147482000, 2147482999]`. See m-r2-3 and n-r2-5.

**m-3 skip.** An entry at account 5 leaves the child's account 0 to discovery: 128 labels. An entry at account 0 skips the whole child, because `child_purposes` gives all four purposes: 124 labels. E46 labels this honestly as a spec-thread *default*, not an owner ruling, and FOLLOWUPS `mr-spec-errata-e46` stays `open` for the spec thread. Accepted.

## E45 build follow-ups

**(5) `current`'s refusal ordering.** `current.rs:152-161` pushes the run-ending error after the earlier refusals and returns them joined.
- Probe: slot 0 answered on stdout, then on stderr "wallet at slot 1: this slot ends within the heir's scan …", then "slot 2: the row leaves no spending path", in slot order, exit 1.
- `m12_fold_current_refusals_before_run_end` pins both cards.
- This fixes it. See n-r2-1 for the label of the run-ending refusal.

**(6) The closed list.** §7 "Input and output" (spec L7728-7737) lists these usage errors: `member` or `address` given no keys or seeds, `@i=` errors, empty `--against`, `--seed-language`/`--accept-seed-language` without `--seeds`, and card-argument refusals. The four `export` refusals moved to exit 1:

| Refusal | Judgment |
|---|---|
| needs keys | The list names `member`/`address` only, not `export`. Off the list, exit 1 correct |
| tip group | Not on the list. Exit 1 correct |
| `--child` without `--seeds` | Not on the list. The analogous `--seed-language` case is listed, but `--child` is not, so the literal closed list gives 1 |
| `--child n` past the seeds | Not on the list. Exit 1 correct |

The new `--next` refusals (two k; a repeat without targets) and the heir-file-with-target refusal are post-parse checks, also off the list, and exit 1. The `parse_next` bound is a parser error, exit 2, which is right.

**The audit really gates.** `m12_fold_usage_error_closed_list` scans every `src/*.rs` for `Failure::usage(` and compares the ordered list of (file, first literal) with a fixed `want` list by `assert_eq!`. Any new site adds an entry, so the test fails, and that holds even for a site with a variable argument, which picks up the next literal. `Failure::usage` is the only constructor using `exit_codes::USAGE` (`common.rs:30`), and `main.rs:252` is clap's own path. See n-r2-2 for two blind spots.

## Important

### r2-I-1: a seed that disagrees with a plate on one seat of a letter is withdrawn from that letter's other, unplated seats, so "the seed's seating" is never emitted and the count line claims descriptors that are not emitted

**Where:**
- `crates/mr-codec/src/seating.rs:1466-1495`: a disagreeing seed becomes a per-seat candidate and is put in `in_candidates`;
- `:1763`, `:1856`, `:1924`: the letter fill skips `in_candidates`;
- `crates/mr-cli/src/export.rs:835-845`: the count line counts every seating as fully emitted.

This is pre-existing (M10a/M11 rule), not introduced by the fold. It is the neighbour of C-1, which the fold's corrected E46 reading ("keeps the plates' seating beside the seed's") now claims is closed.

**Probe.** Card: `HOT`, no Fingerprints TLV, letters A, B, C, A.

| Plates given | Seed A given | Rule | Count line | Seatings emitted | Descriptors emitted |
|---|---|---|---|---|---|
| seats 0, 1, 2 | stranger A only | `@3=missing` | `seatings: 2: 4 descriptors …` | `@0=plate 1 … @3=missing` and `@0=seed 1 … @3=missing`, each "seat 3 missing: no descriptor is emitted for it" | **0** |
| seats 1, 2, 3 | stranger A only | mirror image | 2 seatings | 2 seatings | **0** |
| seat 0 only (3-seat letter, `multi(2,@0,@1,@2)`) | stranger A only | `@1=missing, @2=missing` | 2 seatings | 2 seatings | **0** |

The run exits 0. The seating `@0=seed, @1=plate 2, @2=plate 3, @3=seed` is fully determined, and it is exactly §5c's "the seed's seating", since without the TLV "the seats of letter C are filled by one seed". It is never offered.

**Failure scenario.**
- An heir holds the card, plates for B and C, one plate at seat 0's origin path that is not the owner's key (for example, the same template seat from another family's kit, which a no-TLV card seats by path alone), and the owner's correct seed A.
- `export` puts the wrong plate at seat 0, sets seed A aside as a seat-0 candidate only, and leaves seat 3 empty. Every seating misses seat 3, so it prints "4 descriptors" and emits none.
- The funds are recoverable only if the heir guesses to drop the plate. The output is loud ("seat 3, letter A: missing"), which is why this is Important and not Critical.

**Fix.**
- A seed in a plate-vs-seed candidacy should still fill that letter's unplated seats. Two ways:
  - (i) let the rule fill them, and add the candidate seed's seating as a whole-letter option, with every seat of the letter taking the seed;
  - (ii) at minimum, offer the seed at the missing seats in the seed's seating.
- Make the count line's descriptor figure count only emittable seatings, or say "k of them emit nothing".
- Add a row: plates for seats 0 … 2 and a seed A that disagrees at seat 0. The seed-only seating's descriptors (compare the run with plates 1 and 2 only) must be a subset of the output.

## Minor

- **m-r2-1: the count line's descriptor figure is wrong whenever a seating has a missing seat** (`export.rs:828-845`). "seatings: 2: 4 descriptors, 4,400 scripts per window" is printed where 0 descriptors are emitted (r2-I-1's probe). The scan-time estimate and the K! arithmetic use the same product.
  - TRACE's fold row says "the library's enumerated seatings equal the count line's N". That is true of seatings, not of descriptors, and nothing pins the descriptors.
- **m-r2-2: a repeated `--next` without targets is refused, the refusal is untested, and E46 quotes the wrong text.**
  - `--next 1 --next 1` and `--next 1:0/0 --next 1` exit 1 with "--next is repeated only to name several targets: give each a target" (`export.rs:684-689`).
  - E46 and TRACE say that case is refused with "--next may be repeated only with one k".
  - §7's "may be repeated with one k" does not forbid an identical repeat, so accepting it as a no-op would be the literal reading.
  - `m12_export_next_repeated_one_k` exercises only the two-k branch.
  - Fix: pin the branch, and correct E46's text, or accept the duplicate.
- **m-r2-3: the last window prints a continuation the parser refuses.**
  - `--next 2147482:0/0` prints "if any unspent output: mr export <the same arguments> --next 2147483:0/0".
  - `--history --next 2147482` prints `--history --next 2147483` (`export.rs:1441`, `mr-codec/src/export.rs:685-691`).
  - Both are exit 2 when run.
  - Fix: at `MAX_WINDOW`, print that this is the last window of BIP 32's unhardened range instead of a command.
- **m-r2-4: `enumerate`'s mismatch refusal is dead code in every build the tests use.**
  - `debug_assert_eq!` (`seating.rs:744`) runs before the `Err` (`:745-751`).
  - The dev and test profiles keep debug assertions at `opt-level = 2`, as CLAUDE.md requires. There, a mismatch panics with exit 101 and a trace on stderr. The clean "internal: … nothing is emitted" refusal fires only in a release build, where no test runs.
  - Fix: drop the `debug_assert` and keep the `Err`, so it is testable and user-facing in all builds. Alternatively, assert *after* returning the error in tests.
- **m-r2-5: per-seat independence makes non-physical mixed seatings and a steep count.**
  - Per the fold, a letter on m plated seats with n disagreeing seeds gives (1 + n)^m seatings: for example `@0=plate 1 … @3=seed 2`, although one seed fills every seat of a letter without the TLV. With 4 plated seats and 2 strangers that is 81, which is refused at the default K (24).
  - This follows §7 L9050's per-seat wording ("the seed's seating beside the plate's on each seat …"), so it is not a build defect.
  - It is worth a spec-thread question together with r2-I-1: should the candidate be per letter (1 + n) rather than per seat?

## Nit

- **n-r2-1:** `current`'s run-ending refusal for a marked row reads "slot 2: the row leaves no spending path", not "wallet at slot 2: …" (`current.rs:155-160`). E45 (c) labels "a marked row's refusal" that way, and the ending refusal is pushed unlabelled.
- **n-r2-2:** the closed-list audit (`m12_fold_e45.rs:76-99`) scans only the top level of `src/` (`read_dir`, not recursive), and matches only the `Failure::usage(` spelling. A module in a subdirectory, or a `Failure { code: exit_codes::USAGE, … }` literal, would escape it. Also assert that `exit_codes::USAGE` appears only in `common.rs` and `main.rs`.
- **n-r2-3:** m-6's `head.push(r.out[rule_at])` (`export.rs:347`, `:419`) copies the last line `seat()` printed. With `@i=` bindings that is the "bound:" line, so "rule:" is absent from the file. It also assumes that `seat()` always prints a line. Both are fine today, but neither is documented.
- **n-r2-4:** under `--history` the heir file now lists the 256 discovery accounts, but it has no "child discovery: N accounts …" count line, because the n-6 fix suppresses the line on the history path for both outputs. As before the fold, the file also drops each discovery account's note, including the hit text "funds on child … restore it from seed …", along with the `mr` commands.
- **n-r2-5:** the bound leaves the partial window 2,147,483 unreachable: 648 valid indexes, 2,147,483,000 … 2,147,483,647. This is negligible, and a clamped last window would cover it.
- **n-r2-6:** the Fingerprints-TLV halves of the three C-1 rows are near-trivial.
  - With the TLV, a stranger's fingerprint matches no seat, so it is never a plate-vs-seed candidate: every case counts 1.
  - The property row gives at most one odd seed per letter, and never omits a plate.
  - Two strangers (9 seatings) and partial plates (r2-I-1) were covered only by this review's probes.

## Regressions and security

**`member --for-spend` and M11's I-1 rule.**
- `Seating::enumerate` has one caller, `export.rs:846`, and the fold's `seating.rs` change is confined to it.
- `apply_bindings` and the seat rule are untouched. `member --for-spend` never enumerates.
- Every M11 row, including `m11_fold`'s I-1 row, passes in the 1,168.

**Scan coverage.** The 109 build rows pass by exact name. The fold edited existing rows only to:
- follow E45's exit codes, in 4 places;
- tighten n-1, n-2 and n-4.

No assertion was loosened.

**Security.**
- Probed with `--seeds A,B`, with and without `--history`, with `--heir-file`. The heir file and stdout hold no ms1 string, `xprv`/`tprv` or the seeds' words, and neither does stderr outside the spec-sanctioned "seed n read as …" lines.
- The heir file's m-6 header copy carries only the rule, confirmation and count lines: xpub-level data and seat labels.
- The fold adds or changes no snapshot.
- The new `#[derive(Clone)]` on `Desc` holds labels and public descriptors only.

## Bookkeeping and manual

- **TRACE:** the 15 fold rows' names, kinds and quotes are present, and the build log's counts are reproduced: 1,168, and 124 of 124.
- **FOLLOWUPS:**
  - `mr-spec-errata-e45` resolved at `9b40345`: honest.
  - `mr-spec-errata-e46` `open` with the fold's additions: honest, except m-r2-2's quoted text.
  - r2-I-1 and m-r2-5 should be added, for the build and the spec thread.
- **Manual (toolkit `3d8bfd7`):**
  - The `--next` row equals `mr export --help` verbatim; I checked this against a rebuilt binary.
  - The prose on repeated `--next`, the targeted continuation, the heir-file refusal and the `--history` heir file matches the behaviour probed above.
  - The example `--next 1:0/0 --next 1:held:84:0` works as described: 1 member, the held entry's descriptors, and the continuation carrying both targets.
