#!/usr/bin/env bash
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
cargo build --locked --all-targets > target/gate/K-build0.log 2>&1; echo "build exit $?"
mkdir -p target/gate/vectors-K
./target/debug/mr vectors --out target/gate/vectors-K > target/gate/vectors-K.log 2>&1; echo "vectors exit $?"
for f in m10a_c1_vec_creator_ABH.json m10a_c1_vec_creator_only_2of3.json m10a_c1_vec_partial_keyed.json m10a_c1_vec_same_seed_multi2_not_survivable.json m10a_hot_vec_no_cold_owner_key.json m10a_hot_vec_parent_own_letter.json m10a_kit_vec_card_length.json m10a_kit_vec_heir_older2400_passes.json m10a_kit_vec_hot_branch_after1300000.json m10a_kit_vec_or_i_older5000.json m10a_kit_vec_owner_heir_hot_every_seat.json m10a_kit_vec_r21i3_hot_kit.json m10a_kit_vec_roles_basic.json; do cp "target/gate/vectors-K/$f" "crates/mr-codec/tests/vectors/$f"; done
for f in target/gate/vectors-K/*; do cmp -s "$f" "crates/mr-codec/tests/vectors/${f##*/}" || echo "drift ${f##*/}"; done
