C=0 I=0 M=0 N=1

# Whole-diff review: JF8 Part B, round 2 (fold re-check)

Range `106ef840..0afdc58f`, folding `whole-diff-mr-JF8-B-r1.md`. Read-only, in
`mnemonic-refugium-recheck-jf8b` at `0afdc58f`. Throwaway probe reverted
(`git status` clean); target dir removed.

## Critical

None.

## Important

None.

## Minor

None.

## Nit

**N-1. The new `why` is an internal-fault text, not a next step.**
`crates/mr-codec/src/kits.rs:2805-2808`: "the record does not end in its xpub"
reads under "`--seat-lines` line 1: not a seat-key line (...)", on `create` and
`upgrade` runs that take no `--seat-lines`. The error is unreachable in a valid
run (see N-4 below), so no user sees it. Only if it ever fired would the text
mislead and name no remedy (E47 wants a next step). No change needed.

## Verified

- **N-2: `plan_record` is the only record-parent caller.** `grep hot_on_plan`
  in `crates` finds two call sites: `plan_hot_child` (history.rs:1019, always
  `Parent::Seed`) and `plan_record` (history.rs:1132, `Parent::Record`; it sets
  `plan.tried = rec.tried.clone()` at :1133). The other hits are a test helper
  in `m10b_kitnotes.rs` that shadows the name. Probe: the real-binary row
  `jf8_pr63_10b_hot_on_record_run_note_lists_its_tried_children` (a `--hot-on`
  record run with tried child A/12/0, asserting ", and A/12/0 as its tried, not
  used children") passes at `0afdc58f`, so the note still names its tried
  children. The erratum rewording (E58 Part B, ~L12621-12624) is accurate.
- **N-3: the assertion is not vacuous.** A probe added
  `assert!(alice.matches("mk encode --xpub ").count() >= 1)` to the test: it
  passed. Raised to `>= 99` it failed, so the count is at least 1 and below 99.
  The block holds the bag step's `mk encode --xpub XPUB --privacy-preserving`
  (the same string the preceding `contains` pins), so `match_indices` yields at
  least one item and `.all` checks it. A `tpub`/`xpub` literal there would make
  `starts_with("XPUB")` false and the test fail, on any network.
- **N-4: no false refusal.** `rec` is `format!("@j=[fp/path]{}", parsed.xpub)`;
  `parsed.xpub` is parsed from `line_text`, which printed `xpub` with the same
  `Display`. Base58 is canonical and the network version bytes round-trip
  (regtest and signet both print `tpub`), so `strip_suffix(xpub.to_string())`
  always succeeds in a valid run. The three `jf8_pr63_3_*` rows and `jf6_s50_13a`
  pass; the stated gate is 3175/3175.
- **TRACE counts.** The edit changes one row's cite only (2 changed lines, one
  `-` and one `+`). Summing the per-phase rows by script gives Rows 2497,
  D 99, P 893, W 125, O 524, F 226, V 215, A 415, equal to the Total row. The
  JF8 phase row says 25 and the JF8 Part B table has 25 `jf8_pr63` rows. The
  cite L11340-11341 matches `SPEC_refugium_mr1.md` (the quote "when the md1
  declares no fingerprint for the seat" spans L11340-11341).
- **E58 text.** The M-1 addition ("`address` and plain `member` show the same
  doubling (the run's line, then the refusal)") matches r1's probe and keeps the
  `member --for-spend` three-times claim. The new "review r1 fold" block lists
  M-1, N-1..N-5 and each matches the diff. FOLLOWUPS ST-B2 carries the same
  addition plus N-5. No other design text still credits `hot_on_plan` with the
  tried children.
