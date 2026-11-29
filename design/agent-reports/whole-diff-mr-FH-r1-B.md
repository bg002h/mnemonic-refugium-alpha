# Whole-diff review mr fold H r1 — lens B (spec/text/test integrity) — C 0 / I 1 / M 4 / N 1

Scope: refugium `aed8ff0..55f9f5a` (branch `fh`); toolkit manual `HEAD..FETCH_HEAD` (`0306904`) `docs/manual/src/40-cli-reference/45-mr.md`. Binary `/home/claude/target-fh/debug/mr` (`mr 0.1.0-dev (55f9f5aa)`).

## What was verified (no finding)

- **Procedure, word for word.** I extracted spec L16877–16983 and stripped its 2-space indent. It is byte-identical to `SEAT_KEY_PROCEDURE` (`diff` empty). `mr --help` contains it after `Commands:` and ends with it (only `\n` follows). The manual's ```text``` block (45-mr.md L410–516) is byte-identical to the const. `SEAT_KEY_POINTER` matches the spec's text.
- **Refusal conditions, order and exit codes.** I read the decision logic of every changed function, not only the strings: `check_satisfies_in`, `check_bindings`, `seed_check`, `hot_seat_check`, `check_not_other_keys`, `create_letters` (`SeedKeyOtherPath`, `LetterFingerprintDisagree`), `map_refusal`/`word1_refusal`, `seat_keys` (create, uprun, sibling), `run_numbered`'s deferred plate refusal and the `verify --keys` fingerprint-less arm.
  - Every changed `if`, match arm or early return still refuses under the same condition, with the same `Error` variant or `Failure::fail`, at the same point.
  - `seed_check` now collects every disproved seat, but it still refuses at the lowest one.
  - The new md1 branch in `check_not_other_keys` replaces the text of a refusal that already fired at that spot.
  - The deferred off-path refusal still calls `word1_letter(..)?` first.
  - The new `md1_declared`, `derives`, `hot_keyed` and `md1_hot_key` inputs only choose texts.
  - The `Seater` seat-check closure change and `plate_seat_check` only feed printed values.
- **Build impact (1)–(7), (5a), (5b), (6a)–(6c).** Every site is built, and every text matches the spec's quoted refusal word for word: the mixed-md1 refusal, the letter refusal's `upgrade` form, `SeedKeyOtherPath`'s derives form, the keyed, unkeyed and swap binding forms, *Keys*' "another key", the hot seat's derived, record and unkeyed forms, check (f)'s two md1 forms, the tie refusals, `create`'s off-path lines and tail, `bind_hint`'s shared arm, the fingerprint-less and *Foreign plates* texts with the seat check as data, and the sibling texts with "leave the card out, or" and "give every key of that path, or" kept. `md_route` is restored, and its text is §5c's.
- **Sibling sweep.** I grepped `crates/*/src` for "bind it", "bind each", "rerun with seat", "HOLDERS", "with the seat holder's", "otherwise bind", "other order", "ask the holder", "never copy", "each of these keys", "export the key at" and "belongs at". Every remaining hit is a text the spec keeps: `export.rs` L1892 and L2391, the "is exactly seat @j's key" forms, the one-seat `bind_hint`, the untied and fingerprint-disputed seat lines, the `kits.rs` seat-check texts, `upgrade.rs` "bind each key as the witnessed seating does", `create`'s `SeedKeyOtherPath` cause, and `keys.rs` "bind each seat once". The builder's ruled-out list is correct.
- **Tests.**
  - `cargo test --test cli_tests fh_`: 23/23 pass.
  - No test was deleted: per-file `#[test]` counts are unchanged in all 25 edited test files.
  - The rewritten rows still pin full texts and assert that the removed phrases are absent.
  - The R8-1 rows (`jf8_items` `followed`, `jf7_r7_18`) follow the procedure from each holder's own seed at the path the refusal names, bound by the typed number, and assert the honest card byte for byte.
  - The `fh_7_*` rows reach an issued card, or the `pubkeys` discard (PR 71 C-2), from the holders' exports.
- **Vectors.** The three regenerated `m10a` vectors change only the refusal text: the pointer, plus the in-order form's "seat i:" / "which derives its key, has", which §4 states.
- **Docs.** `trace-quote-check.py` reports 0 new and 0 stale allowlist entries. The 8 dropped allowlist lines match the 8 re-quoted rows. Each FOLLOWUPS item cites RED `df5e9288` / GREEN `0bc86395`.
- **E58 readings 1–7** are faithful, or additive without changing behaviour:
  - 1: the coin-type and round hints are not seat-key advice.
  - 2: preserves the run's order, a rule that outranks the seed-name text (filed M-1).
  - 3: is §4's own text.
  - 4: changes printed values only.
  - 5: is §7 `upgrade`'s three forms.
  - 6: is a superset of the spec's tail.
  - 7: is allowed by r277 I-1.

## Important

### I-1 — The toolkit manual still prints the replaced (5a) seed refusal in `mr create`'s chapter

- **File:** `docs/manual/src/40-cli-reference/45-mr.md` (toolkit `FETCH_HEAD` `0306904`), L2109–2116, in the `## \`mr create\`` section, which also describes `upgrade`'s seed check.
- **Evidence:** the section still reads:
  > ``seat @<i>: the md1 card declares master fingerprint <C> for it, but seed <n>, which derives its key, has <F>`` (a card declaring \<C\> would fail at every signer; …)
- **What `mr` prints now:** `mr-codec/src/error.rs` `SeedDisprovesMd1Fingerprint` prints "seat @{seat}: seed {seed}, which derives its key, has master fingerprint {fingerprint}, but the md1 card declares {declared} for it: the md1 was encoded with a wrong one, … re-encode it, giving {giving} and every other seat its declared fingerprint: {route}{tail}".
- **Why it was missed:** `git diff HEAD FETCH_HEAD` does not touch these lines (grep for `declares master fingerprint <C>` in the diff is empty). The `upgrade` section (L3184–3195) was updated, so the chapter now gives two different texts for one refusal.
- **Consequence:** Build impact's manual clause and CLAUDE.md's lockstep rule both require each replaced text to be updated in 45-mr.md. This site was missed. A reader of `create`'s chapter sees the pre-fold plain text and no md route, for a refusal that now prints the route and the binding tail.
- **Fix:** replace the span with the new text, or with a pointer to the `upgrade` section's description.

## Deferred (Minor / Nit)

- **M-1:** TRACE rows of the rewritten tests keep their superseded rule descriptions, so the matrix now says each row guards the opposite of what its test asserts. Examples:
  - L4230 `jf6_2_bind_hint_elsewhere_is_qualified`: "adds 'only if that key's holder belongs …'".
  - L4241 and L4254 (`jf6_r1_m2_*`, `jf6_r2_m2_*`): "otherwise bind each key `@j=`".
  - L4373 `jf7_r7_18_*`: "bind it `@j=`".
  - L3850 `jf3_mg_create_swapped_keys_name_every_seat`: "with a bind hint".
  - L4636 `jf7_i_1_fingerprint_mismatch_remedy_names_causes_and_comparison`: "the re-mint only if they match".
  - L4718 `jf7_r71_fingerprint_mismatch_refusal_spec_text`: "the halves' reading".

  Their quotes still resolve, so the quote check passes. Only rows whose quote broke were re-written.
- **M-2:** md-cli is not on this box (`/scratch/cache/ci-tools/bin/md` is absent, and so is `MR_TEST_MD_BIN`). The `fh_` rows therefore ran the routes and the procedure in process only. E58's "run through sh, bash, zsh and fish with md-cli 0.20.3" could not be reproduced here.
- **M-3:** A `create` refusal where every key is off only by coin type ("every key is at its seat's path on mainnet: rerun with …") now also ends with the seat-key pointer (`platelead::tail`), though no seat's key is in doubt. The procedure is harmless there, but the pointer is not apt.
- **M-4:** Reading 4's fallback (the `Seater` seat-check closure and `plate_seat_check`) fills another seat with "the one given key at its unshared path, seated or not". Where that key is itself wrong, the printed value's key half matches the kit notes but the rest differs. The procedure's step 2 covers only "key halves differ" and "values match", which leaves an heir without a reading. Before this fold the run printed "needs every seat's key".
- **N-1:** `hotrun.rs` own-card warning: "…without telling which seat each is: see "If a seat's key is in doubt" in `mr --help`. This card does not count …". The pointer is followed directly by a full stop and a new sentence.
- I agree with the builder's own `mr-fold-h-build-minors` M-1 (the seed name is missing on the non-deferred off-path refusal; filing it is the right call because the run's order outranks it) and M-2 (the spec's vector list).
