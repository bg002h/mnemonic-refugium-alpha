r2-s2: 0C/4I/1M/1N

# PR130 scoped re-review r2, slice 2: 14 survivors + 2 timeouts (Sonnet xhigh)

Head `3f6af6d2`, own worktree `/scratch/code/shibboleth/rev-pr130-r2-s2` (removed afterwards), Rust 1.85.0,
`cargo nextest run --locked`, CARGO_TARGET_DIR inside the worktree. Report UNCOMMITTED.

Answer to the one question: 4 of the 14 survivors are real test gaps that remove funds-path behaviour (a wrong
"who can spend" answer or a wrong signer-set reading); each was killed in my worktree by the assertion given
below. The rest are equivalent, a redundant guard, or an unreachable defensive guard. Both timeouts are real
hangs (kills). No ESCALATE: every funds-path survivor was settled by executing a killing assertion or by proof.

Method: each mutant diff was applied with `patch -p0` from
`/scratch/cache/mutation-gate/mr-w14s2-plan-analysis-build-3f6af6d2-ws2/mutants.out/diff/`, the proposed
assertion was run (clean head: PASS; mutant: FAIL), then the mutant was reverted (`git checkout` / `patch -R`).
"Kill" below means that run. Fold r1 `f50fc72a` (tests only, Sonnet xhigh) did not touch any of these; all four
Importants are [pre-existing] logic that PR130 moved or reshaped (so the mutation gate sees it as in-diff) and
that no test pinned before or after the fold.

## Findings

### I-1 `Signs::Groups` holder test is blind to the mandatory-seat conjunction (spending.rs:196)
Mutant `&&` -> `||` in `satisfied_precise` (`mand.is_subset(held) && groups...all(...)`). Every existing Groups
fixture has `mand = {}` (`w14s2_plan_limits` 8-of-16), so `mand.is_subset(held)` is always true and `||` is the
same as `true`; no fixture has a holder who lacks the group threshold or the mandatory seat.
Effect: a person who holds 8 of the group but not the mandatory seat is reported Alone (and the converse).
Reachable: both. Plan: `plan_analysis/holders.rs` `alone`, creator and needs cells. `mr`: `kits/refuges.rs:37`
`satisfied_by` (alone-spend table) for any card whose path is past the 4096-set cap with a mandatory seat.
Spec/TRACE: `w14s2_plan_limits` ("exact quorum 8 after set overflow"), `w14s2_plan_collaborators`
(Alone/With/Never oracle), spec §6 "Alone rows".
Fix: in `w14s2_plan_limits` (crates/mr-codec/tests/w14s2_plan.rs) add, after the first fixture block
(clean PASS; mutant FAIL at the `cell(1)` assertion):
```rust
let keys = (2..17).map(|i| format!("s:pk(@{i})")).collect::<Vec<_>>().join(",");
let mut req = request(
    custom(&format!("wsh(and_v(v:pk(@0),thresh(8,pk(@1),{keys})))"), 801),
    17,
);
req.people = PlanInput::Declared(vec![]);
req.roles = PlanInput::Declared(vec![]);
let g = |r: std::ops::RangeInclusive<u8>| r.map(group).collect::<Vec<_>>();
add_person(&mut req, 300, "alice", PlanRoleKind::Creator, g(0..=0));
add_person(&mut req, 301, "bob", PlanRoleKind::Cosigner, g(1..=8));
add_person(&mut req, 302, "carol", PlanRoleKind::Cosigner, g(0..=7));
add_person(&mut req, 303, "dave", PlanRoleKind::Cosigner, g(0..=8));
let result = analyze(&req);
let rows = known(&result.refuges[0].alone);
let cell = |i: usize| known(&rows[i].cells[0]).clone();
assert_eq!(cell(3), PlanAloneCell::Alone); // mandatory seat + 8 of 16
assert_eq!(cell(1), PlanAloneCell::With(vec![PlanId(300)])); // 8 of 16, no mandatory seat
assert_eq!(cell(2), PlanAloneCell::With(vec![PlanId(301)])); // mandatory seat + 7 of 16
assert_eq!(cell(0), PlanAloneCell::With(vec![PlanId(301)])); // mandatory seat only
```

### I-2 `who_kind` Groups branch has no `who` assertion at all (spending.rs:333, 335, 342:29-false, 342:78)
Survivors: delete `Signs::Groups` arm (333); `keys.len() == 1` -> `!=` in the empty-groups return (335);
guard -> `false` (342:29); guard `==` -> `!=` (342:78). No test asserts `PlanPath.who` (or the typed `who`) for
any past-cap path: `w14s2_plan_limits` checks `quorum`/`conditions` only and the `api.rs` Who rows
(1538/1569/1606/1611) use listed-set quorums. Effect: a past-cap path prints/returns AtLeast instead of
AnyOf/RequiredWith, or Alone vs Together swapped.
Reachable: both. Plan: `PlanPath.who` (`plan_analysis/paths.rs:164`). `mr`: `kits/refuges.rs:253` (`who_text`)
and `:902` (typed `who`).
Spec/TRACE: `PlanPath.who` doc "RequiredWith carries stored seat numbers, as in actual typed reporting";
`w14s2_plan_limits`; `w14s2_plan_actual_parity` (Epoch/paths/quorum/Who/Opens).
Fix: in `w14s2_plan_limits`, add (clean PASS; 333, 335, 342-false, 342:78 each FAIL):
```rust
use mr_codec::api::typed::Who;
let thresh16 = |first: u8| {
    let rest = (first + 1..first + 16).map(|i| format!("s:pk(@{i})")).collect::<Vec<_>>().join(",");
    format!("thresh(8,pk(@{first}),{rest})")
};
let r = analyze(&request(custom(&format!("wsh({})", thresh16(0)), 800), 16));
assert_eq!(known(&r.refuges[0].paths)[0].who, Who::AnyOf);
let r = analyze(&request(custom(&format!("wsh(and_v(v:pk(@0),{}))", thresh16(1)), 801), 17));
assert_eq!(known(&r.refuges[0].paths)[0].who, Who::RequiredWith { required: vec![0], of: 8 });
// A small path beside a past-cap thresh is read from the tree (Groups, no group):
let r = analyze(&request(custom(&format!("wsh(or_d(pk(@0),{}))", thresh16(1)), 802), 17));
let p = known(&r.refuges[0].paths);
assert_eq!(p.iter().find(|p| p.seats.len() == 1).unwrap().who, Who::Alone);
let r = analyze(&request(custom(&format!("wsh(or_i(and_v(v:pk(@0),pk(@1)),{}))", thresh16(2)), 803), 18));
let p = known(&r.refuges[0].paths);
assert_eq!(p.iter().find(|p| p.seats.len() == 2).unwrap().who, Who::Together);
```
Killing assertions: 333, 342:29-false, 342:78 fail the first (AnyOf); 335 fails the Alone/Together pair.

### I-3 `signs` path restriction is untested (paths.rs:1324)
Mutant `n.id >= limit` -> `<` makes every template node "on" regardless of the path's leaves, so seats of a
sibling alternative with the same lock set count toward this path. The only restricted-path test
(`jf13_min_signers_within_past_cap`, or_d with multi/older) is blind because the alternatives there have
different lock sets (`counts.get(&lock_nodes(path))` filters them out); the plan counting tests pass
`u32::MAX` and an unrestricted path. Effect: `min_signers_within` / `satisfied_precise` on a Tree path says a
holder of path B's seats can sign path A.
Reachable: both. `mr`: `rootrun.rs:782` calls `min_signers_within(0, p, ...)` on every path of any template
with roots; `create.rs:863`, `handout.rs:538` for Groups/Over quorums. Plan: `Signs::Tree` (Quorum::Over)
only. Not exercised end to end by me; the call sites are the evidence.
Spec/TRACE: spec §8 step 3 (exact counting within one path), `w14s2_plan_limits`/`counting_boundaries`.
Fix: in `jf13_min_signers_within_past_cap` (crates/mr-codec/tests/jf_items.rs), append (clean PASS; mutant FAIL):
```rust
let e = ev("wsh(or_d(multi(2,@0,@1,@2),multi(2,@3,@4,@5)))");
let left = path_of(&e, &[0, 1, 2], true);
let right = path_of(&e, &[3, 4, 5], true);
assert_eq!(e.min_signers_within(0, &left, &keys(&[3, 4])).unwrap(), None);
assert_eq!(e.min_signers_within(0, &right, &keys(&[0, 1])).unwrap(), None);
assert_eq!(e.min_signers_within(0, &right, &keys(&[3, 4])).unwrap(), Some(2));
```

### I-4 `signs` has no `andor` case (paths.rs:1385)
Deleting the `Tag::AndOr` arm turns every `andor` tree into `CountingFailure::UnsupportedTree`
(`min_signers_within` -> Ok(None) "lossy" contract; plan route -> InternalInvariant). No test counts an
`andor` template through `signs` (listed-set quorums never reach it). Effect on existing `mr`: `rootrun.rs:782`
sees `None` and skips the path ("at once" analysis), so a root-made seat set is wrongly said to sign nothing.
Reachable: both (plan only through a Quorum::Over andor path; `mr` through rootrun/create/handout call sites).
Spec/TRACE: spec §8 step 3 counting recurrence over every supported tag; `w14s2_plan_invariant_faults`
("unsupported tree" is a fault, not the normal answer for a supported tag).
Fix: same function, append (clean PASS; mutant FAIL):
```rust
let e = ev("wsh(andor(pk(@0),pk(@1),pk(@2)))");
let xy = path_of(&e, &[0, 1], true);
let z = path_of(&e, &[2], true);
assert_eq!(e.min_signers_within(0, &xy, &keys(&[0, 1])).unwrap(), Some(2));
assert_eq!(e.min_signers_within(0, &xy, &keys(&[0, 2])).unwrap(), None);
assert_eq!(e.min_signers_within(0, &z, &keys(&[2])).unwrap(), Some(1));
```

### M-1 `who_kind` Sets-arm guards (spending.rs:313:30 guard -> true; 314:32 `&&` -> `||`)
Not graded above: neither is reachable from a constructible input. 313: `Signs::Sets(vec![])` would make the
mutant panic (`sets[1..]`) instead of falling to AtLeast. 314: needs a single signing set that is a strict
subset of the path's keys. I fuzzed 21,769 random valid templates (11,531 wsh with multi/thresh/and_v/or_d/or_i/andor/
older, 10,238 taproot with multi_a; an earlier wsh-only run gave 23,202 templates, 36,586 paths, same result), 50,183 paths, all `Quorum::Sets`: zero empty sets and zero lone sets that
differ from `p.keys` (slot 0, no rows, at most 32 keys; the fuzz was a scratch test, removed). No earlier check
makes them unreachable, so they are Minor, not "redundant guard". Direct unit call kills both:
```rust
// spending.rs, new #[cfg(test)] mod
assert_eq!(who_kind(&set(&[0, 1]), &Signs::Sets(vec![])), tv::Who::AtLeast);              // 313
assert_eq!(who_kind(&set(&[0, 1]), &Signs::Sets(vec![set(&[0])])), tv::Who::AtLeast);     // 314
```
(clean PASS; 313 FAIL by panic; 314 FAIL returning Together).

### N-1 Both timeouts are kills, by hang
`next_combination -> true` (376) and `+=` -> `*=` (381) stop the combination index from advancing, so
`collaborators()` re-tests the first combination forever. Confirmed: with 376 applied, the plan route fails
fast (`w14s2_plan_collaborators` at w14s2_plan.rs:2465, 0.02 s: budget route returns Limit) but
`api::w14s2_typed_matches_print` (actual route, `ACTUAL_COLLABORATOR_BUDGET = None`) goes from 6.3 s clean to
SLOW >180 s until the 240 s kill; 381 shows the same (SLOW >60 s, killed at 100 s). So a regression fails
fast on the plan route and hangs on the legacy route. Nit: nextest has no slow-timeout, so a regression hangs
CI until the job limit; optional.

## Survivor table (all 16)

| mutant | grade | reason | reachable | fix |
|---|---|---|---|---|
| paths.rs:1385 delete `Tag::AndOr` in `signs` | I-4 real gap | andor counting never run through `signs` | both | I-4 assertions, killed |
| paths.rs:1324 `>=` -> `<` in `signs` | I-3 real gap | same-lock-set alternatives not tested | both | I-3 assertions, killed |
| spending.rs:196 `&&` -> `||` `satisfied_precise` | I-1 real gap | all Groups fixtures have empty `mand` | both | I-1 assertions, killed |
| spending.rs:232 delete Tree arm `fewest_legacy` | equivalent | falls back to `keys.len()` for `path.keys.len()`; the card seat map is injective (`ShapeMappingRepeat`, header.rs:~802) so the lengths are equal; fires only when `fewest_precise` is Limit/None on an Over path, the STOP-A case "no text is decided" | `mr` only (`refuges.rs:40`) | none |
| spending.rs:333 delete Groups arm `who_kind` | I-2 real gap | no `who` assertion for any past-cap path | both | I-2 assertions, killed |
| spending.rs:313:30 guard -> true | M-1 | empty `Sets` unreachable (fuzz 0/50,183) | both | M-1 unit test, killed |
| spending.rs:314:32 `&&` -> `||` | M-1 | lone set != keys unreachable (fuzz 0/50,183) | both | M-1 unit test, killed |
| spending.rs:335:38 `==` -> `!=` | I-2 real gap | Alone/Together for empty-groups return untested | both | I-2 assertions, killed |
| spending.rs:342:29 guard -> true | redundant guard | `groups_of` only returns Groups when `mand ∪ all groups == p.keys` (paths.rs, `if all == p.keys`); with one group that is exactly this guard; mapping is a function on both sides | both | none (executed: survives my I-2 test) |
| spending.rs:342:29 guard -> false | I-2 real gap | RequiredWith/AnyOf lost | both | I-2 assertions, killed |
| spending.rs:342:78 `==` -> `!=` | I-2 real gap | same | both | I-2 assertions, killed |
| spending.rs:362:10 `>` -> `==` | equivalent | `binomial` is called only with k < n strictly: sets have uniform size k, `opt` is non-empty and disjoint from `mand`, so k - |mand| = |opt| would force opt into every set, i.e. into `mand`, a contradiction. The `k > n` branch is dead | both (via who_kind) | none; a direct unit test of the private fn kills it |
| spending.rs:362:10 `>` -> `>=` | equivalent | same proof (k == n never reached) | both | none |
| spending.rs:365:21 `-` -> `+` | equivalent | `k.min(n + k)` = k; the product formula is exact for any k <= n; differs only for n >= 63 (computed over n < 256) and `MAX_SEATS` = 32 | both | none |
| spending.rs:376:5 `next_combination -> true` | timeout = kill | infinite loop, see N-1 | both | none |
| spending.rs:381:20 `+=` -> `*=` | timeout = kill | infinite loop, see N-1 | both | none |

(That is 14 missed + 2 timeouts = 16 rows; 362:10 and 342:29 each have two mutants.)

## Notes
- Direct-call check of the three `binomial` mutants (scratch unit test: `binomial(4,4)==1`, `binomial(3,5)==0`,
  `binomial(63,35)==629308289804197437`): all three FAIL, confirming they are killable only below `who_kind`,
  never through it. Not requested as a fix.
- Not covered here: the rewritten-node half of 1324 (`id >= limit`, slot > 0 after a row rewrite); the I-3
  assertion kills the mutant through the template-node half alone.
- One design line, ungraded: `spending::binomial` duplicates the private `paths::binomial`; a later unification
  would remove two of these survivors by construction.
