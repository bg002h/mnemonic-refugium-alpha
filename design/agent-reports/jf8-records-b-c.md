# JF8 records edit, Tasks B and C

Base `8dfd13b4`. Commits: B `e48444f3`, C `f340c62e`. Only FOLLOWUPS, errata and TRACE changed (plus this report).

## Task B (rule 4), commit e48444f3
New FOLLOWUPS entries, one line per numbered Build impact item, shas checked with `git cat-file -t`:
- `mr-spec-pr63-build-items`: (2), (3), (4), (6), (9), (10) resolved `cacacc48`; (1), (5), (7), (8) resolved (no build, reasons given).
- `mr-spec-pr64-build-items`: (1) `d2fe24e7`; (2) to (6), (8), (10) to (14) `0c55ee0c`; (7) `d2fe24e7` (guards `df1ded6d`); (9) `8f61d224`; (15), (16) no build.
- `mr-spec-pr65-build-items`: (1) `8f61d224`.
- PR 64 (7): no part found unbuilt (every site and named test has a row). J2's `repro8.sh` is outside the repo and was not run (jf8-C-build "Not done"); recorded in the line.
- Spec-thread items kept `open`, pointing to their own entries (ST-B1..B10, ST-C1..C13, ST-B8, `mr-bag-own-seed-zero-fingerprint`). Entry status `open` for that reason only.
- No sha marked unverified. Toolkit manual commits are not cited (other repo).

## Task C, commit f340c62e
1. r6 entry: added `- **Status:** resolved 7bcd1e5e` (last GREEN listed in the entry).
2. r7 entry: title now "R7-1 and R7-2 Important, Minors R7-3 … R7-22"; the body bullet that called R7-3..5 Importants fixed the same way (FIXLIST-r7 severities: R7-1, R7-2 Important; R7-3..5 Minor).
3. Errata E57 R7-1: added a Severity paragraph, "Important, not Critical" (Brian, decision card, 2026-10-06 07:46 UTC).
4. New `mr-heir-walkthrough-page` (cross-repo, toolkit `docs/manual/src/30-workflows/`), open, owning phase none; context from E54 choice 10, r4 entry, J3 r8, FIXLIST-r8.
5. TRACE rows (at 8dfd13b4 lines 5013, 5015, 5016, 5017, 5019, the `jf8_pr64_9_*` bag-step rows): Line and Quote columns now cite spec PR 65's text at L11901-11907 / L11946-11949; each new quote verified as a substring of the spec by script; rule cells reworded only where they credited PR 64. Row names and counts unchanged. Binary strings checked (`kits.rs` `bag_step`, `seat.rs`, `plates.rs`): consistent with the rule cells.
   - Not touched: rows 5014 and 5018 still cite the old line numbers L11853-11855 / L11848-11855 (their quotes are still current text).

## Checks
No bare angle brackets outside code spans in added lines (script). `git diff --stat`: three design files only.
