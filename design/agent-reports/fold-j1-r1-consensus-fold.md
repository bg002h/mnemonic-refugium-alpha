# Fold J slice J1: r1 consensus fold

Branch `spec/fold-j1`, base `6b489946`. Commits: `0460774f` (spec and TRACE),
`0b48da31` (FOLLOWUPS), pushed. Source: `design/agent-reports/fold-j1-r1-consensus-opus-on-fable.md`
(owner 2026-10-13, "Approve, fold"; 0 disputes). The Fable critique
(`fold-j1-r1-consensus-fable-on-opus.md`) was not used directly: every Fable line
the Opus report merges is already inside its final texts.

**Points folded: 4 of 4. Stopped: 0.**

## Per point

| point | spec lines (after fold) | TRACE rows |
|---|---|---|
| Q1 (r1 I-4), kind from rounds | §5d *Reports* L20550-20580 ("Which kind a reader sees"); §5d *`export` on a chain* L20647-20648; marker removed | new `fj1_decode_kind_from_rounds` (L6194); `fj1_decode_report_carried_and_swept` (L6192) extended with SA without A |
| Q2 (r1 I-9), round from path form | §5d *Changed seats and rounds* L20057-20069 (replaces the marker) | `fj1_succ_no_path_convention_then_runs` (L6259) tail re-pinned with keys and the AT76 negative run; new `fj1_succ_explicit_convention_path_round` (L6260) |
| Q3 (r1 I-1 residual), KIT_RECORDS | §5d AT5 L20733-20755; marker removed | new `fj1_add_at5_hot_shape_runs` (L6241); `fj1_add_at5_runs` (L6240) re-pinned to "one of seats @0, @3" and "the same header" |
| Choice 6 (r1 I-7) | §5d *What J1's `create` refuses until J2* L21195-21206 (appended); §5d *Keys on a chain run* L20128-20130 (inserted) | `fj1_later_card_pubkeys` (L6234) extended |

All six final texts were checked by script: each report "New" block, whitespace
normalised, occurs verbatim in the folded spec. The TRACE rows were copied from
the report by script, not retyped.

## Adjustments

1. `fj1_add_at5_runs`' quote now reads `"--for-spend --as policy --height H --time T --keys KIT_PLATES \"SEAT_RECORD\" KIT_RECORDS <chain cards>"`. The report says "The quote is unchanged", but the Q3 text inserts `KIT_RECORDS` into the quoted phrase, so the old quote became a new miss. Fixed the quote (an fj1_ row), with no allowlist entry.
2. The spec's J1 status entry (L9779-9796): its sentence "Review r1's fold leaves three questions open … marked in §5d by an HTML comment numbering it Q1 to Q3" became false. It is replaced by Build impact items (28) to (31), one per point, citing the consensus report. FOLLOWUPS `mr-fold-j1-build` mirrors them as `owed-to-build`.

TRACE line numbers in the new rows are kept as the report wrote them (L20524, L20046, L20684). TRACE line numbers are not checked, and the existing fj1_ rows also cite pre-fold lines.

## FOLLOWUPS

- `mr-fold-j1-spec-r1-deferred-minors`: two `deferred-minor` lines, the report's "Notes outside the four points" (the AT4 hot-record note; `--addendum-to` of a no-convention card and the rounds of a repeated parent seat), each citing the report.
- `mr-fold-j1-build`: (28) to (31), `owed-to-build`. Its Surfaced line cites this report.
- Not filed: the Q2 residual (one seed at two seats, cross-index; "Opus lists it for the owner") sits inside the Q2 section, not in "Notes outside the four points", so per the brief it is not filed. The coordinator may want to file it.

## Gate

```
$ python3 scripts/trace-quote-check.py
3848 rows with a Quote column: 3227 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
$ python3 scripts/test_trace_quote_check.py
Ran 22 tests in 0.008s
OK
$ cargo build --locked
    Finished `dev` profile [optimized + debuginfo] target(s) in 2.18s
$ grep -c 'J1-OPEN-R1' design/SPEC_refugium_mr1.md
0
```

**Flags.** Each flag of every new or changed row was checked against `mr <verb> --help` from this build.
- Present: `decode --network`; `export --network --card --seeds --keys`; `create --room --shapes --keys --word1 --role`; `upgrade --network`; `member --network --shape --epoch --slot --for-spend --as --height --time --keys`.
- Not yet built: `create --supersedes --no-other-addenda --replace`, and `--card` on `decode` and `member`. These are J1's chain flags. The spec defines them (`--supersedes` 65 times, `--no-other-addenda` 11, `--replace @` 28), they are owed by Build impact (4), (10) and (11), and fj1_ rows at base already use them (21, 13 and 24 rows; `--card` on decode or member, 12 rows). No flag is outside the spec.

**Model ids and emails.** The diff has none. Its one match is the existing report filename `fold-j1-r1-consensus-opus-on-fable.md`, cited in the spec's Build impact and in FOLLOWUPS, as earlier entries cite `fold-j1-open-architect-opus.md`.
