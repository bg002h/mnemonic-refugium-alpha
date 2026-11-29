# Review: W1 Windows CI fix (mr PR #195), head 4ce813bd, base 2d461b5e

Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), medium. Re-review: no (first round).

Probe: scratch clone /scratch/cache/rv-w1/r, core.autocrlf=true, checked out the pre-step commit, converted Cargo.lock and 3 sitting fixtures to CRLF (stale state), checked out head, ran the step as written under `bash -e`. Result: rc=0, `git ls-files --eol` shows 0 files with attr `text eol=lf` and w/ not lf; Cargo.lock i/lf w/lf; 12 genuinely-CRLF-committed files (i/crlf) stay crlf (not masked or altered); 659 `-text` vendor files stay byte-verbatim (w/-text); untracked files untouched.

## Answers to the four checks
1. Placement: directly after checkout, before toolchain/build/test. `shell: bash` runs as `bash --noprofile --norc -eo pipefail`, so a failing git command fails the step and the job. No continue-on-error in the job. OK.
2. Re-normalises every tracked file (index emptied, so reset --hard writes all of them). No submodules (.gitmodules absent, 0 gitlinks). vendor/** is `-text`, so byte-verbatim, checksums intact. `target/` is outside the workspace on self-hosted (CARGO_TARGET_DIR) and untracked files are not touched by either command. OK.
3. No masking: committed-CRLF files keep CRLF; `git status --short` is informational only, and after reset --hard it is empty by construction, so failing on it would add nothing. A locked file on Windows makes reset fail and the job fail closed.
4. Other persistent runners: see Minor 2.

## Findings
Critical: none. Important: none.

Minor
- M1 ci.yml:~212 comment says "then a no-op" on a fresh checkout. It is not: every tracked file is rewritten (probe: Cargo.toml mtime changed), which costs time (about 17 s on this tree, 5k+ files incl. vendor) and bumps every workspace file mtime, so cargo rebuilds all workspace crates on every self-hosted run instead of only changed ones. Fails closed (slower, not wrong). Fix wording: "then it only rewrites the files (same content)". A cheaper alternative for later: run the step only when `git ls-files --eol` shows `i/lf` with `w/crlf` for an `eol=lf` attr file.
- M2 Test-macos (ci.yml, self-hosted Mac) and any self-hosted Linux job share the latent fault (stale files when .gitattributes changes after checkout); only reachable if a runner has autocrlf set or an earlier checkout used different attributes, so unlikely. Follow-up only.
- M3 An interrupted run between `git rm --cached` and `reset --hard` leaves an empty index; the next run's actions/checkout cleans and re-checks out, so self-healing. Noted, no action.

Nit
- N1 `git status --short` after reset --hard always prints nothing; harmless, could be dropped or kept as a log marker.

C / I / M / N
0 / 0 / 3 / 1
