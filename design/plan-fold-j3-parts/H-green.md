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
run given two or more cards), `h_relative(rel)` ("<n> blocks" or "<d> days"),
`h_opening(abs, rel)` (<opening>: "at height <h>", "at time <t> (≈
<date>)", each with ", and <rel> after each deposit" when the path has a
relative lock), `h_member_command(strings, net, shape, compromised, chain)`
(the command, without backticks), `at48_old_deposits`, `at48_cannot`,
`at48_opens`, `at48_with`, `AT48_NO_PATH`, `older_epoch_line` and
`E_AND_S`, each §5f's words exactly. **H4** replaces step 1's stub `h_letters` (R920, J3-PLAN-OPEN Q8) with
`h_letters(alternatives, letters)` (<letters>: each set's letters by
`seeds::and_list`, the sets joined by " or ").

- **<path>** ("that path's keys in summary words", §7 `address`, *A path in
  words*): step G's `lost::path_key_words(card, k, slot, path)` (G2), the
  walk AT43's <path> uses, so AT43 and AT48 word one path alike: it reads
  the slot's template tree over the path's leaves, a key as its card
  seat's letter, a `multi` "<k> of {…}" (a 2-of-2 `multi` too: TRACE's "2
  of {B, F}" on RV), and a `thresh` with a lock child as its remaining
  quorum ("1 of {B, C}"). The minimal signing sets cannot give these words
  (a 2-of-2 `multi` and two `pk`s have the same one set), so the tree is
  read (decision H-D2; H1 has no walk of its own since J3 plan review r2
  HK-tail I-1).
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

#### Rows homed here

Every mutation named was run (`H-src/mutate.py` on the integration
worktree, one exact find/replace each, the row run against it; *Machine
checks* gives the output). "Killed" = the row fails under it.

| Row | What makes it pass | The one-line mutation of the code it kills |
|---|---|---|
| `fj3_at48_text` | `at48_line`'s first form (`Form::Relative`), `path_key_words` "D"/"B", the shortfall's "With B", `command`'s `--shape 1`, `e_and_s` right after | M2 (first form never: `first = false`); M9 (`could_change` always true: an older-epoch line where HN has no other epoch); M16 (`--shape` never); M22 (`shortfall_at` without its `Form::Now` filter: the relative D path counted); M1b (now to old deposits read as now) |
| `fj3_at48_member_runs` | the printed command, filled, runs: `--for-spend --compromised` | M34 (the first form's command without `--compromised`: `member` prints "migrate on spend" and no destination rule) |
| `fj3_at48_shortfall` | `at48_draw` (no `T_c` seat: "C", not "C or F"), "sweep it now" | M4 (draw keeps `T_c`); M20 ("all of it" on the second form); M3 (<U> ignored); M18 (`multi` read as its letters) |
| `fj3_at48_no_path` | " or " between alternatives; `AT48_NO_PATH`; no "E and S" without a command | M19 (alternatives joined " and "); M33 ("E and S" without a command) |
| `fj3_at48_r_empty` | AT48 for a retired card's shape (<R> empty); `h_shape`'s "of card <d>" | M17 (`h_shape` never names the card) |
| `fj3_at48_not_gone` | `at48_draw` leaves gone seats out | M5 (draw keeps gone seats: "With C as well") |
| `fj3_at48_member_no_plates` | the first form by the C path; the command runs with `--keys` left out | M2; M1b |
| `fj3_held_hot_seat` | no line when <U>'s opening is now (`@<h>` held; B held) | M3 (<U> ignored: lines print) |
| `fj3_held_binds_by_seed` | <U> per card (`runner`), shape names per card | M17 |
| `fj3_od_at48_reads_e_s` | the second form's opening at e_s ("height 1,051,560"); the older-epoch line right after it, `--compromised`; then "E and S" | M7b (older-epoch line without `--compromised`); M8 (`could_change` never); M12 ("E and S" before the older-epoch line); M15 (`--shape` on a one-shape card); M21 (`AT48_NO_PATH` after an opening); M35 (the second form's command without `--compromised`) |
| `fj3_od_at43_reads_e_s` | `older_epoch` plain after G's AT43 line of a shape that is not compromised | M7a (always `--compromised`); M15 |
| `fj3_od_at43_compromised_older_epoch` | `older_epoch` with `--compromised` after a compromised shape's AT43 line; one "E and S" over G's and H's commands | M7b; M11 ("E and S" every time) |
| `fj3_om_at43_not_compromised_older_epoch` | `compromised` read per shape, not per card | M7a; M16 |
| `fj3_od_e_s_past_slot_end` | step G's AT43 at e_s = E_s: no older-epoch line, so `older_epoch` is not called; the hand-written `member` runs at E_s and past it | no step-H mutation (the row pins step G's "could change" being false and `member`'s last-epoch refusal); a G mutation that calls `older_epoch` there fails it |
| `fj3_compute_renumbered_shape` | <path> in card seats from the tree ("2 of {B, F}"); no AT48 line for shape 0 (<U> = {@0} opens it now); the codec leg; the thresh leg (J3 plan review r2 HK-tail I-1: `wsh(thresh(2,pk(@0),s:pk(@1),sln:after(1001000)))`, `ms1@1 --held @0`, "Its 1 of {B, C} path") | M18 (`multi` as letters: "B and F", on G2's `path_key_words` since the r2 fold); M3; the thresh leg: G's M26 (`k_rest` = k, the lock child not subtracted) and AT48's <path> by H1's old walk (`h_path_words`, the pre-fold code), each ran in the r2 fold (M26: this row and `fj3_destroyed_at43_path_words` fail; the old walk: only this row) |
| `fj3_at48_time_and_both_forms` | "100 days" (`Rel::Time`'s days), the both-parts opening, the full "E and S" text, the older-epoch line after shape 1's line (the first it could change), not shape 0's | M2; M7b; M8; M9; M11; M24 ("E and S" text cut); M26 (the relative part of a both-parts opening dropped); M27 (units for days); M29 (the search skips e > e_s) |
| `fj3_at48_chain_cards_order` | <chain cards> with the positional card, in the order given; AT48 in the sweep order | M13 (the positional card left out); M14 (card `c` itself included); M17; M25 (lines in card, then shape, order) |
| `fj3_at48_older_epoch_once` | the older-epoch line once over two lines that qualify; after a line only an earlier epoch changes, and after a line with no command, "E and S" after it | M8; M12; M10c (both "once" guards dropped: a second older-epoch line after shape 1's); M28 (the search skips e < e_s) |
| `fj3_at48_r_empty_destroyed_rerun` | the re-run the warnings print exits 0 and judges S's seat @2 gone (step G's line) | none of step H's code: a "run what you print" row for step V's warning, homed here with `fj3_at48_r_empty` |
| `fj3_at48_letters_alternatives` (new, J3-PLAN-OPEN Q8) | H4's `h_letters` | the joiner " or " changed (ran in the answers' fold: this row and `fj3_at48_no_path` fail); a set joined other than by `seeds::and_list`; `member`'s "any 2 of" form |

Equivalent mutations (not killed, by construction): M1 (the early
`Form::Now` return dropped: `at48_line`'s later `Form::Now => return None`
arm still returns), M10 (`older_epoch`'s own guard dropped: `at48` checks
`older_epoch_printed` before calling it, and step G calls it once), M4 on
`fj3_compute_renumbered_shape` (RV's `T_c` seat signs no path that is open
now), "draw keeps <U>" (*Not covered*).

#### The edits of step 8 (letter H)

H1 and H2 are appends (each section's texts and codec items go at the
end of the shared files, under their own heading); H3 replaces
`sweep.rs` from its `use` line to its end.

#### Edit H1: `crates/mr-codec/src/lost_text.rs` (append)
````rust

// ---- step H: AT48, the older-epoch line and "E and S" ----

/// §5f *The triage, in this order* (its preamble): a shape as \<shape\>,
/// "shape \<k\>" on a run given one card, "shape \<k\> of card \<d\>" on a run
/// given several (`digest` the card's digest, 16 hex digits, `None` on a
/// run given one card).
pub fn h_shape(k: usize, digest: Option<&str>) -> String {
    match digest {
        None => format!("shape {k}"),
        Some(d) => format!("shape {k} of card {d}"),
    }
}

/// §5f *Paths*, a relative part's words: "\<n\> blocks" (n without
/// separators, as §5f's texts write it) or "\<d\> days" (`v · 512 s` rounded
/// down to days).
pub fn h_relative(rel: crate::lost::Rel) -> String {
    match rel {
        crate::lost::Rel::Blocks(n) => format!("{n} blocks"),
        crate::lost::Rel::Time { days, .. } => format!("{days} days"),
    }
}

/// §5f *AT48*, \<opening\> "as AT38's, and here always has an absolute
/// part" (*Paths*: "at height \<h\>", "at time \<t\> (≈ \<date\>)", each with ",
/// and \<n\> blocks after each deposit" when the path has a relative lock
/// too); \<h\> and \<t\> with thousands separators, \<date\> the UTC date of
/// \<t\> as YYYY-MM-DD.
pub fn h_opening(abs: crate::lost::Abs, rel: Option<crate::lost::Rel>) -> String {
    let a = match abs {
        crate::lost::Abs::Height(h) => format!("at height {}", crate::tip::fmt_int(i128::from(h))),
        crate::lost::Abs::Time(t) => format!(
            "at time {} (≈ {})",
            crate::tip::fmt_int(i128::from(t)),
            crate::tip::format_date(t)
        ),
    };
    match rel {
        None => a,
        Some(r) => format!("{a}, and {} after each deposit", h_relative(r)),
    }
}

/// §5f *AT48* and *Paths* (the older-epoch line): the `mr member` command
/// both print, without its backticks: "mr member \<c's strings\> --network
/// \<net\> --shape \<k\> --epoch E --slot S --for-spend [--compromised]
/// --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES
/// KIT_SEAT_CHECKS \<chain cards\>", \<c's strings\> bare, `--shape <k>` only
/// when `shape` is `Some` (a card with two or more shapes), \<chain cards\>
/// `--card <strings>` for each card of `chain`, in order (each as one flag
/// value, `chain_text::card_value`).
pub fn h_member_command(
    strings: &[String],
    net: &str,
    shape: Option<usize>,
    compromised: bool,
    chain: &[Vec<String>],
) -> String {
    let shape = shape.map_or(String::new(), |k| format!("--shape {k} "));
    let comp = if compromised { " --compromised" } else { "" };
    let mut cmd = format!(
        "mr member {} --network {net} {shape}--epoch E --slot S --for-spend{comp} --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS",
        strings.join(" ")
    );
    for c in chain {
        cmd.push_str(" --card ");
        cmd.push_str(&crate::chain_text::card_value(c));
    }
    cmd
}

/// §5f *AT48*, the first form (\<U\>'s opening on the shape is now to old
/// deposits): `age` is "\<n\> blocks" or "\<d\> days" ([`h_relative`]),
/// `command` [`h_member_command`]'s.
pub fn at48_old_deposits(shape: &str, age: &str, path: &str, command: &str) -> String {
    format!(
        "you can sweep every deposit to {shape} older than {age} now with the seeds you hold, by its {path} path, and each younger deposit once it is {age} old: sweep with `{command}`."
    )
}

/// §5f *AT48*, the second form's sentence.
pub fn at48_cannot(shape: &str) -> String {
    format!("you cannot sweep {shape} now with the seeds you hold.")
}

/// §5f *AT48*, the second form's clause when \<U\> has an opening on the
/// shape (`opening` [`h_opening`]'s), with its leading space.
pub fn at48_opens(path: &str, opening: &str, command: &str) -> String {
    format!(" Its {path} path opens to you {opening}; then sweep it with `{command}`.")
}

/// §5f *AT48*, the "With \<letters\>" clause, with its leading space: "sweep
/// all of it now" on the first form (`all`), "sweep it now" on the second.
pub fn at48_with(letters: &str, path: &str, all: bool) -> String {
    let what = if all { "all of it" } else { "it" };
    format!(
        " With {letters} as well (from their holders or the estate), you can sweep {what} now by its {path} path."
    )
}

/// §5f *AT48*, the second form's clause when neither other clause printed,
/// with its leading space.
pub const AT48_NO_PATH: &str =
    " No path of it opens to the seeds you hold: tell the holders of its seats.";

/// §5f *Paths*, the older-epoch line (review r1 I-5; review r2 I-2, I-3;
/// J3-OPEN-R3 Q1, option B): `command` [`h_member_command`]'s, with
/// `--compromised` when the shape of the line it follows is compromised.
pub fn older_epoch_line(command: &str) -> String {
    format!(
        "a deposit at another epoch may open sooner or later: run `{command}` on its member for its paths"
    )
}

/// §5f *AT48*, the "E and S" line, after the first line that printed the
/// `mr member` command (the older-epoch line included; review r2 I-2;
/// review r3 I-4).
pub const E_AND_S: &str = "E and S: the epoch and slot of a member that holds funds (`mr export` with every card of this set finds them); THEIR_SEEDS your seeds, each its words or its ms1 plate in one quoted value (for the hot seat: its parent's, or the hot child's own ms1 plate); KIT_PLATES an mk1 plate (one quoted value each) for every seat whose seed is not in THEIR_SEEDS: your kit holds one for each seat whose seed your role does not list, and for a seat whose seed you no longer hold, any kit whose role does not list its letter holds one; leave `--keys` out when THEIR_SEEDS fill every seat; KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag; H and T the tip's `blocks` and `mediantime` from your node's `bitcoin-cli getblockchaininfo` when you run it; sweep what is in a shape of the sweep order only to a destination `mr procedure a-seed-plate-or-signer-is-stolen` step 3 names, never to a card this run names in its sweep order";
````

#### Edit H2: `crates/mr-codec/src/lost.rs` (append)
````rust

// ---- step H: AT48's reads at one member (spec §5f *Paths*, *AT48*) ----

/// Step H: the [`Shortfall`] of \<U\> `u` on shape `k` of `card`, drawing
/// on the card seats `draw`, over member (e, s) alone, by [`shortfall`]'s
/// rule (the paths whose opening is now, the one needing the fewest seats
/// of `draw`, ties by the path's order). The older-epoch line's test
/// (spec §5f *Paths*: "a valid member (e, s), e ≠ e_s, could change a line
/// when that line, computed with (e, s) in place of (e_s, s), would read
/// otherwise or not print") reads AT48's "With \<letters\>" clause member by
/// member with it. `None` when member (e, s) is not valid, or no path of
/// it whose opening is now can be signed with `u` and `draw`.
pub fn shortfall_at(
    card: &Card,
    k: usize,
    u: &BTreeSet<u8>,
    draw: &BTreeSet<u8>,
    e: u64,
    s: usize,
    tip: Tip,
) -> Option<Shortfall> {
    let shape = card.shape(k).ok()?;
    let ev = shape.evaluator();
    let map = shape.card_seat_map();
    if !ev.member_valid(e, s) {
        return None;
    }
    let sets = ev.member_key_sets(e, s).ok()?;
    let mut best: Option<Shortfall> = None;
    for (path_index, (path, quorum)) in map.key_sets_to_card(&sets).into_iter().enumerate() {
        if form_of(&path.locks, tip).0 != Form::Now {
            continue;
        }
        let Some(alternatives) = fewest_with(ev, &map, s, &path, &quorum, u, draw) else {
            continue;
        };
        let d = alternatives.first().map_or(0, BTreeSet::len);
        if best
            .as_ref()
            .is_none_or(|b| d < b.alternatives.first().map_or(0, BTreeSet::len))
        {
            best = Some(Shortfall {
                alternatives,
                epoch: e,
                slot: s,
                path_index,
                path,
                quorum,
            });
        }
    }
    best
}
````

#### Edit H3: `crates/mr-cli/src/lost_or_stolen/sweep.rs` (replace)
````rust
use super::{Out, Run};

/// Step H: AT48 (spec §5f *AT48, a compromised shape the runner cannot
/// sweep in full now*).
pub(crate) fn at48(run: &Run, out: &mut Out) {
    let _ = (run, out);
}

/// Step H: the older-epoch line, once, and AT48's "E and S" line, once
/// (spec §5f *Paths*), after a line of shape `shape` of card `card` (step
/// G calls it after an AT43 line that a member at another epoch could
/// change).
#[allow(dead_code)]
pub(crate) fn older_epoch(run: &Run, out: &mut Out, card: usize, shape: usize) {
    let _ = (run, out, card, shape);
}
````
````rust
use mr_codec::lost::{self, At, Form, Opening, Shortfall};
use mr_codec::lost_text;

use super::{Out, Run};

/// Step H: AT48 (spec §5f *AT48, a compromised shape the runner cannot
/// sweep in full now*; J3-OPEN Q2, option C′): for each compromised shape,
/// in the sweep order, on which \<U\> (the runner's seats on its card) has
/// no opening that is now, one line; after it, the older-epoch line when a
/// valid member (e, s), e ≠ e_s, could change it and the line has not
/// printed yet, then the "E and S" line once a `mr member` command has
/// printed.
pub(crate) fn at48(run: &Run, out: &mut Out) {
    for &(c, k) in &run.analysis.sweep_order {
        let base = es_pieces(run, c, k);
        let Some(line) = at48_line(run, c, k, &base) else {
            continue;
        };
        out.push(line.text.clone());
        if line.command {
            out.member_command_printed = true;
        }
        if !out.older_epoch_printed && could_change(run, c, k, &base, &line.text) {
            older_epoch(run, out, c, k);
        }
        e_and_s(out);
    }
}

/// Step H: the older-epoch line, once, and AT48's "E and S" line, once
/// (spec §5f *Paths*), after a line of shape `shape` of card `card` (step
/// G calls it after an AT43 line that a member at another epoch could
/// change; [`at48`] after an AT48 line): `--for-spend --compromised` when
/// that shape is a compromised shape of its card, else `--for-spend`
/// alone (J3-OPEN-R3 Q1, option B).
pub(crate) fn older_epoch(run: &Run, out: &mut Out, card: usize, shape: usize) {
    if !out.older_epoch_printed {
        let compromised = run
            .analysis
            .cards
            .get(card)
            .is_some_and(|ca| ca.compromised.contains(&shape));
        out.push(lost_text::older_epoch_line(&command(
            run,
            card,
            shape,
            compromised,
        )));
        out.older_epoch_printed = true;
        out.member_command_printed = true;
    }
    e_and_s(out);
}

/// AT48's "E and S" line, once, after the first line that printed the `mr
/// member` command (spec §5f *AT48*; the older-epoch line included).
fn e_and_s(out: &mut Out) {
    if out.member_command_printed && !out.e_and_s_printed {
        out.push(lost_text::E_AND_S);
        out.e_and_s_printed = true;
    }
}

/// The `mr member` command AT48 and the older-epoch line print for shape
/// `k` of card `c` (spec §5f *AT48*): card `c`'s strings as given, bare;
/// `--shape <k>` on a card with two or more shapes; `--card` with every
/// other card this run was given (the positional card included when `c`
/// is not it), in the order given.
fn command(run: &Run, c: usize, k: usize, compromised: bool) -> String {
    let shape = (run.cards[c].shape_count() >= 2).then_some(k);
    let chain: Vec<Vec<String>> = run
        .strings
        .iter()
        .enumerate()
        .filter(|(j, _)| *j != c)
        .map(|(_, v)| v.clone())
        .collect();
    lost_text::h_member_command(
        &run.strings[c],
        &run.network.to_string(),
        shape,
        compromised,
        &chain,
    )
}

/// One slot's part of an AT48 line: the slot, its member's epoch, \<U\>'s
/// opening on the shape at that member, and the "With \<letters\>"
/// shortfall there.
#[derive(Clone)]
struct Piece {
    slot: usize,
    epoch: u64,
    opening: Option<Opening>,
    short: Option<Shortfall>,
}

/// Slot `s`'s [`Piece`] at member (e, s).
fn piece(run: &Run, c: usize, k: usize, e: u64, s: usize) -> Piece {
    let card = &run.cards[c];
    let u = run
        .analysis
        .cards
        .get(c)
        .map(|ca| ca.runner.clone())
        .unwrap_or_default();
    let draw = run.analysis.at48_draw(c);
    Piece {
        slot: s,
        epoch: e,
        opening: lost::openings(card, k, &u, At::Member { e, s }, run.tip),
        short: lost::shortfall_at(card, k, &u, &draw, e, s, run.tip),
    }
}

/// The pieces at the members (e_s, s), s each slot of shape `k` of card
/// `c` with a valid member (spec §5f *Paths*: \<U\> is read there).
fn es_pieces(run: &Run, c: usize, k: usize) -> Vec<Piece> {
    let card = &run.cards[c];
    let Ok(shape) = card.shape(k) else {
        return Vec::new();
    };
    (0..shape.evaluator().slot_count())
        .filter_map(|s| lost::slot_epochs(card, k, s, run.tip).map(|x| piece(run, c, k, x.e_s, s)))
        .collect()
}

/// An AT48 line and whether it printed the `mr member` command.
struct Line {
    text: String,
    command: bool,
}

/// The AT48 line of shape `k` of card `c` from its slots' pieces, `None`
/// when \<U\>'s opening on the shape is now (spec §5f *AT48*). \<U\>'s
/// opening is the least of the pieces' (*Paths*' ties: the least wait, no
/// relative lock first, the lower slot, the path's order); the shortfall
/// the one needing the fewest seats (ties: the lower slot).
fn at48_line(run: &Run, c: usize, k: usize, pieces: &[Piece]) -> Option<Line> {
    let card = &run.cards[c];
    let opening = pieces
        .iter()
        .filter_map(|p| p.opening.as_ref())
        .min_by_key(|o| (o.wait, o.has_relative(), o.slot, o.path_index));
    if opening.is_some_and(|o| o.form == Form::Now) {
        return None;
    }
    let short = pieces
        .iter()
        .filter_map(|p| p.short.as_ref())
        .min_by_key(|x| (x.alternatives.first().map_or(0, |a| a.len()), x.slot));
    let letters = &card.seat_letters;
    let words = |slot: usize, p: &mr_codec::paths::Path| lost::path_key_words(card, k, slot, p);
    let digest = (run.cards.len() > 1).then(|| card.digest().to_hex());
    let name = lost_text::h_shape(k, digest.as_deref());
    let mut command_printed = false;
    let first = matches!(opening.map(|o| o.form), Some(Form::Relative(_)));
    let mut text = match opening {
        Some(o) if first => {
            let Form::Relative(r) = o.form else {
                return None;
            };
            command_printed = true;
            lost_text::at48_old_deposits(
                &name,
                &lost_text::h_relative(r),
                &words(o.slot, &o.path),
                &command(run, c, k, true),
            )
        }
        _ => lost_text::at48_cannot(&name),
    };
    if let Some(o) = opening.filter(|_| !first) {
        let when = match o.form {
            Form::Absolute(a) => lost_text::h_opening(a, None),
            Form::Both(a, r) => lost_text::h_opening(a, Some(r)),
            Form::Now | Form::Relative(_) => return None,
        };
        command_printed = true;
        text.push_str(&lost_text::at48_opens(
            &words(o.slot, &o.path),
            &when,
            &command(run, c, k, true),
        ));
    }
    match short {
        Some(x) => text.push_str(&lost_text::at48_with(
            &lost_text::h_letters(&x.alternatives, letters),
            &words(x.slot, &x.path),
            first,
        )),
        None if opening.is_none() => text.push_str(lost_text::AT48_NO_PATH),
        None => {}
    }
    Some(Line {
        text,
        command: command_printed,
    })
}

/// Whether a valid member (e, s), e ≠ e_s, could change the AT48 line
/// `line` of shape `k` of card `c` (spec §5f *Paths*; J3-OPEN-R1 Q4,
/// option A): the line computed with (e, s) in place of (e_s, s) reads
/// otherwise or does not print. Each slot's epochs are tried from e_s − 1
/// down to 0, then from e_s + 1 up to E_s; the first that changes the
/// line answers.
fn could_change(run: &Run, c: usize, k: usize, base: &[Piece], line: &str) -> bool {
    let card = &run.cards[c];
    for (i, p) in base.iter().enumerate() {
        let Some(se) = lost::slot_epochs(card, k, p.slot, run.tip) else {
            continue;
        };
        for e in (0..p.epoch).rev().chain(p.epoch + 1..=se.last) {
            let mut v = base.to_vec();
            v[i] = piece(run, c, k, e, p.slot);
            if at48_line(run, c, k, &v).map(|x| x.text).as_deref() != Some(line) {
                return true;
            }
        }
    }
    false
}
````

#### Edit H4: `crates/mr-codec/src/lost_text.rs` (replace)

````rust
// ---- step 1 (RED): the stub step H replaces (edit H4) ----

/// §5f *AT48*, \<letters\> (J3-PLAN-OPEN Q8): a stub at RED, so that the
/// row `fj3_at48_letters_alternatives` compiles and fails; step H's edit H4
/// replaces it.
pub fn h_letters(alternatives: &[std::collections::BTreeSet<u8>], letters: &[u8]) -> String {
    let _ = (alternatives, letters);
    String::new()
}
````

````rust
// ---- step H: AT48's <letters> (J3-PLAN-OPEN Q8; edit H4 replaces step 1's stub) ----

/// §5f *AT48*, \<letters\>: "the fewest such seats that, with \<U\>, sign a
/// path whose opening is now, in card seats": each set's letters joined as
/// a list (§5d's join), and several sets of that fewest size, in ascending
/// order of their card seats, joined by " or " (J3-PLAN-OPEN Q8, A;
/// `letters` the card's seat map).
pub fn h_letters(alternatives: &[std::collections::BTreeSet<u8>], letters: &[u8]) -> String {
    alternatives
        .iter()
        .map(|v| {
            let w: Vec<char> = v
                .iter()
                .map(|i| {
                    letters
                        .get(usize::from(*i))
                        .map_or('?', |x| crate::header::letter_char(*x))
                })
                .collect();
            crate::seeds::and_list(&w)
        })
        .collect::<Vec<String>>()
        .join(" or ")
}
````

#### Step 8's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step H
```

Expected: `plan-edits: applied 3 edit(s) of step H to 3 file(s)`. Then run:

```sh
cargo build --locked --all-targets > target/gate/H-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/H-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/H-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/H-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/H.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/H.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
<the plan's step checker, step H, over target/gate/H.log>
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`, `nextest exit 100` (rows homed at K and P fail),
`trace-quote exit 0`, and the checker's last line `step-ok` (every row homed
at M, L, V, O, G, S and H passes, among them section H's 19). The lead fills
the assembled counts. Measured by this section's author on the integration
worktree (*Machine checks*). Any `step-FAIL`: fix this step's code; a
failure this step's text does not explain: stop and ask. Then:

```sh
git add -A crates
git status --short | grep -vE '^(A|M|D)  crates/'; echo "unexpected: $?"
git commit -m "GREEN H: fold J slice J3, AT48, the older-epoch line and E and S" -m "Plan design/PLAN_build_fold-j3.md step 8. $(grep -E '^ +Summary' target/gate/H.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).

#### Stop questions

- If step G's `gone::at43` does not call `sweep::older_epoch(run, out,
  card, shape)` after the first AT43 line a valid member at another epoch
  could change (or calls it with a shape other than that line's), stop and
  ask: rows `fj3_od_at43_reads_e_s`, `fj3_od_at43_compromised_older_epoch`
  and `fj3_om_at43_not_compromised_older_epoch` need that call.
- If another section's `lost_text.rs` section already defines a name H1
  defines (`h_shape`, `h_relative`,
  `h_opening`, `h_member_command`, `at48_*`, `AT48_NO_PATH`,
  `older_epoch_line`, `E_AND_S`) or `lost.rs` a `shortfall_at`, stop and
  ask; never rename silently.
- If any row of this step fails on a line another step prints (AT38, AT41,
  AT43, AT46, AT47's `next:` and `seat @0: `), stop and ask: the text is
  that step's, pinned here as TRACE quotes it.

#### Decisions

- **H-D1.** Decided: `lost::shortfall_at` (H2) is appended to `lost.rs`,
  calling the module's private `form_of` and `fewest_with`, rather than
  changing step L's `shortfall`. Consequence: step L's API is unchanged; AT48
  reads its shortfall member by member, so the line printed and the lines
  the older-epoch test compares come from one function (`at48_line`).
- **H-D2.** Decided (J3 plan review r2 HK-tail I-1): <path> is step G's
  `lost::path_key_words` (G2), the walk AT43 uses, so AT43 and AT48 word a
  path alike (a `thresh` with a lock child reads its remaining quorum, "1
  of {B, C}"); H1 has no walk of its own, and never reads `Quorum`.
  Consequence: `multi(2,@0,@2)` reads "2 of {B, F}" (TRACE
  `fj3_compute_renumbered_shape`), not "B and F", which the one minimal
  set {@0, @2} would give; on `wsh(thresh(2,pk(@0),s:pk(@1),sln:after(1001000)))`
  with C stolen and B held, AT48 reads "Its 1 of {B, C} path opens to you
  at height 1,001,000", as AT43 reads "its 1 of {B, C} path" (measured
  in the r2 fold; H1's old walk printed "2 of {B, C}"). Row
  `fj3_compute_renumbered_shape`'s thresh leg pins it.
- **H-D3.** Decided: the older-epoch test after an AT48 line is exhaustive
  over every valid member of every slot, e_s − 1 down to 0 first, then e_s +
  1 up to E_s, stopping at the first that changes the line, and is skipped
  once the older-epoch line has printed. Consequence: no member is left out
  (lock values can repeat across epochs, so no shortcut is sound without a
  proof the spec does not give); cost measured at 37 ms for OM's 9,494
  epochs (`ms1@2 --held @1`, a line no epoch changes) and under 2 ms when
  e_s − 1 changes it.
- **H-D4.** Decided: <chain cards> is every other value the run was given
  (`--card <value>` for each card index ≠ c, the positional card included
  when c is not it, a card given twice included), in the order given
  (r1 M-2). Consequence: `mr member N … --card N` exits 0 (measured), so a
  repeated card does not break the printed command; row
  `fj3_at48_chain_cards_order` pins the positional card in SA's command.
- **H-D5.** Decided: `--seeds THEIR_SEEDS` prints bare, as §5f writes both
  commands and TRACE quotes them. §5f does not defer to §7's quoting: its
  own "E and S" gloss makes THEIR_SEEDS a list ("your seeds, each its words
  or its ms1 plate in one quoted value"). Consequence: section T's manual
  text copies §5f's commands bare.
- **H-D6.** Decided: an opening "at time <t> (≈ <date>)" writes <t> with
  thousands separators (as heights, and as §7's "time 1,700,000,000 (≈ …)"
  texts), <date> `tip::format_date`. Consequence: no row reaches a time
  lock's absolute part (`create` needs `--delta-seconds` for one); section
  O's AT38 and section G's AT43 time forms must match (the lead compares).
- **H-D7.** Decided: <shape> is "shape <k> of card <d>" when the run was
  given two or more card values (`run.cards.len() > 1`, a card given twice
  counting twice). Consequence: the same rule as section O's and G's
  <shape> must hold (the lead compares).
- **H-D8.** Decided: an AT48 second-form line with no opening prints no
  command, so it sets no `member_command_printed` and no "E and S" follows
  it (§5f: "After the first line that printed the `mr member` command").
  Rows `fj3_at48_shortfall`, `fj3_at48_no_path` (no "E and S" line: they
  pin the AT48 lines alone).
- **H-D9.** Decided: the `#[allow(dead_code)]` on `older_epoch` goes (H3
  replaces the stubs whole, attribute included): `at48` calls it.

#### Candidate J3-PLAN-OPEN questions (decided)

- **H-Q1, decided** (J3-PLAN-OPEN Q8, option A; §3.2): §5f's gloss, with
  a plan-owned erratum (each set's letters joined as a list, §5d's join;
  the sets of the fewest size in ascending order of their card seats,
  compared seat by seat, joined by " or "; "the form `member` uses"
  dropped). Consequence here: no behaviour change; a codec row,
  `fj3_at48_letters_alternatives` (new, home H), calls `h_letters` with
  two alternatives of two and of three seats. So that it compiles and
  fails at RED, step 1 appends a stub `h_letters` to `lost_text.rs`
  (R920, as R201 does for `openings`) and the row (R921); H1 no longer
  appends `h_letters`, and edit H4 replaces the stub with it (its doc the
  erratum's words). `fewest_with`'s order has no CLI fixture (§7).

#### Deferred minors

- `mr-fold-j3-spec-r1-deferred-minors` **M-2** (<chain cards> when c is not
  the positional card): decided within the spec (*AT48*: "for each other
  card this run was given, in the order given"), H-D4; row
  `fj3_at48_chain_cards_order` (SA's command holds `--card <N's strings>
  --card <A's strings>`, and runs).
- r1 **M-8**, its AT48 part (no row ran AT48's second-form command):
  decided by rows: `fj3_od_at48_reads_e_s` runs the second form's command
  at E = 1 and E = 0, `fj3_at48_time_and_both_forms` the first form's on a
  time lock and the second form's both-parts form.
- r1 **M-11** (the THEIR_SEEDS gloss has no form for a runner who holds
  only the hot device): stays Minor. Measured: the printed command with the
  hot seat neither in THEIR_SEEDS nor in KIT_PLATES exits 1, "mr: seat @2,
  letter J: no seed and no plate given: the hot seat is child 24/0 of seed
  B: give the hot child's own words, or its parent seed, … or the hot seat's
  mk1 plate with `--keys`, …" (fails closed, names the remedy); the gloss's
  KIT_PLATES clause already covers the hot seat's mk1 plate; AT40 sweeps the
  hot wallet from the device itself. Likelihood test: (1) fails closed, (2)
  no printed command fails as printed when filled as the gloss says, (3)
  needs a hot-device-only runner and a compromised shape with the hot seat.
- `mr-fold-j3-spec-r2-deferred-minors` **M-4** (TRACE
  `fj3_at48_member_no_plates`' first case: "use `--held @0,@1,@2`"): the
  row is not false, so no E block; stays Minor (text only). Measured: with
  `--held @0,@1,@2` <U> signs shape 1's B path now and no AT48 line prints
  at all (`h_at48_lines` empty), so the proposed fix would leave the row no
  command to run; THEIR_SEEDS fills the printed command and need not be the
  seeds `--held` names.
- `mr-fold-j3-spec-r3-deferred-minors` **M-1** (the older-epoch line
  prints once, bound to the first changed line's shape): stays Minor, built
  as §5f writes it (J3-OPEN-R1 Q4, option A: "print once"). Rows
  `fj3_at48_older_epoch_once` (once over two lines that qualify) and
  `fj3_at48_time_and_both_forms` (it names the first line it could change,
  shape 1, not the first AT48 line, shape 0). Not a wrong result: the line
  follows the line it is about, and every AT48 line with an opening prints
  its own `--shape <k>` command; a shape that only AT43 judges gets no
  pointer of its own (a missing hint, not a wrong one).
- r3 **M-2** ("E and S": no fill for THEIR_SEEDS under `--held none`):
  stays Minor. Under `--held none` AT48 prints no command (<U> is empty, so
  it has no opening: H-D8); only step G's older-epoch line can, after an
  AT43 line. Measured on OD, `--destroyed ms1@0 --destroyed signer@0
  --held none` (step G's older-epoch line): the command with `--seeds` and
  no value exits 2, "error: a value is required for '--seeds <seeds>...'
  but none was supplied"; with `--seeds` left out it exits 1, "mr: seat @1,
  letter C: no seed and no plate given: give seat @1's seed with `--seeds`
  or its mk1 plate with `--keys`; …". Both fail closed and name the fix.
- r3 **M-5**, its `fj3_at48_r_empty` half (its `--destroyed` case runs no
  re-run): decided by the new row `fj3_at48_r_empty_destroyed_rerun` (the
  re-run its two warnings print: S as the card, N with `--card`: no
  "is retired" line, and "then make a successor replacing seats @2").
- `mr-fold-j3-spec-r4-deferred-minors` **N-1** (the older OD rows' "OD's
  kit plate for seat @0 (one quoted value)" for a two-string plate): stays
  a Nit, no E block: the rows give the whole plate as one quoted value,
  which is what they say. Measured: OD's @0 plate has two strings
  (`fj3_od_at43_compromised_older_epoch` asserts it); its first string
  alone exits 1, "mr: `--keys` value 1: key 1: string 1 of a 2-string mk1
  plate, given without the plate's other strings: give every string of the
  plate: …" (fails closed, names the fix).
- r4 **M-4** (on a `hot` loss Q1 B prints a plain `mr member` for a shape
  that is not compromised, against §7a's label): stays Minor; option B
  binds (owner's ruling), `address --compromised` refuses (fails closed),
  and the carried shape's addresses are the successor's. Row
  `fj3_om_at43_not_compromised_older_epoch` pins the plain form; the §7a
  label's parenthesis is a spec text change, not this step's.

No re-graded minor is Critical or Important: this step changes none of
their texts.

#### New wordings

None: every text is §5f's. The pieces §5f leaves to the build are
decisions, not wordings: <path> (H-D2), "time <t>" (H-D6); <letters> with
several alternatives is the spec's own text now (J3-PLAN-OPEN Q8's
erratum).

#### Not covered

- **A time lock's absolute part** ("at time <t> (≈ <date>)", H-D6): no
  fixture has one (`create` refuses a time `after()` without
  `--delta-seconds`, measured), so no row pins <t>'s separators.
- **<letters> with several alternatives of two or more seats** (H-Q1,
  J3-PLAN-OPEN Q8): no CLI fixture reaches it; the codec row
  `fj3_at48_letters_alternatives` pins `h_letters`' joins, not
  `fewest_with`'s order of the sets.
- **<path> past the simple forms** (a `thresh` of sub-policies, a `tr()`
  key path, a mixed `and`/`or` within a `thresh`): G2's walk (H-D2), which
  G's `fj3_destroyed_at43_path_words` pins for AT43; no H row reaches them
  but the thresh leg of `fj3_compute_renumbered_shape` (a `thresh` with a
  lock child).
- **"With <letters>": a seat of <U> in the draw.** The draw leaves <U> out
  (`at48_draw`), but the shortfall subtracts <U> from every set first
  (`fewest_with`), so including <U> in the draw changes no output: an
  equivalent mutation, not a missing pin.
- **The search order of `could_change`** (e_s − 1 down, then up): only its
  cost depends on it; mutations M28 and M29 (each half of the search
  dropped) are killed, the order itself is not observable.
- **Multi-slot shapes.** Every fixture's shape has one slot (`slots none`);
  the per-slot pieces and the "lower slot" ties are built, not reached.
- **The measured runs of rows that print other steps' lines** were measured
  on an integration worktree (`c54b294f` + the O, G and S drafts at their
  scratch commits named in *Machine checks* + section H): the lead's replay
  is the authoritative measurement once O, G and S are final.

#### Machine checks (run by this section's author)

Two worktrees, both from `c54b294f`, never under `/tmp`:
`/scratch/code/shibboleth/mr-j3-sec-H` (section H alone: R900 to R919, then
H1 to H3, applied with `plan-edits.py`) and the integration worktree
`/scratch/code/shibboleth/mr-j3-sec-H2` (the same, on top of the step O, G
and S drafts at their scratch commits O `a6296a8c`, G `245f9680`, S
`c91a1eec`: each section's module file, and the shared files as the base
plus each section's appended tail). Toolchain `clippy 0.1.85 (4d91de4e48
2025-02-17)`, `CARGO_BUILD_JOBS=4`, `MR_REQUIRE_TOOLS=1`.

- `python3 scripts/plan-edits.py H-red.md --step R` then `H-green.md --step
  H` on `c54b294f`: "applied 20 edit(s) of step R to 2 file(s)", "applied 3
  edit(s) of step H to 3 file(s)" (both worktrees).
- Section H alone: `cargo fmt --check` exit 0; `cargo clippy --locked
  --all-targets -- -D warnings` exit 0; `RUSTDOCFLAGS="-D warnings" cargo doc
  --locked --workspace --no-deps --document-private-items --all-features`
  exit 0; `cargo nextest run --locked --no-fail-fast`: "4087 tests run: 4073
  passed, 14 failed, 35 skipped"; checker (`sec-check.py H target/gate/H.log
  H`): `step-FAIL`, the failures being the 10 section-H rows that pin step O,
  G or S lines (stubs there), V's four rows homed at O, G and S, and
  `fj3_at48_r_empty_destroyed_rerun` (step G's line; not yet in `rows.md`):
  expected for a worktree without steps O, G and S.
- Integration: `cargo fmt --check` exit 0; clippy exit 0; `cargo nextest
  run --locked --no-fail-fast`: **"4087 tests run: 4087 passed, 35
  skipped"**; checker: "rows homed at or before H that fail: none", "other
  failing tests: none", "later rows failing: 0", "section H: 15 rows in the
  table, 15 ran", **`step-ok`** (the four new rows are not in `rows.md` yet:
  they ran and passed, as "other failing tests: none" shows). Rustdoc exit
  101 there, every error in step O's draft section of `lost_text.rs`
  (unescaped `<…>` in its `///` lines, lines 178 to 242), none in section H's.
- Section H's 19 rows on the integration worktree: "19 tests run: 19
  passed".
- Mutations (`H-src/mutate.py`, integration worktree, each an exact one-line
  find/replace, the named rows run against it): M2, M3, M4, M5, M7a, M7b,
  M8, M9, M11, M12, M13, M14, M15, M16, M17, M18, M19, M20, M21, M22, M24,
  M25, M26, M27, M28, M29, M1b, M10c, M33, M34, M35 each killed by the rows
  *Rows homed here* names; M1 and M10 not killed (equivalent, *Rows homed
  here*); M4 not killed by `fj3_compute_renumbered_shape` (equivalent there,
  killed by `fj3_at48_shortfall`); M28 not killed by `fj3_od_at48_reads_e_s`
  (OD's line also changes at e = 2), killed by `fj3_at48_older_epoch_once`.
- Measured facts the text relies on: the `Quorum`-based <path> draft printed
  "B and F" for RV's `multi(2,@0,@2)` (TRACE: "2 of {B, F}"); `could_change`
  on OM's 9,494 epochs with no change, 37 ms; `mr member N … --card N` exit
  0; `create` with a time `after()` and no `--delta-seconds`: "mr: a time
  after() needs its delta, and the header carries none: give
  `--delta-seconds S`"; N `signer@0 ms1@0 --held @0,@1,@2`: no AT48 line; OD's
  @0 plate: two strings, its first alone exit 1; HN's AT48 command with the
  hot seat in neither THEIR_SEEDS nor KIT_PLATES: exit 1, "mr: seat @2,
  letter J: no seed and no plate given: the hot seat is child 24/0 of seed
  B: …"; the r3 M-2 runs (*Deferred minors*).
- J3 plan review r2 fold (HK-tail I-1): H1's `h_path_words` and `h_parts`
  deleted and H3's `words` calling G2's `path_key_words`, measured on the r1
  fold's replay head `2dc2f49c` (`/scratch/code/shibboleth/mr-j3-r2-dev`):
  `4202 tests run: 4202 passed, 34 skipped`, fmt, clippy and rustdoc 0.
  M18 is restated on G2 (`path_key_words`' `multi` arm as `keys.join(" and ")`):
  nine rows fail, `fj3_compute_renumbered_shape` and `fj3_at48_shortfall`
  among them. The thresh leg fails under G's M26 (`k_rest` = k) and under
  the pre-fold H1 and H3 (`design/plan-fold-j3-parts/r2-fold/mut-results.txt`).
- `H-planowned.md`'s `part_h` on a copy of `c54b294f`'s `design/`
  (`H-src/check_planowned.py`): each anchor once; then
  `scripts/trace-quote-check.py` exit 0, "0 new, 194 allowlisted; 0 stale
  allowlist entries; 0 unparsed".
