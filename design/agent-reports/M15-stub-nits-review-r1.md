# M15 stub-nits fold: review r1 (diff fd42778..HEAD, commit 6f7cbd1)

Verdict: GREEN. No Critical, Important or Minor findings. One Nit.

## Checks
- Selftest run once: 86/86 passed.
- m-1 (comments): addressed. run.sh now says that since PR 39 mr writes both texts with no bare 0/1 in the t:/l:/u:/and_n positions and that the conversion is a defence. selftest.sh tsugar comment now calls it pre-PR-39 / synthetic and says mr at HEAD writes both texts sugared. This matches report m-1 and its suggested fix. The phrases "(a typed template's t:/l:/u:)" and "still can be" are gone.
- m-2 (rename): addressed. Test is now t_cc_file_sugared_wrapper_has_no_bare_01; cc_sugar_inputs comment says "tsugar ... (not mr's current output)". Grep of the repo (incl. design/, README, scripts, crates; excluding target/vendor/.git) finds no live reference to the old name t_cc_file_added_wait_has_no_bare_01. The only hits are historical text in design/agent-reports/M15-stub-refresh-review-r1.md (finding title) and a shorthand "added_wait_no_bare_01" in M15-cc-sugared-review-r3.md; both are frozen review records and should not be edited. Test functions are discovered by t_ prefix, so no registry needs updating.
- n-1 (assertion): addressed. The new string ends `...tpubDB/<6;7>/*),after(1325536))))#`. coldcard_file writes `"$sd#<checksum>"` (run.sh ~381/385), so the text before '#' is the sugared descriptor with keys swapped. The stub addwait descriptor is `...tpubCB/6/*),after(1325536))))#rrrrrrrr`: after(1325536) plus and_v, andor and wsh closers is 4 parens before '#', matching the string. The passing selftest confirms the match. Strictly stronger than before; no wrong-after() mutation can survive now.
- n-2 (overstatement): addressed. "passes through unchanged" became "passes through with only its keys swapped".
- No test weakened: no assertion removed; the only assertion change is the extension in n-1. Test count unchanged (86).

## Nit
- N-1: the run.sh comment line "policy text (same script). Without --as descriptor text it falls back to" is now longer than the surrounding wrapped comment lines (reflow left one over-long line). Cosmetic only.
