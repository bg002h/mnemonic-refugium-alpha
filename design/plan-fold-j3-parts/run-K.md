#### Step 9's run

The edits and the step's generator:

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step K
cargo build --locked --all-targets > target/gate/K-build0.log 2>&1; echo "build exit $?"
mkdir -p target/gate/vectors-K
./target/debug/mr vectors --out target/gate/vectors-K > target/gate/vectors-K.log 2>&1; echo "vectors exit $?"
for f in m10a_c1_vec_creator_ABH.json m10a_c1_vec_creator_only_2of3.json m10a_c1_vec_partial_keyed.json m10a_c1_vec_same_seed_multi2_not_survivable.json m10a_hot_vec_no_cold_owner_key.json m10a_hot_vec_parent_own_letter.json m10a_kit_vec_card_length.json m10a_kit_vec_heir_older2400_passes.json m10a_kit_vec_hot_branch_after1300000.json m10a_kit_vec_or_i_older5000.json m10a_kit_vec_owner_heir_hot_every_seat.json m10a_kit_vec_r21i3_hot_kit.json m10a_kit_vec_roles_basic.json; do cp "target/gate/vectors-K/$f" "crates/mr-codec/tests/vectors/$f"; done
(cd crates/mr-codec/tests/vectors && sha256sum m10a_c1_vec_creator_ABH.json m10a_c1_vec_creator_only_2of3.json m10a_c1_vec_partial_keyed.json m10a_c1_vec_same_seed_multi2_not_survivable.json m10a_hot_vec_no_cold_owner_key.json m10a_hot_vec_parent_own_letter.json m10a_kit_vec_card_length.json m10a_kit_vec_heir_older2400_passes.json m10a_kit_vec_hot_branch_after1300000.json m10a_kit_vec_or_i_older5000.json m10a_kit_vec_owner_heir_hot_every_seat.json m10a_kit_vec_r21i3_hot_kit.json m10a_kit_vec_roles_basic.json)
for f in target/gate/vectors-K/*; do cmp -s "$f" "crates/mr-codec/tests/vectors/${f##*/}" || echo "drift ${f##*/}"; done
git status --short crates/mr-codec/tests/vectors | wc -l
```

Expected: `plan-edits: applied 20 edit(s) of step K to 20 file(s)`, then exactly these lines (measured):

```text
build exit 0
vectors exit 0
29d90ce6007a8d8adc59c6f16fea6e8d21a33d38f4bd58ac6275ee940542f5d9  m10a_c1_vec_creator_ABH.json
be49993802ce5df079b66eb645a7d65183cfcb6e382841256f0235ff4e9d9bec  m10a_c1_vec_creator_only_2of3.json
ff1db34a4a8932f0eb4c882ffa5884abff15bf4d366a57690139950b8365cd13  m10a_c1_vec_partial_keyed.json
ce3a8ceba5249a8b95f3fcbc033d9367514d536e97a9213f8e34e2f1dcefc41f  m10a_c1_vec_same_seed_multi2_not_survivable.json
b9a505c8301cf764d1653ce9187c1b7ac3d935ab979f8e7acc2faf7a95e64da3  m10a_hot_vec_no_cold_owner_key.json
0518c08e14768ce42f3c385efeceaf86af105d9f5d6be46d7638765eac3ea90d  m10a_hot_vec_parent_own_letter.json
c6a64292ceeb50d0a69d0a9d5bee1a0cadd45350e65982a28439025db01f16c5  m10a_kit_vec_card_length.json
17c6426b95bfc2f813cc45aa527f76416fb7cdee995e777be22ca870a0d4431c  m10a_kit_vec_heir_older2400_passes.json
d39850126846c3cfc8d26492066adf3cf3c0460c453e511aecdea5177f74e588  m10a_kit_vec_hot_branch_after1300000.json
e1cd6ff92eabf9347554e0ae035758b95cdbd76e5d48e4774f64bee1e7e523f2  m10a_kit_vec_or_i_older5000.json
26980eab6b752f374b627effb113cbc84cb3e969c1bb9ad9348da7b124416f4b  m10a_kit_vec_owner_heir_hot_every_seat.json
8f23cd297b062dcbc7f8760e2c9ea0838b4f09115a07ae6400b0bd78ef2115d1  m10a_kit_vec_r21i3_hot_kit.json
4414f2f371c30fd96c598d2185197a01002372044a4cc695b8333f389b9e311c  m10a_kit_vec_roles_basic.json
13
```

(no `drift` line: every other file `mr vectors` writes equals the committed one).

Then the gate and the step checker:

```sh
S=K; L=K
cargo build --locked --all-targets > target/gate/$L-build.log 2>&1; echo "build exit $?"
cargo fmt --check > target/gate/$L-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/$L-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/$L-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/$L-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/$L.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/$L.log
python3 scripts/trace-quote-check.py
python3 - "$S" target/gate/$L.log <<'PY'
import re, sys
order = "MLVOGSHKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j3.md").read()
t = t[t.index("\n| Row | File | Home | Kills |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `([a-z][a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
lines = open(log).read().splitlines()
fails = {re.sub(r".*\) ", "", l).strip().split("::")[-1] for l in lines if re.match(r"^ +FAIL \[", l)}
ran = {re.sub(r".*\) ", "", l).strip().split("::")[-1] for l in lines if re.match(r"^ +(PASS|FAIL) \[", l)}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
later = sorted(f for f in fails if f in home and order.index(home[f]) > order.index(s))
missing = sorted(r for r in home if r not in ran)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("later rows failing:", len(later))
print("rows that did not run:", missing or "none")
print("step-ok" if not bad_old and not other and not missing else "step-FAIL")
PY
bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin > target/gate/K-regtest.log 2>&1; echo "regtest exit $?"
grep -E '^ +Summary' target/gate/K-regtest.log
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, `doctest exit 0`, `nextest exit 100`, then `Summary […] 4200 tests run: 4181 passed, 19 failed, 36 skipped` (the time in brackets varies), then `4140 rows with a Quote column: 3519 quote spec text, 621 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed`, then the checker's

```text
rows homed at or before K that fail: none
other failing tests: none
later rows failing: 19
rows that did not run: none
step-ok
```

and then, from the step's last commands:

```text
regtest exit 0
<KREGTEST>
```

(all measured by the plan's replay, §7). Any other line: stop and ask (§6). Then write `target/gate/K-msg.txt` with your file-editing tool:

```text
GREEN K: fold J slice J3, kit notes, the destination rule and the hot-device recipe's rows

Plan design/PLAN_build_fold-j3.md step 9.
<Summary line of target/gate/K.log>
checker: step-ok
```

(your session's attribution lines last), and commit:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo "unexpected: $?"
git commit -F target/gate/K-msg.txt
```

Expected: `unexpected: 1` (every change is under `crates/`, `scripts/` or `design/`), then the commit.
