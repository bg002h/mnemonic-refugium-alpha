# Section K: the per-root texts of `create`: AT26b, G31, the later-card line, AT28, the successor's rehearsal line, AT21, the J2 pages (fj2_t21.rs, fj2_pages.rs)

Read `common.md` (same folder) first; <X> = K.

**New CLI rows** (`w14s1_cli.rs`, section K block): `w14s1_at26b_values`,
`w14s1_g31_printed_back`, `w14s1_later_card_line_root_run`,
`w14s1_later_card_line_later_card`, `w14s1_at28_per_root`,
`w14s1_at28_root_off_card_not_named`, `w14s1_successor_rehearsal_line_per_root`,
`w14s1_at21_per_value`, `w14s1_page_adding_a_person_step_3`,
`w14s1_page_replacing_a_seat_flags`.

Decided for you:
- `w14s1_at26b_values`'s codec leg (review r4 S1 M4): the signature is
  `mr_codec::chain_text::at26b(values: &RootLetters, seats: &[u8]) ->
  String`, `RootLetters::PerRoot` of `{1: {B, D}, 2: {E}}` (letters 1 … 15).
- Owed runs (FOLLOWUPS `w14s1-runs-owed`): items (14), (15), (16), (17)
  (review r1 M4's fix: RS's later-card line on an addendum of RS with
  `--card <RN>`; RA's and R3A's lines each on an addendum of it), (18) to
  (20), (22), (28) (the page's stem `mr create --addendum-to` with RA's
  other flags and RN's later-card flags), (29).
- R3's stdin: `w14s1_common::r3_stdin()` (review r4 S1 M1).

**Existing tests to rewrite**: in `crates/mr-cli/tests/fj2_t21.rs`
`fj2_child_at27_addendum`, `fj2_kit_later_card_line_and_at31`,
`fj2_t21_at28_addendum`, `fj2_t21_at28_privacy_only`,
`fj2_t21_at28_successor_runs`, `fj2_t21_rehearsal_line_successor`,
`fj2_t21_two_roots`, `fj2_t21_unused_root_plate` (and
`fj2_t21_at28_addendum_runs`, which §11.1 lists: it passes on the final
code; rewrite it only if it would pass on the base's text too, and say
which); `fj2_pages::fj2_proc_later_cards_text`.
Stranded quotes: `fj2_kit_later_card_line_and_at31`, `fj2_t21_at28_addendum`,
`fj2_t21_rehearsal_line_successor`, `fj2_t21_two_roots`, `fj2_t21_unused_root_plate`.
Allowlisted rows: `fj2_proc_later_cards_text`, `fj2_t21_at28_addendum`.
`fj2_proc_list_and_help`, `fj2_proc_page_adding_a_person` and
`fj2_proc_page_replacing_a_seat` read the spec and pass once step P
regenerates `fold_j_pages.in`: not edited.
Deferred minors to propose dispositions for: r1 M7 (D12 and AT28's
"never"), r4 S3 N3, r4 S3 N5, and `w14-final-review-stage1-minors` M3 if
any of your texts carries it.
