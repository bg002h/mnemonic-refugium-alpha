# Whole-diff review: M10a stages C and D (seating, kits)

- **Reviewer:** independent adversarial reviewer 2 of 2 (stages C and D; stages A and B belong to the other reviewer).
- **Code:** worktree `/home/claude/wt/mr-m10a`, branch `m10a-seats`.
  - Diff reviewed: `git diff 3b67b83..76a2760`, which is stage C (`9c69313`/`e9fc3b6`) and stage D (`3484e15`/`76a2760`).
  - Also reviewed: docs commit `09da5d0`, and the final state of `plates.rs`, `seating.rs`, `kits.rs`, `paths.rs` and `render.rs`.
- **Spec:** `a3897e5:design/SPEC_refugium_mr1.md`, §2 (mk1 binding, records and surplus plates), §4 (the key seating rule), §5c (the precedence, kits by role, extra plates) and §7.

## Counts

| Critical | Important | Minor | Nit |
|---|---|---|---|
| 0 | 3 | 6 | 4 |

**Verdict: NOT GREEN.** There are 3 Important findings.

## Gates

Each gate was run once, output captured to a file, with `CARGO_TARGET_DIR=…/target-cd`.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | exit 0; **603 passed, 0 failed** (matches the docs commit) |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | exit 0 |
| `cargo fmt --check` | exit 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features` | exit 0 |
| `cargo test --locked --doc` | 1 passed |
| `bash ci/repro/vendor-freshness.sh` | OK (md-codec 433 files and miniscript 98 files grounded) |
| Stage C and D TRACE rows by exact name | **132 of 132 pass** |

About the TRACE row count:
- The row names were taken from TRACE and intersected with the functions in `m10a_seating.rs` and `m10a_kits.rs`. That gives C = 59 and D = 73, the same as TRACE and plan §13.
- `cargo-nextest` is not installed on this box. The rows were run with `cargo test -p mr-codec --test m10a_seating --test m10a_kits -- --exact <132 names>`:
  - kits: 73 passed, 2 filtered;
  - seating: 59 passed, 2 filtered.

## External fact checked: the mk-cli stub rule

I downloaded `mk-cli-0.12.1.crate` from crates.io myself and read `src/cmd/mod.rs:73-83`. `derive_stub_from_md1` decodes the md1 and then:
- when `is_wallet_policy()` holds, it takes `compute_wallet_policy_id`;
- otherwise it takes `compute_wallet_descriptor_template_id`;
- the stub is the first 4 bytes of that id, printed by `fmt_stub` as lower-case hex.

`plates::card_stub` and `plates::stub_hex` match this exactly. They apply it to `card.descriptor()`, and that is byte-for-byte what `Card::md1_00()` encodes. So `mk encode --from-md1 <md1_00>` produces the same stub, which `m10a_stub_from_member_00` pins.

Two properties of md-codec's `WalletPolicyId` are worth knowing (`vendor/md-codec/src/identity.rs:191-291`):
- it hashes the Fingerprints TLV (the presence byte and the fingerprint) on a keyed card, so a keyed card's stub depends on its fingerprints;
- the template id does not include fingerprints.

This is consistent inside `mr`, and I raise no finding. It matters only for M13b `upgrade`: plates minted from the *original* keyed md1 carry that md1's stub, not the stub of the fingerprinted card.

## Findings

### Important

**I-1. A multi inside a `thresh` merges back into the union of its keys in `signer_paths`, so the heir "spends today" refusal can silently miss.**

- **Where:** `crates/mr-codec/src/paths.rs:351` (the `thresh` grouping key) together with `:275` (the new `split_multi` arm).
- **What happens:**
  - With `split_multi` on, each k-subset of a multi becomes its own `Partial`. Every subset has the same leaf, the multi node's id, and no locks.
  - `Walker::thresh` with `collapse == false` groups by `locks ‖ u32::MAX ‖ leaves`, and **not by keys**. The subsets therefore land in one map entry, and `e.keys.extend(...)` unions them again.
- **Probe:** a scratch copy, test `probe_thresh_multi_split`.
  - `wsh(thresh(2,multi(2,@0,@1,@2),a:pk(@3)))` gives `member_subset_paths(0,0) == [[0,1,2,3]]`, one path.
  - The expected result is the subsets `{0,1,3}`, `{0,2,3}` and `{1,2,3}`.
- **Failure scenario:**
  - `KitCase::new("wsh(thresh(2,multi(2,@0,@1,@2),a:pk(@3)))", "A,B,C,H", ["alice=creator:A,B,C,H", "bob=heir:A,B,H"])` is **accepted** (`probe_heir_thresh_multi_refused`).
  - Bob's seeds A, B and H satisfy `thresh(2, multi(2,A,B,·), H)` today. Spec §5c says this refusal "has **no override**".
  - The same defect skews `Kits::survivable`, `hot_slots`, the single-sig-root warning and `no_cold_owner_key`. All of them use `member_subset_paths`.
  - E29 §4 states the property this breaks: "each `thresh` subset and each k-subset of a multi is its own path".
- **Fix:**
  - When `split_multi` (or `!collapse`) is set, add the keys to the grouping key in `thresh`. For example, push a second sentinel and then `m.keys`.
  - Add a RED row for a multi child of a `thresh`: the signer-path set, and the heir refusal above.
  - Costing and guardrails are unaffected: they never set `split_multi`, and `subset_paths` keeps `split_multi: false`. So the fix stays additive.

**I-2. `k_subsets` materialises every subset before `check_count` runs, so a large k-of-n multi takes unbounded time and memory.**

- **Where:** `crates/mr-codec/src/paths.rs:421-436` (`k_subsets`, recursive and eager) and `:275-281` (`check_count(out.len())` runs only after the whole `Vec<Vec<u8>>` is built).
- **Measured** in a scratch copy with `opt-level = 2`, on `tr(@0,multi_a(n/2,@1..@n))` and `member_subset_paths(0,0)`:

  | n | Subsets | Time before `TooManyPaths` | Peak RSS |
  |---|---|---|---|
  | 16 | C(16,8) | 5 ms | — |
  | 20 | C(20,10) | 60 ms | — |
  | 22 | C(22,11) | 226 ms | — |
  | 26 | C(26,13) = 10.4 M | **4.1 s** | **608 MB** (about 58 B per subset) |

  The collapsed `member_paths` returns in 11 µs.
- **Extrapolation** to the largest template a card admits, 32 placeholders: `multi_a(15 or 16, 31 keys)` is C(31,15) ≈ 300 M subsets, about **17 GB and 2 minutes**, most likely an OOM abort.
- **Failure scenario:**
  - The kits reach this path through `build_kits`: the heir test, survivability, the hot tests and the owner-cold test.
  - The M9 guards and costing use the collapsed form, so they cannot catch it first.
  - So `create --role …=heir:…` on a large `multi_a` template hangs or aborts, where it should give the clean E26 `TooManyPaths` refusal.
  - This also answers the brief's question "is blow-up bounded": it is bounded only after the whole list is built.
- **Fix:**
  - Compute C(n, k) with checked arithmetic first, and return `TooManyPaths` when it exceeds `MAX_PATHS`, before any allocation.
  - Or generate the subsets lazily, calling `check_count` on each one.
  - Add a test that times `multi_a(15, 31 keys)` under a work bound.

**I-3. (a0) ignores the plate for a keyed seat whose origin path another seat shares. `verify` and `member` then refuse a correct kit as "surplus plate", and `export` sets it aside without the key comparison.**

- **Where:** `crates/mr-codec/src/seating.rs:721-736`. The plate check in (a0) runs only when `self.paths.iter().filter(|p| **p == self.paths[iu]).count() == 1`.
- **Spec:** §5c (a0) says "a given mk1 plate that the §4 rule places at that seat must carry the same key … either is then that seat's key, used once and confirmed by the card".
  - On a shared-origin card with fingerprints, the §4 rule's step (1) places the keyed seat's plate at that seat by its fingerprint.
  - The code instead leaves that plate for (a), whose slots exclude the keyed seat.
- **Probe:** a scratch copy, test `probe_a0_shared_path_plates`.
  - The card is `wsh(multi(2,@0,@1,@2))` with every seat at `m/48'/1'/0'/2'` (md1's usual shared path, and what `upgrade` meets).
  - `@0` is keyed in the Pubkeys TLV. The input is the three correct plates, with fingerprints.

  | Case | Result |
  |---|---|
  | Unkeyed baseline, `verify` | seats `Key(1)`, `Key(2)`, `Key(3)`: correct |
  | Keyed `@0`, fps, `verify` / `member` | `Err("the seating rule fails: plate 1 at seat @1's path m/48'/1'/0'/2': surplus plate …")` |
  | Keyed `@0`, fps, `export` | plate 1 set aside as "surplus plate"; the TLV comparison never happens and the "(a0) set aside" warning is not printed |
  | Keyed `@0`, no fps, `export` | seats `@1` and `@2` undecided over **3** plates, the keyed seat's own plate included: count 6 instead of 2 |
- **Why reachable:**
  - E29 §4 keeps an mk1 plate for a keyed seat in every kit.
  - An heir or co-signer who passes their whole kit to `--keys` on an upgraded, partially keyed, shared-path card is therefore refused by `verify` and `member`.
  - This is the spec's own r32 I-1 upgrade scenario ("a 2-of-3 md1 `wsh(multi(2,@0,@1,@2))` keyed for `@0` only") whenever that md1 uses a shared path.
- **Fix:** before (a), take the plates at the keyed seat's path that the §4 rule assigns to it.
  - Simplest: run `plates::seat_keys` over **all** slots once, and have (a0) compare the plate the rule places at each keyed seat.
  - Or: in (a0), consume any plate at the seat's path whose `same_key` matches the TLV entry, or whose fingerprint equals the keyed seat's declared fingerprint, whether or not the path is unique.
  - Keep the "derives another" refusal or set-aside for the plate the rule places there.
  - Add a RED row for the shared-path keyed card with the whole kit given, in `verify`, `member` and `export`.

### Minor

**m-1. `--try-seatings` is counted but never bounded.**

- **Where:** `plates.rs:574` (`check_bound`) and `seating.rs` (`Seating::count` / `factors`).
- **What:** `check_bound` has no caller outside the corpus and the tests. `seat()` computes the count analytically, with no enumeration, so nothing can blow up in M10a.
- **The plan disagrees on where enumeration lives:**
  - plan §11 (m5) says the "enumeration logic lives in M10a as a library function";
  - TRACE puts `m12_export_try_seatings` in M12, and there is no enumerator in M10a.
- **Other checks:** K = 4 is the default (`DEFAULT_K`). K can be raised, since it is a parameter. `saturating_mul` keeps a large K safe from overflow.
- **Fix:** name in FOLLOWUPS `mr-m11-m13-seeds-kits-wiring` both the enumerator and the rule "call `check_bound(seating.count(), K)` before any enumeration". Or fix the plan text.

**m-2. `check_bound(count, k)` loops k times, so a huge `--try-seatings` stalls.**

- **Where:** `plates.rs:575`, which folds over `1..=k`.
- **Failure:** `--try-seatings 4000000000` spends billions of iterations before it answers.
- **Fix:** stop once the accumulator reaches `count` or saturates. A cap on K at the flag parser also works, since 34! already exceeds `u128`.

**m-3. `check_bindings` panics on an out-of-range key index and silently ignores a binding to a seat number past n.**

- **Where:** `plates.rs:646` (`keys[k]`).
- **What:** the `@i=` values are caller-controlled.
  - An index ≥ `keys.len()` panics.
  - A binding to a seat past n skips both checks, because `slots.iter().find` returns `None` and `rule.filled.get` returns `None`.
  - Binding one key to two seats is also not refused in `export` or `member --for-spend`.
- **Fix:** return errors for all three cases. At the least, document the precondition for M11/M12's parser.

**m-4. Extra plates need the creator to list the parent even when the hot child has no seat.**

- **Where:** `kits.rs:780-781`, the clause `card.hot.is_none_or(|h| creator.lists_letter(h.parent))`.
- **What the clause does:**
  - With a hot **seat**, the clause is redundant: `seat_seed(hot)` is already the parent.
  - With `--hot-child` and no `--hot`, a parent that fills no seat and is listed by a co-signer suppresses every extra plate, although the creator lists every seat's seed.
- **Spec:** the §5c parenthetical names "the hot **seat's** parent".
- **Owner decision.** Recommended default: drop the clause. The extras protect seat xpubs, and a cheap-wallet parent fills no seat.

**m-5. Seat xpubs are kept as given, even when that breaks the later registration step.**

- **Where:** `seating.rs:730` and `:882`.
- **Keyed seat:** (a0) keeps a matching plate's own xpub even when its network, depth or parent fingerprint differ from the card's. "Same key" deliberately ignores those fields. `render::bip388_policy` then refuses the seat as `SeatedXpubMismatch` ("an xpub of another network").
- **Recovery verb:** a plate whose fingerprint differs from the card's, which is only a warning, becomes `Seat.master_fingerprint` and is refused the same way.
- **Result:** there is no silent wrong output, but for-spend registration fails late.
- **Fix:**
  - At (a0), prefer the seed-derived xpub, then the TLV-built one, over a plate whose metadata disagrees with the seat's path or network.
  - Or document in E29 that such a seat is not registrable.

**m-6. The seating and kit vectors are self-generated.**

- **Where:** `corpus_m10a.rs`.
- **What:** the refusal and replay vectors are produced by the code under test and replayed against it, so they are regression pins, not an oracle.
- **The real oracle is the hand-written spec values in the tests.** I recomputed the four named C1 cases from the spec rules and they agree:

  | Case | Extra plates | Total line |
  |---|---|---|
  | `creator:A,B,H` (+ `bob=heir:H`) | `@0`→B, `@1`→H, `@2`→A | "2 kit mk1 plates + 3 extra plates" |
  | creator-only 2-of-3 A,B,C | `@0`→B, `@1`→C, `@2`→A | "0 kit + 3 extra" |
  | owner-heir with hot `@0` (child of A), `creator:A,H` | `@0` (seed A, the parent)→H, `@1`→A | — |
  | keyed-`@0` 2-of-3 | `@1`→C, `@2`→A (A's place is used although A's seat is keyed) | "0 kit + 2 extra" |

  - The keyed-`@0` case also prints "this card carries the xpubs of seats @0: extra plates for seats @1, @2 only".
  - The one-seed placement (all "own") and the `--same-seed` placement (`A,A,B` gives `@0`→B, `@1`→B, `@2`→A) agree too.
- **Refusal coverage:** every seating, plates and kits refusal kind I found has a `m10a_refuse_*` vector. `NoReceivableEpoch` and `Md` are generic and have none.
- **No change is needed.** Say in TRACE that the vectors are pins, not oracles.

### Nit

- **n-1.** `plates::seat_keys` takes `network` and discards it (`plates.rs:396`, `let _ = network;`). Remove the parameter, or use it to check each plate's xpub network.
- **n-2.** `parse_role("carol=helper:")` is accepted, because the empty letter list after `:` counts as no letters. Refuse a trailing `:` for consistency with `creator:`.
- **n-3.** `LetterInputs` derives `Debug`, which prints the `--word1` words. Word 1 is printed on purpose elsewhere (spec §5c), so this is not a leak, but a redacting `Debug` would match `SeedSet`.
- **n-4.** The heir spend-today test uses `hot::opens_soon` (absolute threshold, 9 min per block), not M9's `guard::open_test`, which compares against slot 0 and would never fire at slot 0. That is the right reading for slot 0 ("spends now, or opens within the short-delay threshold"). E29 should name `opens_soon` as the open test so that no port reaches for the relative one.

## Other things checked with no finding

**mk1 plates**
- **Set-aside by path:** "plate at \<path\>: no seat of this card".
- **Surplus stub set-aside:** only when another plate at the same path carries the card's stub.
- **The fingerprint step (1), with its conflict detection.**
- **Canonical order (3):** the 33-byte compressed key, lowest to lowest `@i`.
- **Recovery verbs:** fingerprint mismatches are warned, and undecided origin groups are counted as g!/(g−k)! or k!/(k−g)!.
- **The wrong-network note:** coin index 1 swapped.
- **Records:**
  - they are keys only in `create`, `upgrade`, `decode` and `verify`;
  - they only confirm in `member` and `address`;
  - `export` and `member --for-spend` refuse them.
- **Typed → stored `@j` translation:** it comes from M3 (`Template::typed_to_stored`). `CreateSeat.typed` carries the typed `@j` for the texts. The role table print is deferred to M13a (E29).

**Seating precedence**
- **(a0) with a unique path:**
  - it compares the 33-byte key plus the chain code only;
  - a mismatch is refused in `verify`, `member`, `address`, `create` and `upgrade`, and set aside in `export` and `for-spend`;
  - without fingerprints, the letter's seed wins and the other seeds of that letter are set aside;
  - a keyed seat still needs its fingerprint in `verify`, `member` and `address`;
  - `filled_descriptor` keys every `@N`.
- **(a):**
  - a plate fills its seat;
  - a seed that disagrees is refused outside the recovery verbs; in `export` it is a candidate (factor 2), and in `for-spend` it gets the `@i=` stem;
  - a child that disagrees is warned.
- **(d):** the drop warning; the fingerprint pick; and without fingerprints, one kept child and no other seed of that letter, or else candidates (refused except in `export`).
- **(b) and (c):** a shared letter without fingerprints is refused except in `export`, with one factor per colliding letter equal to its number of seeds.
- **(e):** fingerprint over letter.
- **Fingerprint-class candidates:** n!/(n−k)!, matching the spec's 6, 12, 20 and 30 series.
- **Order:** (a0), then (a), then (d), then (b)/(c), then (e).

**`bip388_policy` probe** (`probe_bip388_byte_exact`)
- Two setups: seats from seeds A, B and C; and from seed A plus the mk-codec-minted plates of `@1` and `@2`.
- Both give `render_seats`, then `bip388_policy`, then `for_registration() == Ok`, and every key string equals `[<seed master fp>/<path>]<seed xpub at path>` byte for byte (real depth, parent fingerprint and child number).

**Kits**
- **One rule:** the hot seat is held through its parent or `hot`.
- **Heir refusals:** holding every seat (the hot seat counted), then spending today (only the `hot` token set aside, per r22 I2).
- **`upgrade`:** only warns at epoch 0.
- **Rows s ≥ 1:** a note only.
- **Refusal order:** as E29 says.
- **Extra plates:**
  - the label carries the set id;
  - the total line is always printed;
  - the creator's per-seed places;
  - the rehearsal line per seed L;
  - a fully keyed card prints `EVERY_XPUB`, and a partially keyed card prints the partial line;
  - no extra plate for a keyed seat.

**`paths.rs` is additive**
- `member_paths`, `tree_paths` and `subset_paths` keep `split_multi: false`.
- The M9 costing and guard tests still pass, as part of the 603.

**Secrets**
- `Seed` and `SeedSet` have redacting `Debug`.
- `Kid` and `Seater` do not derive `Debug`.
- Kit prints, notes and errors carry letters, fingerprints and positions only.
- `read_key` and `parse_record` errors do not echo the input.

**Panics on caller input:** apart from m-3, none found. `falling` is guarded where it is called, and the `expect`s in the seater are behind a `hot.is_some()` check.

## Mutation probes

All three ran in a scratch copy, each against its own test binary.

| # | Mutation | Result |
|---|---|---|
| 1 | Extras ignore keyed seats (`kits.rs`: `for j in 0..n`) | **killed**: 4 kit tests fail (`m10a_c1_fully_keyed_no_extras`, `m10a_c1_partially_keyed_extras`, `m10a_c1_vec_partial_keyed`, `m10a_kit_c1_extra_plates_minted`) |
| 2 | The stub check no longer refuses in `member --for-spend` | **killed**: `m10a_stub_mismatch_refused` |
| 3 | (b) drops the fingerprint filter (letter only) | **killed**: 6 seating tests, including `m10a_seat_prec_b_fp`, `m10a_seat_prec_e_fp_over_letter` and the refusal replay |

The probes for I-1 and I-3 are "surviving mutants" in a sense: the suite has no row that exercises either shape.

## Owner decisions (E29 defaults), with recommended defaults

**Role grammar** (non-empty name; `co-signer` alias; letters in either case; `L#<8 hex>`): **accept.** Also refuse `helper:` with a trailing colon (n-2).

**Refusal order**
- Duplicate name and creator; then per-role items; then heir-lists-parent; then unlisted seat; then unlisted hot parent; then every seat; then spends-today.
- **Accept.** It matches the spec's "refuses a hot-child parent that an heir lists before this test is reached".

**Kits still take an mk1 plate for a keyed seat** (the literal one rule)
- **Accept, but only with I-3 fixed.** Otherwise the redundant plate breaks `verify` and `member` on shared-path keyed cards.
- The alternative, no kit plate for a keyed seat, contradicts "one mk1 plate for every other seat".

**The hot extra plate is labelled with its parent's letter**
- **Accept.** The parent is the seed it must be kept away from, and the placement rule already counts the hot seat as its parent's.

**Marked rows are tested only at the first receivable epoch**
- **Accept as a deferral.** These are notes, never refusals.
- M13a must pass the `--own-wallet` marks, as FOLLOWUPS `mr-m11-m13-seeds-kits-wiring` already says.

**The digest note is two lines** ("set id …", then the spec's digest sentence): **accept.**

**Warning texts** (single-sig root; no cold owner key: "at once" means no relative lock and every absolute lock at or below the tip; the hot token note; the upgrade epoch-0 prefix "heir bob:"): **accept.**

**Candidates and the (a0) mismatch in `member --for-spend`**
- E29 refuses candidates and sets the (a0) mismatch aside. The spec is silent for `for-spend` on (a0).
- **Accept.** This is consistent with the spec's stranger-seed vector, which refuses (d) candidates in `member --for-spend`.

## Required before GREEN

1. **I-1:** add keys to the `thresh` grouping key when multis are split, and add the `thresh(…multi…)` heir-refusal row.
2. **I-2:** refuse on the binomial before materialising, or enumerate lazily.
3. **I-3:** make (a0) compare the plate that the §4 rule places at a keyed seat on shared-origin cards, and add the shared-path keyed-card rows for `verify`, `member` and `export`.
