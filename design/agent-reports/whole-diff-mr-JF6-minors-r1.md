C=0 I=0 M=3 N=5

# Whole-diff review, journeys round 6 Minors batch A + Nits batch B (JF6 minors r1)

Tree: `2a3ba11`. Scope: batch A = 4d07aa4, 70b96a2, 65e94f6; batch B = e2cd1ad, 1a18db8. Merges and the build thread's `2aadcb5` were read as context only. The review ran in a read-only worktree, now removed. Nothing was committed or edited in `/home/claude/mnemonic-refugium`, and no `mcp__hearthbot__*` tool was called.

No Critical or Important findings. Every fix item is fixed on every route the fix list names. The probes found no regression and no wrong result a user would act on. The Minors are text and manual accuracy, and one fix that holds only part of the time (M-3).

## Findings

### Minor

**M-1. The J1 N-2 length hint compares a per-string count with a whole-card total on a chunked card.**
- Location: `crates/mr-cli/src/common.rs:235` (`checksum_length`).
- The refusal says "the string has N characters … compare them with the `card length` line `mr create` printed". `create.rs:2886` prints `card length: {sum of all chunks} symbols in {k} chunks`.
- Repro, with `c13::Cr::preset("3of5-2heirs")` and `--delta-blocks 52560`:
  - `create` prints "card length: 168 symbols in 2 chunks"; the chunks are 85 and 83 characters.
  - Drop one character from chunk 1 and run `decode`. The refusal says "the string has 82 characters", with no figure to compare it against. Chunk 0 gives 84.
- Single-string cards match, since the line is the string's own count. Multi-chunk cards are the common case for the 3of5 presets.
- Fix: for more than one chunk, say "the card length line is the sum over all chunks: the other chunks' lengths added to this one's". Alternatively, print per-chunk lengths in `create`'s line.

**M-2. The manual and E56 say a record is handled in `export`'s pre-release (499') note. `export` refuses records outright.**
- Location: manual `45-mr.md`, the R6-13 hunk ("a record, in `verify` and `export`: …"); E56 R6-13 "`verify` and `export`'s record text is kept".
- Repro: `export` with a 499' record in `--keys` gives "record 2: `export` takes mk1 plates as keys; a `[fingerprint/path]xpub` record is a key only in `create`, `upgrade` and `verify`: give the seat's mk1 plate". The same holds for `member --for-spend`.
- The seating note is reachable only in `verify`, `member` and `address`. `SeatVerb::records_are_keys` is Create, Upgrade, Decode and Verify.
- No behaviour is wrong. The prose is.
- The R6-13 RED/guard rows cover `member`, `address` and `verify` only. They do not cover `export` or `--for-spend`, which refuse earlier.
- Fix: say "in `verify`" in the manual and in E56.

**M-3. R6-7 holds only for damage after the header symbols. When string 1's header is damaged, the unquoted form still reads "string 1 of 1" where the quoted form reads "string 1 of 2".**
- E56 discloses the rule. The GREEN commit moved the RED test's five-substitution positions from `[4,11,18,30,40]` to `[14,22,30,40,50]` to avoid it. E56 does not say the row was edited.
- Probe, unquoted groups of 1 and 2:
  - 111 single deletions: none reads "invalid HRP". Deletions at positions 0-2 read "neither an mk1 plate nor a record".
  - Deletions at positions 3-13 read "string 1 of 1", not "of 2".
  - 150 pseudo-random five-substitution cases each at n=1 and n=2: 0 "invalid HRP", but 51 read "string 1 of 1". About a third of random five-substitution damage touches the header.
  - The old RED positions give "string 1 of 1" unquoted, with the same text as the quoted form except the count: "of 1" versus "of 2".
- The user's real bug (a refusal about the HRP) is fixed. "Expected: the quoted form's text for every form" is not met when the header is hit.
- The manual says "a damaged string 1 or 2 is named by its checksum, also unquoted". That is true as far as it goes.
- Fix: make the plate count of a damaged-header run follow the `mk1` spellings, as the R6-7 rule does, or state the residual in the manual and E56 and keep the RED positions in the row.

### Nit

**N-1. The R6-3 mixed-network text treats the run's network as the right one even when it is the default.**
- Probe: `verify --network main` with testnet plates for seats 0 and 1 and a mainnet plate for seat 2 says "these plates are for a test network, while the other keys are on mainnet: keep `--network` as it is, and export them again at the seat's path on mainnet".
- The same shape appears in `create` with default mainnet and a majority of testnet keys.
- It is never wrong as a statement. The remedy is valid, but it points away from the likelier intent.
- Fix: when the keys on the other network outnumber the seated ones, or `--network` was not given, name both remedies.

**N-2. The J5 N2 change to the md1 "every kit" line departs from spec L9944's pinned text.**
- The spec text is "mark the old ones 'old set <set id>' while the old card stays" (*default*, r141 M-1). The new md1 line reads "mark the old md1 card "old md1 …"".
- E56 lists spec-thread items for J1 N-2, J1 N-1, J7 N-4/N-5/N-6, but not this one.
- Fix: add it to the spec-thread list.

**N-3. The FOLLOWUPS line for R6-9 reads "OWNER CHOICE R6-9 (Brian): E56 choice 39".**
- E56 says "I chose … Brian decides". The label reads as if Brian had decided.
- Fix: write "pending Brian".

**N-4. The J7 N-4 clause is appended to every missing-seat remedy.**
- Examples: an owner's seat on an owner-heir card, and an `export` warning on a card with no heir. "(an executor-mode heir's kit holds none: its executor's kit does)" is true but irrelevant there.
- This is E56 choice 45, already flagged for the owner.

**N-5. The `--hot-on`/`--compromised` early check has no row for the digest-of-a-given-card case.**
- Location: `history.rs` `check_flag_ids`, the `FlagGivenCardDigest` arm. Its logic mirrors the later checks at `history.rs:704` and `:942`, but nothing exercises it before the passphrase.
- Row `jf6_n_j6_f6_*` covers not-given and malformed ids only. This is a coverage gap, not a defect.

## Checked and fine

**Item by item**
- **R6-3, create:** the "every key" lead fires only when no key fits (`coin_only > 0 && coin_only == off_path.len()`, `fits` from `out`). Both orders were tested (testnet run with a mainnet key, mainnet run with a testnet key). The hot seat and the typed-out-of-order lead are unaffected.
- **R6-3, read verbs:** `verify`, `member` and `export` were run with mixes of 1 and 2 seated and 1 and 2 odd. Singular and plural are right, and the remedy names the seat's path. With no key seated, the spec §7 text stands (one plate still reads "these plates are for …"). A seed beside an other-network plate does not count as seated, per E56 choice 41. `seat.rs` computes `seated` as inputs minus stray, with no underflow risk.
- **R6-4:** the other-coin branch comes before the earlier-set and fingerprint branches, for `export` and `member --for-spend`. `verify` is unchanged.
- **R6-7:** `spells_mk1_next` cannot split a valid plate or a non-plate value. `1` is not in the bech32 alphabet, and a value run is joined only while `groups_only` holds. Intact plates in groups of 1-5, upper case, and bound `@0=m k 1…` all pass. A junk trailing value behaves as before. The damaged-string probes are under M-3.
- **R6-9:** the owner choice (keep exit 1, narrow the manual) is defensible. Spec §7 "Input and output" (L14268-14300) makes exit 2 a closed list. L15240-15244 names only `--hot-record`, `--hot-key` and `--hot-parent-fp`. L15248 says `--first-hot-child` without `--hot-child` is refused (exit 1). The six values are named nowhere in the list.
- **R6-11:** `current::answer` is called at the minimum lead, with the card's horizon, only on the deadline-refusal path, so it is cheap. Two sweeps compared `address`/`member`'s "no epoch can be handed out" against `mr current` for the same slot:
  - Time-axis card: about 6 tips × 6 epochs × 3 minimum leads.
  - Height-axis card: 44 comparisons.
  - Zero real disagreements. The only flagged cases were the post-2038 `TimeMembersEnded` outcome, which `current` also refuses (my probe's classifier was too narrow there).
  - A receivable slot keeps the pointer.
- **R6-12:** "skip it" stays for a path with no signature, and a partial co-signer's path gets the new text. Step (4) is the signing-on-the-signers step, so the wording is true.
- **R6-13:** `member` and `address` say "re-mint … give that plate". `verify` keeps the record text.
- **Review leftovers:** M-1 (the undecided `--seat-check` tail) is dropped only where no plate line prints. N-1 (`same_key` in `apply_bindings`) is behaviour-neutral in its effect.
- **J1 N-1:** earlier-set notes are split in `verify`, `member`, `address` and `export`, including the case where seat 0 has no note of its own.
- **J3 N-C, J5 r5 N1/N2, J7 N-2/N-4/N-5/N-6, J4 N2:** texts match E56. The tests do not check that the J5 r5 N1 `bind it `@1=`` advice is applied.
- **J4 N1:** `member --for-spend` now warns and never refuses.
- **J5 N2:** the `(the --sibling value k)` name feeds the mark consistently.
- **J5 N3:** `--time` conflicts with `--epochs` and `--exhaustive`, as `--height` did. Valid `--height H --time T` runs are unaffected. No printed command or Core row combines them.
- **J6 F6:** the early check runs only with `--hot-child`, and prefix ids resolve before it. Upgrade shares the path (`run_mapped` → `run_numbered`). No valid-run regression across the suite. `--hot 0` and `--hot @0` mint the same card.
- **Usage line:** `mr verify`, `mr verify --network=testnet`, `mr --network testnet verify` and `export --height 5 …` give `Usage: mr verify [OPTIONS] [mr1]...` / `Usage: mr export [OPTIONS] <mr1>...`. Verbs with required flags keep them (`mr vectors --out <OUT>`, `mr current --height … --lead …`). The error message still names the missing arguments, and unknown-argument and unknown-subcommand errors are untouched. `--network` is the only global flag, and `verb_usage` handles it in both forms.

**Other checks**
- **Texts:** nothing new contains a heredoc, `$(…)` or `<placeholder>`. Command placeholders are the existing `MR1_CARD`, `THEIR_SEEDS` and `KEY_n` forms, quoted. No new text echoes a seed or a typed value (E47).
- **Manual:** `45-mr.md`, taken from the toolkit diff `31c5ed9..b29a7ab` (the L1717 measured-timing figures are the journeys' and could not be re-checked here):
  - No "```" occurs in any added line.
  - Double-backtick spans balance, counting the multi-line ones.
  - The new statements match the binary, except M-2.
- **Ignored Core rows:** `m14_regtest.rs` and `m15_offline.rs` do not assert any changed text. They parse the recipe path line only by `the @… path: `field` N`, which R6-12's label does not touch. None combines `--epochs`/`--exhaustive` with `--time`. I could not run them (no Core).
- **TRACE and errata:**
  - Every new TRACE test name exists once.
  - Batch A is 19 rows and batch B is 20, matching the tests run.
  - The phase-count table sums to Total 2,288 (columns checked by script).
  - E56 choices 39-44 and 45-50 match the code. The re-pins (`jf5_n_network_note_names_a_record`, the kit-copy and mixed-case texts, the vectors) are legitimate text changes.
- **Vectors:** `mr vectors --out` on the GREEN binary, then `diff -r` against `crates/mr-codec/tests/vectors`: empty.
- **Suites at 2a3ba11:** `cargo test --locked --workspace --no-fail-fast`: 143 binaries, 2,965 passed, 0 failed, 31 ignored (the #[ignore] rows are the Core/regtest ones). `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` are clean.

**RED-ness** (pre-GREEN trees `git archive`d with sources touched and `mr` rebuilt):
- **Batch A** (4d07aa4, which is `70b96a2^`): 11 failed and 8 passed of 19.
  - Failures, each for its own reason:
    - R6-3 create, verify, export: old "every key"/"rerun" and "these plates" text.
    - R6-4 export, for-spend: "an earlier set" / fingerprint note.
    - R6-7 unquoted, bound: "invalid HRP".
    - R6-11: the `mr current` pointer.
    - R6-12: "skip it".
    - R6-13: "give that record".
    - M-1: the compare tail.
  - Passes (the guards the commit declares): r6_3 only_odd and every_key_off, r6_4 verify, r6_7 intact, r6_9, r6_11 receivable, r6_12 skip, r6_13 verify.
- **Batch B** (e2cd1ad, which is `1a18db8^`): 17 of 18 CLI rows failed, and both library rows failed.
  - The one pass is the `--hot 0` guard, which E56 says passes at RED by design.
  - Each failure is its own rule's (checks for J1 N-1/N-2, J4 N1/N2, J5 N2/N3 and r5 N1/N2, J6 F6, J7 N-1/N-2/N-4/N-5/N-6, usage, J3 N-C, and the two library rows).
- A first probe of the usage line ran against the stale RED `mr` left in the shared target dir. I rebuilt the GREEN `mr` before every conclusion above.

**What I ran:**
- The full workspace test suite, fmt and clippy.
- The vectors regeneration and diff.
- The two RED-tree builds and their rows.
- The probe tests: R6-11 consistency against `current` on two axes, R6-3 mixes, an R6-7 deletion/substitution sweep with groups of 1-5, J1 N-1 across four verbs, J1 N-2 on a chunked card, R6-13 across `export`/`for-spend`/`verify`, and the CLI usage lines.
- Cleanup: the probe file, `/home/claude/rv-jf6m`, `/home/claude/review-target-jf6m` and the logs are removed, and the worktree is removed and pruned.
