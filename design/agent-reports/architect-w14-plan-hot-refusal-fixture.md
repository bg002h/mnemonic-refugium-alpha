architect w14-plan-hot-refusal-fixture: 1 answered; 0 prior rulings changed; **⚠ 0C/1I/0M/0N (additional inherited fixture)**

This addendum answers the parent's later root/hot-refusal question. The existing
[Needs report](architect-w14-plan-needs-ordering.md) and its artifacts are immutable.
Combined diagnosis counts are 0C/2I/0M/0N, both inherited RED-fixture defects.

Only the fourth hot-refusal control fails baseline sanity. Change its inner
`or_i` to `or_d`; retain the first three controls and every production guard.

Source identities:
- Actual baseline: `5b9a17bb42f2037449ef0e4026f1dddfebf86aca`.
- Original frozen diagnosis: `1cf599e51e53e608c126bffe8ac480305a97d5ca`.
- Newly reached root/hot row: `a6cf8784d94f255c6d3ce191e27b41ce305abe6e`.
- The affected tests, normalizer, graph, hot guard and walk are unchanged from
  1cf599e5 to a6cf8784. The fixture originated in
  `dd46834e41e1aafe481107e444066cbad838ea7f`.
- All three source worktrees remained clean and detached beneath
  `/scratch/code/shibboleth/mr-w14-plan-needs-architect-probe-20261031/`.
  The additional API library was built in the separate owned `target-collaborators/`.
- Full source/artifact SHA-256 identities and run exits:
  [receipt.json](w14-stage2-plan-hot-refusal-probe/receipt.json).
  Compiler was Rust1.98.1; clients enable debug assertions and overflow checks.
  Official Rust1.85 validation remains the parent's responsibility.

Additional Important — inherited threshold-hidden refusal control:
`crates/mr-codec/tests/w14s2_plan.rs:1035` uses
`wsh(thresh(2,pk(@0),a:or_i(pk(@2),pk(@1)),s:pk(@3)))`
while the loop asserts its normalization/paths are known.
Both baseline and frozen real parser calls succeed. Their member_analysis then
reports `sanity_error=Some("Miniscript is malleable")`, without type/size errors;
check_member_tree refuses with RowCheck/not-sane-miniscript.
The normalizer correctly returns InvalidTemplate before graph holder analysis
(`plan_analysis/normalize.rs:226–235`). This is not a new implementation regression.

The inner or_i has two possible dissatisfactions when both signature children
have unique dissatisfaction; its resulting dissatisfaction is Unknown
(`vendor/miniscript/src/miniscript/types/malleability.rs:263–274`).
The a: wrapper preserves that property. The enclosing thresh requires unique
dissatisfaction for every child (`malleability.rs:300–320`).
or_d retains its right child's unique dissatisfaction (`malleability.rs:239–249`),
so the replacement passes full member sanity while preserving the threshold's keys.

The original threshold control's actual tree_costs returns Ok, weight465.
That does not establish sanity admission. Direct hot_seat_test rejects both original
and replacement with rule2, and actual hot_flag_check uses that same test
(`hot.rs:82–132,190–208`). The replacement's tree_costs also succeeds, weight464.
No complete create/CLI invocation is claimed.

Exact next edit, owned by the parent:
In only the fourth tuple of the structural-refusal loop, replace:
```text
("wsh(thresh(2,pk(@0),a:or_i(pk(@2),pk(@1)),s:pk(@3)))", 4),
```
with:
```text
("wsh(thresh(2,pk(@0),a:or_d(pk(@2),pk(@1)),s:pk(@3)))", 4),
```
The exact [replacement.patch](w14-stage2-plan-hot-refusal-probe/replacement.patch)
applies cleanly to a6cf8784 and changes one character in one test fixture.
Existing seat/group declarations and all loop assertions stay unchanged.

Mechanically checked script and hot boundaries (hot is typed @2 throughout):

| Control | Member sanity | Hot stored seat | Expected hot refusal | Stored typed order | Groups | Paths |
| --- | --- | --- | --- | --- | --- | --- |
| multi(2,@0,@1,@2) | PASS | 2 | rule2: root unit | [0,1,2] | 4 | 1 |
| or_i(pk(@0),multi(2,@1,@2)) | PASS | 2 | rule3: multikey branch | [0,1,2] | 4 | 2 |
| and_v(v:pk(@0),or_i(pk(@1),pk(@2))) | PASS | 2 | rule4: enclosing other key | [0,1,2] | 4 | 2 |
| thresh(2,pk(@0),a:or_d(pk(@2),pk(@1)),s:pk(@3)) | PASS | 1 | rule2: threshold-hidden/root unit | [0,2,1,3] | 5 | 1 |

Each typed i still binds seat ID100+i to group ID200+i; group700 is the extra root.
The threshold case retains existing seat3/group203. Its explicit typed-to-stored map
is 0→0,2→1,1→2,3→3; ascending stored mapping IDs are [100,102,101,103].
The first three maps are identity. All four normalized local_to_stored vectors
are identity in their own local numbering; refuges=1 and people=3 throughout.

Independent ordered path expectations, written as (seat IDs, quorum):
- Root multisig: ([100,101,102],2).
- Multikey branch: ([100],1), ([101,102],2).
- Enclosing conjunction: ([100,101],2), ([100,102],2).
- Threshold-hidden replacement: ([100,102,101,103],2).
  Its five minimal signing subsets, in stored numbers, are
  {0,1},{0,2},{0,3},{1,3},{2,3}; threshold remains opaque to the unit walk.

All four script structures were probed against both baseline and frozen libraries:
five primitive cases each, including the deliberately bad original fourth case.
The API client independently asserted every mapping, path vector/quorum and count
above for both chosen hot letter/index0 and pending hot letter/undetermined index:
8/8 cases PASS. It also asserted InvalidHot on seats/alone/needs/creator/gift, with
groups.origin, group-list input_index2 and refuge1000 preserved. The threshold
diagnostic names stored @1; the other diagnostics name stored @2.
The threshold's nested split remains hidden because the unit walker treats thresh
as opaque (`walk.rs:228–250,310–334`), preserving the intended structural rejection.

Executed exact-row evidence at a6cf8784:
- Original w14s2_plan_root_hot: FAIL on the fourth control's InvalidTemplate.
- Replacement complete w14s2_plan_root_hot: PASS, including its later legs.
- Independent eight-case API probe: PASS.
- Two primitive clients: PASS with five asserted cases each.
Thus five compiled clients have all five expected outcomes: four PASS and one
expected original failure. Only the named root/hot row and probe ran; other tests
were filtered. Sources, commands and full logs are in
[w14-stage2-plan-hot-refusal-probe/](w14-stage2-plan-hot-refusal-probe/).

No normative text, erratum, coverage owner, TRACE quote/Rule, product ruling,
test-inventory or preservation-owner change is needed. Focused spec §5/§10 already
requires valid script paths to survive InvalidHot and names threshold-hidden
branches. Keep this coverage in w14s2_plan_root_hot.
Persist this addendum verbatim before the separate test-only response fold.
No product edits or final whole-build acceptance were performed by this diagnosis.

