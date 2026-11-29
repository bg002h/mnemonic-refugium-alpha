fold r4: closed 2/2; 23 M/N deferred

# W-14 stage 1 spec, fold r4 (mr PR #112): review r4's S1 I1 and S2 I1

Fold author and architect, Opus, xhigh. Brief: coordinator `briefs/w14-stage1-spec-fold-r4.md`.
Base `55978b3c`; fold commit `53bcf4c8`. Scratch (not committed): `/scratch/cache/w14s1-fold4/`
(clones `at-<commit>` and `probe-b`, logs `cap-*`, `ctl-*`, `guard1..7.log`, `gate/`).

## S1 I1: the horizon cut (closed)
Checked: `read_header` reads the version (3 bits, `layout.rs:114`), 8 flags (`header.rs:64`), then
the 5 low bits, which end at bit 16. `decode_inner` reads whole 5-bit symbols, and
`decode_card_bits` zero-fills to a symbol boundary (`card.rs:1330-1333`). So the high bit is
always there.
- SPEC L11404-11411 (§3 *Horizon*): S1's text, made exact. A cut inside the 5 low bits is
  refused "the card header ends inside its horizon field"; no header ends between the parts (with
  the reason); a filled high bit reads 0.
- SPEC L33947-33950 (Build impact (3)): both parts are read under "horizon". This closes r1 M3
  (noted at FOLLOWUPS L5353).
- TRACE L7200 (row 15), third clause, with exact inputs:
  - 3 symbols, version 0, only the horizon flag: "the card header ends inside its horizon field".
  - 4 symbols, 5 low bits 10, the next 4 bits 0: "a horizon of 10 years is refused: …".
- Measured on `55978b3c` + probe b: `[2,0,5]` gives the first text; `[2,0,5,0]` gives "a horizon
  of 10 years is refused: absent means 10, so a written horizon is 11 to 31" (probe b keeps the
  old tail). The row's run produces both pins.

## S2 I1: re-capturing the bases (closed)
- SPEC L33838-33883 (§11.1 bullet). Per base: the commit, `stage1probe.py a`, the capture
  command, the files and where they go, each file's SHA-256, and the guard that fails if it
  differs. Then `stage1rebase.py`. Both literal tables are named, with
  `J3_CARD_SEAT_HASHED_LINES`'s three ids in the text, and "no guard's comparison changes".
  The fold J plans' "never re-capture" is bound to their own builds.
- SPEC L33941-33944 (Build impact (2)): points to that bullet.
- New `design/w14-tools/stage1rebase.py`. It checks the four SHA-256s, naming any file that is
  still the fold J base or differs. It rewrites the 18 values; each old value must occur exactly
  as often as listed, and a second run changes nothing. `stage1probe.py` L14-15 adds a note that
  probe a applies at the three commits.
- Other lines made to agree (grep found no others):
  - TRACE L7150-7152 (*Fixtures*): it said the FX roots are "re-captured under walk 2b at the
    build's RED step", but nothing captures them. It now reads "nothing here is re-captured, the
    recorded bases are §11.1's".
  - FOLLOWUPS L5270 (final-review M2) and L5282 (`w14-stage1-build-impact` (2)).
- Measured, in my own clones, one run each:
  - The captures at `4fc748a6`, `77f65997` and `9f1fdba0` + probe a each pass. The files are
    byte-identical to S2's (`/scratch/cache/w14s1-r4-s2/recap-*`).
  - Control: without the probe, each capture rewrites its committed base byte for byte.
  - On `55978b3c` + probe a + the four files, 3 guards pass. `fj1_..._gain_only_j1_lines`
    fails at `J3_CARD_SEAT_HASHED_LINES`, as S2 found. After those 3 ids are rewritten it fails
    again, at `SEAT_CHECK_LINES` (`j3/member` @0), which S2 had not reached.
  - With all 18 values, written by `stage1rebase.py`: 4 passed. The tool exits 1 on the fold J
    bases.

## Architect decisions
- D1 (S1 I1): "ends inside its horizon field" stays as a reachable refusal (a 3-symbol header
  with the horizon flag reaches it). Why: it is today's tested text (`jf6_items.rs:482`) and
  needs no new error. Dropping it would leave a reachable cut undecided.
- D2 (S1 I1): row 15 names exact symbols and bits rather than S1's "zero-filled". Why: Sonnet then
  writes them with no judgement, and both pins are measured.
- D3 (S2 I1): S2's method is kept. It was incomplete, not wrong: `SEAT_CHECK_LINES` also holds
  walk 2b values (3 xpubs, 12 seat checks), so the fix covers both tables with measured values.
- D4 (S2 I1): the 15 long values go in a committed tool, not in the spec; the spec gives the
  three ids, the SHA-256s and the commands. Why: a smaller spec, no hand-copied 111-character
  xpubs, and the check is a command. The tool states what it does not cover: it captures
  nothing, and the guards' handling of the stage 1 texts (probe c) is left to the plan.
- D5 (S2 I1): the four files' SHA-256s are pinned, as the J2 and J3 plans pinned theirs
  (`PLAN_build_fold-j2.md` L1197, `PLAN_build_fold-j3.md` L932). Why: two independent captures
  agree, so a wrong capture fails before any guard runs.
- D6 (M/N): `w14-stage1-spec-r4-deferred-minors` (FOLLOWUPS L5391-5419), `deferred-minor`.
  Owner: the stage 1 build, except S2 M1 and S2 M5, whose text names the stage 1 plan.

## Deferred (not fixed)
S1 M1-M4 and N1-N3; S2 M1-M5 and N1-N5; S3 M1 and N1-N5 (10 M, 13 N), each title quoted in the
entry. Re-grade: no deferred item cites text this fold changed, except S1 M1. Its *Fixtures*
sentence changed outside the clause it quotes, and it stays Minor.

## Allowlist deltas
None. The quote allowlist, runs allowlist and `trace-runs-rows.txt` are unchanged. Row 15's quote
("a value of 0 … 10 is refused, once both parts are read") is still spec text.

## Gate (final head `53bcf4c8`, each run once)
- `python3 -I scripts/trace-quote-check.py` exit 0: "4215 rows with a Quote column: 3594 quote
  spec text, 621 cite none; 211 rows with a quote the spec does not hold (214 pieces: 0 new, 214
  allowlisted); 0 stale allowlist entries; 0 unparsed"
- `python3 -I scripts/test_trace_quote_check.py` exit 0: "Ran 22 tests in 0.008s" / "OK"
- `python3 -I scripts/trace-runs-check.py` exit 0: "762 printed-command rows (listed "printed"):
  128 run a printed command, 601 run nothing printed, 33 name a test not found; 634 misses: 0
  new, 634 allowlisted; 0 stale allowlist entries; 24 rows listed "not printed"; 0 stale rows
  entries; advisory check: 783 rows flagged (137 by their quote, 195 by a run note, 395 by a
  hint, 464 by their test), 0 not listed; 0 unparsed"
