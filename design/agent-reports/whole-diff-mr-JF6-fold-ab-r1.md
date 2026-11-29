C=0 I=0 M=2 N=1

# Whole-diff review, JF6 A+B review fold (fold-ab r1)

Diff `54b05b76..5f0c29c7` (d576bd46 RED, 0c39c74c GREEN, 5f0c29c7 docs), plus toolkit `7d3e98c7`. Reviewed read-only at HEAD 5f0c29c7. No Critical or Important findings. Every item M-1..N-5 is handled as claimed. The two Minors are about the M-3 change: it is narrower than the fold says, and it over-joins.

## Critical

None.

## Important

None.

## Minor

**M-1. The new `continues` branch does not check that the next string belongs to the same chunk set, so another plate's later chunk is drawn into a damaged string 1.**
- Location: `crates/mr-cli/src/keys.rs:209-212`. The test is `damaged_lone_string(key) && chunks(next).is_some_and(|(_, _, add)| !add.contains(&0))`. It compares neither set id nor count, and it applies even when the damaged string's header is readable.
- Repro (probe, since deleted): `verify --network testnet` on the 2-of-3 card `wsh(multi(2,@0,@1,@2))`, `--keys` given as:
  - A.s1 with six substitutions: beyond correction, header intact, so it still reads as chunk 0 of a 2-string set
  - B.s2, valid, plate 1's second string
  - B.s1
- Before the fold the refusal reads `key 1, string 1 of 1`. After it, `key 1, string 1 of 2`: B's string 2 is counted as A's string 2. B.s1 is left standing alone as a key of its own.
- The same happens for damaged A.s1 followed by B.s2 only, before plate 3.
- Bound and unbound, in groups of 0, 1, 2, 3 and 5, give the same result.
- No wrong result is accepted. Key 1 refuses either way. The count is wrong where the user gave one string of A, and B is split in later diagnostics.
- Fix: join only when the damaged string's header is unreadable, or the set ids and counts match. Alternatively, say in E56 that any later chunk joins.

**M-2. M-3 is closed only for two-string plates. For a plate of three or more strings the unquoted form still reads a wrong count, so the "as quoted" claim in E56, the manual and FOLLOWUPS does not hold there.**
- Location: `keys.rs:201-232`. After A.s1 (damaged header) and A.s2 are joined, the key is two pieces. `damaged_lone_string` is then false, and `chunks(last)` is `None` because the header is unreadable. So A.s3 starts a key of its own.
- Repro: a 4-string plate (`mk_codec::KeyCard::new` with 25 stubs), string 1 with a character deleted at position 5:
  - Quoted `"s1 s2 s3 s4"`: `key 1, string 1 of 4`.
  - Unquoted, one value per string: `key 1, string 1 of 2`.
  - Groups of 1 and 2 with `s1 s2 s3`: also `of 2`.
- Reachability: a plate has three or more strings only with many policy stubs. This is rare, but the manual says "a string 1 damaged in its header reads `key 1, string 1 of 2 …` unquoted as quoted" in general.
- Fix: keep joining later chunks while `plate_open` holds, or state in E56 and the manual that the rule covers two-string plates.

## Nit

**N-1. The second remedy is repeated per line, not "once".**
- E56 and the manual say the per-key set-aside line keeps one remedy and the note gives the second once. The clause also lands on every missing-seat refusal and every earlier-set warning.
- Probes on a 3-seat card, with odd keys outnumbering seated ones:
  - `verify`: 2 copies (the warning and the refusal).
  - `export`: 2 to 3 copies (the note plus one per odd seat's earlier-set warning).
  - `create`: one copy per odd key line, by the code and the RED output.
- Each copy is about 150 characters. The text is not wrong.
- The manual names "the note, the refusal and `create`'s odd-key line" but not `export`'s per-seat earlier-set warnings.

## Verified

- **Gate.** `cargo nextest run --locked --workspace` in my worktree: 2993 passed, 0 failed, 31 skipped (matches the claim). `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` clean after my probes were removed. `cargo fmt --check` clean.
- **Vectors.** `mr vectors --out <dir>` then `diff -r <dir> crates/mr-codec/tests/vectors`: identical.
- **RED-ness.**
  - Method: `git archive d576bd46` into a scratch dir with its own target dir, since removed.
  - The 5 `jf6_m_ab_` rows gave 2 pass and 3 fail, as claimed.
  - M-3 failed on `five substitutions at 4, 11, 18, 30, 40, groups of 1, bound false: … key 1, string 1 of 1`.
  - The N-1 create row failed on the old odd-key lines, which end `keep --network as it is` with no `; or, if this wallet is on mainnet` alternative.
  - The N-1 verify row failed on its first assertion: no alternative, `--network` not given.
  - The M-1 guard and N-5 coverage rows pass at RED, as declared.
  - Mutation: in the scratch RED tree I replaced the `check_flag_ids` call at `create.rs:1850` with a no-op. The N-5 row failed, and so did batch B's `jf6_n_j6_f6_*` row, so the N-5 row can fail.
- **TRACE.**
  - A script over "Counts per phase": every row's columns (D..A) sum to its Rows, and the columns sum to the Total, 2,317.
  - Computed column sums are 2317, 99, 718, 125, 521, 226, 213 and 415, equal to the Total row.
  - Each of the 5 new test names exists exactly once as a `fn` and exactly once in TRACE.
- **N-1 sites.** I ran the binary on a 3-seat 2-of-3 card with mainnet and testnet plates, for each site:
  - **Run networks.** Main and test runs, `--network signet` and `regtest` given, not given, and given with fewer or more odd keys.
  - **Both remedies** appear only when `--network` was not given, or the odd keys outnumber the seated ones. Otherwise one remedy.
  - **Wording.**
    - A main run says "if this wallet is on a test network, rerun with `--network signet`, `--network testnet` or `--network regtest`".
    - A test run says "if this wallet is on mainnet, rerun with `--network main`".
  - **Sites checked.**
    - Verify, member and export warnings.
    - The missing-seat refusal, in `verify` and `address`.
    - The earlier-set note, in `export`.
    - `create`'s odd-key line, in the row.
  - **Not exercised:** `member --for-spend` with `--network` not given, which failed earlier in my harness. It shares `seat.rs` with the verified sites.
- **`SeatingCard.network_given`.**
  - I grepped every `SeatingCard::of` and `SeatingCard {` in `crates/mr-cli/src` and `crates/mr-codec/src`.
  - All CLI sites go through `common::seating_card` except `decode.rs:85`, which reads `.hot` only. `create/sibling.rs:513` sets `network_given` from `common::network_given()`.
  - `corpus_m10a.rs` sets `true`. `history.rs:284` uses `SeatingCard::of`, which sets `true`, and prints no note.
  - `network_given()` defaults to `true` when unset, so library paths keep the one-remedy text.
- **M-1 guard, M-2, N-2, N-3.**
  - M-1: the row runs `decode` on a chunk with a character dropped, and checks that the typed length matches the kit line's runs plus one.
  - M-2: the fold text reads "in `verify`" in errata E56 and the toolkit manual, and the old "`verify` and `export`" is gone from the manual at `7d3e98c7`.
  - N-2: the md1 every-kit line is in the spec-thread items.
  - N-3: FOLLOWUPS reads "pending Brian".
- **M-3 probe.**
  - Cases:
    - Damaged string 1, with its header deleted or its payload beyond correction.
    - Followed by its own string 2, or by another plate's strings in either order.
    - Groups of 0, 1, 2, 3 and 5, bound and unbound, quoted and upper case.
    - Damage in string 2, a record, a bound `@1=` plate and a junk value after the damaged string.
  - A following valid plate that starts at chunk 0 is not joined. A record, a bound `@j=` value and junk are not joined. A correctable single string is untouched.
  - Damage in string 2 reads `string 2 of 2`.
  - The failures are M-1 and M-2 above.
- **m13a_fold_r5 bans.** Grep over the added `src` lines for `/proc/`, `BorrowedFd`, `OwnedFd`, `borrow_raw`, `fd::`, `::dup`, `print!`, `dbg!`, `Command::new`, `libc`, `include!`, `extern "C"`, `STD*_HANDLE`, `WriteFile` and `WriteConsole` found nothing. The `m13a_fold_r5` suite passes.
- **Windows.** The new tests do not split output text, and `length_line` and `line_starting` already normalise `\r\n`. There are no new `#[cfg(unix)]` helpers.
- **Printed text.** No new text has a heredoc, `$(…)` or a `<placeholder>`, and none prints secret material. The remedy text names flags only.
- **Manual `7d3e98c7`.**
  - The two new sentences match the binary's output: the N-1 text, and `key 1, string 1 of 2: the mk1 checksum does not verify …`, for a two-string plate.
  - The "verify" fix is present.
  - No double-backtick span ends in a backtick.
