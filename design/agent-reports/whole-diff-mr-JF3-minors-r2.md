# Whole-diff adversarial review: JF3 Minors review r1 fold, r2

Scope: c854ecf (RED), 5e05a23 (GREEN), 4f81d5c (docs), toolkit manual 32eb94e; merge 6a4a403 (parents 5e05a23 and fb96031).

## VERDICT: C=0 I=0 M=3 N=5

## Gates run (foreground, `CARGO_PROFILE_*_DEBUG=0`)

- `cargo test --locked --workspace --no-fail-fast`: 2,174 passed, 0 failed, 31 ignored. All 14 `jf3_r1_*` rows exist and pass.
- `cargo fmt --check` clean; `cargo clippy --locked --all-targets -- -D warnings` clean.
- Merge 6a4a403: relative to parent 1 (5e05a23) it adds only the r3 report; relative to parent 2 (fb96031) it adds exactly the fold's files. Nothing dropped, nothing duplicated.

## M6 differential (the memo and the `reorder_at` hoist)

Pre-fold 59c609e and HEAD built in separate worktrees outside /tmp (removed afterwards). A scratch integration test (not committed) drove 104 random valid evaluators over 11 template/axis cases (owner-heir, long-sleep, narrow, a 4-leaf tr(), transposed, exact, time axis), 4 tips, both verbs, every slot, marked and unmarked. It printed `{:?}` of `reorder_verdict`, `reorder_at` (epochs 0, 1, 2, 5, 9) and `reorder_handout`. Result: 23,136 output lines, byte-identical pre and post (3,736 inversion-bearing lines, 3,690 Refuse). So the hoist (per-path `same_opening`, per-path/axis `pieces`, per-axis `handout_range`) is result-identical, including argument order into `reorder_regions` (p0, q0, pm, qm).

Memo key: `(s, marked, verb == Upgrade, tip.height, tip.time, lead.blocks, lead.seconds)`. `Ctx` has exactly tip, lead and verb, and `Verb` has two variants, so the key is complete. `row_epochs` and `reorder_at` read nothing else. The evaluator has no `&mut self` method after construction, so clones sharing the `Arc` hold the same rows, anchors and deltas. The template and network are in the evaluator. Errors are not cached. Lock handling: the guard is dropped before the compute, and a poisoned lock falls back to recompute without panic (`lock().ok()`), so there is no deadlock or poison-panic path. Printed output is unaffected: the `HashMap` is only looked up, never iterated.

Timing (16-leaf tr(), `add-deadline-height`, delta 65,536, anchor 1,300,000): the hoist alone takes one verdict from about 1.0 s to about 0.75 s (about 25%); a memo hit is about 2 microseconds. The "31 rows 63 s to 25 s" claim is consistent with halving (two asks per row) times 0.75. The rest stays inherent, as E53 says.

## Per-finding results

- **M1** (create bind hint, typed labels): fixed. The seat appears only after `typed ` or inside backticks, which `Numbering::line` skips. `jf3_r1_mg_*` use `OH_SWAPPED`, so they fail on the old text.
- **M2** (`--word1` remedy): fixed. `run_mapped` takes the number from the mapper's "(typed @j" suffix, and falls back to the stored number when the seat is identity-mapped. The row asserts stored != typed, so it fails on old behaviour.
- **M3** (`--seeds` help): fixed. `--help` of all six verbs is the short text; the grep for "errata", "SeedArgs" and "not by clap" is 0 in each. The row fails on the old rustdoc.
- **M4** (string numbering): fixed in `ChunkSetIdMismatch`, `ChunkCountMismatch`, `NotAChunk` and the lone-`mr1` text. The index is the caller-list position (0-based), the note appears only above 0, and there is no double note, because these errors are not wrapped in `InString`. The eight chunk vectors changed only in `refusal` strings (diff checked line by line): no wire value, no digest, and `manifest.json` carries no hash. The generator note in `corpus_m8.rs:598` ("count mismatch at string 1") is now consistent with the refusal. See N1 for the remaining 1-based `key k, string i of n`.
- **M5** (J4 N9): fixed. The kit note names `--reorder-slot` only when a first-receivable-epoch hand-out test refuses. See N3.
- **M6**: verified above. The old "not reproduced" text is corrected in the errata; see N2.
- **M7**: the condition is `any key given && every key given is an mk1 plate carrying a fingerprint`. Cases:
  - md1-only: line printed (correct).
  - Records-only: printed (correct, a record proves no plate).
  - Plates without a fingerprint: printed.
  - Mixed plate and record: printed.
  - All plates with fingerprints: suppressed (the documented departure, owner choice 2).
  - Seeds-only: printed.
  - See M-1 for seeds mixed with plates.
- **M8** (manual): the toolkit manual was brought in lockstep for most texts; see M-2.
- **Nit 2** (00000000 candidate): the new row builds a card whose Fingerprints TLV declares 00000000 and asserts both new texts. It reaches the branch and fails on the old wording.
- **Nit 3** (`earlier_notes`): `x/32 < y/32` is key-round vs card-round, so "an earlier"/"a later" is right. Both rows fail on old text.
- **Nit 4** (`is_open_row`): the function is used by `migration_line` and the CLI. The row passed at RED by design ("O"), so it cannot fail on old behaviour; see N4.
- **Nit 6**: one-slot note added. The nine snapshot diffs are only that sentence (card strings and set ids unchanged).
- **Nit 1 rest** (placeholders): `address`, `export` and `create` now print capitals. `member.rs:96` is still `<mk1…>`, declared fenced in E53 (build thread).

## Checks (a)-(e)

(a) Verified above. (b) See M7 and M-1. (c) Consistent: the CLI `public_text` note, the library `from_zero_note` and the CLI lone-`mr1` text share one convention. Repair vectors changed text only. (d) New printed text has no heredoc, `$(`, or `<…>` placeholders; none of the banned spellings (`/proc/`, `BorrowedFd`, `OwnedFd`, `borrow_raw`, `fd::`, `::dup`, handle names) appear in the fold's own diffs (c854ecf, 5e05a23); no secret is echoed; no mainnet. (e) See M-2.

## Minor

**M-1. M7 suppresses the re-mint line when seeds supply some seats and plates the rest.** `crates/mr-cli/src/create.rs` (the `keys_carry_fps` block, about L2395): `is_none_or` treats a seed-supplied seat (`None` in `cold_inputs`) as proven, so `upgrade --seeds A --keys @1=PLATE_WITH_FP` prints "every key given is an mk1 plate that carries its own: those plates verify". The seed seat's previously engraved privacy-preserving plate, if any, still fails `verify --keys`, and the spec line (L10786 now) is unconditional. The failure is loud (verify refuses), so Minor. Fix: require no `None` seat, or only suppress when `cold_inputs` is all `Some`. This is not covered by `jf3_r1_upgrade_remint_line_follows_the_keys_that_prove_plates`, which has no seeds-plus-plates case.

**M-2. Manual lockstep gaps remain** (`/home/claude/mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md`).
- L156-165 still describes M-b as "an earlier round" and "carrying the seat's fingerprint at a path the card does not use" with no mention of the new "of a later set" and "another key of that seed, perhaps a plate of an earlier set" texts.
- The `address`/`export` "needs the keys: --keys MK1_PLATES or --seeds SEEDS" and the `create` "--keys @j=KEY … (KEY: an mk1 plate or a [fingerprint/path]xpub record)" refusals are not quoted anywhere (L1023 mentions the placeholders only in general).
- L379 says "Every refusal that names a string counts the strings from 0", but the same chapter quotes the mk1 plate refusal "key 1, string 1 of 2" (L59), which is 1-based. Say "every `mr1` string" or "every refusal that names an `mr1` string".

**M-3. TRACE/E53 cite spec lines that have moved.** E53 M7 and TRACE row 3944 cite "spec L9749-9752", but the re-mint text is at `design/SPEC_refugium_mr1.md:10786` at this head (the build thread's spec PR moved it). The departure should be recorded against the live lines, since a spec departure is exactly what the brief wants traceable.

## Nit

- **N1.** `key k, string i of n` (mk1 plate strings, `error.rs:962`) and the library `Error::InString` Display (`error.rs:1709`, no note) stay as they were; the claim "one convention" holds for `mr1` strings only. Informational.
- **N2.** `crates/mr-cli/tests/jf3_items.rs:2513`: the comment on `jf3_mz_large_table_says_it_is_checking` still says "(the cause of the slowness was not reproduced)", contradicting E53 M6. The row also still uses a time axis, as the original, so it does not exercise the slow height-axis path.
- **N3.** `kits.rs` `handout_consents`: with no other flags and a later-only reorder, the line reads "slot 1: a hand-out needs no consent; the order of paths changes later, ... and then needs `--reorder-slot`", which is slightly self-contradictory. Wording only.
- **N4.** `jf3_r1_nit_is_open_row_is_the_migration_lines_condition` is an "O" row (it passed with the RED stub) and does not check that the CLI calls `is_open_row`; the existing M-v CLI row covers behaviour. `jf3_r1_mz_*` asserts the memo size only for slot/mark/verb/tip.height; `tip.time`, `lead` are not distinguished by it, though they are in the key.
- **N5.** `Evaluator` derives `Debug`, so `{:?}` of an evaluator (or of a card holding one) now includes memo contents that depend on call history. Nothing prints it; informational.
