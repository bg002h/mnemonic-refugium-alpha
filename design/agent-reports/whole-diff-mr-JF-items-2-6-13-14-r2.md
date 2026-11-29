# Whole-diff review r2: journeys fix-list items 2, 6, 13, 14 (`create`)

**Verdict: GREEN** (0 Critical, 0 Important, 0 Minor, 2 Nit)

## Scope and method

**Scope.** This round reviews the fold of
`agent-reports/whole-diff-mr-JF-items-2-6-13-14-r1.md` (RED, 0C/1I/2M/4N):

- mnemonic-refugium `1337f06` (RED), `5c97464` (GREEN) and `95e8dbe` (docs: E51, TRACE, FOLLOWUPS);
- mnemonic-toolkit `4fe8b82` (`45-mr.md`).

The spec `design/SPEC_refugium_mr1.md` is normative.

**Method.**

1. I read the code diff `1337f06^..95e8dbe` (crates only; `c337261` is the items 3-5 report) and the net `create` diff since `ab17db7^`.
2. I built in a detached worktree of `95e8dbe` under `/home/claude/wt/`, with `CARGO_TARGET_DIR` inside it and `CARGO_INCREMENTAL=0`. `cargo-nextest` is not installed on this box, so I used `cargo test`, per test binary, with the output captured once.
3. Every suite passed:

   | Suite | Passed |
   |---|---|
   | `mr-codec` `jf_items` | 9/9 |
   | `mr-codec` `m10b_history` | 15/15 |
   | `mr-cli` `jf_items` | 25/25 |
   | `m13a_create_core` | 54/54 |
   | `m13a_create_kits` | 18/18 |
   | `m13a_fold_review` | 20/20 |
   | `m13a_fold_r5` | 21/21 |
   | `m14_regtest` | 1 passed, 28 ignored (Core) |

   `cargo fmt --check` is clean.
4. I ran throwaway probes (scratch test files, never committed):
   - the codec quorum logic on 12 templates past the cap;
   - `min_signers_within` on 7 path/group pairs;
   - 20,000 random seat vectors through `same_seed_groups`, compared with a brute-force maximal-clique enumeration;
   - a CLI run shaped like the M14 control.

The worktree and its target were removed afterwards. Nothing in the shared checkout was touched except this file.

## r1 findings: all fixed

### r1-I-1 (fixed): the compromised `--bundle-card` is listed again

**Spec.** §5c L7002-7003 says: "or, for a card given with `--compromised`, 'set <id> is compromised: move every funded member by §7a (deadline: its hot path's opening)'; `--bundle-card` also lists it on the new card (§3)". §7a step (3) L11136-11139 says: "each also as `--sibling`, not `--bundle-card`, which would list a compromised card on the new card's bundle for good".

**Code.**
- `compromised_early`/`unlisted` are gone. Every `--bundle-card` goes into `given_entries` again (`create.rs` ~L1324-1327).
- The warning now states the listing: "set <id> is compromised and is listed on this card's bundle for good (§3); §7a step (3) gives a compromised card as `--sibling`, not `--bundle-card`". It prints once per id, matching the resolved `compromised` ids, so an 8-hex prefix works too (probed).
- `CompromisedCardNotGiven` now says what `--bundle-card` would do. The tool no longer contradicts itself.
- E51 item 6 withdraws the erratum. The sweep line for a card given only as `--bundle-card` is recorded as additive.

**Core row `m14_regtest_hot_lost_step3_new_set`**, read against the new output (`m14_regtest.rs:2378-2470`). I cannot run Core, so I checked each assertion by hand:

| Assertion | Run | Why it holds |
|---|---|---|
| `has` "set {id} is compromised: never pass `--hot-on {id}`" | `n` (siblings) | That text is unchanged (history.rs). |
| `also` lacks `bundle_name(id)` for S1, S2, S3 | `n` | Siblings only, so there are no card entries. |
| `also` contains `bundle_name(id)` for S1 and S2 | the control | `--bundle-card` S1, S2 with `--compromised` both is listed again. |
| `lacks(&n.out, "to keep set")` | `n` | The only source of that text is `history.rs:737` (`hot_on_hints`), which filters `!c.compromised`. The new warning, the sweep line and the role-table/kit lines contain neither "to keep set" nor `--hot-on` hints. |
| `--hot-on` S1 refusal | `base()` | That refusal is unchanged. |

The control goes through `mint_in`, which asserts only `code 0`, `set id:` and the `hot child:` line. New warnings cannot trip it.

My Core-free probe had the same shape: S1 first hot child; S2 `--hot-on` S1; a new card with `--bundle-card` S1 and S2, `--compromised` both (S1 by prefix), and `--retire-child A/24/0`. It exited 0, the minted header has **2** `BundleEntry::Card` entries, it printed two listing warnings and two sweep lines, and its output had no "to keep set". The row would pass.

### r1-M-1 (fixed): past the cap the role table prints a quorum, never "with"

`member_key_sets` returns `Quorum::{Sets, Groups, Over}`. `role_table` prints `Quorum::text`, and the `with` branch is reached only when `text` is `None`. That happens for `Sets` with every key needed, or for `Groups` with no k-of group (`mand == keys`, so every key does sign). Probed past the cap (stored numbering):

| Template | Path text |
|---|---|
| `or_d(multi(8,@0..@15),and_v(v:pkh(@16),older))` | "8 of @0, …, @15"; heir alone (Sets) |
| `andor(pk(@16),multi(8,…),and_v(v:pk(@17),older))` | "@0 + 8 of @1, …, @16" (pk(@16) is stored @0) |
| `and_v(v:multi(8,…),thresh(2,pk,s:pk,s:pk))` | "8 of … + 2 of @16, @17, @18" |
| `thresh(2,pk(@16),a:multi(8,…),s:pk(@17))` | `Over`: "a quorum over … (too many signing sets to list)" |
| `tr(@16,multi_a(8,…))`, and with a second leaf `multi_a(2,…)` after `older` | key path alone; "8 of …"; "2 of …" (Sets) |
| Liana `or_d(multi(8,…),and_v(v:thresh(2,pkh,a:pkh,a:pkh),older))` | "8 of …"; "2 of @16, @17, @18" |
| `thresh(2,pk,s:pk,sln:older(10))` under `older(100)` | "1 of @16, @17" (two locks); "with" both keys (one lock): correct |
| `or_i` of an older'd pk and an older'd `thresh(1,…)` | "1 of @17, @18" |

`groups_of`/`plain` are conservative in every case I could build:
- It returns `Over` when any touched `thresh` has a non-single-key child.
- It also returns `Over` when a key of that thresh is off the path, or when the seats do not add up to `p.keys`.
- Outside a `thresh`, a collapsed path needs every leaf, so "mand" is sound. An `or`'s other branch contributes nothing because none of its leaves is on `p`.

**`min_signers_within`** (the `--same-seed` check past the cap) gave the correct count in every probe:
- per lock set: an `after` branch with g={16,17} gives `Some(2)` on the locked path and `None` on the primary;
- andor nests;
- `multi_a`;
- the or_d split.

The lookup `m.get(&lock_nodes(p))` reads exactly the path's lock set. Row-added locks (id ≥ limit) are "on" as the walker treats them.

`jf13_create_same_seed_quorum_past_cap` pins both the 8-seat flag and the 7-seat silence.

### r1-M-2 (fixed): codec unit tests added

These rows were added:
- `jf13_key_sets_one_of_form`, including the `or_i`-in-thresh and mandatory-key variants;
- `jf13_key_sets_liana_nests`;
- `jf13_key_sets_past_cap_threshold` and `jf13_key_sets_past_cap_no_form`;
- `jf13_min_signers_within_past_cap`;
- `jf13_quorum_text_one_of_truncated`;
- `jf13_same_seed_groups_not_transitive`;
- the CLI `jf2_create_mk_encode_kit_plate_typed_column` (exact line, typed column);
- the 2-of-2 "with" assertion in `jf13_create_role_table_threshold`.

None is vacuous: each asserts exact text or exact values.

### r1-N-1 (fixed): `--seeds` named only when given

The `--keys` refusal names `--seeds` only when it was given. `jf14_create_keys_refusal_seeds_only_when_given` asserts its absence.

### r1-N-2 (fixed, one residue: r2-N-1): the records line

It now names `mr verify` and `mr upgrade`. That matches §2 L3335-3336 ("accepted only by `create`, `upgrade` and `verify` as keys") and §7 L8509-8511. Upgrade's `@i=` is the stored numbering (§7 L8514-8515), which the line says.

### r1-N-3 (fixed): the `--same-seed` grouping

- **Non-transitive grouping.** `same_seed_groups` is Bron-Kerbosch over `same_seed == Some(true)`, without a pivot, and correct. On 20,000 random vectors (2-9 seats, fingerprints ∈ {none, 3 values}, letters ∈ {none, 2 values}) it matched brute-force maximal cliques exactly. It cannot miss a group. It cannot double-warn from nested groups, because maximal cliques never nest.
  - Two overlapping cliques ({a,b}, {b,c}, with a and c of different fingerprints) can each warn the same path. That is correct: they are two different possible seeds.
  - The clique count is polynomial for this relation: known-known adjacency is equality of fingerprints, unknown adjacency is equality of letters.
- **Slot 0 only.** The justification holds against §5 "Rows" (L4845 ff.): a row's operations keep, remove a branch or change locks, and never add a key.
- **`MAX_ALTS`.** Truncation at 8 prints the count, and lists of 8 or fewer are printed in full (tested).

### r1-N-4 (fixed): a retired child named once

`retired_line` de-duplicates by the whole rendered string, which carries the child text and the set id or "`--retire-child`". Two equal strings state the same fact, so no distinct line can be dropped. Probed: `--sibling S1 --bundle-card S1 --bundle-card S1 --compromised S1` prints "A/24/0 (the hot child of compromised set …)" once, "given twice: listed once", and the listing warning once. Distinct reasons for one child still print separately, for example `--retire-child A/24/0` beside two compromised sets that share it. Those are distinct facts, and the behaviour predates this fold.

## Other checks (no finding)

- **The r5 snapshots.** In all ten regenerated snapshots the only changed line is the records line's prefix. I stripped both prefixes and compared: the `--keys …` tails are byte-identical. In `m13a_create_core` and `m10b_history` only the two changed texts move.
- **Allowlist output.** The new outputs carry no secrets: quorum texts, group warnings, the listing warning, the sweep line and the records line hold only seat names, set ids, xpubs, fingerprints and paths, all public. Child words stay on stderr as before.
- **CRLF.** There is none in the changed sources or tests.
- **Manual.** Toolkit `4fe8b82` (`45-mr.md`) matches the build: the listing warning, the past-cap forms, the 8-set cut, the groups and the records line, apart from r2-N-1, which it shares.
- **TRACE.** It records the 12 new rows and 1 rename.

## Findings

### r2-N-1 (Nit): the records line says a record confirms a seed in `export`, but `export` refuses a record

**Where:**
- `crates/mr-cli/src/create.rs:811`: "`member`, `address` and `export` take each seat's key from its mk1 plate or seed; a record only confirms a seed there";
- toolkit `docs/manual/src/40-cli-reference/45-mr.md:585`.

**Spec.** §2 L3339-3341: "`member` and `address` take a record only as the **confirmation** of a seat whose key a given seed supplies". §7 L8511-8512 likewise names only `member` and `address`.

**Code.** `plates.rs:1004-1012` puts a record into `confirm` only for `Member | Address`. For `Export` it refuses with `RecordNotAKey`.

**Failure scenario.** A user follows the line and passes a record to `mr export` alongside a seed. `export` refuses it.

**Fix.** "… (`member`, `address` and `export` take each seat's key from its mk1 plate or seed; `member` and `address` take a record only to confirm a seed)". Update the manual sentence in lockstep.

### r2-N-2 (Nit): the `--same-seed` hit test differs between the listed sets and the past-cap tree reading

**Where:** `crates/mr-cli/src/create.rs:847-852` (`same_seed_quorum`):
- `Quorum::Sets` flags when **any** minimal set of two or more seats lies within the group;
- `Groups`/`Over` flag when the **fewest** signatures the group needs is two or more.

**Probe.** Template `or_d(multi(8,…),thresh(1,pk(@16),a:and_b(pk(@17),s:pk(@18))))`, group {16, 17, 18}:
- the second path's sets are [{16}, {17, 18}], so `Sets` flags "one of @16 or @17 + @18";
- `min_signers_within` gives 1 there, so the same path past the cap would not be flagged.

**Impact.** Harmless: a seed already holding a single-key alternative spends alone anyway. But the two branches of one check disagree.

**Fix.** Pick one rule and state it in the doc-comment. The simplest is `Sets`: `sets.iter().filter(|x| x.is_subset(&members)).map(len).min() >= 2`, which matches the tree reading.
