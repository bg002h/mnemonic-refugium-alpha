# Plan author report: excise gift (W23)

Plan `design/PLAN_gift_excision.md`, coverage `design/PLAN_gift_excision-coverage.tsv`, gate `scripts/plan-gift-excision-gate.sh` (helper `scripts/plan-gift-excision-check.py`). Draft PR 139, branch `plan/gift-excision`, base be372d16.

## Machine-check output (run once to files, grepped)

Gate `plan` on master: PASS plan-no-code-blocks, coverage (82 lines; delete 18, control 5, red 32, new 3), trace-quote, trace-runs, fixed-inventory, plan-inventory-tests, plan-inventory, plan-count (127). GATE plan: PASS.

Gate `implementation` on unmodified master (required RED): FAIL plan-count (127, not 110), FAIL residue-src, FAIL count-delete (18, not 0), FAIL count-new (3 rows absent), FAIL red-green. PASS: wire-untouched, count-control, count-red, fmt, clippy, test, doctest, doc, vendor-freshness, api-stub, the five decide steps. GATE implementation: FAIL.

## Does not cover

Assertion, advice and fixture correctness; failure causes (a RED row may fail for another reason); mutants; the toolkit's full CI and manual prose/PDF; the manual heading wording; `gate-w14s2-plan.sh`; `gate-w14s2-plan-spec.sh` (r3-M2, fails on master already); Windows/macOS CI; independent review. Regtest and manual-lint run only when `MR_BITCOIN_BIN` or `TOOLKIT_REPO` is set (else SKIP). The `red` mode was not run: it needs the P1 RED commit.

## STOPs (undecided, not chosen)

1. r1-N4: the manual heading "Roles, refuges and gifts (W-14 stage 2)" (45-mr.md L3598) needs a new title; section 14 does not decide it. Recommendation only: "Roles and refuges (W-14 stage 2)".
2. Build impact 8 says `scripts/gate-w14s2-plan.sh` passes, but it has no runnable mode here (implementation mode needs an archived receipt; baseline mode requires 19 real failures). Which mode must pass is undecided.

## Minor observations

O1: spec item 3's sentence gives the `gift` parse text to `w14s2_role_parse_codec`, but its TRACE row uses `boss`; the plan adds a gift leg. O2: `w14s2_executor_hot_child_note` and `w14s2_fixed_address_refusal` changed in TRACE outside the spec's 29; treated as controls. O3: the three `w23_*` row names are the plan's. O4: `m13a_create_vec_presets_six` changes by fixture only. Minors r3-M2, r1-N3, r2-N1, r3-N1 not applied (see plan section 7).

Counts: 0 Critical, 0 Important, 2 STOPs, 4 Minor observations.
