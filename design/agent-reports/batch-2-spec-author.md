batch-2 spec: +496/−42 spec lines, 26 TRACE rows, 4 must-decides

# mr-batch-2 spec author report

Author: Opus, spec author (brief `refugium-coordinator/coordinator/briefs/batch-2-spec-author.md`).
- Branch `spec/batch-2` from `3b84e918`, worktree `/scratch/code/shibboleth/mr-spec-batch-2`.
- Draft PR #115. Nothing reviewed and nothing merged.
- Sources:
  - the architect's answer `agent-reports/architect-2026-10-28-pre1013-sweep.md` (S1 to S5) and its addendum `-s7.md`;
  - the sweep and triage reports for the reproductions;
  - the twelve FOLLOWUPS entries.
- Measurements: three Sonnet probes (high effort), each in its own detached worktree at `3b84e918`. Each wrote its own report, committed alone in `d105a320`: `design/agent-reports/batch-2-spec-probe-{a,b,c}.md`.

## Commits
- `d105a320` probe reports, verbatim.
- `16c24107` spec: the twelve fixes in place, §12 and one preamble pointer line.
- `fbec4662` errata E60, items 1 to 12.
- `fafa262a` TRACE section "mr-batch-2", plus the quote list, runs list and runs allowlist.
- `e353ec81` FOLLOWUPS and WORDING_REVIEW.

Diff against the base, from `git diff --numstat`:

| File | Added | Removed |
|---|---|---|
| SPEC | 496 | 42 |
| ERRATA | 158 | 0 |
| TRACE | 173 | 0 |
| FOLLOWUPS | 113 | 27 |
| WORDING | 24 | 0 |
| quote allowlist | 4 | 0 |
| runs rows | 31 | 0 |
| runs allowlist | 30 | 0 |

## Coverage per item
Item numbers are the architect's: rows 1 to 8 (row 5 is S6's AT53), then S5-e = 9, S5-f = 10, S7's AT81 = 11 and NOFP = 12. Each item has its E60 item, its Build impact item of the same number and its `mr-pre1013-sweep-importants` item.

| # | Spec section (head line) | TRACE rows | Run with today's `mr` (probe) |
|---|---|---|---|
| 1 | §7 `create` *Siblings* step (2) (L28829) | `p13s_move_step2_text`, `_cosigner_runs`, `_helper_runs` | a: checklist line at Bob's Y kit exit 0; old step exit 1 "seat @1, letter G: no seed and no plate given"; with X plates exit 1 "the seating rule fails"; seedless at Dave's YD kit exit 0; `--digest` exit 0. The checklist prints after the order (lines 199 vs 189). |
| 2 | §5c "seat map unverified" (L15657) | `p13s_seatmap_closed_heir_text`, `_runs` | a: Alice's fill exit 0, plain "verify: passed"; Carol's `--seat-lines` exit 0; Carol following today's line exit 2. |
| 3 | §5d orders' step 2 (L21899-21913) | `p13s_addition_step2_runs`, `p13s_successor_step2_runs` | b: `mr verify <A>/<S> --network testnet --digest <d>` exit 0, "card digest: matches", "verify: passed"; today's span exit 2. |
| 4 | §5d AT4 (L21614) | `p13s_at4_text`, `_seedless_runs`, `_passphrase_runs` | b: seedless at AHE Erin's kit exit 0 (address pinned); `--seeds` with no value exit 2; APP Alice with Carol's @0 plate and value exit 0; with seed B exit 1. b run 6: an extra plate for a seat outside `--shape k` is neither refused nor warned. |
| 5 | §5d AT53 and the co-signer page (L21944, L22039) | `p13s_at53_text`, `_after_move_runs` | a: fixed fill at Bob's YA kit exit 0; plus `--card X` exit 1 "names no card given"; plus X plates exit 1; md1 card exit 2. b run 8: see B2-MD2. |
| 6 | §5c step 3 (L19519) | `p13s_help_md_network` | c: md `--network main` exit 2, `mainnet` exit 0 (template and descriptor); `md_encode_in_process` Err "--network main is not md's". |
| 7 | §7 `upgrade` KEY (L29088) | `p13s_upgrade_zero_key_text`, `_runs` | c: zero plate exit 0; zero record exit 0; real-fp plate exit 1; set id 3714dd7f2ed4f8b3. |
| 8 | §4 coin lead (L13214); §5c (d) (L18984) | `p13s_create_coin_lead_text`, `_runs`, `p13s_hot_key_coin_text`, `_runs` | c: lead exit 1, one line; `--network main` with the signet tip exit 1 (anchor); with the mainnet tip exit 0; the coin-1 rerun with a mainnet tip on signet only warns (exit 0). HK's rerun hits the tip refusal (exit 1); with mixed coins it loops to the other coin's lead. |
| 9 | §7 `upgrade` witness (L29157) | `p13s_upgrade_witness_wrong_key_text`, `_right_key_runs` | c: UX exit 1, today's whole line quoted, labels `record 1` / `the md1 card's xpub`. |
| 10 | §7 `address` *Its words* (L31096) | `p13s_row_paths_literal_one` | c: LB today prints "path 1: 2 of {B, D, (nobody)}"; the new "1 of {B, D}" is derived, not measured. |
| 11 | §5d AT81 (L21140) | `p13s_at81_unkeepable_text`, `_runs` | b: HSR exit 1 (today's AT81); plus `--replace @2 --hot-child E:24 --seeds E` exit 0, new child E/24/1; HS control equals today's AT81. |
| 12 | §6 NOFP note (L17437) | `p13s_nofp_note_text`, `_remint_chain_runs` | b: Carol's APW check exit 1; old remedy exit 1 "give H there"; NPF and APF set ids equal NPW's and APW's; plates and values identical; Carol's old plates on APF exit 0; role left H exit 1. |

## Must-decides
Each is written to its recommendation; FOLLOWUPS `mr-batch-2-spec-must-decides`.
- **B2-MD1** (item 8): `create`'s `--hot-key` other-coin record text takes the coin lead's tip clause plus "if not, export this record again at <path′>"; `verify` is unchanged. Recommended: yes, the architect's "if it prints there", and it does print there.
- **B2-MD2** (item 5): AT53's exceptions are narrowed to a move's marking "old …: keep until …", and a successor's AT14-marked predecessor is given. Recommended: yes. Measured: the architect's text fails after a successor at a carried seat (exit 1).
- **B2-MD3** (item 10): " alone" applies to a path that is one key once simplified. Recommended: yes.
- **B2-MD4** (item 8): the lead's "at its seat's path below" becomes "at the seat's path this line names for it", because the refusal is one line (measured). Recommended: yes.

## STOP
None.

## Machine-check output (pasted; each run once on the final tree)
```
trace-quote-check.py: 4248 rows with a Quote column: 3625 quote spec text, 623 cite none; 191 rows with a quote the spec does not hold (193 pieces: 0 new, 193 allowlisted); 0 stale allowlist entries; 0 unparsed
trace-runs-check.py: 791 printed-command rows (listed "printed"): 166 run a printed command, 600 run nothing printed, 25 name a test not found; 625 misses: 0 new, 625 allowlisted; 0 stale allowlist entries; 31 rows listed "not printed"; 0 stale rows entries; advisory check: 815 rows flagged (...), 0 not listed; 0 unparsed
test_trace_quote_check.py: Ran 22 tests, OK      test_trace_runs_check.py: Ran 65 tests, OK
--write-allowlist diff: +4 lines exactly (fj1_add_order_commands_run, fj1_kit_at53_runs,
  jf8_e_pr69_3_has_no_key_names_the_zero_record_and_followed_issues, jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values)
cargo nextest run --locked (whole suite, at the text edits): 4304 tests run: 4301 passed, 3 failed, 34 skipped
re-run at the final head of the spec-reading files (fi10_pointer, fh_items, fj1_proc, fi2_scan, jf8_items, jf6_items, fj2_pages, fj3_pages): 319 run, 316 passed, 3 failed;
  fj2_*, fj3_*, w14s1_* (fj2_common reads the spec): 341 run, 341 passed
fold-i-clean-procedures.py --fold-j to scratch: exit 0; diff vs fold_j_pages.in: the co-signer page only, 2 hunks
identifier check (backticked names in §12 and the TRACE section against crates/**/*.rs and *.in): 133 checked;
  unresolved only the new names at81_unkeepable, literal_simplify, the prefixes jf16_upgrade_ and jf8_pr64_14_,
  and snapshot-name fragments (all 12 snapshot files exist; every cited source path exists)
TRACE: 26 rows "| B2 | p13s_", no duplicate test name; runs rows 25 p13s entries (24 printed, 1 not printed); 24 owed lines
```
Three tests are red by design. Each reads this PR's spec text and passes, unedited, once the code prints it:
- `fh_items::fh_1_help_prints_the_procedure_word_for_word` (item 6);
- `fi10_pointer::fi_help_prints_the_thirteen_procedures_word_for_word` (item 6);
- `fj1_proc::fj1_proc_page_cosigner` (item 5).

So the landing holds this PR and lands it inside the build PR's merge, as #112 did.

## Decisions made in the text (stated in it, not silent)
- **Numbering.** Item n is architect row n for 1 to 8, then S5-e = 9, S5-f = 10, AT81 = 11 and NOFP = 12. The S4 FOLLOWUPS list orders items 5 to 8 differently; S7's "items 11, 12" fixes the tail.
- **Fixtures.**
  - The architect's L fixture is replaced by LB, `b1_items::hot_card` with the L template on seat map B, D, hot, so its letters are B and D: L's seeds were not specified.
  - YA (Y's addendum) takes `--seat-map` in place of `--seeds`: probe a, a refusal otherwise.
  - SA2 needs `--card <N> --no-other-retired-cards`: probe b.
- **Measured value over the architect's.** Item 2's Alice fill passes plain "verify: passed", not "passed, but seat @2 is only filled".
- **AT53's recorded outputs.** The 12 snapshots and `fj2_base/runs.json` are edited in place, as the J3 build edited those snapshots. No guard code changes.
- **New names fixed for Sonnet.** `kits::closed_heirs_holding`, `plates::create_coin_lead`, `chain_text::at81_unkeepable` and `SuccessorHotIn::predecessor_unkeepable`, the last set from `base.card_seats()` in `chainrun::successor`.
- **Text rows are listed "printed" (R).** Their tests also run the command; FOLLOWUP `mr-batch-2-runs-owed` says which run.

## What the checks do not cover
- **The "Tests that change" list** comes from grepping the old texts, not from a patched run. A test that builds its expected text from a library function is not listed, and item 9's list is a superset that the build's run narrows.
- **New texts with no run today.** They were checked against the spec's grammar only, not run. That covers every new printed text (items 1 to 12 and B2-MD1). Item 10's "1 of {B, D}" is derived from `summary_simplify`: if the build differs, stop and ask (the architect's rule).
- **The toolkit manual is not edited**, since that is the build's lockstep. Build impact (13) lists its sections from a grep of `45-mr.md` at toolkit `c6563779`.
- **Noticed, not in scope.**
  - r4 M-9's original case, a kit holding another set's mr1 bundle card that is not marked old, still meets AT53's not-linked refusal. The architect scoped the fix to a move. Per §1a a kit holds only its own set's cards.
  - Probe b found that a plate for a seat letter a successor replaced is silently left unused by `verify` (exit 0, no warning).
- **Scratch kept:**
  - the build cache `/scratch/cache/batch-2-spec-target`, named by the brief;
  - removed with `rm -r --` when this report was written: probe a's raw outputs `/scratch/cache/batch2-probe-a-out`, and the author's scratch `/scratch/cache/batch2-scratch`, `/scratch/cache/batch2-briefs` and `/scratch/cache/batch2-45mr.md`.
  - The probe worktrees and their targets were removed by the probes.
