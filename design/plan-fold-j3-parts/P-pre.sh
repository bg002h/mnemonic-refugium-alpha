#!/usr/bin/env bash
mkdir -p target/gate
python3 scripts/fold-i-clean-procedures.py --fold-j design/SPEC_refugium_mr1.md crates/mr-codec/src/fold_j_pages.in > target/gate/P-pages.txt; echo "fold-j exit $?"
sha256sum crates/mr-codec/src/fold_j_pages.in target/gate/P-pages.txt
