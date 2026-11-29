#!/usr/bin/env bash
# scripts/s2b-fix-gate.sh -- gate for design/FIX_w14s2_s2b.md (W14S2 S2b,
# epoch-move boundary errata E1-E6; no behaviour change).
#
# Does NOT cover: the wallet reminder (S3 rows).
#
# Stages: (a) full suite `cargo nextest run --locked`; (b) `grep -rn -i
# 'reminder boundary' design/ crates/` is empty, excluding design/agent-reports/,
# design/FIX_w14s2_s2b.md, design/SPEC_ERRATA_mr_v0_1.md and design/FOLLOWUPS.md
# (historical records that quote the old text); (c) the 24
# `w14s2s2_(boundary|current)` rows pass.
#
# Usage: scripts/s2b-fix-gate.sh [a] [b] [c]   (no argument runs all three)

set -u
cd "$(dirname "$0")/.." || exit 2
export PATH="$HOME/.cargo/bin:$PATH"

stages="${*:-a b c}"
fail=0

echo "cargo: $(cargo --version)"

case " $stages " in *" a "*)
  echo "== (a) cargo nextest run --locked"
  if cargo nextest run --locked; then
    echo "PASS (a)"
  else
    echo "FAIL (a)"; fail=1
  fi
;; esac

case " $stages " in *" b "*)
  echo "== (b) grep 'reminder boundary' in design/ crates/"
  hits=$(grep -rn -i 'reminder boundary' design/ crates/ \
    --exclude-dir=agent-reports --exclude=FIX_w14s2_s2b.md \
    --exclude=SPEC_ERRATA_mr_v0_1.md --exclude=FOLLOWUPS.md || true)
  if [ -n "$hits" ]; then
    printf '%s\n' "$hits"
    echo "FAIL (b)"; fail=1
  else
    echo "PASS (b)"
  fi
;; esac

case " $stages " in *" c "*)
  echo "== (c) cargo nextest run --locked -E 'test(/w14s2s2_(boundary|current)/)'"
  out=$(cargo nextest run --locked -E 'test(/w14s2s2_(boundary|current)/)' 2>&1)
  rc=$?
  printf '%s\n' "$out" | tail -n 3
  if [ $rc -eq 0 ] && printf '%s\n' "$out" | grep -q '24 tests run: 24 passed'; then
    echo "PASS (c)"
  else
    echo "FAIL (c)"; fail=1
  fi
;; esac

if [ $fail -eq 0 ]; then echo "GATE: PASS"; else echo "GATE: FAIL"; fi
exit $fail
