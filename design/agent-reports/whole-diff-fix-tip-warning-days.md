r1: 0C/0I/0M/1N

# Whole-diff review: mnemonic-refugium #108 (`fix/tip-warning-days`)

Reviewer: Opus, medium effort, 2026-10-25. Head b13dc520 (fix a33c4ddf), vs
origin/master. Brief `coordinator/briefs/combined-57-108-review.md`.

Diff: `crates/mr-codec/src/tip.rs` L238 "more than 180" -> "more than 180 days";
`m9_tip_refusal_anchor_age`'s expected line updated; new test
`tip_warning_names_days_unit`.

Run here: `cargo fmt --check` ok; `cargo nextest run --locked -p mr-codec -E
'test(/m9_tip::/)'`: 9 run, 9 passed (incl. the new test).

Who else prints, quotes, parses or snapshots the line (grep for "more than 180",
"extrapolated at 10 minutes", "disagree by"):
- mnemonic-refugium: the spec, errata and TRACE quote only "by more than 180 days"
  prose, never the printed line; no insta snapshot holds it; mr-cli tests
  (`jf2_items`, `jf5_items`, `m13a_create_core`, `m13b_upgrade_guard`) and
  mr-codec `jf2_items` match the substring "disagree by", unaffected.
- mnemonic-toolkit manual (`docs/manual/src/40-cli-reference/`) and descriptor-mnemonic:
  no match; no manual lockstep owed (no flag or quoted text changed).
- refugium-wallet: no test quotes the line; its spec quotes only the prefix "…disagree by
  2,222 days with this release's anchor"; `spec-d24-e35-check.py` refuses an unsuffixed
  quote. 922027fe..a33c4ddf changes nothing else in mr-codec, so #57's item 8 bump moves
  only this line.

Can the new test fail: yes; reverting `tip.rs` fails it (the implementer's RED is
recorded in `design/agent-reports/fix-tip-warning-days.md`).

## Nit

- N-1 [a33c4ddf] `tip_warning_names_days_unit` repeats the exact fixture and first-line assertion of `m9_tip_refusal_anchor_age` (both fail on a revert); redundant, harmless.
