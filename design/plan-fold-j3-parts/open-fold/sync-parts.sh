#!/usr/bin/env bash
# Copy the parts the answers' fold changed or added (against the pre-fold
# backup) into the plan branch's design/plan-fold-j3-parts/.
set -eu
P=/scratch/code/shibboleth/mr-j3-parts; B=/scratch/code/shibboleth/mr-j3-parts.pre-open-fold
D=/scratch/code/shibboleth/mr-plan-fold-j3/design/plan-fold-j3-parts
cd "$P"
find . -type f ! -path './L-src/*' ! -path './M-audit-fixtures/*' ! -name '*.keep' ! -path '*/__pycache__/*' ! -name 'PLAN_build_fold-j3*.md' | sort | while read -r f; do
  if [ ! -f "$B/$f" ] || ! cmp -s "$f" "$B/$f"; then mkdir -p "$D/$(dirname "$f")"; cp "$f" "$D/$f"; echo "$f"; fi
done
