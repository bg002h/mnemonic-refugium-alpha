**Q39 whole-diff review r1: GREEN (0C, 0I, 2M, 3N)**

(Persisted verbatim by the build thread.)

Scope: mnemonic-refugium `45ae7a2..3676bae` (RED aabd78a, GREEN 1767caa, docs 3676bae). mnemonic-toolkit `3ea98af..159978c` (`docs/manual/src/40-cli-reference/45-mr.md`). I checked against the spec at `e0fad4c` (§5c L7479-L7489, §5c "Any card given includes an md1" L6650-L6670, §9 Q39 L11677-L11695, E47 amendment Build impact (4) L2899-L2912). I edited, committed and pushed nothing. The one throwaway probe file is deleted, `git status` is clean, and the repo is at 3676bae.

## Critical
None.

## Important
None.

The code satisfies each requirement checked:
- **Selection rule.** `crosscard_impossible` (create.rs L2079) treats a seat as decided by exactly the three things the guard that refuses the hot child on an md1 seat uses (`history::md1_forward`, via `seat_holds` and `undecided_group`):
  - a real fingerprint, through `sibling::real`;
  - an identified key, which is `--sibling-keys` placed with `identified=true`, else `tlv[i]`; this is the same vector `md1_history` passes as `xpubs`;
  - candidate keys, through `Given::candidates()`, which is non-empty exactly where `undecided[j]`.

  So the print names exactly the seats the guard could not read.
- **Each way a seat can be decided:**
  - A bound `@i=` key, a key identified by its fingerprint or by pass 2's single option, and a TLV key all count as decided.
  - Keys that fill a path's undistinguished seats count as candidates.
  - A seat at that path that declares a fingerprint none of those keys carries stays unfilled. It has a real fingerprint, so it is decided anyway. A seat declaring `00000000` is "may" for every key, so it is filled as a candidate.
  - Partial key sets at a shared path are refused before this point ("give every key of that path"). The only "partial" state left is "some seats bound, others open", which is reading (5) and correct.
  - An md1 has no hot seat. The set-aside md1 has left `given` (create.rs L1436-1437) before the print at L1911.
  - In `upgrade`, candidates come from the same `read_all` path.
- **Trigger.** `a.hot_child.is_some()` is equivalent to `hot_run.is_some()` (L1269: `hot_req` is `Some` exactly when `a.hot_child` is). `upgrade` passes its `hot_child` into `CreateArgs` (upgrade.rs L261).
- **Removed `Given::has_sibling_keys`.** No code reference is left, and it compiles. One stale prose reference remains in TRACE (Nit 1).
- **Output and exit codes.** The line goes through `Report::lines` to stdout, so output stays on the Report sink. It quotes only the 8-hex id prefix and seat indices, with no secret or typed text. No exit-code path changed. The old `r.line` and the new `r.lines` both write to stdout.
- **Implementer readings (1)-(7)** all fit the spec text:
  - (1) The spec gives one template, "seats @i, …: … tie them".
  - (2) The "and" join matches the build's other "and" seat lists.
  - (3) The spec says "each given md1 card".
  - (4) The spec says "a seat the card's Pubkeys TLV keys is decided".
  - (5) Follows directly from the per-seat rule.
  - (6) §5c L6660: "`<prefix>` the md1's policy id prefix, or its template id's for an md1 that is no wallet policy".
  - (7) Holds for the 14 new rows. The 3 changed rows are covered in Minor 2.

## Minor

**M1. The same md1 given twice prints twice, and the two lines can contradict each other.**
- **Where:** `crates/mr-cli/src/create.rs` `crosscard_impossible` (L2079-2103); `Report::lines` does not de-duplicate (common.rs L211). `r.warn` does.
- **What:** I ran a probe (a throwaway test, since deleted) giving the 2-of-3 md1 as both `--sibling` and `--bundle-card` on `create --hot @0 --hot-child A:24`.
  - With no keys, the same line printed twice ("md1 9229657a's seats @0, @1 and @2" ×2).
  - With `--sibling-keys @0=` on the first occurrence only, it printed "@1 and @2" and then "@0, @1 and @2" for the same card. The second line says @0 went unchecked, but the guard did check it through the first occurrence.
  - The spec says "one line per given md1 card". Neither run gave a "given twice" merge note, and the run exits 0.
  - Before this change, the old code joined names into one line, so it also repeated the name. The per-seat contradiction is new.
- **Fix:** group `given` md1 entries by `g.name` (or by payload) and list a seat only if no occurrence decides it, giving one line per card. Alternatively, record this as a reading in E47 and FOLLOWUPS, and add a TRACE row either way.

**M2. The 3 changed TRACE rows keep Line/Quote anchors that are not in the spec they now implement.**
- **Where:** `design/TRACE_mr_v0_1.md` L962 (`L6386`, quote "`create` prints that the cross-card check was not possible"), and L2578 and L2609 (`L6910`, "cross-card check was not possible").
- **What:**
  - Neither line number holds the quote at the branch spec (`bb1c05b`/`8db2fe2`, where the text is at L7130) or at `e0fad4c` (L7480).
  - The L962 quote is not in `e0fad4c` at all; it now reads "`mr` prints that the cross-card check was not".
  - Only L962's Rule cell cites "`e0fad4c` L7479". Reading (7), "TRACE quotes cite e0fad4c line numbers", is true for the 14 new rows only.
- **Fix:** re-anchor the three rows to `e0fad4c` L7479-L7480 with a quote that is in that text, e.g. "`mr` prints that the cross-card check was not", or "possible for each given md1 card" for the two md1 rows. Alternatively, state in the Q39 build log that the changed rows keep their pre-Q39 anchors.

## Nit

**N1. Stale prose about the removed field.**
- **Where:** `design/TRACE_mr_v0_1.md` L3547 (M13b r5 fold log).
- **What:** It says "`Given::has_sibling_keys` feeds `crosscard_impossible`", but the field is gone.
- **Fix:** append "(removed by the Q39 build, 1767caa)".

**N2. The TRACE counts are a correct recount but are labelled "not a recount".**
- **Where:** TRACE "Counts per phase" note: "adds 14 O rows to the figures above, not a recount".
- **What:** I parsed every 8-column row (splitting on unescaped `|`, skipping header and separator rows, excluding the 13 RETIRED rows). The figures agree with the table in every column:

  | Phase | Rows | P | W | O | F | V | A | D |
  |---|---|---|---|---|---|---|---|---|
  | P0 | 3 | | | | | | | |
  | M1 | 6 | | | | | | | |
  | M2 | 15 | | | | | | | |
  | M3 | 97 | | | | | | | |
  | M4 | 54 | | | | | | | |
  | M5 | 31 | | | | | | | |
  | M6 | 58 | | | | | | | |
  | M7 | 12 | | | | | | | |
  | M8 | 27 | | | | | | | |
  | M9 | 109 | | | | | | | |
  | M10a | 256 | | | | | | | |
  | M10b | 52 | | | | | | | |
  | M11 | 229 | | | | | | | |
  | M12 | 140 | | | | | | | |
  | **M13a** | **311** | 117 | 18 | 103 | 53 | 5 | 15 | 0 |
  | **M13b** | **174** | 56 | 4 | 29 | 53 | 6 | 26 | 0 |
  | M14 | 29 | | | | | | | |
  | M15 | 6 | | | | | | | |
  | **Total** | **1,609** | 376 | 66 | 317 | 196 | 192 | 367 | 95 |

  - No row name is duplicated.
  - The same parse at `45ae7a2` gives 302 / 169 / 1,595 (O 94 / 24 / 303), which matches the old table.
  - 309 of the 1,609 rows are not in phase-number order in the file, which is likely why the implementer's parse looked off; the figures themselves are right.
- **Fix:** replace "not a recount" with "recounted by the same parse; every phase agrees".

**N3. Manual line wrap.**
- **Where:** toolkit `45-mr.md` L467-468.
- **What:** the edit left one long unwrapped line ("since an md1 has no letters (its seats are listed instead, below). In `upgrade`, …"). The content is accurate. The manual's "by its key from `--sibling-keys` or its Pubkeys TLV" plus "or by keys that filled its path's undistinguished seats" matches the code.
- **Fix:** re-wrap the paragraph.

**Docs agreement.** These all agree with the code: errata E47 (the superseded note and the struck old text), the FOLLOWUPS entry `mr-q39-crosscard-impossible-hot-child` (`resolved 1767caa`, citing RED, TRACE and the manual), the manual, the `crosscard_impossible` doc comment, and the TRACE build log rule text. No `mr` flag changed, so no GUI or manual flag-coverage lockstep applies.

**TRACE row names.** All 14 new rows match the test functions in `crates/mr-cli/tests/m13_q39_crosscard.rs` exactly. The 3 changed rows match `m13a_create_print_crosscard_impossible` (m13a_create_hot.rs L818), `m13a_create_crosscard_impossible_zero_fingerprints` (m13b_fold_r6.rs L487) and `m13a_create_crosscard_impossible_tlv_keyed_md1` (m13b_fold_r7.rs L289). All 10 quote/line pairs in the new rows (L7479, L7481, L7482, L7486, L7487, L7488, L7489, L11687) are verbatim at `e0fad4c`.

**Coverage gap (not a finding).** No test names a non-wallet-policy md1 by its template-id prefix (reading 6). That naming path (`md1_id`) is unchanged and is shared with the existing refusals.

## Suite
cargo-nextest is not installed, so I used the fallback. All runs were on the repo at 3676bae, toolchain 1.85.0 from `rust-toolchain.toml`.

- **Full suite:** `CARGO_TARGET_DIR=/home/claude/scratch-q39-review/target CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test --locked --workspace --no-fail-fast`, captured once to `/home/claude/scratch-q39-review/suite.log`.
  - Exit 0; 98 test binaries including doc-tests.
  - **1,676 passed, 0 failed, 29 ignored.** This matches the implementer's figures.
  - opt-level 2 and debug-assertions were kept. `--release` was not used.
  - I turned debuginfo off and used a scratch target because the disk (vda, about 4.6 GB free) filled up: my first run in the repo's 20 GB `target/` hit ENOSPC.
  - To recover, I deleted only regenerable cache: `target/debug/incremental`, and the 28 test binaries my aborted run had just built (listed in `/home/claude/scratch-q39-review/mine.txt`). The repo's `target/debug/mr` was relinked from HEAD by that run and works (`mr 0.1.0-dev`). The scratch target is deleted.
- **Q39 TRACE rows** by exact name (`^test <row> ... ok$`) in the captured log: **17 of 17** (14 new, 3 changed).
- **`cargo fmt --check`:** ok.
- **`cargo clippy --locked --all-targets -- -D warnings`:** ok (same scratch target and env).
- **Probe (M1):** a throwaway `crates/mr-cli/tests/zz_probe_q39.rs`, run with `cargo test --locked -p mr-cli --test zz_probe_q39 -- --nocapture` and deleted afterwards. Its output is in `/home/claude/scratch-q39-review/probe.log`.
- **Not run:** `ci/repro/vendor-freshness.sh`, which needs the network, and the manual lint; no dependency or flag changed.
- No background processes are left running.
