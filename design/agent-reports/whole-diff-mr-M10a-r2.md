# Confirmation review (r2): the M10a whole-diff fold

- **Reviewer:** the CD reviewer, now confirming both reviews: `whole-diff-mr-M10a-AB.md` and `whole-diff-mr-M10a-CD.md`.
- **Code:** `git diff 09da5d0..m10a-seats` in `/home/claude/wt/mr-m10a`. The fold is four commits:

  | Commit | Content |
  |---|---|
  | `ce2e6cd` | reports |
  | `8dc416d` | RED |
  | `671e7a2` | GREEN |
  | `69b9cde` | docs |

- **Judged against:** the spec at `a3897e5`. Where a fold decision contradicts the new head `eb21af5` (PR 1), this report says so.

## Counts and verdict

| Critical | Important | Minor | Nit |
|---|---|---|---|
| 0 | 1 | 2 | 2 |

**NOT GREEN.** The one Important finding is an owner-to-confirm default that contradicts normative spec text (r2-I-1). Every other finding in both reports is fixed and verified. If the owner explicitly accepts that deviation, or the fold reverts it to a warning, the phase is GREEN.

## Gates

Each gate ran once, with output captured to files and `CARGO_TARGET_DIR` inside the worktree. The target directory, the logs and the probe copy are all deleted.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --all-targets --all-features` | EXIT 0: **620 passed, 0 failed, 2 ignored** (both pre-existing, as in the AB report). This matches the docs' 620 |
| clippy `-D warnings` | EXIT 0 |
| `cargo fmt --check` | EXIT 0 |
| rustdoc `-D warnings` | EXIT 0 |
| `cargo test --doc` | 1 passed |
| vendor-freshness | OK |
| M10a TRACE rows by exact name | **208 of 208 pass** |

How the TRACE rows were checked:
- The names are the TRACE rows tagged `| M10a |`: 208 of them, and every one has a function.
- `cargo-nextest` is not installed, so they ran with `cargo test --exact`. The per-file counts sum to 208:

  | File | Passed |
  |---|---|
  | seeds | 40 |
  | hot | 24 |
  | seating | 67 |
  | kits | 77 |

## Probes

All probes ran in a scratch copy of the fold.

### CD I-1: the thresh-and-multi merge (fixed)

| Case | Result |
|---|---|
| `wsh(thresh(2,multi(2,@0,@1,@2),a:pk(@3)))` | `[[0,1,3],[0,2,3],[1,2,3]]` |
| `bob=heir:A,B,H` on that card | refused: `HeirSpendsToday` "(@0 + @1 + @3)" |
| new: `wsh(thresh(2,and_b(multi(2,@0,@1,@2),a:pk(@3)),a:pk(@4),a:pk(@5)))` | 7 paths, no merged multi |
| new: `wsh(and_v(v:thresh(2,multi(2,@0,@1,@2),a:pk(@3)),older(10)))`, a multi in a thresh inside `and_v` | 3 subsets |
| new: `tr(@0,{and_v(v:thresh(2,pk(@1),a:multi_a(2,@2,@3,@4)),older(5)),pk(@5)})` | `{1,2,3}`, `{1,2,4}`, `{1,3,4}` |

A literal "multi inside `and_v` inside `thresh`" does not typecheck: `and_v` is not `d`, and the parser says so.

**Mutation:** with the new keys-in-grouping-key line disabled, `m10a_signer_paths_thresh_multi_split` fails. The mutant is killed.

### CD I-2: the work bound (fixed)

| Case | Result |
|---|---|
| `multi_a(13 of 26)` | `TooManyPaths` in 5 µs (was 4.1 s and 608 MB) |
| `multi_a(15 of 31)` | `TooManyPaths` in 3 µs |
| `and_v(multi(6 of 12), multi(6 of 12))` | `TooManyPaths` in 9 ms |
| `thresh(2, multi(6 of 12), a:multi(6 of 12))` | `TooManyPaths` in 27 ms |

The last two are 924 × 924 crossings, where each multi is under the bound. They are refused by the existing checks on `cross` and on the `thresh` states.

`binomial` cannot overflow: n ≤ 255, and it saturates in `u128`.

### CD I-3: a keyed seat on a shared origin path (fixed)

The card is `wsh(multi(2,@0,@1,@2))` with every seat at `m/48'/1'/0'/2'` and `@0` keyed, given the whole kit.

With fingerprints:
- `verify`, `member`, `export` and `for-spend` all seat `@0` from the TLV and `@1`/`@2` from their own plates, with a count of 1.
- A foreign plate for `@0` (another seed of letter A) is refused as a surplus plate in `verify` and `member`, and set aside in `export` and `for-spend`. That is the §4 rule's own outcome, since its fingerprint matches no slot.

Without fingerprints, `export` counts 2 seatings for the two remaining plates, where it used to count 6.

**New: a shared-path keyed card with a hot seat.** The template is `or_d(multi(2,@0,@1,@2),and_v(v:pkh(@3),older(144)))`, with the parent seed and four plates. I ran keyed `@0`, `@3` and both, with and without fingerprints, in `verify` and `export`. Every card with fingerprints seats every seat with its owner's key. The one exception is r2-m-1 below, which predates the fold.

**Mutation:** with the `by_fp` arm dropped, `m10a_seat_a0_shared_path_mismatch` fails. The mutant is killed.

### AB I-1: the free-letter search (fixed)

- **All letters taken:** refused in 9 µs with `ReservedChildNoFreeLetter`.
- **Exactly one free letter** (1, 7 or 15): found at index 18, 54 or 25 respectively, in at most 63 ms, and always inside `FREE_SEARCH_LIMIT`.
- **Why the bound refuses no legitimate search:** with one letter free, each index misses with probability 15/16, so 4,096 straight misses has probability (15/16)^4096 ≈ 10^-115.
- **Taken letters ≥ 16** are ignored.

## Findings

### Important

**r2-I-1. `member --for-spend` refuses a plate whose fingerprint differs from the card's. This contradicts spec §4.**

- **Where:** `crates/mr-codec/src/seating.rs`, step (a) (`PlateFingerprintDiffers`); errata E29 §3 marks it *owner to confirm*.
- **The spec, `a3897e5` §4 (L2156-2160):** "Fingerprints never change a script, so the recovery verbs (`export`, `--try-seatings`, `member --for-spend`) treat a missing or different declared fingerprint as a **loud warning** … `member --for-spend` then needs explicit `@i=` bindings for those slots".
- **The spec, §5c:** "recovery never blocks on a fingerprint". `eb21af5` keeps both texts unchanged (L2444-2452).
- **The fold's own text agrees it deviates:** E29 says "The spec seats it by origin path with a loud warning".
- **Failure scenario:**
  - An heir's kit holds the mk1 plate of a lost seed's seat. The plate carries an origin fingerprint that disagrees with the card's, for example because one of the two was minted from a mistyped passphrase.
  - `member --for-spend` refuses with no override. The error text says "it is not this seat's key", which is not established: the key may well be right.
  - The only ways out it offers are to drop the plate (and lose that seat's xpub) or give the seed (which is lost).
  - `export` accepts the same input.
- **The original CD m-5 asked for less:** only that the late registration failure be avoided or documented.
- **Fix, either of:**
  - (a) Follow the spec. Warn in `member --for-spend` as `export` does. Seat by path, keep the warning, and let `bip388_policy` report the seat as not registrable, or print both fingerprints.
  - (b) Keep the refusal, but lift it when the heir gives an explicit `@i=plate k` binding. The spec already asks for explicit bindings in `for-spend`. Then record in E29 that this is an addition, not a contradiction, and correct the error text.
- **Recommended default:** (a).

### Minor

**r2-m-1. (d) fills the hot seat although it sits in an undecided plate group.** This predates the fold, and my first review missed it.

- **Where:** `seating.rs`, `Seater::d()` checks only `self.out.seats[hs].is_some()`. It does not check `self.open(hs)` or the undecided groups.
- **Probe:** the shared-path hot card above, keyed `@0`, no fingerprints, `export`, with the parent seed and the plates of `@1`, `@2` and `@3`:
  - (a) leaves seats `@1`, `@2` and `@3` undecided over three plates, a factor of 3! = 6;
  - (d) then also fills `@3` with "child 24/0 of seed 1".
- **Effect:**
  - The seat is at once filled and in a group that `--try-seatings` will permute. The count of 6 includes seatings that put a plate at `@3`.
  - Spec §5c says "a seat left to candidates is filled by none of them".
  - It is reachable only on a card with no fingerprints, a hot seat, and origins shared with cold seats (an `upgrade`d md1).
- **Fix:** either
  - let (d) skip a seat that is in `self.out.undecided`; or
  - when (d) can fill a hot seat that an undecided group holds, take the hot seat out of the group and let (d) decide it.

  Add a row for the shared-path hot case in `export`.

**r2-m-2. Two AB M-2 refusals narrow what the spec accepts. They are noted for the owner.**

- **The first refusal:**
  - Spec: "words valid in more than one list are accepted when every reading gives one sentence"; `eb21af5` L7303 is unchanged.
  - Fold: refuses such words when the readings' letters differ (`SeedWordsLetterAmbiguous`).
  - It has an override, `--seed-language`, so it is a defensible default rather than a contradiction.
- **The second refusal:** `SeedMergeLetters` refuses two inputs that are one seed read with two letters.
  - Its text says "give both in one list (`--seed-language`)". But a `0x02` plate's language cannot be forced (`SeedLanguageOnMnemPlate`).
  - So when one of the two inputs is a `0x02` plate, the advice works only by re-reading the *typed* input in the plate's language.
- **Recommended:** confirm both refusals, and word the merge refusal "read the typed words in the plate's language with `--seed-language <n>=<lang>`, or give only one of them".

### Nit

- **r2-n-1.** E29 §4 now has two bullets that open "The open test is `hot::opens_soon`" (`SPEC_ERRATA_mr_v0_1.md:1235` and `:1237`). Merge them.
- **r2-n-2.** The `PlateFingerprintDiffers` text ("it is not this seat's key") overclaims (see r2-I-1). Reword it whatever the owner decides.

## The owner-to-confirm defaults

**CD m-4: the extra-plate trigger dropped for a hot-child parent that fills no seat.**
- **Confirm.** The hot seat's parent still counts through `seat_seed`, and `m10a_c1_seatless_hot_parent_extras` pins the co-signer case.

**CD m-5: `for-spend` refuses a plate whose fingerprint differs from the card's; `export` warns and uses the card's fingerprint.**
- The `export` half: **confirm.** It is a sensible choice, and the spec does not say which fingerprint to keep.
- The `for-spend` half: **do not confirm** (r2-I-1).

**AB M-2: phrases whose letter is ambiguous are refused; so is the letter-changing merge.**
- **Confirm.** It has an override, and letter determinism is worth it. Reword the merge text as in r2-m-2.

**AB M-4: passphrases grouped by derived seed.**
- **Confirm.** It matches the spec's "exactly one given **seed**". Each input of the group derives under the passphrase, and `PassphraseTwice` still guards positions.

## The three changed tests

**`m10a_words_multi_list_one_sentence`**
- **Needed.** The old phrase reads as K in English and L in French, which AB M-2 now refuses.
- The new phrase shares letter D in both lists.
- **Not weakened.** The old phrase is now asserted as a refusal in `m10a_secrets_never_printed` (`EN_FR_K_L`) and in the new vector `m10a_refuse_words_letter_ambiguous`.

**`m10a_secrets_never_printed`, the passphrase-letter case**
- **Needed.** AB M-4 lets one seed given twice count once, so the old input no longer refuses.
- It now uses two different G seeds.
- **Strengthened overall.** The test adds:
  - the corrupted plate, with an 8-character sliding window over both plates;
  - `SeedLanguageOnMnemPlate`, both ambiguous-word refusals and both `--word1` refusals;
  - two stage-B hot-parent errors.

**`m10a_seat_a0_same_key_compare`**
- **Needed.** CD m-5 now sets aside the same key with another network or depth.
- "Same key ignores metadata" is still tested with a different parent fingerprint at depth 4, which render does not check.
- The new case asserts the set-aside, and that the card's xpub is kept.
- The mismatched-chain-code refusal is unchanged. **Not weakened.**

## Secrets and zeroize (AB M-6, M-7)

- **`SeedSet::prints`** is `Zeroizing<Vec<String>>`. `Zeroize` for `Vec<String>` scrubs every string and then the spare capacity.
- **The "read as" line** is written into a buffer sized `words.len() + 64` before any write. The longest prefix is `"seed NN read as Chinese (traditional): "`, about 40 bytes. So no reallocation copies the words.
- **`word1_letter`'s** normalised word is `Zeroizing`.
- **The new errors carry no input text:**
  - `SeedWordsLetterAmbiguous`: lists and letters;
  - `SeedMergeLetters`: positions and letters;
  - `ReservedChildNoFreeLetter`, `PlateFingerprintDiffers`, `BindingRefused`: letters, labels, fingerprints and indices.
- **`LetterInputs` `Debug`** shows only the seats of `--word1`, pinned by `m10a_letter_inputs_debug_redacted`.
- **The passphrase grouping** builds `Seed`s, which are scrubbed on drop.
- **Verdict:** fixed.

## Every other finding, checked

**CD findings**

| Finding | Status |
|---|---|
| m-1 | `Seating::check_try_seatings`. FOLLOWUPS names the M12 enumerator and the bound-first call. TRACE `m12_export_try_seatings_bound_first` |
| m-2 | `check_bound` stops within 35 steps |
| m-3 | `BindingRefused` for a key or seat out of range and for a double binding, before any indexing |
| m-6 | `m10a_c1_independent_check` asserts the four hand-computed cases as literals. TRACE calls the vectors pins |
| n-1 | `seat_keys` uses the network through `xpub_gap` |
| n-2 | `helper:` is refused |
| n-3 | `LetterInputs` `Debug` is redacted |
| n-4 | E29 names `opens_soon`, but duplicated (r2-n-1) |

**AB findings**

| Finding | Status |
|---|---|
| M-1 | `andor` assertions `[A,B,A]` accepted and `[A,A,B]` refused |
| M-3 | `=english` no longer overrides |
| M-5 | 12 new vectors. The seeds and hot replays assert that every stage A and B refusal kind is vectored |
| N-1 | `HotPlaceholderUnknown` |
| N-2 | the `lists` doc is corrected |
| N-3 | E29 §1 additions |
| N-4 | the TRACE note |

Every one is fixed.

**New code checked for regressions:**
- **`xpub_gap`** mirrors render's seat check: network, depth and child number, the parent fingerprint at depth 1, and the master rules. Record seating in `create` is unaffected for device-exported records.
- **The (a0) loop on a unique path** still consumes every plate at the path, as before.
