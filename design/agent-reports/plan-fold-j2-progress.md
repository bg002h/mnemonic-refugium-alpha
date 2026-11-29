# Fold J J2 build plan: progress (lead author)

Resume from this file and `design/plan-fold-j2-parts/` alone.

## State (2026-10-16)

- **Sections done** (each file in `design/plan-fold-j2-parts/`; author = a
  fresh Opus agent at high effort, brief in `briefs/<X>.md` +
  `briefs/common.md`):
  - C (codec texts, successor command composer): `C-red.md` R100-R111,
    E100; `C-green.md` C1-C15. Done.
  - F (flags, step-1 usage, T10, AT26, root-made seats, `--seat-map`):
    `F-red.md` R200-R202, E200-E201; `F-green.md` F1-F43 (lead renamed
    F's calls to C's `seat_map_kept_seat`, `at26b(&[u8],&[u8])`). Done.
  - A (AT21, AT18 whole): `A-red.md` R300-R305, E300-E302; `A-green.md`
    A1-A2. Done.
  - N (new-root successor, AT22, AT80 deferral, AT29): `N-red.md`
    R400-R403, E400; `N-green.md` N1-N18. Done.
  - K (AT28, rehearsal, heir check, AT32, `mr child`): `K-red.md`
    R500-R503; `K-green.md` K1-K13. Done.
  - P (pages, RPI, guard row + base capture): `P-red.md` R600-R602 (lead
    dropped the draft's R603-R606, a duplicate J1-guard re-pin; C14/C15
    and F40 do it); `P-green.md` P1-P20; `T-green.md` T1-T17 (toolkit).
    Done.
  - Lead: `lead-red.md` D1-D9 (fixtures `fj2_common`, file headers,
    `all.rs`), `lead-e.md` E1 (r3 I3 fix), `lead-q.md` Q1-Q5 (Q1 = A edits,
    for the answers' fold), `rows.md` (row table; the plan's §4.3 must use
    header `| Row | File | Home |` exactly, the step checkers read it, and
    add the 8 rewritten existing tests: C's 5, A's 2, K's 1), lead-head,
    lead-s1..s6, lead-step01 (front matter, §1-§4, §6, steps 0-1 drafts).
- **Assembled and measured by the lead** (scratch worktree
  `/scratch/code/shibboleth/mr-j2-lead`, branch `j2-plan-scratch`, never
  pushed): base `d7447993` 3938/3938 pass, 34 skipped; after RED+GREEN
  C,F (`aec6b2a7`): 3955 run, 2 fail (homed A, K); after A,N: 3984 run, 3
  fail (homed K); after K: 3998 run, all pass; after P: 4007 run, 1 fail
  (the guard: needs the RED-time capture). fmt/clippy clean each stage.
  P's pages regeneration hashes match P's.
- **Next steps:** (1) assemble `design/PLAN_build_fold-j2.md` from the
  parts in order: lead-head, s1, s2, s3 (+s32, s33), s4 + row table, §5
  (lead-step01, C-green as step 2, F step 3, A step 4, N step 5, K step 6,
  P step 7, step 8 bookkeeping [to write], T-green as step 9, step 10 PRs
  [to write]), s6, §7 gate coverage [to write], §8 (lead-red, C-red,
  F-red, A-red, N-red, K-red, P-red, lead-e). (2) full sequential replay
  from `d7447993` in a fresh worktree with the plan file (RED incl. the
  capture, each GREEN step's checker `step-ok`), fill step 1's
  placeholders (<CAPBYTES> etc.). (3) toolkit lint on the assembled `mr`.
  (4) commits: plan-owned FOLLOWUPS edit (Q1 measurement note), plan,
  report `plan-fold-j2-author.md`; push.
- **Decisions:** §3.1 D1-D12 in `lead-s3.md` (D1: the eight-shapes fix
  text's RB8 is refused, "placeholder @1 occurs 2 times", so it is Q1).
- **J2-PLAN-OPEN questions (12)** in `lead-s32.md`: Q1 eight shapes (A:
  block k `wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),older(52560+k))))`),
  **Q2 ⚠ r1 M13 re-graded Important** (heir check's
  `"<NAME>_BAG_MK1_PLATES"` holds several plates), Q3 the `@<h>`-only
  fixture, Q4 "Later cards" sentence, Q5-Q12 smaller.
- **Effort note:** the lead could not read its own effort label; the
  coordinator should check it.

## Update: assembled and replaying

- `design/PLAN_build_fold-j2.md` assembled by `design/plan-fold-j2-parts/assemble.py`
  (reads `/scratch/code/shibboleth/mr-j2-parts/`, the same files as
  `design/plan-fold-j2-parts/`); §7 still a stub. Re-run assemble after any
  part edit.
- Replay (`replay.sh`, `green.sh <L>`) in `/scratch/code/shibboleth/mr-j2-replay`
  from `d7447993`: Q fold applied (5 edits); step 1: D 9, R 32, E 8 edits;
  capture 519934 B sha256 24db0033…bfee (= P's); count row old Total 3254 →
  3324, FJ2 70 (D0 P34 W0 O32 F3 V1 A0); RED build/fmt/clippy/rustdoc 0,
  quote check 0 new 0 stale; 71 `fn fj2_` (70 + capture); RED nextest 4008
  run, 3930 passed, 78 failed (the 70 rows + the 8 rewritten tests; no
  row passes at RED); C step-ok (4008: 3936 pass, 72 fail), F step-ok (4007:
  3953/54), A step-ok (4007: 3968/39).
- Left: replay N, K, P, B/M --check with fake hashes, toolkit lint; write §7;
  the three commits; the report.

## Update: done

- Replay through every step: N step-ok (4007: 3981/26), K step-ok (3999/8),
  P step-ok (4007 passed, 35 skipped); B (35) and M (3) apply; vendor,
  quote-check tests, plan-edits tests, identity scripts OK; regtest 31/31;
  toolkit T (17) apply at fc420d11, audit 0 (after fixing two MD038 spans
  in T17), flag-lint 12/0, pdf 0. §7 written. Plan 14,678 lines.
- Commits: plan-owned FOLLOWUPS/WORDING_REVIEW, the plan, the report.
