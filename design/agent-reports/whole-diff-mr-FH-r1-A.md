# Whole-diff review mr fold H r1 — lens A (wrong-key soundness) — C 0 / I 0 / M 3 / N 1

Scope: `git diff aed8ff0..55f9f5a` (mnemonic-refugium `fh`), toolkit `45-mr.md` at FETCH_HEAD 0306904. Binary built at /home/claude/target-fh/debug/mr (dev profile, HEAD 55f9f5a). `cargo test -p mr-cli --test cli_tests fh_` (nextest is not installed here): 23/23 pass.

## Critical
None.

## Important
None.

## What was checked (each advice text followed literally, in every case it can reach)

- **Procedure and pointer (1).** `mr --help` (and `-h`, and with COLUMNS=40, so clap does not re-wrap it) prints `SEAT_KEY_PROCEDURE`, and it is byte-identical to spec L16877-16983 with the 2-space indent removed. The manual's `45-mr.md` copy matches it too. `SEAT_KEY_POINTER` matches §5c.
- **Reading (4): the plate seat-check value.** `seat.rs::plate_seat_check` and the `seating.rs` closure fill each other seat from one of four sources: the card xpub, a given key at the seat's path that carries its declared non-zero fingerprint, the one given key at an unshared path, or a seed. Neither can make a wrong plate look right. In `render::seat_check_over`, the key half is SHA-256 over (set id, i, cc_i, key_i) only, so it depends only on the plate's key at that seat index. The wallet half covers every seat. A full match with the kit-notes value therefore needs the plate and every filled-in key to be the real ones. A wrong other-seat key (a foreign key at an unshared path, or a laundered plate carrying the declared fingerprint) can only cause a mismatch: a false alarm, never a wrong plate accepted. The closure is used only to build refusal text; it never decides seating. On a shared path, each value is computed with the plate placed at that seat, so the seat index in the key half stops a value for one seat matching the kit-notes value of another seat.
- **Restored `md_route` (5a, 5b).** It is the same as `d5e3616f` apart from the `fp_gloss` parameter (all FP_i are now always filled). Every filled value is proven:
  - XPUB_i are the md1's own Pubkeys TLV entries, so `pubkeys` match by construction.
  - In `seed_check` (`uprun.rs`), FP_i is the fingerprint of the seed that `by_seed` shows derives the seat's key; every other seat gets the md1's declared value. `fingerprint(i)` is Some on every seat, because a mixed md1 is refused at admission.
  - In `hot_seat_check`, the route is printed only when the md1 keys the hot seat and `same_key` has already proved that key is the derived child's. The record form and the unkeyed form print only the pointer.
  - The network word maps Main→`mainnet` and otherwise `signet`/`testnet`/`regtest`. I checked these against md-cli's `CliNetwork` (descriptor-mnemonic `md-cli/src/main.rs`); all are accepted.
  - TEMPLATE is a placeholder in double quotes. There is no shell metacharacter in the filled-in part (`@i=xpub…`, hex). I found no sh/bash/zsh/fish hazard.
  - Refusal condition and order: the loop still refuses at the lowest disproved seat, now after collecting the rest; the exit code is still 1 (Failure::fail).
- **Reading (6): the per-seat binding tail.** It is printed only at a disproved seat whose binding carries the md1's declared C, and it names the record exported by a seed proven to derive the key (its fingerprint f). The `keys.bindings` stored-seat → 1-based position indexing matches the existing uses. Followed literally (the `fh_5a_tail` rows), the run issues with f.
- **Reading (5): `check_satisfies_in(md1: Option<&[(u8,Xpub)]>)`.** Every arm still returns `Err` exactly where it did with `zero_remedy`, so the condition is unchanged. The new md1 forms end in the pointer. The swap form's test (keyed seat j whose xpub ≠ this key) is correct. `check_bindings`, which passes `Some(&[])`, simply never takes the swap form.
  - The one remaining filled-in remedy, the `00000000` record rewrite, is kept by the spec. When the key carries another seat's fingerprint, following it can bind seat j's key at seat i. That seat is either md1-keyed, where the "carries this seat's xpub" and "is exactly" checks catch it, or unkeyed, where the required witness catches it (spec L2716: a witness whenever any seat is unkeyed). So it cannot reach a wrong card.
- **`create`'s off-path and tie refusals (3).**
  - The lines now name only the key, its path and "this seat's path W". Step 1 / step 3 of the procedure say to export at that path and bind by the typed number. W = convention(stored i), and typed j maps to stored i, so following it gives the right holder/path pairing. The kit-plate clause matches the kit line's "seat @i (typed @j)".
  - The deferred refusal (`platelead::refusal`) no longer uses the map or `--word1`, but `word1_letter` is still evaluated first, so its error still comes first. The old `refusal` always returned `Failure::fail`, so the exit code is 1 both before and after.
  - The kept coin-type, round and same-key hints prescribe no seat binding.
- **check (f) (`hotrecord.rs`).** Every fingerprint match still returns `Err`; only the text and pointer are added. `hot_keyed` compares public key and chain code.
- **Sibling, own-card and undecided texts (6a).** They now end in the pointer instead of "bind each with `@i=`". This removes a guess-binding path; it adds none.

## Deferred (Minor / Nit, one line each)
- M-1: when a filled-in other-seat key is wrong, the plate's key half can match while the wallet half differs. Procedure step 2 covers only "key halves differ" and "values match", so the heir is left without a reading for this case (a false alarm, no wrong card) (`seat.rs` plate_seat_check, `seating.rs` closure).
- M-2: procedure step 1 says "take no … fingerprint for the seat from … `mr`'s messages", while the kept (5a)/(5b) route prints FP_i "filled in by `mr`". The texts appear to conflict, though the route's values are proven (spec-thread wording item).
- M-3 (unverified): in the upgrade form of `LetterFingerprintDisagree` (`seating.rs` ~L5507), "the md1 card declares master fingerprint {x} for both" may be literally false when the other seat's x is a seed's fingerprint rather than the md1's declared one. It ends in the pointer only, so there is no wrong card.
- N-1: `map_refusal`/`word1_refusal` keep an unused `_at` parameter.
