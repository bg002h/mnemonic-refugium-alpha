Claude Haiku 5.5, claude-haiku-5-5

# Transcription fold: W1p0 whole-diff s2 I-1 and Minors (M2, M3, N1, N2)

Brief: `C/briefs/fold-w1p0-s2.md` (C = coordinator dir). Review: `C/agent-reports/whole-diff-w1p0-s2.md` (0C/1I/3M/2N).
Base: 57391cfefe7426d9f17da0a5bf8485838c234939 (PR #186 head before this fold, branch build/w1-phase0).

## Commits (in order)
- c2e27495cdb04b269c98d3ad68cb0dbf661c4289: `test: W1p0 s2 I-1, ST-RR-06 (c) typed != stored leg in typed_numbering_leg` (test only; applies `I1-st-rr-06-c-typed-leg.patch`, 10 insertions in `crates/mr-cli/tests/w1p0_root_record.rs`).
- 85be2eb2d2577ddf1a10ae1e1a5d0156fe0e2352: `docs: W1p0 s2 Minors and Nits filed (deferred-minor)` (four lines in `design/FOLLOWUPS.md` after `w1p0-s1-n1`: `w1p0-s2-m2`, `w1p0-s2-m3`, `w1p0-s2-n1`, `w1p0-s2-n2`, text taken verbatim from report lines 70-73 after each label).

## Check
- `fold-check.sh` on 57391cfe with `fixtexts.txt`: rc=0. Output file `/scratch/cache/w1p0-s2-fold/check.txt`; gate and red outputs under `/scratch/cache/fold-check.g4lLFV/`. Result: `PASS (1 fixes, 2 files changed, 2 commands)`.
- Toolchain: cargo 1.85.0, matches `rust-toolchain.toml`.
- No RED run before the test patch: the patch adds a regression leg for behaviour the review says production already has (I-1 survived), so no RED state exists to show. The fixtexts red row (`ms_rr_record_check`) passed on the fold head.

## Push
- `git push origin HEAD:refs/heads/build/w1-phase0` done for 85be2eb2d (check passed on this head).
- PR #186 body: M1 applied (`Gate at 29183b0f4` replaced with `Gate at 29183b0f4 (re-run on 57391cfe, same results)`), verified on the PR.

## STOPs
1. PR #186 body: the brief asks to add the line `s2 review: C/agent-reports/whole-diff-w1p0-s2.md (0C/1I/3M/2N), I-1 folded at <new head sha>` but gives no placement, and it is not clear whether `<new head sha>` is the fold head 85be2eb2d or the head after this report commit. Not added; the coordinator to decide.

STOPs: 1 (see above).
