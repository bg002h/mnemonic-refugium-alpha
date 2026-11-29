C/I/M/N = 0/3/6/6

# Review r1: build plan for spec PR 76 (fold I readings)

- **Artifact:** `design/PLAN_build_fold-i-readings.md` and `scripts/plan-edits.py`, branch `plan/fold-i-readings`, head **`7d505ffc`** (draft PR #79).
- **Reviewer:** Opus 5.5, independent adversarial review. Effort is whatever the dispatch set; a session cannot read its own effort, so it is not stated here as fact.
- **Fold attribution:** n/a (round 1).
- **Question:** can a Sonnet implementer follow the plan literally and correctly build items (4), (6), (8), (9) and (11), with no judgement of its own?
- **Measured for this review:** `plan-edits.py --check` for steps R, G and B against snapshots of `3e8edd0a` and of `origin/master` `69014623`. Empty `--subst` values were tried on a scratch copy. A fresh Bash call was checked for which cargo and clippy it resolves.
- **Confirmed sound:**
  - G1's text matches spec §5c L14105-14108 byte for byte.
  - R7's 15 expected seats lines match Build impact (8) (a) to (e) exactly.
  - The count arithmetic in R8, R13, R14 and B10 is correct: 3,034 = 112 + 1,245 + 134 + 630 + 226 + 225 + 462. FI-4 is 28 and FIR is 7.
  - `lists_letter` is a superset of `RoleDecl::lists`. So the new T6 loop refuses only runs that `SeatUnlisted` already refused, and changes no outcome that used to succeed.
  - `mask_checks` is the only place T6 fires, so "wherever T6 fires" is covered.
  - The edit-ID counts (15/6/11/5) match the plan's headings.

## Important

### I-1: Edit B9 fails on current master; its replacement re-adds text that PR 78 removed

- **Where:** plan §5.3 Edit B9 (L1473-1485). Related: §1 "Base commit" (L35-37) and step 0's `--check` of step B (L324).
- **Failure:** PR 78 (`ab80c63b`, merged in `69014623`) rewrote the `mr-fold-i-root-mode` Status line that B9 finds. It dropped "; the toolkit manual is FI-12". Measured on a snapshot of `69014623`:

  ```
  B9 design/FOLLOWUPS.md: FAIL: its find block occurs 0 times, not once
  plan-edits: 1 of 11 edit(s) of step B cannot apply; nothing written
  ```

  §1 says the base is `origin/master` at this plan's merge, which is now at least `69014623`. So step 0's third check fails on every run, and the build halts at "stop and ask" before RED.
  
  Patching only the find block is not enough. B9's replacement still ends with "; the toolkit manual is FI-12)", which would put back the clause PR 78 deliberately deleted.
- **Fix:** rebase the plan branch onto `69014623`.
  - B9's find block becomes master's line: `- **Status:** \`open\` (built: items (2) to (14) above resolved; open only for (1)'s signet re-make \`owed-to-owner\`; the spec wordings were adopted by the spec "Build readings of fold I (spec PR 74)", item (11), and its three new texts are owed to the build in \`mr-fold-i-readings\`)`
  - Its replacement becomes the same line ending `… and its three new texts were built by \`mr-fold-i-readings\` (GREEN \`<GREEN>\`))`, with no FI-12 clause.
  - Re-run `--check` for step B with stand-in hashes against the new base.
  - B1-B8 still apply on master (measured), so no other edit changes.

### I-2: Steps 1-3 assume `export PATH` and `cd` from step 0 persist across calls, which they do not

- **Where:** §1 Toolchain (L51-62); §4 preamble (L292-297). The step 0 block (L301-311) is the only block that runs `cd` and `export PATH`. Steps 1, 2 and 3 (L333-339, L390-394, L429-456) run `cargo …` with neither.
- **Failure:** In Claude Code's Bash tool, environment variables never persist between calls, and a subagent's cwd resets every call. Measured in a fresh call on 13764k: `cargo 1.98.1 … (Arch Linux rust)`, `clippy 0.1.98`.
  - If an implementer runs step 3's block as printed, `cargo clippy --locked --all-targets -- -D warnings` runs clippy 0.1.98. That reports the 9 known errors in untouched code (papercut 2026-10-08), so the gate goes red.
  - Steps 1 and 2 build, format-check and test under 1.98, not the pinned 1.85.0. The close commit's message then says "toolchain 1.85.0, clippy 0.1.85" for runs that used neither.
  - `scripts/regtest-spend/run.sh` also inherits PATH.
  - If an implementer subagent's cwd resets, the relative `scripts/plan-edits.py`, `git add` and `git commit` run in whatever directory the agent started in, not in the build worktree.
  
  The §1 sentence "every cargo command … runs in a shell that first ran" is prose. The blocks the implementer actually runs break it ("Run what you print", RULES.md).
- **Fix:**
  - Start every block of steps 1, 2 and 3 with `cd /scratch/code/shibboleth/mr-fold-i-readings-build && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version`, with the expected `clippy 0.1.85 (4d91de4e48 2025-02-17)` restated.
  - Step 4's block already has its own `cd`.
  - Add a sentence to §4: "Run each fenced block as one Bash call; never split a block across calls."
  - Add `cargo clippy --version > target/gate/clippy-version.txt` to the step 3 gate, and paste that file into the close message instead of the hard-coded "clippy 0.1.85".

### I-3: `plan-edits.py` accepts an empty `--subst` value, and the plan's only guard cannot catch it

- **Where:** `scripts/plan-edits.py` L91-97, which accepts `KEY=` with an empty value. Plan step 3 (L429-437).
- **Failure:** step 3 sets `RED=$(…); GREEN=$(…)` on one line and uses `$RED`/`$GREEN` two lines later. If those lines run in different Bash calls (the same non-persistence as I-2), or `rev-parse` fails, the command becomes `--subst RED= --subst GREEN=`. Measured on a scratch copy of the base:
  - The script prints `plan-edits: applied 11 edit(s) of step B to 3 file(s)` and exits 0, which is exactly the plan's expected line.
  - The plan's guard `grep -n -e '<RED>' -e '<GREEN>' …` prints nothing, which is the plan's expected result.
  - FOLLOWUPS gets `resolved \`\``, TRACE gets `RED \`\`, GREEN \`\``, and the errata table gets empty Built cells.
  
  Every check passes and the wrong bookkeeping is committed and pushed. This is a false PASS from the very guard the plan offers ("a run without `--subst` would leave them").
- **Fix:**
  - In `plan-edits.py`, refuse an empty VALUE with exit 2: `plan-edits: --subst KEY=VALUE: VALUE is empty`.
  - In step 3, before the apply, add `test ${#RED} -eq 8 && test ${#GREEN} -eq 8 && echo hashes-ok` with expected output `hashes-ok`.
  - After the apply, add `grep -c "resolved \`$GREEN\`" design/FOLLOWUPS.md` with its expected count (B2, B3, B4 and B8 give 4). Also grep that `RED \`$RED\`` appears once in the TRACE file.

## Minor

- **M-1:** §4 steps 1-4 give each commit-message file *after* the block whose `git commit -F` reads it, and no step writes it. In steps 3 and 4 the `git push` in the same block runs even when that commit failed; step 4 would push a manual branch identical to toolkit master. Fix: add a "write the message file first" step, and chain `git commit -F … && git push …`.
- **M-2:** Decision 1 and edits B1 and B5 close items (4) and (11) `resolved <RED>`. Repo CLAUDE.md "Process gates" and RULES.md say each `owed-to-build` line is "closed by its GREEN commit". Either cite GREEN for all five items or cite Brian's ruling for the exception.
- **M-3:** §4 L296 "write what you saw in the status file" names no file. It should name `coordinator/status/mr-fold-i-readings-build.md` in the coordinator worktree.
- **M-4:** Step 5.3 says to add "one line under `mr-fold-i-deferred-minors`" for each review Minor or Nit, but gives no line format or position in that entry's **What** list. The implementer has to choose; give a template line.
- **M-5:** The T6 row and the hot-note row use root 1 only. A build that wrote the literal "root 1" in place of `r.n` or `x.n` would pass both. A two-root case, for example J3b with a no-role letter of FX4, would pin `<n>`. The code is given verbatim, so this is coverage only.
- **M-6:** No seats-lines row runs on a hot-seat card (for example J4 with `--root`), so the hot-seat exclusion in `seats_lines` (G4) is untested by any row.

## Nit

- **N-1:** §5.1 Edit R12 cites lines one off: row (a) should be L21780-21781, row (d) L21779-21780, row (e) L21778-21779. §1's "L9365-L9422" should start at about L9376. §7 claims every cited line was resolved by grep.
- **N-2:** `plan-edits.py` uses `read_text()` and `write_text()` with locale encoding and universal newlines. Pass `encoding="utf-8", newline=""` to keep the "byte for byte" claim.
- **N-3:** `plan-edits.py` accepts `--step ""`, which matches every edit. Validate `^[A-Z]$`.
- **N-4:** G2 leaves a ragged doc comment line (`/// \`map\` is \`--seat-map\` (the hot seat's`). Reflow it.
- **N-5:** R10 replaces the retired row's Quote with "—". TRACE's other retired rows (L1065, L1649) keep their quote and put the "was:" in Behaviour. This is harmless to the quote check but inconsistent.
- **N-6:** Steps 2 and 3 use the placeholder `'<the step 1 filter>'`, which the implementer must hand-copy. Define `FILTER='…'` once in each block instead.

0 / 3 / 6 / 6
