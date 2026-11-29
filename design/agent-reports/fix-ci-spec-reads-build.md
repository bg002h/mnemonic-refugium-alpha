# fix-ci-spec-reads build: STOPPED at step 3 (no edit, commit, push or PR)

Repo bg002h/mnemonic-refugium. Worktree /scratch/code/shibboleth/mr-fix-ci-spec-reads, branch fix/ci-spec-reads from origin/master 922027fe. Nothing edited.

Step 2: PASS. ci.yml lines 18 and 20 are exactly `    paths-ignore: ['design/**', '**/*.md']`. `grep -n -E 'paths|design/|\.md'` shows only those two lines as filters (other hits are comments, lines 8, 44, 78).

Step 3: STOP. Every hit of the git grep is a comment/doc comment or a write (coordinator/tools/bi_note.py:30-31 only writes) EXCEPT:
- scripts/api-provenance.py:65 `git ls-tree -r --name-only {base}:design/agent-reports` and :70 `git show {base}:design/agent-reports/{n}` READ design/agent-reports/ (reads git objects at --base, not the working tree).
Context: no workflow runs it (git grep shows no .github reference). It is run only by the plan/spec of the mr-codec-api work (design/PLAN_build_mr-codec-api.md:410, design/SPEC_mr_codec_api.md:678 and :1529: `python3 scripts/api-provenance.py --base f8f8b786 --check`). Because it reads git objects at a fixed base, a new agent-report would not change its output, but the rule says STOP on any reader, so the choice is Brian's.

Step 4 onward: not run. PR number: none.

## Step 3 decided; steps 4-7

Step 3 STOP is DECIDED by the coordinator (2026-10-21): scripts/api-provenance.py reads design/agent-reports via `git ls-tree`/`git show` at a fixed `--base` commit, not the working tree, and no workflow runs it; so ignoring design/agent-reports/** in CI cannot hide a breakage it would catch. It does not count. Proceed.

Step 1 done: both `paths-ignore` lines in .github/workflows/ci.yml (push, pull_request) are now `['design/agent-reports/**', 'design/FOLLOWUPS.md']`; a two-line comment sits above the push line's paths-ignore.

Step 2 outputs:
- yaml: `['design/agent-reports/**', 'design/FOLLOWUPS.md'] ['design/agent-reports/**', 'design/FOLLOWUPS.md']`
- actionlint (/usr/bin/actionlint) on ci.yml: no output, rc=0
- `git diff --stat`: `.github/workflows/ci.yml | 6 ++++--` (1 file changed, 4 insertions, 2 deletions)

Steps 4-7: ci.yml committed alone, then this report committed alone, pushed, draft PR opened (PR number and heads are in the hand-back).
