# Section P: `create --root-letters` per root and `--grown none`: the parser, the refusals, the union (fj2_root.rs)

Read `common.md` (same folder) first; <X> = P.

**New CLI rows** (`w14s1_cli.rs`, section P block):
`w14s1_flag_root_letters_values`, `w14s1_root_letters_value_refused`,
`w14s1_root_letters_none_refused`, `w14s1_root_letters_bare_and_per_root_refused`,
`w14s1_root_letters_root_twice_refused`, `w14s1_root_letters_letter_in_two_roots_refused`,
`w14s1_root_letters_skipped_root_refused`, `w14s1_root_letters_refusal_order`,
`w14s1_root_letters_union`, `w14s1_at87c_text`, `w14s1_flag_root_letters_help`,
`w14s1_root_letters_needed_text`, `w14s1_flag_grown_none_create`,
`w14s1_grown_value_refused`, `w14s1_grown_twice_refused`.

Decided for you:
- The library legs of `w14s1_root_letters_refusal_order` and
  `w14s1_grown_twice_refused` (review r4 S1 N2): build each
  `mr_codec::api::CreateRequest` by hand in the test
  (`CreateRequest::default()`, then each field as the fixture's flags give
  it), call `mr_codec::api::create(req, Network::Testnet,
  &mut mr_codec::api::ScriptedIo::new(""))` (check `crates/mr-cli/tests/api_parity.rs`
  for how the library is called; do not call its private helper).
- `w14s1_root_letters_union`'s leg "with `2:E,F,J`" (review r3 M2): R3A's
  `2:` value is replaced by `2:E,F,J`, its `1:` value kept (union holds J:
  AT87c, exit 1). Every other "with X" in your rows replaces all the
  fixture's values (common rule 4). Write this into the row's Rule cell.
- Parser: `none` is refused (the cut); `str::trim` around items is kept as
  built (review r1 N5).

**Existing tests to rewrite** (every test in `crates/mr-cli/tests/fj2_root.rs`
that fails on the final code: `fj2_at21_option1_runs`,
`fj2_at21_without_root_letters`, `fj2_at22_privacy_replacement_runs`,
`fj2_flag_root_letters_help`, `fj2_flag_root_letters_required_with_new_root`,
`fj2_flag_root_letters_values`, `fj2_flag_root_with_later_card`,
`fj2_newroot_carry_over_runs`, `fj2_root_letters_every_kit_line`,
`fj2_root_letters_no_seat`, `fj2_root_letters_printed_back`), and
`m12_fold_e45::m12_fold_usage_error_closed_list` (step P adds two
`Failure::usage` sites in `create/rootrun.rs` step 1: the four
`--root-letters` refusals and the `--grown` repeat; add their two entries,
each with a comment naming its rule, as the list does for its others).
Stranded quotes: `fj2_at21_without_root_letters`, `fj2_flag_root_letters_help`,
`fj2_root_letters_every_kit_line`. Allowlisted rows: `fj2_at21_without_root_letters`,
`fj2_at22_privacy_replacement_runs`, `fj2_flag_root_letters_values`,
`fj2_flag_root_with_later_card`, `fj2_root_letters_every_kit_line`,
`fj2_root_letters_no_seat`, `fj2_root_letters_printed_back`.
Owed runs: FOLLOWUPS `w14s1-runs-owed` items (12) and (13).
Deferred minors to propose dispositions for: r1 M1 (AT87c's "or leave <L>
out" with per-root values), r1 M2 (a swapped root plate exits 2), r1 M8
(every pointer names only the newest card's line), r2 M1, r3 M2, r4 S3 N2.
