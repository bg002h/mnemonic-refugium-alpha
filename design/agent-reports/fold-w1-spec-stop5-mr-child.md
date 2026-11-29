**⚠ 1 Important in existing text beyond the brief's list (STOP-7: AT28, AT29, the successor rehearsal line and the root procedures still say a root child carries no passphrase); 2 new STOPs (STOP-6, STOP-7).**

# Fold: W1 spec phase 0, B48 (`mr child` asks a failing letter's own passphrase)

Model: Claude Opus 5.5 (claude-opus-5-5). Worktree `/scratch/cache/wt-mr-refugium-os`, branch
`design/refugium-os`, base 935dce8cf. Brief: coordinator `briefs/fold-w1-spec-stop5-mr-child.md`.

## Progress notes (appended as I go)

- Read B29, B47, B48, STOP-5 (report :99-112, spec §22), `mr child` (child.rs @4e927cc7), the
  four kit texts (error.rs L860, L902, L994, L1003 @4e927cc7) and their callers (kits.rs L3445,
  L3519, L4625, L4663), the mr spec's `mr child` paragraph (L30380-30440), the toolkit manual's
  `mr child` section (45-mr.md L5345, texts L7385, toolkit 9069ad83).
- T8 needs no text change: it is printed only in `--root -` runs (which refuse a grown seed with
  its own passphrase, T20c/T20r) and in `--root-record` runs only as ST-RR-07 (verified no), which
  sends the holder to `mr-sitting verify`, not `mr child`. Recorded in §14.6.
- The four kit lines change only in `--root-record` runs (new §14.6 rows, ST-RR-15 … ST-RR-18):
  in a `--root -` run no seed can have its own passphrase, and §14.1 keeps every run without
  `--root-record` unchanged, so no existing create test or golden changes.
- E79's ST-C-01 (the words-end text) moves into phase 0: a letter matched with its own passphrase
  prints its words (J11), and the shipped K13 end ("these words carry no passphrase") would be
  wrong right after it.

## What changed where (commits bc43148ea, d389a8b1d)

- `design/SPEC_mr_sitting.md`
  - §14 title and intro: phase 0 now changes `create` and `mr child`; parts list names §14.9,
    ST-RR-15 … ST-RR-18, ST-C-01/03/04, rows `ms_child_pass_*`, E85, §21 item 19.
  - §13.2: parity claim kept, now naming ST-C-01 and the ST-C-03 prompt; a grown seed with its own
    passphrase matches in both binaries once typed (fixes the report's "no line differs" Important).
  - §14.6: four new table rows (rehearsal line K63 -> ST-RR-15, J11 K66 -> ST-RR-16, re-mint
    mismatch K68 -> ST-RR-17, re-mint child source K67 -> ST-RR-18), the "unchanged" list no
    longer names the rehearsal and J11 lines; a paragraph says why `--root -` runs keep the shipped
    four texts and why T8 needs no change.
  - §14.8: coverage lines for the new rows and §14.9's items.
  - New §14.9 (B48): bare walk as shipped; which letters are asked (STOP-6, written to (a));
    the prompt ST-C-03 on stderr, read by K69 `ask_secret` (echo off on a terminal, one stdin line,
    end of input = empty), once, ascending letters, no repeat, no warning after it, never printed,
    zeroised; piped form `ROOT`, empty, `PASS`, `PASS`, then one line per asked letter, same with
    `--check`; re-check by K65's fingerprint (NFKD, BIP-39, BIP-32 master); outcomes: match (the
    shipped matches / matched / words lines, words ending ST-C-01, nothing says a passphrase was
    used), still no match (shipped lines, then ST-C-04 after the letter line), empty (shipped
    lines, no ST-C-04); exit codes the shipped scheme after re-check.
  - §15: ST-C-03 (E), ST-C-04 (O), ST-RR-15 … ST-RR-18 (O, each "K text with span X reads Y");
    ST-C-01 marked built in phase 0.
  - §16 Q33 (stdin "nothing else is read"), Q34 (matched-letter rule); §17 K63-K74.
  - §18: file `crates/mr-cli/tests/w1p0_child_pass.rs`; fixtures J1's card, J1p's card, the child
    stdin; rows `ms_child_pass_check_matches`, `_words`, `_empty`, `_wrong`, `_default_walk`,
    `_no_card`, `_unchanged`; `ms_child_words_end_text` made phase 0; `ms_rr_grown_passphrase_minted`
    also expects ST-RR-15 … 18 where the `--root -` run prints K63/K66/K68/K67.
  - §19 phase 0: ST-RR-15 … 18 change no `--root -` test; fi3 L67 and w14s2 L1778/L1785/L1789
    moved here (ST-C-01); the `mr child` statement (author's grep found no test asserting a whole
    stderr or unread stdin of a failing-letter run; `cli_tests` unchanged is the check; any other
    change is a STOP at build).
  - §20, §21: E85; build order names item 19; item 12 keeps ST-C-02 only; item 19 (phase 0
    `mr child`, with manual lockstep: 45-mr.md `mr child` section L5345-5397 and texts L7385 at
    toolkit 9069ad83, `ci/toolkit-manual.rev`).
  - §22: STOP-5 RULED B48; STOP-6, STOP-7 added. §23: gate coverage updated.
- `design/SPEC_ERRATA_mr_v0_1.md`: E79's "(`mr child` cannot tell …)" now says with a card it asks
  (E85); new E85 (cites L30402-30407, L30389-30390 @4e927cc7).
- `design/FOLLOWUPS.md`: new `w1-bi-19` (owed-to-build, phase 0); `w1-bi-12` (ST-C-01 moved);
  `w1-bi-16` (ST-RR-15 … 18).
- `design/agent-reports/fold-w1-spec-phase0-root-record.md`: STOP-5 and its Important marked
  RULED B48.
- `scripts/spec-gate-mr-sitting.sh`: check 9 (B48) and its not-covered lines.

Decisions I took as technical (reviewer: check): ST-C-03's wording is the spec's own option-(a)
text Brian ruled; ST-C-04 and ST-RR-15 … 18 wordings are mine (the brief asked for them); the
four kit lines change only in `--root-record` runs; ST-C-01 moved into phase 0 (needed: J11 prints
the words of a passphrase-matched seed); no warning after ST-C-03; a letter with any matching seat
is never asked; a re-check matches only when every checked seat of the letter equals.

## Gate output

GREEN (final tree, `bash scripts/spec-gate-mr-sitting.sh`):

```
cites checked: 122
quotes checked: 33
symbols checked: 74
text ids: 160 defined; not named outside the table (warning only): none
TRACE rows: 125
phase 0: 18 ST-RR texts, 16 ms_rr rows, §14.6 rows 17, I2 fields read 8, not read 8, hot block 4, §5 fields 18
B48: 8 rows, 5 changed spans checked
vectors: §9.6 equals sitting_vectors.py output
RESULT: PASS (0 misses)
```

RED (ST-RR-17's span planted as "these words carry no passphrase", a copy of the spec):

```
MISS: B48: ST-RR-17: span 'these words carry no passphrase' occurs 0 times in K68's lines, not 1
B48: 8 rows, 5 changed spans checked
RESULT: FAIL (1 misses)
```

Also run: `python3 scripts/trace-quote-check.py` exit 0 (0 new, 0 stale).

## STOPs

- STOP-5: RULED B48 (folded).
- STOP-6 (new): which failing letters a default-walk (`--letters`-less) run asks, given "runs
  that pass today are unchanged". Options (a) named letters, or every failing letter when no seat
  matched; (b) named letters only; (c) every failing letter. Recommend (a); spec written to (a).
- STOP-7 (new): AT28, AT29, the successor rehearsal line and the root procedures (with toolkit
  manual mirrors) still say a root child carries no passphrase; outside the brief's list. Options
  (a) a follow-up fold changes them everywhere to the ST-C-01 form, (b) defer to W2, (c) none.
  Recommend (a) as a phase-0 item. Not written.

## Findings in existing text

- Important (STOP-7 above): texts beyond the first card contradict B29 for a `--root-record` set.
- The report's Important (§13.2, E79, T8, rehearsal line, J11, re-mint "these words carry none"):
  fixed (T8 by stating why no change is needed).

## Not covered

- The gate does not check: that §14.9's walk matches child.rs beyond the cited symbols; that no
  existing test asserts a whole stderr or the unread stdin of a `mr child` run with a failing
  letter (my grep of crates/mr-cli/tests found none; the build's `cli_tests` run is the check);
  the toolkit manual lines of §21 item 19; that a text reads well; that TRACE expectations are
  achievable (build RED/GREEN); STOP-7's line numbers (not durable cites).

Model: Claude Opus 5.5 (claude-opus-5-5).

Counts: 0 Critical, 1 Important (STOP-7), 0 Minor; STOPs: STOP-5 ruled, 2 new (STOP-6, STOP-7); commits bc43148ea, d389a8b1d.
