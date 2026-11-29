## 3. Decisions and open questions

### 3.1 Decisions this plan made

Each is the plan's choice where the spec leaves the build a tool or code
choice; none changes what a holder sees or must do (those are §3.2's).

- **D1. The steps and their order.** Five GREEN steps, O (items 1, 2, 3,
  12), F (4), N (5, 11), U (6, 7, 9), C (8, 10), each a group of items
  whose code shares a file or a text family (O: `create`'s order lines and
  kit notes; F: `chain_text::at4`; N: `chain_text::at53`,
  `fold_j_pages.in` and AT81; U: `error.rs`, `uprun.rs`, `upgrade.rs`; C:
  `plates.rs`, `handout.rs`). The items are independent, so any order
  builds; this one was measured (§4.2): each row passes from its home on,
  and no row passes before its home but those §4.3 names.
- **D2. The skeleton (letter D, step 1.2).** New signatures and their call
  sites with today's behaviour, so the RED tests compile and the base's
  suite on the skeleton alone is the base's (measured: `{{BASESUMMARY}}`,
  the same 3): `chain_text::at4` gains its last parameter `fp_seats: &[u8]`
  (Build impact (4)), filled by `chainrun::at4_lines` from the new card's
  `card_seats().fingerprints`, the seats with `Some(f)`, `f !=
  Fingerprint::default()`, ascending (ignored until F);
  `order_of_an_addition(set_id, d, net)` and `order_of_a_successor(set_id,
  d, old_set_id, net)` gain `net: &str` last, `create.rs` passing
  `&network.to_string()` (Build impact (3); ignored until O);
  `hotrecord::check_paths` gains `create: bool` last, `hotrun.rs` passing
  `true` and `parentage.rs` `false`, the other-coin record text taking
  `plates::hot_key_coin_remedy(coin)` when `create` and
  `plates::coin_remedy(coin)` otherwise (Build impact (8), B2-MD1;
  `hot_key_coin_remedy` returns `coin_remedy`'s text until C);
  `plates::create_coin_lead(coin: Option<u32>) -> &'static str` (today's
  two leads until C), called by `create.rs`'s "every key" lead with
  `coin_lead`, the off-path keys' `plates::coin_of(&k.path)` kept beside
  `coin_remedy` (review r2 N-1, decided: the lead's coin is the coin of
  the keys it names, which are all at the other coin type);
  `handout::row_path_words(c, letters, tip)` (today's words until C),
  called by `row_paths_line` over `alts.into_iter()` (Build impact (10));
  and the test call sites §12 names: `at4`'s `&[0, 3]`, `&[0, 1, 2, 3]`
  and `&[0, 1, 2]`, the orders' `"testnet"`, `check_paths`' `false`
  (their tests compute their expected text from the same functions and
  pass at every step).
- **D3. Every test at RED; the owed runs-allowlist lines at RED.** Every
  row's test and every test the build changes is written at step 1 (R),
  so each fails at RED and passes from its home step. The 29 owed `"test
  not found"` lines of `scripts/trace-runs-allowlist.txt` go at step 1
  (E), not at a GREEN: `trace-runs-check.py` judges a row by its test's
  text (definition 2), so once the test exists its owed line is stale and
  the check would fail at RED and at every step after it. Each line thus
  leaves in the commit that writes its row's run, and its FOLLOWUPS
  `mr-batch-2-runs-owed` item is closed by its row's home GREEN (step 7),
  where that run passes. The (P) rows that the check cannot judge put
  `["<row>", "runs nothing printed"]` in place (§4.4), as the FOLLOWUP's
  closing check allows, and nothing else is added.
- **D4. `fj3_base/kits.json`: its recorded hashes are test data (review r3
  I-3 (a), decided as the brief asks).** The guard
  `fj3_kit_outputs_gain_only_j3_lines` hashes each golden kit-notes output
  (its J3 lines stripped, W-14 stage 1's lines put back by `g_unstage1`)
  and compares the hash with the one `kits.json` records. AT53 is in
  {{KITSN}} of those outputs; their {{KITSN}} recorded hashes are replaced
  at step 1 by the hashes of the same outputs with every AT53 line in §5d's
  new text, measured on the author's build, and no other hash and no line
  of the guard's code changes, so Build impact (5)'s "no guard or snapshot
  test's code changes" stays true. Before recording them the author
  checked each (`design/plan-b2-parts/s3_kits_rehash.rs`, a scratch test
  run on the GREEN build): the output with its AT53 lines put back to the
  text `chain_text::at53` printed at `c2a004aa` (the helper form where the
  line is a helper's) hashes to the recorded base value, for every one of
  the {{KITSN}}, so the only change is AT53's. The guard then fails at RED
  (the old AT53) and passes from step 4. The alternative, a put-back step
  in the guard's code (r3's text), was not taken: it changes guard code,
  which Build impact (5) excludes.
- **D5. The AT53 test data (Build impact (5)).** The 12 snapshot files and
  `fj2_base/runs.json` are edited at step 1 by edit blocks generated from
  the author's edit, which replaced, in every AT53 text, the old card
  clause and plate clause whole with the new (`\"` in `runs.json`'s JSON
  strings); step 1 counts the new texts with a command
  ({{AT53COUNTS}}). Review r1 M-2 (Build impact (5)'s "9 in `runs.json`"
  counts strings, not texts): the measured count is the one step 1 prints.
- **D6. `fold_j_pages.in` (Build impact (5)).** Regenerated at step 4 by
  the spec's command, `python3 -I scripts/fold-i-clean-procedures.py
  --fold-j design/SPEC_refugium_mr1.md crates/mr-codec/src/fold_j_pages.in`
  (it also prints every page on stdout: the step sends that to a log), and
  pinned by its SHA-256, which equals the author's. Measured: it changes
  the page "For a co-signer" only, in two hunks.
- **D7. Every new identifier, and where it lives.**
  `mr_codec::kits::closed_heirs_holding(card: &KitCard, roles: &[RoleDecl],
  kits: &[Kit], i: u8) -> Vec<String>` (Build impact (2): the role names,
  in `--role` order, of the heirs whose `card_mode` is closed and whose kit
  holds seat `i`'s seed, when an open holder's kit holds it too; else
  none); `mr_codec::chain_text::at81_unkeepable(h: u8, p: char, len: u32,
  j: u32, id: &str) -> String` (Build impact (11)); `SuccessorHotIn::
  predecessor_unkeepable: bool` (the predecessor `base`, `all[0]`, has
  `card_seats().fingerprints[h]` `None` or `Fingerprint::default()` and
  `card_seats().xpubs[h]` `None`), set in `chainrun::successor` beside
  the struct's other fields; `mr_codec::plates::create_coin_lead` and
  `hot_key_coin_remedy` (D2); `mr_codec::handout::row_path_words` and the
  private `literal_simplify` (`summary_simplify` without its first arm,
  recursing into itself; Build impact (10)); in `upgrade::check_witness`
  the locals `from_keys` (any label beginning "record " or "plate ") and
  `check_keys` (D8). No `pub` item is removed or renamed, and no API stub
  line changes: `scripts/api-stub/lib_stub.rs` and `cli_stub.rs` name none
  of these functions (measured: `grep` finds none of `at4`,
  `order_of_an_addition`, `order_of_a_successor`, `check_paths`,
  `row_paths_line` in either).
- **D8. Item 9: the two `(None, _)` arms (Build impact (9)).** Two arms are
  added before today's two, each guarded by `from_keys`: `(None, _) if
  (searched || !bindings) && from_keys` gives "{check_keys}; if it does,
  {NEW_ACCOUNT}", and `(None, _) if from_keys` gives "{unsearched}:
  {check_keys} and its `@i=` bindings; if they are right, {NEW_ACCOUNT}",
  `check_keys` being "check that `--keys` holds this wallet's keys (an
  export made without the wallet's passphrase, or with a wrong one, is
  another key: {SEAT_KEY_POINTER})", its pointer formatted from
  `error::SEAT_KEY_POINTER` (the plan-owned r3 I-3 text); today's arms
  follow unchanged, and `Witness::Funded`'s arm, before them, is untouched.
- **D9. Item 2: where the clause goes.** In `create.rs`'s loop over
  `letters.unverified`, after the line's command is put in place
  (`replacen`), so the clause ends the whole line, after "; on this card a
  wrong letter cannot be corrected at recovery" where the line has it
  (§5c); the names joined by `seeds::and_list` ("carol and erin",
  "carol, erin and fay").
- **D10. Item 6: two lines become four (review r1 M-1).** Build impact
  (6)'s "five changed lines" is wrong (r1 M-1): §5c step 3's hunk replaces
  the constant's two lines from "TEMPLATE the template" to "without `m/`"
  with the spec's four, each with its leading two spaces removed; the edit
  block carries exactly those lines, and `fh_1_help_prints_the_procedure_word_for_word`
  and `fi_help_prints_the_thirteen_procedures_word_for_word` read them
  from the spec.
- **D11. The B2 count row and the build paragraph.** Step 1.5 adds TRACE's
  phase row **B2** (counted from TRACE's own B2 rows by Kind, by the
  script the step embeds) and the paragraph "**mr-batch-2 build**" with
  placeholders `<B2-RED>` and `<B2-GREEN>`, which step 7 fills; step 7
  adds the "**B2 re-pinned test files**" paragraph from `git diff`.
- **D12. The toolkit (Build impact (13)).** Step 8's blocks are the toolkit
  commit the plan's toolkit author made and checked on the GREEN `mr`
  (every page equal to `mr procedure`; the chapter's lint, its flag lint's
  mutation test and `make audit`), generated by the same tool as every
  other step's; `docs/manual/tests/cli-subcommands.list` is unchanged (no
  verb added).
{{MOREDECISIONS}}
