**⚠ 1 Important in existing text (SPEC_mr_sitting §13.2/E79 vs B29: `mr child` with a card cannot match a grown seed's own passphrase), raised as STOP-5.**

# Fold report: W1 spec phase 0, `mr create --root-record` (B46)

Author: Claude Opus 5.5 (claude-opus-5-5). Brief: coordinator `briefs/fold-w1-spec-phase0-root-record.md`.
Worktree `/scratch/cache/wt-mr-refugium-os`, branch `design/refugium-os`, base 0fa2ed5d0; mr master 4e927cc7.

## Work log (appended as I go)
- Read: brief, RULES "Every agent"/"Authors", repo CLAUDE.md/AGENTS.md, rulings B29/B30/B45/B46,
  author report (STOP-1 at :122-131), SPEC_mr_sitting.md whole, spec gate script.
- Read shipped code at 4e927cc7 (== HEAD for crates/ and spec): mr-cli create.rs args (L96-112), codec create.rs
  root block L2227-2331, rootrun.rs (step1, read_roots, t5, mask_checks, assign_seats, signer_check, plate_lines,
  checklist_lines, root_plate_lines), error.rs root texts (L330-420, L750-870), kits.rs L2205-2245, L3417-3494;
  shipped spec §5c Root mode L14680-15040, §7 create Root mode L27832-28251, `mr child` L30373-30441;
  root_fixtures journeys J1/J1x/J4.
- Note: local `master` ref is 885930720 (a Liana branch whose tree drops crates/); the brief pins mr master
  4e927cc7 and every cite stays there. Not a finding.
- Finding (Important, existing W1 text): `mr child` with a card checks each letter's BARE child (no passphrase)
  against the seat fingerprint (spec L30402-30409), so a grown seed with its own passphrase (B29) is "not a child
  of this root" there: T8, the root rehearsal line and the J11 restore line fail for such a seed, and J11 prints no
  words for it. SPEC_mr_sitting §13.2 says "no line differs" and E79 only changes the words-end text. -> STOP-5.
- Spec, gate, errata, FOLLOWUPS committed 2fb215d9a (author report's STOP-1 marked RULED B46 in the same commit).

## What phase 0 decides (SPEC_mr_sitting §14), per B29/B30 clause

- B30 "new public `mr create` input (working name `--root-record <file>`)" / "Name: spec (manual lockstep)":
  final name `--root-record <file>` (§14.1); help text and manual flag-table row ST-RR-14; manual + pin
  `ci/toolkit-manual.rev` in §21 item 16.
- B30 "reads the root's public block from the hand-back": §14.2 lists exactly the I2 fields read (`network`;
  `root`, `letters`, `child`, `verified`; `key`, `fingerprint`, `record`) and those parsed and not read
  (plan-id, plan-sha256, made-by, networked, person, role, key `verified`, the `hot` block, which mr-gui gives by
  the shipped hot record route). Gate check 8 machine-checks they are exactly §5's fields.
- B30 "runs T11m": §14.4 (mask warnings incl. T11m run on the record roots' masks, as shipped at 4e927cc7, where
  K32 makes them stderr warnings).
- B30 "fingerprint checks": §14.2 form e (key fingerprint = child fingerprint), §14.4 seat-to-root map by child
  fingerprint, T10 on child fingerprints, §14.5 record check (fp, path, xpub vs the hand-back's record) in place
  of T20r/T20c; T5 not run (no root fingerprint, Q8).
- B30 "the root-mode report and kits": §14.6 line table: unchanged lines named; 13 rows that differ (secret
  prints and prompts not printed; first line ST-RR-12; T8 omitted for `verified yes`, ST-RR-07 for `verified no`;
  T20 line ST-RR-08; heir re-run branch dropped; ST-RR-09/10 neutral passphrase wording per B44; destroy line
  ST-RR-13; has-no-key tail ST-RR-11). Row `ms_rr_matches_root_run` is the differential check.
- B30 "keep `--root -` until it exists": §14.1: `--root -` unchanged; conflicts with `--root-record`.
- B29 grown seed with own passphrase, minted as the root's child: §14.4 last paragraph; rows
  `ms_rr_grown_passphrase_minted`, `ms_rr_root_dash_refuses_grown_passphrase`.
- Exit codes §14.7; refusals/warnings ST-RR-01..14 in §15; tests that change §19 (fj2_root.rs L51 clap group
  text); errata E84 (new) and E81 (edited); FOLLOWUPS w1-bi-01a, w1-bi-16; build order §21 (phase 0 first,
  landable alone: needs only the I2 reader, item 1a).
- Decided technically (not STOPs; mr-gui composes these arguments): `--root-record` conflicts with `--root -`,
  `--addendum-to`, `--supersedes`; `--root-first-card` required (AT23 verbatim); `--root-label-set-id` refusal
  text left unchanged without a root source (no shipped-spec quote churn); hand-back file errors exit 1 as
  `--keys-file`'s; ST-FILE-03's reason reworded to name no one program (shared by create's ST-RR-02).

## Machine checks run

GREEN (`bash scripts/spec-gate-mr-sitting.sh`, final tree 2fb215d9a):
```
cites checked: 106
quotes checked: 31
symbols checked: 62
text ids: 154 defined; not named outside the table (warning only): none
TRACE rows: 118
phase 0: 14 ST-RR texts, 16 ms_rr rows, §14.6 rows 13, I2 fields read 8, not read 8, hot block 4, §5 fields 18
vectors: §9.6 equals sitting_vectors.py output
RESULT: PASS (0 misses)
rc=0
```
RED (scratch copy; planted: K47 cite moved to L99999, §14.2 `fingerprint` -> `fingerprints`, `ms_rr_record_check`
dropped from §14.8, §14.6's K40 row given "the same"):
```
MISS: cite crates/mr-codec/src/error.rs@4e927cc7:L99999: range outside 1-5576
cites checked: 106
quotes checked: 31
MISS: cite crates/mr-codec/src/error.rs@4e927cc7:L99999: range outside 1-5576
symbols checked: 62
text ids: 154 defined; not named outside the table (warning only): none
TRACE rows: 118
MISS: phase 0: row ms_rr_record_check is not in §14.8's coverage map
MISS: phase 0: §14.2 names field 'fingerprints', which §5's grammar does not have
MISS: phase 0: §5's field 'fingerprint' is neither read nor listed as not read in §14.2
MISS: phase 0: §14.6 row without 'not printed' or an ST-RR text: | the report's first line K40 | the same |
phase 0: 14 ST-RR texts, 16 ms_rr rows, §14.6 rows 13, I2 fields read 7, not read 8, hot block 4, §5 fields 18
vectors: §9.6 equals sitting_vectors.py output
RESULT: FAIL (6 misses)
rc=1
```
(the cite miss is counted twice: once as a cite, once as K47's symbol.)
`python3 scripts/trace-quote-check.py`: rc 0, "0 new, 193 allowlisted; 0 stale allowlist entries" (no shipped spec
text edited).

Catalog purpose line (coordinator `scripts/catalog/mnemonic-refugium.tsv`, not written by me, other repo):
`spec-gate-mr-sitting.sh  scripts/spec-gate-mr-sitting.sh  Machine gate for design/SPEC_mr_sitting.md (cites,
quotes, symbols, text ids, TRACE cells, vectors; phase 0: ST-RR use, ms_rr coverage map, I2 fields read vs §5,
§14.6 rows, build order)  bash scripts/spec-gate-mr-sitting.sh [SPEC] [ERRATA]`.

## STOPs

- STOP-1: RULED B46 (marked in spec §22 and the author report).
- STOP-2, STOP-3, STOP-4: kept as written (B46).
- STOP-5 (new; B29 x `mr child` with a card; RULED B48, option (a), folded into SPEC_mr_sitting §14.9 by `fold-w1-spec-stop5-mr-child.md`): `mr child --check`/J11 compare each letter's BARE child with the
  card's seat fingerprint (Q28), so a grown seed with its own passphrase reads "not a child of this root": the
  kit's root rehearsal and J11 restore lines fail for it and J11 prints no words; the re-mint sheet's "these
  words carry none" is wrong for it. Options: (a) `mr child`, on a letter that fails, asks once for that seed's
  own passphrase and re-checks (passing runs unchanged); (b) ask every letter every run; (c) no change (only
  `mr-sitting verify` with plan+hand-back can check it). Recommend (a), as a phase-0 item. Spec written to the
  shipped `mr child`.

## Findings in existing text

- Important: SPEC_mr_sitting §13.2 ("no line differs") and E79 (words-end text only) miss that `mr child` with a
  card cannot match a grown seed with its own passphrase (B29); T8, the rehearsal line and J11 fail for it. Raised
  as STOP-5 (product choice), not fixed. (RULED B48; fixed by `fold-w1-spec-stop5-mr-child.md`.)

## Not covered

- The gate does not check: that §14.6 lists every differing line (the build's `ms_rr_matches_root_run` does);
  that ST-RR-08's three spans occur in K42's text; clap's exact texts in §14.1/§19; the toolkit manual row;
  wording or decisions; coordinator-status cites.
- No code built (spec only); no spec review of the phase-0 fold has run (r1 approval per B46 is "after the
  phase-0 fold").
- The heir plate check (`mr verify --seeds "<NAME>_PLATES"`) for an heir seed with its own passphrase is the
  same as any passphrase heir seed today; left unchanged.
- Local `master` ref is 885930720 (unrelated branch); all cites stay on 4e927cc7 as briefed.

Model: Claude Opus 5.5 (claude-opus-5-5).

Counts: 0 Critical, 1 Important (STOP-5), 0 Minor; 1 new STOP (STOP-5), STOP-1 ruled; commits 2fb215d9a + this report.
