C=0 I=0 M=0 N=2

# Whole-diff review, JF7 whole-round review r2 fold (round r3)

Scope: `102ea1df..ff8d09bc` (RED `223922b2`, GREEN `9396ba42`, docs `7279ea31`, report `ff8d09bc`) and toolkit `b5cb03e7`. Worktree `mnemonic-refugium-recheck-round-r3`, detached at `ff8d09bc`, left unchanged. Builds ran under fresh target dirs in `/scratch/code/shibboleth/`, plus a `git archive` copy of `223922b2` for the RED run. All of it is deleted. No probe files were needed.

## Critical

None.

## Important

None.

## Minor

None.

## Nit

### N-1. The JF7 `Status` line in FOLLOWUPS does not mention the r2 fold.
- **Where:** `design/FOLLOWUPS.md:850`. It still reads "`resolved 65ea7852` (… the whole-round review r1 resolved; …)".
- **Detail:** the new r2 bullet above it and the closed residual item are correct. The r1 fold added its clause to this line, so the r2 fold leaves the one-line summary one fold behind. Docs only.

### N-2. The manual sentence "a record where a key is needed is refused with the same line" now reads as if the new clause applies there.
- **Where:** toolkit `docs/manual/src/40-cli-reference/45-mr.md`, the sentence that ends the revised bullet.
- **Detail:** the sentence was there before the fold. The refusal it points at, `RecordNotAKey` (`plates.rs:2095`, `error.rs:3544`), prints "(`mk encode` mints it from the record): …" with no clause. That line carries the record's own declared fingerprint, not the card's. It is not the unchecked-xpub-under-the-card's-fingerprint shape, so it is not a finding. "The same line" now sits right after a clause the record refusal does not have. "the same `mk encode` command" would be unambiguous.

## Verified

**Q1. The two refusals agree, and no ready mint command stamps the card's fingerprint on an unchecked xpub.**
- I grepped every `mint_for_xpub`, `mint_for`, `mint_command`, `mk_encode_cmd` and "mint it" site under `crates/*/src`.
  - `Seater::mint_for_xpub` (`seating.rs:4003`) has two callers: `no_fingerprint_seed` (`seating.rs:3886`, feeding `error.rs:3768`) and `mint_for`. `mint_for` has one caller: the missing-seat refusal (`seating.rs:4438`, feeding `error.rs:3645`).
  - Both texts now read ", or, once its seat check matches the seat holder's (a plate minted from a record is only filled: nothing on this card ties its key to this wallet), mint it…". The only difference is the tail, "mint it from the record" against "mint it".
  - `Error::SeatNoFingerprintSeed` is built at one place and rendered by one tail function, `seat_no_fp_seed_tail`, which the fold edited.
  - `plates::mint_command` has one other caller, in `keys_for_card` for `RecordNotAKey`. It uses the record's own fingerprint (see N-2), so it is not this class.
  - `create`'s `mk_encode_cmd` mints from keys `create` derived or was given as its own, which is outside this question.
- `git diff --stat` for the source dirs shows `error.rs` only (6 insertions, 1 deletion). `seating.rs` is unchanged, as the fold report says.

**Q2. The vector changes are text only.**
- `git diff --stat 102ea1df ff8d09bc` over the vectors dir: exactly two files, one line each.
- I applied the one substitution (", or mint it: " to the new clause) to both files at `102ea1df` and diffed them against HEAD. Both are identical after it, so no key, address, seating outcome or other field changed.
- I ran `mr vectors --out DIR` from the built head and ran `diff -rq` against the committed vectors dir. Both hold 438 files and the diff is clean (rc 0).

**Q3. The RED row fails for its own reason.**
- `223922b2` changes only `crates/mr-cli/tests/jf7_rr.rs` (+46).
- Run against a copy of it with a fresh target dir, the row fails at `jf7_rr.rs:525`, the assertion `!t.contains(", or mint it: `mk encode")`, on `member` first. The first assertion, the "no given seed has its fingerprint" check, passed, and the printed refusal is the old text. This matches the fold report.
- At the head, the row passes: the full suite is 3131 run, 3131 passed, 31 skipped.
- Method note: my first RED run reused the head's target dir and reported a false PASS from a stale cached `mr-codec`. I discarded it and reran in its own dir.

**Q4. The re-pinned assertion at `m10a_seating.rs:2279` was not weakened.**
- It is still `got.starts_with(&want)` plus `got.contains("--origin-fingerprint ")`.
- Only the literal changed: the old ", or mint it: `mk encode --xpub " became the new clause and then the same ending. The pinned prefix is longer than before.

**Q5. Docs against the tools.**
- **TRACE counts, by script:**
  - The 22 phase rows each have columns D to A summing to Rows (0 mismatches).
  - Column totals match the Total row: Rows 2455, D 99, P 854, W 125, O 521, F 226, V 215, A 415, last column 14.
  - JF7 is 114 and P is 854, as stated.
  - `jf7_rr2_m1_wrong_seed_refusal_offers_the_mint_line_only_after_the_comparison` appears once as a `fn` and once as a row.
  - Every `fn jf7_` in `jf7_rr.rs` has exactly one TRACE row.
  - Across `crates/*/tests/jf7_*.rs` the 113 `jf7_`-named TRACE rows and the 113 fns match one to one. JF7's count of 114 is therefore one more than that, the same as the 113 against 112 before the fold, so the offset is not from this fold.
- **E57:**
  - The "Whole-round review r2 fold" section's claims hold: one `jf7_rr2_` row, failing at RED at its own assertion, vectors differing in those two files alone, and the prefix re-pinned.
  - The N-1 fix (`<helper>` in a code span) is in place at the B I1 reading.
  - The spec-thread item 4 addition is consistent.
- **FOLLOWUPS:** `mr-mint-line-after-fingerprint-mismatch-from-unverified-key` is `resolved 9396ba42`, and its fix idea matches what was built. See N-1 for the Status line.
- **Manual (`b5cb03e7`):**
  - The new clause matches the binary's text word for word. The `mk encode --xpub <xpub> --origin-fingerprint <fp> --origin-path "m/…" --policy-id-stub <stub>` form matches `plates::mint_command`.
  - The double-backtick span is well formed.
  - The toolkit commit touches `45-mr.md` only.
  - I did not rerun `make lint`; the caller's exit 0 is taken as settled.
- **Not rerun:** Core 31/31 and the gate's other steps (fmt, clippy, rustdoc, vendor). Only the workspace nextest was run here.
