# Section V: the verb `mr lost-or-stolen`, its checks, and the triage frame

Read `briefs/common.md` first; it binds. You write GREEN step **V**
(plan step 4; GREEN order M, L, V, O, G, S, H, K, P) and your rows' RED
blocks. **Starting commit: `2abac883`** (the lead's skeleton). Your
worktree: `/scratch/code/shibboleth/mr-j3-sec-V`. RED range: R300-R399,
E300-E399. Files: `V-red.md`, `V-green.md`, `V-planowned.md`,
`V-progress.md`, `V-summary.md` in `/scratch/code/shibboleth/mr-j3-parts/`.
Sections M and L author in parallel with you from the same commit (M:
`member`/`handout`/`export`/`address`; L: `crates/mr-codec/src/lost.rs`'s
`Analysis` and `analyse`): never edit `lost.rs` or those files.

## Items

Build impact (1) and (2) of spec "Fold J, slice J3", with every line of
their FOLLOWUPS `mr-fold-j3-build` entries ((1): the verb, `main.rs`'s
verb list with its about line, the argument parser; (2): steps 1 to 7,
every refusal text and exit code, the `--held` value and `none`
refusals first in step 2, the addendum refusal first in step 7, r2 I-1's
retired-card warning and r3 I-1's `hot` line), the tip line (Build
impact (4)'s first item), AT36 and AT37, and the **triage frame** below.
Spec: §5f *`mr lost-or-stolen`* (Invocation, ITEMs, Seats and seeds of an
ITEM, `--held`, `--root-letters`, The tip, The chain, Streams and exit
codes), *What `mr lost-or-stolen` checks, in order*, *The triage, in
this order* items 1 to 3, and the §7 entry `mr lost-or-stolen` (`grep -n
'^- `mr lost-or-stolen <mr1>' design/SPEC_refugium_mr1.md`).

## Your rows (row table; you author them all)

Homed at V: `fj3_flag_verb_listed`, `fj3_flag_height_time_required`,
`fj3_flag_no_accept_tip`, `fj3_flag_tip_line_no_check`,
`fj3_flag_root_letters_values`, `fj3_refuse_no_card`,
`fj3_refuse_bad_item`, `fj3_refuse_at35`, `fj3_refuse_no_item`,
`fj3_refuse_held_value`, `fj3_held_takes_item`, `fj3_held_none_alone`,
`fj3_held_repeated_merges`, `fj3_refuse_at33`, `fj3_refuse_at34`,
`fj3_refuse_not_linked`, `fj3_chain_warnings`,
`fj3_refuse_seat_out_of_range`, `fj3_refuse_at79`,
`fj3_refuse_hot_seat_item`, `fj3_refuse_at86`, `fj3_refuse_at87`,
`fj3_out_at36`, `fj3_out_at37`. Homed later (you write them whole from
TRACE; they pass once the later step prints its lines):
`fj3_refuse_both_forms` (O: "AT41 and AT45 print once"),
`fj3_flag_destroyed_one_value` (G: AT44), `fj3_addendum_needs_base`
(S: AT41, AT45, AT47, AT40), `fj3_retired_hot_warning` (S: AT47's hot
line). All in `fj3_los.rs`.

Add rows (in `V-red.md` and `V-planowned.md`) where lesson (a), (b) or
(c) finds a rule input, an order or a disagreeing leg with no row: at
least step 2's order between its refusals (the `--held` value refusal
before "give the card's strings"; the not-an-item refusal against
AT35 and the both-forms refusal), step 7's order (plain items first,
then `--destroyed`, then `--held`, then `--root-letters`; the addendum
refusal first), the retired-card warning for a `--held` seat (r3 M-5:
no row pins one), and the warning's order and "an item given twice
once".

## The triage frame (the contract wave 2 builds on; use these names exactly)

Wave 2 (O, G, S, H, K, P) starts from the assembled M + L + V. Write
these files and items; you may add private helpers and `Run` fields,
never rename or drop these:

- `crates/mr-cli/src/lost_or_stolen.rs`: the clap `Args` struct
  `LostOrStolenArgs`; `pub fn run(a: &LostOrStolenArgs, network: Network,
  r: &mut Report) -> Result<u8, Failure>` (steps 1 to 7, then the
  triage, exit 0); `mod triage; mod verdict; mod gone; mod succ; mod
  sweep;` (files under `crates/mr-cli/src/lost_or_stolen/`).
- `pub(crate) struct Run` (in `lost_or_stolen.rs`), with at least these
  `pub(crate)` fields: `cards: Vec<mr_codec::card::Card>` (positional
  first, then each `--card` in order), `strings: Vec<Vec<String>>` (each
  card's strings as given, the positional card's in the order given),
  `chain: mr_codec::chain::Chain`, `plain: Vec<mr_codec::lost::Item>`
  and `destroyed: Vec<mr_codec::lost::Item>` (each in the order given,
  each once), `held: mr_codec::lost::Held`, `root_letters:
  Option<BTreeSet<u8>>`, `tip: mr_codec::eval::Tip`, `network:
  mr_codec::Network`, `at7: Option<String>` (AT7's text, unprefixed,
  when step 6 warned it), `check3: bool` (chain-wide check 3 warned at
  step 6), `analysis: mr_codec::lost::Analysis` (from
  `mr_codec::lost::analyse(&run.input())`, computed once after the
  checks); and `pub(crate) fn input(&self) -> mr_codec::lost::Input<'_>`.
- `pub(crate) struct Out` (in `lost_or_stolen.rs`): `pub(crate) lines:
  Vec<String>`, `pub(crate) older_epoch_printed: bool`, `pub(crate)
  member_command_printed: bool`, `pub(crate) e_and_s_printed: bool`;
  `#[derive(Default)]`; `pub(crate) fn push(&mut self, line: impl
  Into<String>)`.
- `triage.rs`: `pub(crate) fn lines(run: &Run) -> Vec<String>`, which
  makes an `Out` and calls, in exactly this order (§5f *The triage, in
  this order*): the tip line (`mr_codec::tip::tip_line`), AT36 and AT37
  (yours, in `triage.rs`), then `verdict::verdict`, `gone::at43`,
  `gone::at44`, `verdict::at40`, `verdict::sweep_order`,
  `verdict::at41_at42`, `verdict::at45_at46`, `gone::at46`,
  `succ::at47`, `sweep::at48`, `verdict::at49`, `gone::at50`,
  `verdict::at51`, each `(run, &mut out)`, and returns `out.lines`.
  `run` prints each line on stdout.
- The stubs, each with a `///` line naming its step and its spec items,
  a body `let _ = (run, out);` (or `let _ = (run, out, card, shape);`),
  and nothing else: `verdict.rs` (step O): `pub(crate) fn verdict(run:
  &Run, out: &mut Out)`, `at40`, `sweep_order`, `at41_at42`,
  `at45_at46`, `at49`, `at51`; `gone.rs` (step G): `at43`, `at44`,
  `at46`, `at50`; `succ.rs` (step S): `at47`; `sweep.rs` (step H):
  `at48`, and `pub(crate) fn older_epoch(run: &Run, out: &mut Out,
  card: usize, shape: usize)` (G calls it after an AT43 line that a
  member at another epoch could change; H prints the older-epoch line
  once and the "E and S" line once).

## Points to settle in your step (decide, or ask; common brief)

- `main.rs`: the verb in `Command` and `run`, its about line (Build
  impact (1)), its place in `mr --help` ("between `child` and `help`";
  `procedure` is listed after `child` today: decide and pin with
  `fj3_flag_verb_listed`). `parse_cli`'s `card_out_of_variadics` hoists
  `mr1` strings out of variadic flags for some verbs: `lost-or-stolen`
  must not be hoisted (step 2 refuses `--held mr1…`); prove it with
  `fj3_held_takes_item`.
- clap: positional values never `required`; `--card` and `--destroyed`
  one value per flag (`action = Append`, `num_args = 1`); `--held`
  `num_args(1..)`, appended across repeats; `--root-letters` through
  `mr_codec::chain_text::parse_root_letters` (J2's; its value name as
  `create`'s); `--height`, `--time` required; no `--accept-tip`.
  Existing guard tests may list every verb's flags
  (`crates/mr-cli/tests/flag_coverage.rs`) or every `Failure::usage`
  site (`m12_fold_usage_error_closed_list`): update each in your edits
  (J2's D9).
- Steps 3 and 6: reuse the recovery verbs' card reading and chain
  warnings (`member --for-spend`'s, `export`'s); cite them.
- The retired-card warning: "a seat's letter as *The live chain's
  seats* gives it" (the live base card's and each live addendum's seat
  letters); compute it in your code, not through `lost.rs`.

## Deferred minors assigned to you

FOLLOWUPS `mr-fold-j3-spec-r1-deferred-minors` M-1, M-3, M-4, M-7 (the
fixture list's S1P and HN1: a TRACE edit in `V-planowned.md`), M-13,
N-3 (TRACE header: a `V-planowned.md` edit), N-4 (FOLLOWUPS title);
`mr-fold-j3-spec-r2-deferred-minors` M-5's V parts (re-runs of AT35's
`ms1@1`, step 2's "give the card's strings and the items before it",
AT86's and the hot-seat refusal's named forms), M-7;
`mr-fold-j3-spec-r3-deferred-minors` M-4, M-5's `--held` warning half.
