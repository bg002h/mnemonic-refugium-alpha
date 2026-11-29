fold r2: closed 2/2 I; 3 M/N deferred; 0 stops

# mr-batch-2 spec, fold r2 (Opus): mr PR #115

Fold commit `dfea595c` on `spec/batch-2` (from `ce4d69b3`). Brief: coordinator `briefs/batch-2-spec-fold-r2.md`. Inputs: review r2 (`batch-2-spec-r2.md`, 0C/2I/2M/2N); architect batch2-r2 (coordinator `8ff689f3`), which supersedes fold r1's batch2-r1 I-2 passphrase text. No code or test changed. Line numbers are the fold commit's.

## What changed

**Step 1: input 2's texts at the sites it names.**
- SPEC §5d AT4 L21622-21644: the passphrase clause, verbatim. It has one route, <FP_SEATS>, and the stop where the card declares no fingerprint.
- SPEC AT4 gloss L21651-21669: "reviews r1 I-2 and r2 I-1 and I-2, decided by the architect (batch2-r2 …) … `p13s_at4_passphrase_unchecked_runs`);". The later "in the passphrase clause's `mr verify` …" sentence is kept, as input 2 says.
- SPEC §12 Build impact (4) L34625-34629: `at4` gains `fp_seats: &[u8]`; `chainrun.rs:1828` passes it; it is printed with `seeds::and_list`, or "none".
- Errata E60 item 4 L14855-14863. WORDING B2-W6 L2205: the new clause, cited "(§5d AT4; reviews r1 I-2, r2 I-1, I-2)".
- TRACE:
  - `p13s_at4_passphrase_runs` L7447 is replaced whole. Quote "add \"SEAT=RECORD\" to `--keys`". It holds the notation, the literal fill rule (closes r2 M-1), the three-step leg, the nine legs, the REDs, the fingerprint guard and the text checks.
  - New `p13s_at4_passphrase_unchecked_runs` L7448 (COn, the stop).
  - `p13s_at4_text` L7445 gains <FP_SEATS>, with A's and S's measured values.
- §12 "The items" line 4: unchanged, as input 2 says.

**Step 2: other lines the changed clause touches.**
- SPEC L21676-21679: the architect's build rule "printed whole on every AT4 line, with or without a hot seat", placed after the rule that prints HOT_RECORD only for the hot seat. Without it, that rule could be read as gating the clause.
- SPEC §12 Status L34383-34385: review r2 folded.
- SPEC §12 *Tests that change*, new Item 4 L34530-34535. `fj1_add_at4_text` and `fj1_succ_at4_at5` call `chain_text::at4`, which gains `fp_seats`. Grep at `3b84e918` finds 3 calls: 2 in those tests, 1 in `chainrun.rs`. Measured arguments: A `&[0, 3]`, SA `&[0, 1, 2, 3]`, S `&[0, 1, 2]`. "No existing test pins … 4's old text" still holds, since both compute the text.
- SPEC §12 TRACE paragraph L34592 (28 to 29 printed rows). Build impact (14) L34717 (31 to 32 rows) and L34720 (28 to 29 owed lines).
- TRACE preamble L7308-7311: who measured fold r2's rows.
- TRACE: the NPP/APP fixture bullet is removed. Only the replaced APP leg used it, and an unused fixture function would fail clippy's dead-code check.
- FOLLOWUPS `mr-batch-2-build-impact` (4) (`fp_seats`) and (14) (32 rows); `mr-batch-2-runs-owed` (10) (legs replaced) and new (29).
- `scripts/trace-runs-rows.txt` +`["p13s_at4_passphrase_unchecked_runs", "printed"]`; `scripts/trace-runs-allowlist.txt` +its "test not found" line.
- New FOLLOWUPS `mr-batch-2-spec-r2-deferred-minors` (`deferred-minor`, owner: the mr-batch-2 build):
  - it quotes r2 M-2, N-1 and N-2 with their ids;
  - an ungraded note records input 2's "not covered" case (a passphrase seat at an `upgrade` card's 00000000 seat; <FP_SEATS> omits it, so the clause stops; not run), with `mr-m11-passphrase-prompt` as the clause's real end.
- Not in the gloss: input 2's gloss text does not cite `mr-m11-passphrase-prompt`, so neither does the spec's.
- Grep, no other site: the old phrases ("line for that seat says", "extra plate comes with the value", "creator-only kit", "SEAT=RECORD"\` prints", "batch2-r1 I-2") are gone from the design files. `mr-batch-3-extra-plate-value-later-card` still cites the CO leg, which stays.

## Measurements (at `3b84e918` code, spec fixtures, scratch test in a detached worktree; removed)

Every value input 2 cites agrees. That covers digests, set ids, kit lines, Alice's plates and values, verify record lines, refusal order, shape ids, addresses, every RED's exit and text, both fingerprint guards and the FP_SEATS of COA, CO2A and HNQ1.
- COn: 81424ee4d48435b5 / 9e73e208e741e0d2, FP_SEATS "none", the "it carries no fingerprints" line on COn and COnA.
- COn's `verify` gives exit 1, "mr: seat @2 is not confirmed: …", and still prints the record line.
- RB then gives exit 0, f25a3090 tb1qw3ut…jw. RB′ gives exit 0, **tb1qautymj…9jc**.

**Differences (none changes a decision; both are written as measured):**
1. Input 2's "which must say "verify: passed"". The line is "verify: passed, but seat @0 is only filled: …" ("seats @0, @1" in CO2, "seats @0, @2" in SH, PPC and HNQ1), at exit 0. It begins with the quoted words. No printed command fails, and no stop moves.
2. The HNQ1 shape-0 RED (`verify` without the hot record), which input 2 calls "the same refusal", reads "mr: seat @2, letter N: no seed and no plate given: the hot seat is child 24/3 of seed B: …". It has no "(record 2 at its path confirms …)", because no record 2 is given.

**Not differences:**
- `--seeds` is written as one quoted value per seed, as measured (input 2 writes them comma-joined).
- Values input 2 does not give, now measured and written:
  - CO2 set ids 662fb1392a03549d and af968757198f14f4; HNQ set id b9a08d5529eaa32c;
  - COnA 7b1fd6f07d4aa732 / c6dbd5c1b76aea2d; RC fp f18129c0;
  - COn's verify values 152b-… (RB) and 3156-… (RB′).

## Allowlist delta
- `scripts/trace-quote-allowlist.txt`: unchanged. It has no B2 entry, and no pre-existing row is stranded (0 new, 193 allowlisted).
- `scripts/trace-runs-allowlist.txt`: +1, `["p13s_at4_passphrase_unchecked_runs", "test not found: p13s_at4_passphrase_unchecked_runs"]`. The diff adds only that line.

## Red by design
Exactly the three known, none new:
- `fh_items::fh_1_help_prints_the_procedure_word_for_word`
- `fi10_pointer::fi_help_prints_the_thirteen_procedures_word_for_word`
- `fj1_proc::fj1_proc_page_cosigner`

## Gate (fold tree `dfea595c`, each run once, captured)
- `trace-quote-check.py`: exit 0; 4254 rows; 0 new / 193 allowlisted / 0 stale / 0 unparsed. `test_trace_quote_check.py`: exit 0, 22 OK.
- `trace-runs-check.py`: exit 0; 796 printed rows; 630 misses: 0 new / 630 allowlisted / 0 stale; 0 not listed; 0 unparsed. `test_trace_runs_check.py`: exit 0, 65 OK.
- `cargo nextest run --locked --no-fail-fast` (target `/scratch/cache/batch-2-spec-target`, kept): 4304 run, 4301 passed, 3 failed (above), 34 skipped.
- `bash ci/code-docs-check.sh`: exit 0 (411 files scanned).
