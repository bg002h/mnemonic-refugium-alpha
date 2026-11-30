#!/usr/bin/env bash
# scripts/plan-gate-mr-read-verbs.sh -- plan gate for design/PLAN_pp-mr-read-verbs.md (unit pp-mr-read-verbs: spec
# design/SPEC_refugium_mr1.md section 18 and erratum E107): coverage map, rows/tests/BI tables, the scan of the
# existing tests for the old texts, and every gated RED row run on an `mr` built from origin/master's code.
# Stages and what the gate does NOT cover: see scripts/plan_gate_mr_read_verbs.py's docstring.
#
# usage: bash scripts/plan-gate-mr-read-verbs.sh coverage|rows|tests|red|all|selftest
# env:   MR (an `mr` built from a tree whose crates/ and Cargo.lock equal origin/master's; needed by red and all),
#        PLAN, SPEC, ERR, TSV, COV (default: this checkout's files).
# No stage, or an unknown one, exits 2; `all` announces each stage as it runs.
set -u -o pipefail
exec python3 -I "$(dirname "$0")/plan_gate_mr_read_verbs.py" "$@"
