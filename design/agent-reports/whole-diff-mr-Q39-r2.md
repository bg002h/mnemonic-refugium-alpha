**Q39 review r2 (Sonnet, Minor/Nit re-check): GREEN (0C, 0I, 0M, 0N)**

(Persisted verbatim by the build thread.)

I edited, committed and pushed nothing, and wrote no probe file. Refugium stayed at 41cb9bc and the toolkit at 8e65756; `git status` is clean.

## Per-finding status

**M1 (md1 given twice): resolved.**
- **Key.** `crosscard_impossible` (create.rs) now groups the md1 `given` entries by `Given::entry`, a `BundleEntry`. This is the `PartialEq` identity that `kitrun::merge` lists once (`out.contains(&e)`).
- **Order.** Entries are kept in first-appearance order, and one line is printed per group, named by the first occurrence.
- **Name.** `Given::name` (sibling.rs L536-544) is `md1 {prefix:08x}`, built from the same 32-bit prefix as the entry. Grouping by entry therefore equals grouping by the printed name, so the line text is unchanged.
- **No false merge.** The prefix comes from `md1_id`: the `WalletPolicyId` for a wallet policy, else the template id. Two distinct md1 cards merge only on a 32-bit-prefix collision, which TRACE and errata E47 document, and in that case the bundle list merges them too.
- **Seat count.** `decided()` is guarded by `j < g.paths.len()`, so a seat index beyond one occurrence's seat count is not decided by it. The seat range is `0..max(paths.len())`, so no panic and no lost seat.
- **Seat rule.** A seat is listed only if no occurrence has a real fingerprint, an identified key, or candidate keys for it. This is the same three-part rule as before, now applied across occurrences.
- **Tests.** The 3 new tests cover:
  - the same md1 given twice: one line, and it keeps its first place when another md1 comes between;
  - `@0=` on the first occurrence only, then on the second only: "@1 and @2";
  - `@0=` on one occurrence and `@1=` on the other: "@2";
  - the `upgrade` variant.
- **Docs.** The code comment, E47, FOLLOWUPS and the toolkit manual all agree with the code.

**M2 (TRACE re-anchoring): resolved.** I took the spec from `git show e0fad4c:design/SPEC_refugium_mr1.md` and checked the quotes against it. All are verbatim at the cited lines:
- L7480 "`mr` prints that the cross-card check was not" (`m13a_create_print_crosscard_impossible`)
- L7486 "`00000000` counts as no fingerprint there" (`m13a_create_crosscard_impossible_zero_fingerprints`)
- L7487 "card's Pubkeys TLV keys is decided" (`m13a_create_crosscard_impossible_tlv_keyed_md1`)
- L7482 "one line per card" (the 3 new rows)

Each rule cell names its old anchor.

**N1: resolved.** The M13b r5 log entry now reads "(removed by the Q39 build, 1767caa)".

**N2: resolved.**
- The note now says "recounted by the same parse".
- I recounted by parsing 8-column rows, splitting on unescaped `|`, excluding RETIRED rows and headers.
  - **Totals:** 1,612 rows. P 376, W 66, O 320, F 196, V 192, A 367, D 95.
  - **M13a:** 313 rows (P 117, W 18, O 105, F 53, V 5, A 15).
  - **M13b:** 175 rows (P 56, W 4, O 30, F 53, V 6, A 26).
- These match the implementer's figures and the TRACE table, and no row name is duplicated.

**N3: resolved.** The toolkit `45-mr.md` paragraph is re-wrapped. The only content change is the sentence "One md1 given twice (as `--sibling` and `--bundle-card`, say) is one card: one line, at its first appearance, listing a seat only if no occurrence decides it", which matches the code.

## New findings
None. I checked the fold diff for these and found nothing:
- `gs[0].name` is always present, because a group is only created when a first element is pushed.
- Output stays on the same `Report::lines` stdout path.
- Public API and flags are unchanged, so there is no manual flag-coverage or GUI schema-mirror lockstep.
- One observation, not a finding: two non-wallet-policy md1s with an identical template id but different Fingerprints TLVs share one bundle entry, so they would also share one line. This is the same identity the bundle list already merges on, i.e. the documented prefix-collision case. I did not probe it.

## Suite
- **Full suite:** `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`, run once and captured to `/home/claude/scratch-q39-r2/suite.log`.
  - Exit 0; 98 test binaries including doc-tests.
  - **1,679 passed, 0 failed, 29 ignored.** This matches the implementer's figures.
  - No FAILED or panic lines in the log.
- **Q39 TRACE rows by exact name** (`^test <row> ... ok$` in that log): **20 of 20** (14 new, 3 changed, 3 fold rows).
- **`cargo fmt --check`:** ok.
- **`CARGO_INCREMENTAL=0 cargo clippy --locked --all-targets -- -D warnings`:** clean. The run finished in 0.20s because it reused the suite's build artifacts.
- **Not run:** `ci/repro/vendor-freshness.sh` (needs the network; no dependency change) and the manual lint.
- **Build constraints.** No `--release`, nothing built under `/tmp`, and no nextest.
