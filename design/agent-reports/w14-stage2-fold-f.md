fold F: 10 items applied; 0 STOPs

Fold F of the W-14 stage 2 build (Sonnet xhigh), branch `build/w14-stage2`, started at head `89accf50` (checked). Texts were extracted byte-exact by script from `architect-2026-10-29-w14s2-build-stop-1.md` (item F) and `architect-2026-10-29-w14s2-owed.md` (Q1's FOLLOWUPS edit), never retyped. Every anchor was asserted to occur exactly once (F2: exactly twice, as the brief says).

Commits: fold F `0d7004f9` (message as item F gives it); FOLLOWUPS grade `399824e0`; this record is the third.

## Items
- F1 done: bullet inserted before `- **Deadlines are checked where a member is produced.**` (spec L25962-L25985), wrapped at 74 columns with a 2-space hanging indent (script check: no wrapped line starts like a list or heading).
- F2 done: 2 synopsis occurrences replaced (`create`, `upgrade`); `synopses.txt` untouched.
- F3 done: the re-mint item line text replaced.
- F4 done: bullet after the `--accept-creator-cannot-spend` help bullet, one line as given.
- F5 done: item 12 after item 11 of "The rules, where they live", one line as given.
- F6 done: item 16 after item 15 of Build impact, wrapped at 74 columns with a 4-space hanging indent (as items 13-15).
- F7 done: errata E62 item 12 between item 11 and "Review r1 (slices S1-S3) adds", one line as given.
- F8 done: `SPEC_mr_codec_api.md` §3.7 replacement.
- F9 done: (16) line after (15) in `w14-stage2-build-impact`; the "Also" bullet in `w14-stage2-typed-results`.
- F10 done: section before `## Counts per phase` (TRACE L7801-L7815): heading, paragraph, the stage 2 header and separator, 8 rows. `trace-runs-rows.txt` and `trace-runs-allowlist.txt` each gained their one line.
- FOLLOWUPS edit done (commit `399824e0`): `mr-verify-only-filled-unchecked-export` gained Where / Measured / Fix after What; its last four lines (Grade, Owning phase, Status, Tier) became the given four.

## Not given by the texts (derived or positional; no product content), for the coordinator to eyeball
- F10 rows' Line cells: computed by script, the line where each normalized quote starts in the edited spec (refused L25977, accepted L25982, after_2140_refused L25968, order L25970, rows L25972, upgrade L25963, help L35264, remint L29250).
- F10 rows' Spec § cells (the brief gives Test | Quote | Rule only): rows 1-6 `§6 *Late unlocks are refused*`, the help row `§11.2 *Help lines*` (F4's own heading), the remint row `§7 re-mint item` (F3's own words). The test-name cell is the name without backticks, as the other rows write it.
- F4, F5, F7, F8 and F10's paragraph are single long lines because the brief gives them as single lines and asks for wrapping only in F1 and F6.
- F9's "Also" bullet sits just before that entry's `Owning phase` line; the two trace-runs lines are appended at the end of their files (the allowlist after the last w14s2 owed line).

## Gate (run once, logs in the scratchpad)
- `python3 -I scripts/trace-quote-check.py`: exit 0. 4362 rows with a Quote column; 194 rows with a quote the spec does not hold (196 pieces: 0 new, 196 allowlisted); 0 stale; 0 unparsed. No allowlist entry added (no row stranded by F2-F3).
- `python3 -I scripts/trace-runs-check.py`: exit 0. 834 printed-command rows; 646 misses: 0 new, 646 allowlisted; 0 stale; 0 not listed; 0 unparsed (no row reported UNLISTED).
- `cargo nextest run --locked --workspace --no-fail-fast`: 4367 run, 4366 passed, 1 failed, 34 skipped; the one failure is `mr-codec::codec_tests w14s1_codec::w14s1_hdr_cards_unchanged_at_31_or_less` (stop-1, the builder fixes it next). No other failure.
- `git diff --stat 89accf50..HEAD` (before this record): `design/FOLLOWUPS.md`, `design/SPEC_ERRATA_mr_v0_1.md`, `design/SPEC_mr_codec_api.md`, `design/SPEC_refugium_mr1.md`, `design/TRACE_mr_v0_1.md`, `scripts/trace-runs-allowlist.txt`, `scripts/trace-runs-rows.txt` (77 insertions, 7 deletions). Nothing outside `design/` and `scripts/trace-runs-*.txt`; no quote allowlist change.
