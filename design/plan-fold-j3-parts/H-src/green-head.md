### Step 8: GREEN H, AT48, the older-epoch line and "E and S" (letter H)

#### Items

- Build impact (5) of spec "Fold J, slice J3", its AT48 half: AT48 (J3-OPEN
  Q2, option C′: printed whether or not <R> is empty; its first form for an
  opening now to old deposits; its "With <letters>" clause never naming a
  `T_c` seat, a gone seat or a seat of <U>, <letters> in card seats, review r4
  I-1 / plan Q1; its command with `--for-spend --compromised`, review r3 I-4);
  the older-epoch line (review r1 I-5; J3-OPEN-R1 Q4, option A: printed once,
  right after the first AT43 or AT48 line a valid member (e, s), e ≠ e_s,
  could change; review r2 I-2, I-3: the whole `mr member` command, "sooner or
  later"; J3-OPEN-R3 Q1, option B: `--for-spend --compromised` after a line
  of a compromised shape, plain `--for-spend` after an AT43 line of a shape
  that is not); the "E and S" line (once, after the first line that printed
  the `mr member` command; its gloss's KIT_PLATES with `--keys` left out when
  THEIR_SEEDS fill every seat; its destination clause, review r3 I-4).
- FOLLOWUPS `mr-fold-j3-build` line **(5)**, its AT48 half (rows `fj3_at48_*`,
  `fj3_od_at43_compromised_older_epoch`,
  `fj3_om_at43_not_compromised_older_epoch`); line **(3)**'s row
  `fj3_held_binds_by_seed` (a `--held` seat binds by its seed, printed here)
  and `fj3_compute_renumbered_shape` (Q1's row: its CLI legs print AT48, its
  codec leg calls `lost::openings`). Step H closes neither line: (5) closes
  with step S's AT47 half and this step, (3) with step L and the printing
  steps; the lead records the closing commit.
- Deferred minors: `mr-fold-j3-spec-r1-deferred-minors` M-2, M-8's AT48
  part, M-11; `mr-fold-j3-spec-r2-deferred-minors` M-4;
  `mr-fold-j3-spec-r3-deferred-minors` M-1, M-2, M-5's `fj3_at48_r_empty`
  half; `mr-fold-j3-spec-r4-deferred-minors` N-1, M-4 (*Deferred minors*,
  below).

#### What exists (at `c54b294f`)

Resolved by `git grep -n` at `c54b294f`:

- `crates/mr-cli/src/lost_or_stolen/sweep.rs`: the stubs `at48` (L8) and
  `older_epoch` (L17, under `#[allow(dead_code)]`), each `let _ = …;`.
- `crates/mr-cli/src/lost_or_stolen/triage.rs` L24: `sweep::at48(run, &mut
  out);`, after `succ::at47` and before `verdict::at49` (*The triage*, item
  10). Step G's `gone::at43` calls `sweep::older_epoch(run, out, card,
  shape)` after the first AT43 line a member at another epoch could change
  (G's brief: deciding "could change" for an AT43 line is G's).
- `crates/mr-cli/src/lost_or_stolen.rs`: `Run` (L72; `strings` L78, each
  card's strings as given; `network` L92), `Out` (L122;
  `older_epoch_printed` L126, `member_command_printed` L129,
  `e_and_s_printed` L131).
- `crates/mr-codec/src/lost.rs` (step L): `openings` (L877; `At::Member { e,
  s }` reads one member), `slot_epochs` (L956), `Analysis::at48_draw` (L735:
  card `c`'s seats not in <U>, not in `T_c`, not gone),
  `CardAnalysis::runner` (L266, <U> on `c`), `CardAnalysis::compromised`
  (L252), `Analysis::sweep_order` (L208), `Opening::has_relative` (L926);
  the private `form_of` (L1130) and `fewest_with` (L1240), which an append
  to the same module may call; `shortfall` (L1025) reads the members (e_s,
  s) only.
- `crates/mr-codec/src/tree.rs`: `ENode` (L136), `EBody` (L148);
  `crates/mr-codec/src/paths.rs`: `CardSeatMap::to_card` (L173);
  `crates/mr-codec/src/card.rs`: `Card::seat_letters` (L963),
  `Card::digest` (L1017), `Card::shape_count` (L1052),
  `CardShape::card_seat_map` (L1169).
- Texts: `chain_text::card_value` (L161, a card as one flag value),
  `tip::fmt_int` (L360), `tip::format_date` (L308), `seeds::and_list`
  (L1378), `header::letter_char` (L1768). `member --for-spend
  --compromised` prints `handout::destination_rule` (L850) on stderr, and no
  "migrate on spend" line; a plain `--for-spend` run prints "migrate on
  spend" (measured, *Machine checks*).
- Test helpers: `fj3_common::v_spans` (L519, section V's: the text of each
  backtick pair), `fj1_common::shell_words` (L775), `Made::plate` (L238).

#### What to build

Three edit blocks: H1 appends the texts to `lost_text.rs`, H2 appends one
function to `lost.rs`, H3 replaces `sweep.rs`'s two stubs (from its `use`
line to its end; the module's `//!` lines stay). No other file.

**H1, `lost_text.rs`, section "step H".** Pure functions and constants,
each with a `///` line citing §5f, every path fully qualified (no `use`
line, so that sections appending to this file cannot collide):
`h_shape(k, digest)` (<shape>: "shape <k>", or "shape <k> of card <d>" on a
run given two or more cards), `h_path_words(root, leaves, map, letters)`
with its private walk `h_parts` (<path>, below), `h_letters(alternatives,
letters)` (<letters>), `h_relative(rel)` ("<n> blocks" or "<d> days"),
`h_opening(abs, rel)` (<opening>: "at height <h>", "at time <t> (≈
<date>)", each with ", and <rel> after each deposit" when the path has a
relative lock), `h_member_command(strings, net, shape, compromised, chain)`
(the command, without backticks), `at48_old_deposits`, `at48_cannot`,
`at48_opens`, `at48_with`, `AT48_NO_PATH`, `older_epoch_line` and
`E_AND_S`, each §5f's words exactly.

- **<path>** ("that path's keys in summary words", §7 `address`, *A path in
  words*): the path's keys only, read from the shape's template tree over
  the path's leaves (`Path::leaves`, node ids): a key is its card seat's
  letter; a `multi` "<k> of {…}" with its keys' letters (a 2-of-2 `multi`
  too: TRACE's "2 of {B, F}" on RV); a `thresh` "<k> of {…}" with each of
  its branches on the path, a branch of two or more parts in parentheses; a
  `tr()` key path its internal key's letter; any other node its parts on
  the path (an `and` both, an `or` the branch on the path); locks and
  hashes no word; the parts joined by " and ". The minimal signing sets
  cannot give these words (a 2-of-2 `multi` and two `pk`s have the same one
  set), so the tree is read (decision H-D2).
- **<letters>**: each alternative's letters as a list (`and_list`: "B",
  "B and C", "B, C and F"), the alternatives joined by " or " (§5f's own
  description; candidate question H-Q1).

**H2, `lost.rs`, section "step H".** `pub fn shortfall_at(card, k, u,
draw, e, s, tip) -> Option<Shortfall>`: `shortfall`'s rule over member (e,
s) alone (the paths whose `form_of` is `Form::Now`, `fewest_with`, the
fewest seats, ties by the path's order); `None` when the member is not
valid or no such path can be signed. It exists so that step H can read an
AT48 line at any one member (the older-epoch test); it changes nothing of
step L's.

**H3, `sweep.rs`.** In this order:

1. `at48(run, out)`: for each (c, k) of `run.analysis.sweep_order`: its
   pieces at the members (e_s, s) (`es_pieces`), its line (`at48_line`);
   no line → next shape. Push the line; when it printed the command, set
   `out.member_command_printed`. Then, when `!out.older_epoch_printed` and
   `could_change(…)`, call `older_epoch(run, out, c, k)`. Then
   `e_and_s(out)`.
2. `older_epoch(run, out, card, shape)` (also step G's entry point): when
   `!out.older_epoch_printed`: push `older_epoch_line(command(run, card,
   shape, compromised))`, `compromised` = `shape` is in
   `run.analysis.cards[card].compromised` (J3-OPEN-R3 Q1, option B); set
   `older_epoch_printed` and `member_command_printed`. Then `e_and_s(out)`.
   The `#[allow(dead_code)]` goes: `at48` calls it.
3. `e_and_s(out)`: when `member_command_printed && !e_and_s_printed`, push
   `E_AND_S` and set `e_and_s_printed`. So "E and S" prints once, after the
   AT48 line or older-epoch line that first printed the command, and after
   the older-epoch line when both follow one AT48 line (§5f: "so before
   AT48's "E and S" line when "E and S" has not printed yet").
4. `command(run, c, k, compromised)`: `h_member_command` with card `c`'s
   strings as given (`run.strings[c]`), `run.network`'s name, `Some(k)`
   only when `run.cards[c].shape_count() >= 2`, and <chain cards> = every
   other value `run.strings` holds (index ≠ c: the positional card included
   when c ≠ 0; a card given twice included, decision H-D4), in the order
   given.
5. `Piece { slot, epoch, opening, short }` and `piece(run, c, k, e, s)`:
   <U>'s opening at member (e, s) (`lost::openings`, `At::Member`, <U> =
   `cards[c].runner`) and the shortfall there (`lost::shortfall_at`, `draw`
   = `analysis.at48_draw(c)`); `es_pieces`: one piece per slot with a valid
   member, at its e_s (`lost::slot_epochs`).
6. `at48_line(run, c, k, pieces) -> Option<Line>`: <U>'s opening = the
   least of the pieces' by (wait, has a relative part, slot, path index),
   *Paths*' ties; `Form::Now` → `None` (no line). The shortfall = the
   pieces' with the fewest seats (ties: the lower slot). First form when
   the opening is `Form::Relative` (now to old deposits): `at48_old_deposits`
   with `h_relative`, the opening's <path> and the command; else
   `at48_cannot`, then, when there is an opening (`Absolute` or `Both`),
   `at48_opens` with `h_opening` and the command. Then the shortfall's
   `at48_with` ("all of it" on the first form, "it" on the second), or,
   with no shortfall and no opening, `AT48_NO_PATH`. `Line.command` says
   whether the command printed.
7. `could_change(run, c, k, base, line)`: for each slot's piece in turn,
   for e from e_s − 1 down to 0, then from e_s + 1 up to E_s
   (`slot_epochs(…).last`), the line from `base` with that slot's piece
   replaced by `piece(run, c, k, e, s)`; true at the first that differs
   (another text, or no line). §5f's test, word for word ("computed with
   (e, s) in place of (e_s, s), would read otherwise or not print"),
   exhaustive over every valid member (decision H-D3; measured 37 ms on
   OM's 9,494 epochs when nothing changes the line).

Edge cases decided (each under *Decisions*): the path words (H-D2); the
search order and its cost (H-D3); <chain cards> with a card given twice
(H-D4); `--seeds THEIR_SEEDS` bare (H-D5); "time <t>" with thousands
separators (H-D6); a shape on a run given two or more card values (H-D7);
no "E and S" after an AT48 line that printed no command (H-D8).
