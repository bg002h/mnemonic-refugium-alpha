# Whole-diff review: mr#200 code-docs exemption (2c29dabfe)
Author: Sonnet 5.5 (claude-sonnet-5-5), medium. Diff: ci/code-docs-exempt.txt +3 only.

1. Regex `^scripts/plan-mr-wait-range-gate\.sh$` is anchored and dot-escaped. `git ls-files | grep -E` on it returns exactly one path, scripts/plan-mr-wait-range-gate.sh; no other tracked path contains "plan-mr-wait-range-gate".
2. `grep -rn plan-mr-wait-range .github ci` finds only the exemption line itself (no workflow, run-decision or ci script runs it). "Not run by CI" is true. No Makefile/justfile reference either.
3. Plant: untracked scripts/zz-plant.sh containing `cat FOLLOWUPS.md` -> `FAIL design/FOLLOWUPS.md is named at scripts/zz-plant.sh:2`, "1 docs file reference(s)", exit exit nonzero. The exemption silences no other file. (A first plant naming no docs file passed, as expected, since it was not a violation.)
Worktree removed; plant removed.

Minor: the comment "(local gate only)" omits the "run by hand ... reads FOLLOWUPS.md" reason that the sibling entry states; wording only.

0 C / 0 I / 1 M / 0 N
