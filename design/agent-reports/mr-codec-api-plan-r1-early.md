r1-early: 0C/1I/2M/1N

# mr-codec API build plan, review r1, slice `early`

Reviewer: Opus, medium effort, 2026-10-19. Artifact:
`design/PLAN_build_mr-codec-api.md` at `8da7efe7` (branch
`plan/mr-codec-api`). Slice: setup (preamble, §1 to §5), step 0 (P0),
step 1 (P1, golden corpus), step 2 (P2, letter S), steps 3 to 5 (B1 to B3,
letters R, I, V). Read-only; probes ran in a private clone
(`/scratch/code/shibboleth/review-apiplan-r1-early-target`, removed).

## Probes run (machine-checked, not reviewed by eye)

- **Edit blocks reproduce the replay, from the plan file at HEAD.** On a
  checkout of the replay's P1 `8ed5e0f8`, applying `plan-edits.py --step S`
  (plan at `8da7efe7`), then `cargo fmt --all`, gives a `crates/` tree
  equal to the replay's P2 `a6f21f0b`. The same holds for R (with the
  `touch` of B1-1) to B1 `5e9dbe66`, I (with B2-1's `touch`) to B2
  `a3ce2048`, and V to B3 `84273521`. The printed `applied <n> edit(s) of
  step <X> to <f> file(s)` lines (6/3, 89/17, 76/13, 10/4) and the printed
  `git status --short` lists are exact. Without B1-1's `touch`, R fails
  closed (`1 of 89 edit(s) ... cannot apply; nothing written`).
- **P0-1 and P0-2 run as printed** (run-block.py from the clone at
  `8da7efe7`): every expected line appears, in order (toolchain lines,
  nextest 0.9.140, `0`, `spec-merged`, `inputs-checked`, `OK`, the S
  `--check` line, `trailers-present`; `api-items build exit 0`,
  `moves.tsv: ok`, `provenance: ok`, `api-move-check self-test: ok (1 pass
  case, 15 fail cases)`). The tree stayed clean (`scripts/api-items/target`
  and `__pycache__` are ignored), so P0's COMMIT `0` holds.
- **P0-3's inputs exist:** `/scratch/code/shibboleth/mr-api-baseline` is
  clean at `f8f8b786…` and its binary prints `mr 0.1.0-dev (f8f8b786)`.
- **GATE-3's checker can fail.** Extracted verbatim from the plan and run
  on copies of the replay's B1 logs: unmodified gives `step-ok`; each of
  these mutations gives `step-FAIL`: nextest count 4208, a failed test,
  golden `differ: 1`, golden `compared: 15524`, regtest 30 of 31, `clippy
  exit 101`, a missing `regtest exit` line, trace `1 new`, doc tests 0
  passed.
- **Plan vs spec, B1 to B3:** the replay's `request.rs` equals the stub's
  `app::request` body (whitespace and trailing commas aside; `use` and
  `//!` lines as spec §5.4 B1 step 1); `io.rs` at B3 equals the stub's
  `app::io` less exactly `NO_HEIR_FILE` and `ScriptedIo` (spec §5.4 B2
  step 1, B3); the P2 helpers contain spec §5.3's two texts exactly; the
  `main.rs` `mod` placements, `#[allow(clippy::too_many_arguments)]` before
  `fn finish(`, the four `pub(crate)` of §4.2, `upgrade.rs`'s `TerminalIo`
  and B3's three calls and two `use` lines are as the spec states.
- GATE-3 timing in the replay (P2 to B3): about 210 s, well inside a
  600 s foreground timeout.

## Important

### I-1 [fold] The plan says the build waits for MD-P1, and also that MD-P1 is ruled

**Location.** Preamble "Status" paragraph (plan lines 12-13, from
`7d6037b9`) and §9's lead sentence (plan line 6681, from `7d6037b9`),
against §9's MD-P1 entry (line 6683, `8da7efe7`).

**Failure.** Status says: "**The build does not start before Brian rules
on §9's MD-P1**". §9 opens: "One is open; the build waits for it." The
entry beneath then says "**RULED (a) by Brian 2026-10-19 ...**". A literal
implementer meets the first two before the third, and spec §12 makes "a
must-decide of section 10 is still open" a STOP; plan §7 makes "a step is
silent" a STOP. Whether the build may start is left to the implementer's
judgement, on the plan's first page. It fails closed (a stop and ask),
but every implementer reaches it, so the likelihood test does not apply.

**Fix text.**
- Status: replace "**The build does not start before Brian rules on §9's
  MD-P1** (entropy in argv in PAR-5 and PAR-6)." with "§9's one
  must-decide, MD-P1 (entropy in argv in PAR-5 and PAR-6), is ruled (a)
  (Brian, 2026-10-19); nothing is open."
- §9: replace "One is open; the build waits for it." with "One was open,
  MD-P1, and Brian has ruled it (below); none is open."
- Make both changes in `design/mr-codec-api/plan/plan.in.md` too (see
  M-1), then reassemble.

## Minor

- M-1 [fold] `8da7efe7` edited only the assembled plan: `plan.in.md` (line
  1094) lacks the "RULED (a)" sentence, so the next `assemble.py` run (any
  r1 fold) silently drops Brian's ruling from the plan.
- M-2 [pre-existing] D8 says that otherwise step 0 "makes" the baseline
  worktree, but P0-3 makes it only when the folder is missing. An existing
  folder that is dirty or at another commit is not repaired; the printed
  sha or `0` then differs, and the build stops. It fails closed and needs an
  unusual prior state; D8's wording should say "otherwise stop (§7)".

## Nit

- N-1 [pre-existing] GATE-3's nextest regex accepts any parenthesised note
  after `passed`, `(1 flaky)` included. This cannot happen today: the
  workspace has no nextest retry config, so no test can pass on a retry.
