#!/usr/bin/env bash
# scripts/spec-gate-mr-read-verbs.sh -- spec gate for
# design/SPEC_refugium_mr1.md section 18 (unit pp-mr-read-verbs): cites,
# quotes, the tests TSV and the RED rows against an `mr` built from
# 725d131d8. Stages, what it does and what it does NOT cover: see
# scripts/spec_gate_mr_read_verbs.py's docstring.
#
# usage: bash scripts/spec-gate-mr-read-verbs.sh cites|quotes|tests|red|all|--self-test
# env:   MR (the base `mr`; default `mr` on PATH), TOOLKIT (mnemonic-toolkit
#        checkout), SPEC, TSV.
# No stage, or an unknown one, exits 2.
set -u -o pipefail
exec python3 "$(dirname "$0")/spec_gate_mr_read_verbs.py" "$@"
