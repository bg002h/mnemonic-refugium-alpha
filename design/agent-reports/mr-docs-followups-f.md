# mr docs PR: queued FOLLOWUPS + S6 wording handover (PR 161, draft)

## Done
- `design/FOLLOWUPS.md`: `preset-mr-heir-check-per-kit` (item 1; deferred-minor, owner as the rw source states) and `s6-emergency-key-own-kit` (item 4; deferred, owner Preset multi-role phase), texts verbatim from rw origin/main 9565dc06 L3646 and L2775. Field layout copied from the recent W-14 entries (Status, Owning phase, Source, Tier, Owed).
- `design/WORDING_REVIEW.md`: new section "W-14 stage 2 S6" (S6-W1 to S6-W5, one line each, before Part B), texts from rw `s6-wording-review` and the S6 spec. PROVISIONAL on W1, W2, W5 only, because the spec marks only those (L136, L258-259). W3, W4 carry no spec PROVISIONAL mark. K3's line placement is noted in the section intro as the rw entry says.

## STOPs (not filed; nothing chosen)
- Item 2 (4,320 vs 4,800 lead): the source Minor is `architect-preset-spec-stops.md` L90-93 in rw origin/main (9565dc06; file is under refugium-wallet `design/agent-reports/`, the brief's grep L61-62, 91-92 and 280 also hit). It says "Minor (mr, cross-repo, for the controller to file in mr's FOLLOWUPS)" with no slug and no owner. Needs: a slug (owner "ownerless (Minor batch)" is allowed by the brief).
- Item 3 (nested sortedmulti): no slug, no owner, and the sources conflict on grade: `s5-sortedmulti-factcheck.md:167` counts it Important 1 / Minor 0; `s5-walk-notes.md:18` says "controller grades Minor (fails closed), FOLLOWUP owed". Needs: slug and which grade/status to record.

## Controller edits in refugium-wallet (I edited nothing there)
- `design/FOLLOWUPS.md` L2775 `## s6-emergency-key-own-kit`: Status/Owning phase text to read: owner is mnemonic-refugium `design/FOLLOWUPS.md` `s6-emergency-key-own-kit` (PR 161); Brian ruled option (a) 2026-11-07.
- `## s6-wording-review` (L2807): set Status to closed by mnemonic-refugium PR 161 (S6-W1 to S6-W5 in `design/WORDING_REVIEW.md`, section "W-14 stage 2 S6"). Also `preset-mr-heir-check-per-kit` (L3646) can be marked carried to mr by PR 161.

## Gates (worktree /scratch/cache/wt-mr-docs-f)
- `ci/code-docs-check.sh`: ok (459 files scanned, 2828 docs files); `ci/code-docs-check.test.sh`: 41 passed, 0 failed.
- `sha256sum --check --strict ci/shared-ci.sha256`: OK; `ci/run-decision-test.sh`: 52 passed, 0 failed; `scripts/pr-merge-check.test.sh`: 23 passed, 0 failed.
- trace.yml scripts (test_trace_quote_check, trace-quote-check, test_trace_runs_check, trace-runs-check): all rc 0.
- mr CI runs no markdownlint or cspell on design/*.md (only the toolkit manual lint on the mr chapter); markdownlint-cli2 on the two files reports only existing style findings (line length etc.), not run as a gate.

## STOPs resolved
Controller decisions: item 2 filed as `preset-stops-30day-lead-blocks` and item 3 as `nested-sortedmulti-core-refuses`, both `deferred-minor`, owner "ownerless (Minor batch)". Item 2 text verbatim from `architect-preset-spec-stops.md` L90-93 (the finding's lead-in dropped, lines joined). Item 3 text is the walk-notes L18 sentence verbatim; the entry records the Important (fact-check) vs Minor (controller regrade, mr fails closed) grades with cites at coordinator f4ad9bbb and e0dc4f01 (cited lines checked at those commits). Checked: `ci/code-docs-check.sh` rerun below.

Counts: Critical 0, Important 0, Minor 0, STOPs 0 (2 resolved).
