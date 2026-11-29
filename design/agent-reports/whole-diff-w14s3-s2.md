# Whole-diff W-14 s3 (mr#160), slice s2: tests-can-fail + survivors (head 35b70cab)

Reviewer: Sonnet 5.5. Scratch worktree /scratch/cache/wd-w14s3-s2 (removed), mutants planted by sed, restored.

## Q1: the two equivalence claims (both hold; no gap)
Ran each mutant over `cargo nextest run --locked --workspace`: 514 `||`->`&&` 4547/4547 pass; 1067 guard removed
(`Ms1Plate::Seed(s) =>`) 4547/4547 pass. So the mutants do survive; the question is reachability.
- 514:32. `made_letters`/`made` change only at rootrun.rs:521-522, so no other writer can feed 1067. Operand `*l == 0`:
  `child(0)` is None (children come only from plate letters via `lists`, which is 1..=15; `read_roots` loop and `grown`),
  so `child_key_is(0,..)` is false. Operand `Some(i)==hot_seat`: create.rs seat_keys gives the hot seat no key on a first
  card (the `--keys` form refuses a hot-seat key, create.rs ~985); on a kept-hot successor the key is the hot child's,
  which would have to equal a root child's xpub at the same letter (different BIP-85 seeds), so no input reaches it.
  Equivalent for every `mr create` input; only a hand-built unit state would differ (unreachable).
- 1067:38. `card.root_made` (create.rs:3629 from rootrun::root_made, create.rs:2240) is the union of every `made_letters`
  and is the same set plate_lines reads; kits.rs:2115-2116 drops a creator's root-made `Listed::Seed` before `ms1`, so the
  arm's `find_map` is None for any creator-kit Seed plate and it `continue`s. Equivalent.

## Q2: the three hardening tests
- Planted 1079 guard -> `true || ...` and 1107 `prints_words` -> `true` over the w14s3/rhk/root test filter (230 tests):
  exactly one failure each, `w14s3_create_hot_child_of_own_seed_has_no_root_plate_line` and
  `w14s3_create_heir_own_seed_gets_no_day0_plate_check`; both pass unmutated. The 553 unit test was not re-planted by me;
  its fixture reads correctly (B,C,D named, @1 unkeyed, @2 hot with has_key true, expect [0]) and the gate re-run caught it.
- They pin spec 4.3 item 9 and section 7 day-0 checks by exact substrings (kit lines, "before sealing bob's bag"),
  not mere presence; hot-child test also holds "root 1's plate: engrave this ms1 string" so it is not vacuous.
- Production touch: 66cc5c6b touches rootrun.rs only inside `mod tests` (+41 lines, git diff of the hunk begins at the
  existing tests module); the other file is tests/w14s3_cli.rs. Confirmed.

## Q3: tests-can-fail across the diff
- Machine-checked every `const ... : &str` in w14s3_cli.rs against the spec text: all appear verbatim in the spec
  (G10A_B appears with <n>/<L> placeholders, matching error.rs:612; HISTORY_OFF_START wraps a line in the spec, text equal).
- Section 9 rows are read from the spec at run time, so rows and tests cannot drift.
- Changed old tests (w14s2_cli.rs, fi2_root.rs): the removed T4/T4m/RG1E assertions are replaced by exact G10a/G6/no-kit
  texts; none is weakened to a bare presence check. m9_guard.rs lost 5 lines (T4m removal), consistent with plan.

## Minors
- M1. rootrun.rs:514 and :1067 carry dead operands/guards by the claims above; a one-line comment at each saying why
  (so the next mutation run's `missed.txt` is explained in-tree, not only in agent-reports) would help. Not gating.
- M2. harden report says the `--missed-from` argument mismatch; fine, noted by the author already.

Counts (C/I/M/N origin): all from the fix commit 66cc5c6b (Sonnet 5.5 implementer); none Critical or Important.

0 / 0 / 2 / 0
