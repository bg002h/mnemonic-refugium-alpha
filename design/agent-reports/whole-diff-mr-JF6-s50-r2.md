C=0 I=0 M=1 N=3

# Whole-diff review: spec PR 50 build review r1 fold + spec PR 53 build readings, r2

Scope: `git diff 61d2cae 6e552a2` (RED `b11dec1`, master merge `1456a9e`, RED `533955d`, GREEN `fc5e599`, docs `6e552a2`), plus toolkit `e078e05..7e38936 -- docs/manual/src/40-cli-reference/45-mr.md`. I reviewed read-only in a worktree at `6e552a2`. Probe tests were added there only for the review, then reverted, and the worktree is now removed. Nothing was committed or edited in `/home/claude/mnemonic-refugium`.

## Critical
None.

## Important
None. The r1 I-1 fix holds on every route I tried (see "Checked and fine").

## Minor

### M-1. On a fingerprinted card, a `--seat-check` at an undecided seat says to compare with plate seat checks that are never printed
- **Where:** `crates/mr-codec/src/seating.rs` `apply_seat_checks`, the new undecided arm (~L1398–1402), next to `undecided_plate_lines` (~L1356).
- **The mismatch:**
  - `undecided_plate_lines` prints plate lines only for groups with a seat in `untied_possible_seats`. Choice 33 says there are none on a card that gives the group's seats a fingerprint.
  - The warning picks its text from `self.undecided.iter().any(|g| g.seats.contains(&i))` alone, so it always ends "compare it with each undecided plate's seat check".
- **Repro** (a probe on the `jf6_items.rs` helpers): `let mut fx = Fx::new(MULTI); fx.shared_path = true;`, three owner plates without a fingerprint (`plate_of(i, owner, false, None)`), then `export_tip(&fx, ["--keys", P0, P1, P2, "--try-seatings", "--seat-check", "@1=<sc of xpub 1>"])`.
  - It exits 0 and prints `seat @0..@2: undecided` with no `plate k: sc:…` line.
  - It also warns `seat @1: undecided, so `--seat-check` value 1 checks nothing: compare it with each undecided plate's seat check`.
  - So the user is told to compare with lines that do not exist.
- **Fix:** give the "compare it with each undecided plate's seat check" tail only when the group has a seat in `untied_possible_seats`. Otherwise use the plain "seat @i: undecided, so `--seat-check` value p checks nothing". `apply_seat_checks` has no card in scope, so either pass the open set in or record it on `Seating`. Add a row for the fingerprinted shared-path case and note it in E56 choice 34.

## Nit

- **N-1.** `crates/mr-codec/src/seating.rs:811`: `Some(f) if f.xpub != key.xpub` now also decides `rebound`, but it compares the whole `Xpub` (depth, parent fingerprint, child number, network). Every other comparison in the seater uses `same_key` (public key and chain code only; L775, L1618).
  - The risk: a bound key equal to a seed's fill but with other xpub metadata would count as rebound. Its seat would then lose the seed's tie and read "filled by …, sc:".
  - That only errs toward more caution, and I found no input that triggers it: mk1 plates and `[fp/path]xpub` records round-trip the full metadata. Still, use `!same_key(&f.xpub, &key.xpub)` for consistency.
- **N-2.** The TRACE heading for "Spec PR 50 build review r1 fold" says that at RED "the two force-chunked rows [failed] with the path cause or no chunking cause". In fact `jf6_s50r1_r2_force_chunked_md1_reads_the_chunking` printed "(its chunking)" at RED. The chunking cause was there under its old text, and the row failed on the rename to "the chunking". Only the path-convention row lacked a chunking cause (it printed the path cause). Reword it as "with the old cause text 'its chunking', or the path cause".
- **N-3.** Manual `45-mr.md` (`7e38936`, ~L2416) glosses "the chunking" as "the printed md1 is one string or other chunks".
  - Spec §6 (L13451–13456) says "or its strings are not the ones md-codec's `split` frames from its own bits".
  - A big chunk set of non-canonical bits, cut as `split` cuts it, prints "other chunks" but correctly gets no chunking cause (lib row `…_big_non_canonical_chunk_set_cut_as_split_reads_its_bits`).
  - Suggest: "and the printed md1 is one string, or your chunks are not the ones md-codec's `split` cuts from your card's bytes".

## Checked and fine

- **I-1 (`Seating::retie` at the end of `apply_bindings`).** Order: in both callers, `apply_bindings` runs inside `seat()`/`seat::run` before `apply_seat_checks` (`export.rs` L2248 then L1000; `seat.rs` L503 then L531). So no `--seat-check` is lost to the retie, and a matching value ties a bound seat. Routes probed on the GREEN build:
  - Full bindings in `export` and `member --for-spend`: "filled by plate k, sc:…" and no "confirmed".
  - Heir file: it holds the same filled lines.
  - Partial binding (`@1=` only), with and without `--try-seatings`: the bound seat is filled with its sc, the rest undecided with plate lines. `--for-spend` refuses the undecided seats.
  - Binding the same key back over a seed's seat: it stays "confirmed by plate 1", correctly tied, since `rebound` is not set when the xpub is equal.
  - Binding the same plate the rule seated, at an untied seat: still "filled by".
  - A foreign plate bound over a seed's seat: filled. With its own sc it reads "tied by `--seat-check`". With the seed's sc it is refused, naming plate 2's sc and not echoing the value, with "; or leave the value out".
  - Keyed seats: the binding only confirms or is set aside, and the seat is never untied.
  - `member`/`address` without `--for-spend`: bindings are not applied, the run is refused, nothing reads "confirmed".
- **No wrong demotion.** `retie` matches the old `Seater::untied`: `card.fingerprint(i)` equals `seat_fp[i]` gated on `has_fingerprints`. Seed seats, `Child` seats, keyed seats, seats with a non-zero fingerprint and witnessed seats are skipped, and `tied` is kept.
- **M-1 (`verify` with no keys or seeds).** A differing value at a keyed seat is refused in `export`'s text without the leave-out clause. A matching one passes. An unkeyed seat's value still warns. No value is echoed.
- **M-2 lines and N-1.** M-2 prints only seat checks, which E47 allows. N-1 refuses `@01=` and `@00=` as FORM, exit 2, not echoed, and `@0=` still works. N-2 is a comment only.
- **PR 53 (2), `keep_causes`.**
  - The order is paths, then bits, then chunking. The path cause appears exactly when `payload(md1, None, network) != md1.descriptor`. The chunking condition is `g != p && chunked && (printed.len()==1 || !split_framed)`. All of this matches the spec text and the Build impact.
  - `split_frames` matches `vendor/md-codec/src/chunk.rs` `split_with`: `div_ceil(SINGLE_STRING_PAYLOAD_BIT_LIMIT)` (0 becomes 1), `div_ceil` slices, and each chunk rewritten from its own header and bytes through `wrap_payload(37+8k)`.
  - Probe: I added a surplus symbol to a chunk with k ≡ 0 mod 5, where the extra symbol reads as a whole zero byte. md-codec refuses it ("TLV ordering violation"), so that case cannot be read as `split`'s framing.
  - The removed `create.rs` "its chunking" fallback and `bits_causes` lose nothing. Every case with differing strings now gets a cause, and the general line comes only when nothing differs. `p_differs` keeps its texts for the card's own report.
- **PR 53 (1), Jade.** Only the comment in `policy.rs` changed. The `tr()` row (all three warnings) and the `wsh()` row (no registrations line) pass.
- **PR 53 (3), executor-only plates.** One line per seat in seat order, then the note on the next line, once. The one-, two- and three-seat texts match §1a (L6093–6106): commas, "and" before the last seat, no Oxford comma. A fingerprinted card shows no note (`card_note`). A second helper gives no line and no note. E56 choices 29 and 30 are amended.
- **RED-ness.** I ran `git archive 533955d` (= `fc5e599^`) with the sources touched, so `mr` was rebuilt.
  - CLI: 11 failed and 5 passed.
  - Each failure is its own rule's: "confirmed by plate k" (×4 binding rows), "nothing fills it" with exit 0 for M-1, no plate line for M-2, `@01=` exit 0 for N-1, "(its chunking)" or the path cause for the force-chunked rows, choice 29's note for two and three seats.
  - The 5 passes are the declared guards: the member/address binding refusal, both Jade rows, the one-seat note, the second helper.
  - The 6 lib rows fail to compile at RED (no `keep_causes` or `KEEP_CAUSE_*`).
- **Re-pins.** GREEN's test diff is the two `m12_golden` snapshots (the two plate lines each) and a parenthesis in `to_bits`. The lib row `jf6_s50_6` was re-pinned at RED `533955d` ("the chunking"). `mr vectors --out` followed by `diff -r` against `crates/mr-codec/tests/vectors` is empty.
- **TRACE.** All 22 `jf6_s50r1_*` names exist once each (16 CLI, 6 lib) and pass. The spec line citations against `68bd8d6` that I spot-checked point at the quoted text.
- **E47 and fish.** No new printed commands, and no values echoed.
- **Manual.** No added line has a double-backtick span ending in "```". `--seat-check` coverage is unchanged.
- **Core rows.** `m14_regtest.rs` and `m15_offline.rs` use no `@i=` bindings, no undecided no-fingerprints groups and no `upgrade`, so they are unaffected. I did not run them (no bitcoind here).

## What I ran

- `df -h /`: 21G free. One target dir, `/home/claude/review-target-s50b`, built with `CARGO_PROFILE_{DEV,TEST}_DEBUG=0` (nextest is not installed).
- `cargo test --locked --workspace` at `6e552a2`, captured once: 2,855 passed, 0 failed, 31 ignored (2,833 + 22 new).
- `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings`: both clean.
- RED tree at `533955d` (sources touched): the `jf6_s50r1` CLI rows (11 failed, 5 passed, each message read) and the mr-codec `jf6_items` compile (2 errors, as declared).
- Probe tests, since reverted:
  - partial bindings, with and without `--try-seatings`, plus `--for-spend`
  - seed seat with the same key rebound, and the rule's plate rebound
  - keyed card with bindings
  - foreign plate bound over a seed's seat, plus `--seat-check` (right and wrong values)
  - heir file with bindings
  - fingerprinted shared-path undecided group plus `--seat-check` (M-1)
  - lib probe: surplus-symbol chunk (refused by md-codec)
- `mr vectors --out` followed by `diff -r`: empty.
- Cleanup: the worktree `/home/claude/review-s50b`, `/home/claude/review-target-s50b`, `/home/claude/rv-s50b` and the log files are removed.

Files cited: `crates/mr-codec/src/seating.rs` (L811, ~L1356, ~L1398), `crates/mr-codec/src/upgrade.rs`, `crates/mr-codec/src/kits.rs`, `crates/mr-cli/src/verify.rs`, `crates/mr-cli/src/export.rs`, `design/TRACE_mr_v0_1.md` (the "Spec PR 50 build review r1 fold" heading), `mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md` (~L2416).
