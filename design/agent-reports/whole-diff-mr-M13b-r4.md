# Whole-diff review r4 (confirmation): M13b (`mr upgrade`) review r3 fold

- **Scope:** `git diff 97652b1..aad65bd` (`5617490` RED, `89d5dae` GREEN, `aad65bd` docs), plus mnemonic-toolkit `37294e7` (`docs/manual/src/40-cli-reference/45-mr.md`).
- **Checked against:** spec §4, §7 `create`/`upgrade`, errata E45 and E48, and the r3 report.
- **Method:**
  - I read every line of the diff.
  - I reverted each fix to check that its test fails without it, restoring with `git checkout -- .` each time.
  - I ran throwaway probes in `crates/mr-cli/tests/zz_probe_r4.rs`, since deleted; a copy is at `/home/claude/scratch-m13b-r4/zz_probe_r4.rs.txt`. I ran them at the fold head, and for the shared-path cases also against the `crates/*/src` of `97652b1` and `a7f7224`, restored afterwards.
  - The tree is clean: `git status` shows nothing.

## Verdict: RED

There is **one Important** finding: the r3 I-1 failure is still reachable on a template whose seats share an origin path. On such a template a real collision also passes silently. Both come from one root cause that predates this fold. Every r3 finding is fixed as specified, and each fix's test fails without it. There are no Critical findings.

## Critical

None.

## Important

### I-1 (r4): on a card whose seats share an origin path, `--sibling-keys` goes to the wrong seat

**The cause.** `read_one` binds each `--sibling-keys` key to the **first** seat at the key's origin path:

```rust
let j = paths.iter().position(|p| *p == key.path)...;
sibling_keys[j] = Some(key.xpub);
```

(`crates/mr-cli/src/create/sibling.rs`, `read_one`, around L120-L131.)

- When several seats share a path, every key at that path lands on seat 0 and the **last one wins**.
- The other seats at that path stay unknown.
- An explicit `@i=` binding is parsed by `keys::read` and then ignored.
- This is the case of `Paths::Shared` (every seat at `m/48'/1'/0'/2'`), a template shape the suite itself uses (`m13b_fold_r2.rs` `i1_hot`).
- It dates from `a792e54` (M13a S5). It now feeds `upgraded_md1`'s `agrees` and `collision_check` with keys that are wrong or missing.

**Probes at the fold head:**

| Probe | Setup | Result | Should be |
|---|---|---|---|
| **S1** (r3 I-1 reopened) | Shared paths, no fingerprints, keyless. `other` shares @0's seed, and its @1 differs; `other.md1() == u0.md1()`. Given `--bundle-card <md1> --sibling-keys <other @1> <other @0>` | exit 0, "it has the same payload as the md1 being upgraded and no key known for it differs … set aside". The other wallet's md1 is dropped from the bundle list and the collision is skipped: its @1 key, which differs, was overwritten by @0's, which agrees | refuse: one key on two cards |
| S1b | The same, keys in the order @0, @1 | exit 1, "cannot tell whether these share keys; pass the sibling's keys with `--sibling-keys`" (the keys *were* passed) | refuse as a collision |
| **S2** (collision false negative) | Shared paths, **with** fingerprints. `other` shares @0's seed, and its @1 differs, so the payload differs. Given `--sibling`/`--bundle-card <other md1> --sibling-keys <other @0> <other @1>` | **exit 0**: the card is issued, and as `--bundle-card` "bundle list: 1 entry" lists a wallet that shares seat @0's key. The same run without `--sibling-keys` correctly exits 1 with "collides … (the same master fingerprint at the same origin path)" | refuse (spec §7 `create`: "Two cards collide when any key matches … A collision is refused, with no override") |
| Genuine copy, no fingerprints | The md1 itself given back with both of its correct keys | exit 1, "cannot tell …; pass the sibling's keys with `--sibling-keys`" | set aside |
| Genuine copy, with fingerprints | The md1 itself given back with both of its correct keys | exit 1, "this card's seat @1 collides with md1 0aeaa2ea's seat @0 (the same xpub): one key on two cards …" (false) | set aside |
| `@i=` form | `--sibling-keys @0=… @1=…` | the same result as the unbound form | the binding should be honoured |

**The same probes at older revisions:**

| Case | `97652b1` | `a7f7224` |
|---|---|---|
| S1 | wrongly set aside | wrongly set aside |
| S2 | exit 0 (the same false negative) | exit 0 (the same false negative) |
| Genuine copy with keys | set aside (the old payload branch) | refused |

**What this means.**
- **S1 is the r3 I-1 case this fold was meant to close.** The fix is correct wherever each seat has its own path, but on shared paths the key it compares is not the seat's.
- **S2 is older and broader.** `collision_check` has the same input in `create`: `create.rs:1095` `read_all`, then `create.rs:1461` `collision_check`. I found this by reading the code and did not probe it in `create`.
  - Giving `--sibling-keys`, the route §7 offers to decide *more* precisely, can turn a refused collision into an issued card.
  - The result depends on the order the keys are given in.
- The genuine-copy refusals fail safe (exit 1, nothing wrong is minted). They are a regression against `97652b1` for the payload-identical md1, and their text is misleading.

**Fix (one place, `read_one`):**
1. Honour `@i=` in `--sibling-keys`.
2. Otherwise fill the next **unfilled** seat at the key's path.
3. Refuse more keys at a path than the card has seats there.
4. Refuse a key that repeats one already given.
5. Alternatively, `collision_check` can compare every given sibling key against every new seat, as the spec's "when any key matches" says. `upgraded_md1` would then compare, per shared path, the set of given keys with the seats' keys at that path.
6. Add S1, S2 and the genuine copy with keys (with and without fingerprints) as rows, the `create` form of S2 included.
7. Note in E48 (6) and the manual how `--sibling-keys` addresses seats that share a path.

If you prefer, the `create` half of S2 can be tracked as an M13a follow-up, but S1 belongs to this fold's I-1 and blocks GREEN on its own.

## Minor

None new.

## Nit

- **n-1:** E48 (6) and the manual's "no key you give for it with `--sibling-keys` differs from the seat's" hold only where each seat has its own origin path (see I-1). Restate them with the fix.

## Each r3 finding

| r3 | Status | Evidence |
|---|---|---|
| **I-1** (payload branch ignored `--sibling-keys`) | **Fixed where each seat has its own path; still open on shared paths (I-1 r4)** | `upgraded_md1` (`sibling.rs` ~L215-L237) takes `SamePayload` only when `agrees` holds for every seat.<br>• Reverting to the bare `g.md1 == md1` makes `m13b_fold_r3_same_payload_sibling_keys_collide` and `…_other_keys_listed` FAIL.<br>• Re-probes: P1 `--sibling` exit 1 "collides with md1 0aeaa2ea's seat @0 (the same xpub)"; P1 `--bundle-card` the same; P2 exit 0 with "bundle list: 1 entry", no note. |
| **m-1** (wrong-path binding misdiagnosed) | **Fixed** | `uprun.rs` L164-L174 runs `plates::check_satisfies` for every ruled binding before the `card_fps` guard.<br>• Removing it makes `m13b_fold_r3_wrong_path_unknown_fingerprint` FAIL.<br>• P6 now gives "`@0=record 1`: its key does not satisfy seat @0 (its path is m/48'/1'/1'/2', the seat's m/48'/1'/0'/2')".<br>• It cannot refuse a valid input: the slot's fingerprint is `md1.fingerprint(i)`. With the md1's Fingerprints TLV this is exactly the slot `check_bindings` already used (`card_slot_fingerprint` returns `Some(md1.fingerprint(i))` for every seat). Without it, only the path is checked, and a wrong path is never valid. The hot seat is outside `ruled`, as before.<br>• A `BindingNotSatisfying` error bypasses `with_remedy` exactly as before (`e => e.into()`). |
| **m-2** (TRACE table) | **Fixed** | Parsed independently (8-column rows, Phase and Kind columns, **RETIRED** rows excluded); every phase matches the table (see the recount below). |
| **n-1** (`address` trailer) | **Fixed** | `address.rs` L60-L62 pushes the trailer before the card read. Moving it back makes `m11_fold_address_trailer_every_run` FAIL. The exit-2 usage run now carries the trailer too, and `m12_fold_usage_error_closed_list` still passes. |
| **n-2** (same-payload note) | **Fixed** | Setting the `SamePayload` text back makes `m13b_fold_r3_same_payload_note`, `m13b_fold_r2_sibling_keys_given_collides` and `m13b_upgrade_not_own_sibling` FAIL.<br>The fully keyed md1 given back still says "it is the md1 card being upgraded". |

## Other `upgraded_md1` probes: the right result in every case

| Probe | Result |
|---|---|
| Partial `--sibling-keys`, only @1, which differs | exit 1 "cannot tell" (@0 undecidable). Correctly not set aside. |
| Partial `--sibling-keys`, only @0, which agrees | `SamePayload`, set aside with the payload note, as E48 (6) intends |
| Genuine copy, both keys correct, own paths | `Is` |
| Fingerprints TLV present, another wallet sharing @0 (payload differs), no keys | exit 1, collision by (fingerprint, path) |
| The same, keys given | exit 1, collision by xpub |
| Own md1 with fingerprints given back as `--bundle-card` | `SamePayload`, unlisted |
| Keyed copy without fingerprints of an md1 with fingerprints | `Is` |
| Partial Pubkeys TLV (@0 keyed) given back, no keys | `SamePayload` |
| The same with @1 agreeing | `Is` |
| The same with @1 differing | exit 1, "collides … seat @0 (the same xpub)" |
| A `--sibling-keys` @0 that contradicts the md1's own TLV | not set aside; exit 1 "cannot tell" at @1 |
| Hot seat @1, md1 given back | `SamePayload` |
| Hot seat, given back with @0 and the child's @1 | `Is` |
| Hot seat, another wallet's @1 | exit 1, collision on @0. The runs stop later on the probe's role table, which is unrelated. |
| Shared paths, no keys | `SamePayload` (the r2-accepted ambiguity) |
| Shared-path keyed copy (TLV) | `Is` |

## `plates::check_satisfies`, and what else it changed

- `check_bindings` (`plates.rs` ~L895-L903) went from `if !satisfies && !disputed { Err(...) }` to `if !disputed { check_satisfies()? }`. `check_satisfies` returns the identical `BindingNotSatisfying { seat, bound, why }`, with the same `why` strings, exactly when `!satisfies`.
- The behaviour is unchanged for `verify`, `export`, `member --for-spend`, `create` and `address`, and recovery-verb disputes are still exempt.
- The full suite passes, including every M11, M12 and M13a binding row.

## TRACE recount (independent parse)

Every phase matches the "Counts per phase" table (`TRACE_mr_v0_1.md` L2499-L2519). The ones this fold touches:

| Phase | Rows | Kinds | Retired rows (not counted) |
|---|---|---|---|
| M11 | 229 | D 1 / P 43 / W 9 / O 72 / F 73 / V 17 / A 14 | 1 |
| M12 | 140 | P 22 / W 7 / O 40 / F 17 / V 21 / A 33 | 0 |
| M13a | 279 | P 104 / W 12 / O 91 / F 53 / V 5 / A 14 | 8 |
| M13b | 117 | P 21 / W 2 / O 19 / F 53 / V 6 / A 16 | 0 |
| **Total** | **1,519** | D 95 / P 328 / W 58 / O 294 / F 196 / V 192 / A 356 | |

- The Total matches.
- Every M11, M12, M13a and M13b row names an existing test function, with no duplicate names.
- The 5 new rows (L2491-L2495) match the 5 functions in `m13b_fold_r3.rs`.

## Adversarial checks that held

- **Allowlist and secrets:**
  - The new output strings are constants (the `Upgraded` note texts, and the `check_satisfies` reasons with paths and a fingerprint).
  - Beyond those, only `g.name` (a set id or md1 policy-id prefix), key labels and seat numbers are printed, all public.
  - No user text is quoted, and no secret is printed.
  - Everything goes through `Report` into the Sink; the trailer goes through `r.trailer`.
- **Exit codes:**
  - The new refusal is a codec `Error` converted to exit 1; the probes and the row confirm exit 1.
  - The exit-2 closed list is unchanged: `m12_fold_usage_error_closed_list` passes, and `address`'s usage site only gains the trailer.
- **Windows line endings:** the new tests go through `lines()` (`m13a_common` L328, which normalises `\r\n`) and `has`/`lacks`. `m13b_fold_r3.rs` has no CR, and `git diff --check` is clean.
- **Docs:**
  - E48 (6) and (14) match the code, apart from the shared-path nit.
  - Manual `37294e7` matches the code: the set-aside paragraph, the payload note and "kept in the bundle list".
  - The broadened `lacks(&o, "being upgraded")` in `m13b_fold_r2.rs` and `m13b_fold_review.rs` makes those tests stricter, not weaker.

## Gates (captured once, under `/home/claude/scratch-m13b-r4/`)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --no-fail-fast` (nextest is not installed) | EXIT 0: 1,586 passed, 0 failed, 1 ignored (`test.log`) |
| `cargo clippy --locked --all-targets -- -D warnings` | clean (`clippy.log`) |
| `cargo fmt --check` (tracked files) | clean |
| `git diff --check 97652b1..aad65bd` | clean |
| Revert I-1 (the bare payload branch) | both P1/P2 rows FAIL |
| Revert n-2 (the note text) | 3 rows FAIL |
| Revert m-1 (drop the `check_satisfies` loop) | the P6 row FAILS |
| Revert n-1 (`address.rs` at `97652b1`) | the trailer row FAILS |
| S1, S2 and the genuine copy with keys, at the head, `97652b1` and `a7f7224` | I-1 (r4) confirmed; S2 predates this fold |

I did not run vendor-freshness, because the fold changes no dependency.
