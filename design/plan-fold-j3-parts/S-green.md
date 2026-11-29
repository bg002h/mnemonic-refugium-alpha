### Step 7: GREEN S, AT47, the successor command (letter S)

#### Items

- Build impact **(5)** (FOLLOWUPS `mr-fold-j3-build`, line (5)), its
  AT47 half (J1 Build impact (12), `chain::`'s successor command): AT47's
  <R>, the kind, the parent's fate, the letters (the A skip and condition
  (iii)), lines 1 to 10, part 1b, H-K's `--retire-child`, the room
  successor's <file> clause, the consent clause, the root line, the AT7
  and check-3 forms, the addendum-alone form (review r1 I-4), and AT17
  in place of everything after "next:" when the letters run short. Spec
  §5f *AT47, the successor command* (every bullet), §5d *The successor
  command* (parts 1 to 7; *Fresh letters*; *Changed seats and rounds*;
  *Keys and AT76*; *Source lines*), §5e item 8 (one backtick pair) and
  item 9 (the consent clause, "applied to AT47"), §5e part 1b and part 3's
  <map>; §7a's recipe command (row `fj3_recipe_hot_command` runs it).
  Line (5) closes at step H (its AT48 half); this step makes every row of
  line (5)'s AT47 half pass.
- Rows of other sections homed at S that print AT47's lines: V's
  `fj3_addendum_needs_base` and `fj3_retired_hot_warning`; G's
  `fj3_destroyed_at43`, `fj3_destroyed_root_signer_gone` and
  `fj3_addendum_alone_gone_seat` (their AT47 legs: "AT47 follows with
  <R> = @0", the addendum form).
- Deferred minors (under *Deferred minors*): `mr-fold-j3-spec-r1-deferred-minors`
  M-8's AT47 part; `mr-fold-j3-spec-asides` A2;
  `mr-fold-j3-spec-r3-deferred-minors` M-4's `hot`-line half.

#### What exists (at `c54b294f`; resolved by grep)

- `crates/mr-cli/src/lost_or_stolen/succ.rs`: the stub `at47` (V6), its
  body `let _ = (run, out);`. `triage.rs` :23 calls `succ::at47(run, &mut
  out)` after `gone::at46` and before `sweep::at48`.
- `crates/mr-cli/src/lost_or_stolen.rs`: `Run` :72 (`cards`, `strings`,
  `chain`, `plain`, `destroyed`, `held`, `root_letters`, `tip`, `network`,
  `at7`, `check3`, `analysis`); `Run::input` :105; `at7` :552 (the first
  `ChainError::TwoSuccessors`' text, unprefixed); `check3` :556 (any
  `ChainError::NewSeatsStart`).
- `crates/mr-codec/src/lost.rs` (step L): `Analysis::live_base` :212
  (`None` only for an addendum given without its base card),
  `live_cards` :216, `live_hot` :218, `replaced` :233 (AT47's <R>:
  `live_compromised` ∪ `at43_seats`); `CardAnalysis::root_made` :260;
  `SeedAnalysis::compromised` :352, `no_carrier_left` :370;
  `Analysis::live_letter` :761.
- `crates/mr-codec/src/chain_text.rs` (J1, J2): `at16_one` :353; `at76`
  :439; `HotClauseIn` :750 (its `retire_index`, "J3's AT47 sets" it,
  :748); `hot_flags` :777 (H-K with `retire_index` prints "`--hot-child
  <P>:<len> --retire-child <P>/<len>/I`"); `source_line` :795;
  `letters_csv` :1364; `seats_list` :1386 (private, used by S1);
  `at17_for` :1419; `ChainCmdHead` :1440; `SuccessorCmd` :1492;
  `successor_command` :1516 (parts 1, 1b, 2, 3, 4, 4a, 5, 6, 7 in one
  backtick pair); J2's `CONSENT_CLAUSE` :1566 (AT18's and AT21's, not
  AT47's: its words differ); `at18_hot_line` :1571 (H-R's line).
- `crates/mr-cli/src/create/chainrun.rs` (J2, private to `create`):
  `letters_named` :307, `round_on` :932, the `--no-other-addenda` test
  :1881 (an addendum whose `parent_set_id` is the live base card's set
  id). S3 carries its own copies of the first two (the same rules;
  `create`'s are private to `create`, and this step edits only its own
  stub and its own text sections).
- `crates/mr-codec/src/chain.rs`: `Chain::dup_of` :410, `next_seat` :456
  (the live chain's card seats are `0 … next_seat − 1`).
  `crates/mr-codec/src/header.rs` `ChildLength::words` :327.
  `crates/mr-codec/src/lost_text.rs`: steps V's section ends at `AT37_NONE`
  :174 (S2 appends after it; O, G, H and K append their own sections).

#### What to build

Three edit blocks over three files, none new. Every printed text is a
`lost_text` or `chain_text` item; `succ.rs` only chooses which prints,
with what.

**S1. `chain_text.rs`, section "fold J slice J3: AT47"** (appended after
J2's last item): `AT47_RUN_KEYS` and `AT47_RUN` (line 8's two prefixes),
`AT47_FILE_CLAUSE` (the room successor's <file> clause), `AT47_CONSENT_CLAUSE`
(AT47's own words: "that a card of this set was made with", "the
successor checks its shapes at its own tip"), `at47_command_line(&SuccessorCmd)`
(prefix by `c.replaced.is_empty()`, J2's `successor_command`, the <file>
clause when `c.room`, the consent clause; no closing period: the spec's
line ends at ")"), `at47_hot_line(h, j, p_seat, &HotClauseIn)` (line 7:
H-K, H-S, H-N word for word, each followed by J1's `source_line`, H-K
then its `--retire-child` sentence with `c.len`; H-R J2's
`at18_hot_line`), `at47_short_what(seats, new_parent, hot_child)` (AT17's <what>:
"seat @<i>" per seat, then "the hot seat's new parent seed", then "the hot
seat's new child" (J3 plan review r1 S I-1), joined by " and "), `at47_root_line(seats, letters, map, root_letters, hot_parent)`
(line 9: <list> by `seats_list`, <letters> joined as a list in seat
order, <map> comma-separated with `hot`, <rl> by `letters_csv`, then the
"; the hot seat's new parent <P'> …" clause when `hot_parent`).

**S2. `lost_text.rs`, section "step S: AT47's lines"**: `AT47_NEXT`
("next:"), `AT47_NO_PATH_CONVENTION` (line 2), `AT47_SIBLING_HINT` (line
2a, J3-PLAN-OPEN Q7), `at47_seat(i, letter)`
(line 3: "seat @<i>: " and AT16's one-letter form), `at47_new_parent(letter)`
(line 4), `AT47_LOAD` (line 5), `AT47_ROOT_LETTERS_HINT` (line 10; each
`\"` of the spec is a printed `"`), `AT47_CHECK3` (the check-3 form),
`at47_addendum_alone(d, parent_set_id)` (the addendum form).

**S3. `succ.rs`: `at47` and three private helpers**, replacing the
stub's whole body (and the file's `use` line: S3's block is the file
after its first doc line). `at47(run, out)`, in this order:

1. <R> = `run.analysis.replaced`. Empty: print nothing, return (§5f
   *When*: AT47 prints whenever <R> is not empty).
2. Print "next:". Then the first form that applies, each alone: `run.at7`
   → its text, unprefixed; `run.check3` → `AT47_CHECK3`;
   `analysis.live_base` `None` → the addendum line (<d> the positional
   card's digest, <parent set id> its link's `parent_set_id`, 16 hex);
   return after each.
3. The live base card `base`; `room` = it has no path convention (the
   kind); `h` = `analysis.live_hot`'s seat; `seats` = <R> but `@<h>`,
   ascending.
4. `p_seat` (`@<p>`): the lowest live chain seat `0 … next_seat − 1` but
   `@<h>` whose `live_letter` is the hot parent's letter. The clause:
   `@<h>` in <R> → H-S when `p_seat` is in <R>, H-K when `p_seat` is not;
   with no `p_seat` (the parent fills no seat), H-N when the parent's
   seed (`analysis.seeds`, by letter) is `compromised` (named plain by a
   letter item) or `no_carrier_left` (both carriers destroyed), else
   H-K; `@<h>` not in <R> → H-R on a room successor, else none.
5. Letters: `used` = every letter any card given, or any `--sibling`
   card (`run.siblings`, J3-PLAN-OPEN Q7), names (seat letters; each
   bundle entry's letter and child letter); `fresh` the others,
   ascending; `need` = `seats`' count, plus 1 under H-N, plus 1 when
   `@<h>` is in <R> (the successor's new hot child; J3 plan review r1 S I-1). `conditions`
   (the root line's (i) and (ii)) = `root` named (plain or
   `--destroyed`), every root-made seat of the live chain (the union of
   `CardAnalysis::root_made` over `live_cards`) in <R>, and <list> (the
   seats of `seats` that are root-made) not empty. `skip_a` =
   `conditions` and `fresh` without A has at least `need` letters
   (condition (iii)). The pool is `fresh`, without A when `skip_a`; each
   seat of `seats` in order takes the next pool letter; H-N's <P'> the
   one after them; H-S's <P'> is the letter `p_seat` took.
6. Fewer pool letters than `need` (a seat with no letter, H-N with no
   <P'>, or no letter left for the new hot child): AT17 (`at17_for` with
   `at47_short_what`, its `hot_child` the `@<h>`-in-<R> test, and `used`
   ascending), return.
7. Line 2 (room); line 2a (`AT47_SIBLING_HINT`) when line 3 or 4 prints
   and `run.siblings` is empty (J3-PLAN-OPEN Q7); line 3 per seat; line 4
   (H-N); line 5 when line 3 or 4 printed; line 6: AT76 per seat of `seats`, or on a room successor per
   live chain seat but `@<h>` (a kept seat's letter its `live_letter`),
   each at `seat_path(i, new_round)`, `new_round` = 1 + the highest round
   seat `i` has on any card given (`round_on`), else 0.
8. Line 7 when a clause applies: `HotClauseIn { clause, parent: <P>,
   new_parent: <P'> (or empty), len: the live hot entry's child length,
   parent_fills_seat: p_seat is some, path: the hot seat's path at its
   new round, retire_index: Some("I") for H-K only }`, `j` the live hot
   entry's index.
9. Line 8: `ChainCmdHead { card_strings: the live base card's strings
   as given, other_cards: every other card given, in the order given, a
   card given again (`Chain::dup_of`) left out, no_other_addenda: none of
   them an addendum whose `parent_set_id` is the live base card's set id,
   network, root_letters: the run's `--root-letters` }`, `room`, no part
   3, part 4 `seats`, no part 4a, part 5 the clause.
10. Line 9 when `conditions` and `skip_a`: `at47_root_line` over <list>,
    the letters <list> took, <map> (each live chain seat: `hot` at `@<h>`,
    else the letter it took or its `live_letter`), `--root-letters`, and
    `hot_parent` = <P'> when `p_seat` is in <list>.
11. Line 10 when the run was not given `--root-letters`.

Helpers: `letters_named(card)` (as `create`'s), `round_on(card, i,
network)` (as `create`'s: the rounds field on a card with the path
convention; on one without, `r` from a path `m/270028'/<coin>'/(32·r +
i)'`, else none), `new_round(cards, i, network)`, `seat_path(i, round,
network)` (`m/270028'/<coin>'/(32·r + i)'`, as `plates::show_path` prints
`card::convention_path`).

Edge cases decided here (each a *Decision* below): the forms' order
(S-D3); the parent's fate for a parent filling no seat (S-D2); <chain
flags> over copies (S-D4); rounds and paths (S-D5); the letters' "names"
(S-D6); line 6 on a room successor (S-D7); H-R's condition (S-D8). Every
seat AT47 prints is a card seat: it reads only `Analysis`'s card seats
and the cards' seat letters, never `member_key_sets` (FOLLOWUPS
`mr-fold-j3-cross-verb-local-seat-audit`'s rule does not reach it).

#### Rows homed here

Each mutation is one change of this step's code (`succ.rs` S3, or
S1); "ran" means this section's author ran it on the assembled S
(`mutate.py`, *Machine checks*) and the rows named failed (counted only
among rows passing at S without it).

| Row | What makes it pass | The one-line mutation it kills |
|---|---|---|
| `fj3_at47_text_carry_over` | S3 steps 1 to 11 on N; S1 `at47_command_line`, `AT47_CONSENT_CLAUSE`; S2 | the consent clause J2's `CONSENT_CLAUSE` (ran, M29: also killed by 9 other rows); its AT46 leg pins V's frame order (step O prints AT46) |
| `fj3_at47_runs_carry_over` | the printed command runs (part 4, part 1, `--network`) | <R> read as `at43_seats` (ran, M2) |
| `fj3_at47_hk_text` | H-K: `at47_hot_line`'s `Kept` arm, `retire_index` `Some("I")` | `retire_index: None` (ran, M21); the hot path at round 0 (ran, M37); `@<h>` kept in part 4 (ran, M36) |
| `fj3_at47_hk_runs` | H-K's command runs with `--retire-child …` left out | M21, M36, M40 (ran) |
| `fj3_at47_hs_text` | H-S: `p_seat` in <R>; <P'> the letter `@<p>` took | the H-S test never true (ran, M5); <P'> the pool's last letter (ran, M42) |
| `fj3_at47_hs_runs` | H-S's command runs | M5, M42 (ran) |
| `fj3_at47_hn_text` | H-N: line 4, line 5, no AT76; `at47_hot_line`'s `NewParent` arm; its AT40 leg is step O's | (its AT40 leg fails at S: counted on `fj3_at47_hn_runs`) |
| `fj3_at47_hn_runs` | H-N's command runs | the seatless fate by `no_carrier_left` only (ran, M7); <P'> one letter late (ran, M24) |
| `fj3_at47_root_line` | conditions (i) to (iii), the A skip, line 9, no line 10 | line 10 always (ran, M13) |
| `fj3_at47_root_line_runs` | both of the root line's forms run | M2 (ran) |
| `fj3_at47_part1b_without_root` | part 1b with no `root`; no skip, no line 9 or 10 | M13, M25 (A always skipped) (ran) |
| `fj3_at47_room_successor` | line 2, line 6 over every live seat, part 2/6, the <file> clause | no line 2 (ran, M14); line 6 only per <R> (ran, M15); no <file> clause (ran, M30); a kept seat's AT76 without its letter (ran, M35) |
| `fj3_at47_letters_short` | AT17 in place of everything after "next:" | M2 (ran) |
| `fj3_at47_at7_form` | the AT7 form | `run.at7` never read (ran, M3) |
| `fj3_at47_check3_form` | the check-3 form | `run.check3` never read (ran, M4) |
| `fj3_recipe_hot_command` | §7a's command, run: the H-K form | M21, M29, M36, M37, M40 (ran) |
| `fj3_at47_r_sources` (new) | <R> = AT41's ∪ AT43's | <R> read as `live_compromised` (ran, M1) or `at43_seats` (ran, M2) |
| `fj3_at47_fate_triggers` (new) | each fate trigger; H-K with a seatless parent; no AT47 for `--destroyed hot` | seatless fate by `compromised` only (ran, M6); `parent_fills_seat: true` (ran, M22); M5; line 5 not after line 4 alone (ran, M16); `if a.replaced.is_empty()` dropped (ran, M41) |
| `fj3_at47_root_line_conditions` (new) | (ii) failing, (iii) failing, (i) failing with (ii) holding, <map>'s kept seats | `skip_a = conditions` (ran, M9); (ii) dropped (ran, M10); (i) dropped (ran, M11); line 9 without (iii) (ran, M12); <map> without kept seats' letters (ran, M32) |
| `fj3_at47_chain_flags` (new) | <card strings> the live base card's; <chain flags> in order, copies once; `--no-other-addenda` | `run.strings[0]` (ran, M18); others by `c != 0` (ran, M19); `--no-other-addenda` always (ran, M20); copies printed (ran, M38) |
| `fj3_at47_hk_runs_retire_child` (new) | H-K's command run with I filled | M21 (ran) |
| `fj3_at47_letters_short_new_parent` (new) | AT17's <what> for H-N; bundle letters counted | bundle letters dropped (ran, M26); the short test without H-N (ran, M27); <what> without "the hot seat's new parent seed" (ran, M28); <what> without "the hot seat's new child" (ran in the r1 fold) |
| `fj3_at47_letters_short_hot_child` (new, J3 plan review r1 S I-1) | `need` counts the new hot child when `@<h>` is in <R>; AT17's <what> | `need` without it; <what> without "the hot seat's new child" (each ran in the r1 fold) |
| `fj3_at47_addendum_form` (new) | the addendum form; <R> empty → no AT47 | the addendum line not printed (ran, M34); M41 |
| `fj3_at47_root_line_hot_parent` (new) | line 9's hot clause, <map>'s `hot`; both forms run | `hot_parent = None` (ran, M33); `hot` dropped from <map> (ran, M39) |
| `fj3_at47_sibling_letter` (new, J3-PLAN-OPEN Q7) | S3's letter set over `run.siblings` | `used` from the chain's cards alone (`.chain(run.siblings.iter())` removed): letter A, and `create` refuses the printed command with AT15 (ran in the answers' fold: only this row fails) |
| `fj3_at47_sibling_hint` (new, J3-PLAN-OPEN Q7) | S3's line 2a, S2's text | line 2a's condition `true` (printed with `--sibling` and on HN `hot`), or never, or after line 5; `s_is_at47_line` without line 2a's start (each ran in the answers' fold; the last three also fail the eleven AT47 block rows) |
| V's `fj3_retired_hot_warning` | H-K's <j> from the live hot entry | <j> = 0 (ran, M23) |
| V's `fj3_addendum_needs_base` | the addendum form (its last legs) | M34 (not measurable at S: its AT41 leg, step O's, fails first) |

G's `fj3_destroyed_at43`, `fj3_destroyed_root_signer_gone` and
`fj3_addendum_alone_gone_seat` are not in this section's worktree; their
AT47 legs ("AT47 follows with <R> = @0"; the addendum form) are the same
paths as `fj3_at47_r_sources`' AT43 leg and `fj3_at47_addendum_form`.
Not killed: M8 (H-R never printed): no fixture has a hot seat on a card
without the path convention (*Not covered*).

#### The edits of step 7 (letter S)

#### Edit S1: `crates/mr-codec/src/chain_text.rs` (append)

````rust

// ---- fold J slice J3: AT47 ----
// Spec §5f *AT47, the successor command* (`design/SPEC_refugium_mr1.md`):
// the parts of AT47's lines 7 to 9 that compose with J2's successor command
// ([`successor_command`], [`hot_flags`], [`source_line`]). No "mr: " and no
// "warning: " prefix; `KEY`, `WORD1`, `I`, `<fp>`, `FP`, `<file>` and "…"
// print as written.

/// AT47's line 8 prefix when part 4 printed (spec §5f *AT47*, line 8).
pub const AT47_RUN_KEYS: &str = "then run this, KEY each seat's key exported as above and WORD1 its new seed's first word (a seed you hold may also go in `--seeds`): ";

/// AT47's line 8 prefix when part 4 did not print (spec §5f *AT47*, line
/// 8).
pub const AT47_RUN: &str = "then run this: ";

/// AT47's room successor `<file>` clause (spec §5f *AT47*, line 8; review
/// r8 I-2 (4)), with its leading comma.
pub const AT47_FILE_CLAUSE: &str = ", <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats); a room successor takes every shape from <file>, and one left out is dropped";

/// AT47's consent clause (spec §5f *AT47*, line 8; J2-OPEN-R3 Q1 option D
/// applied to AT47), with its leading space. It differs from J2's
/// [`CONSENT_CLAUSE`]: no refused run, and the successor checks its shapes
/// at its own tip.
pub const AT47_CONSENT_CLAUSE: &str = " (… also takes every consent flag, such as `--hot-cold-seed`, that a card of this set was made with, as its kit notes list them; the successor checks its shapes at its own tip, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)";

/// AT47's line 8 (spec §5f *AT47*, line 8; *The command's parts in
/// AT47*): [`AT47_RUN_KEYS`] when part 4 prints (`c.replaced` not empty),
/// else [`AT47_RUN`]; the command ([`successor_command`], one backtick
/// pair, §5e item 8); on a room successor [`AT47_FILE_CLAUSE`]; then
/// [`AT47_CONSENT_CLAUSE`] on every form.
pub fn at47_command_line(c: &SuccessorCmd) -> String {
    let prefix = if c.replaced.is_empty() {
        AT47_RUN
    } else {
        AT47_RUN_KEYS
    };
    let file = if c.room { AT47_FILE_CLAUSE } else { "" };
    format!(
        "{prefix}{}{file}{AT47_CONSENT_CLAUSE}",
        successor_command(c)
    )
}

/// AT47's line 7, the hot line (spec §5f *AT47*, line 7): `h` the hot seat,
/// `j` the live hot entry's index, `p_seat` `@<p>` (read by H-S only), `c`
/// the clause's input (H-K's `retire_index` `Some("I")`). H-R prints §5e's
/// AT18 hot line ([`at18_hot_line`]).
pub fn at47_hot_line(h: u8, j: u32, p_seat: Option<u8>, c: &HotClauseIn) -> String {
    let p = c.parent;
    let q = &c.new_parent;
    let src = source_line(c);
    match c.clause {
        HotClause::Kept => format!(
            "seat @{h} is the hot seat: the successor takes the next hot child of {p}, above index {j}, the stolen child's, {src}; `--retire-child {p}/{}/I` below names one other child of {p}, I its index: give it once for each other child your kit notes list on the stolen device's line and on the line of each device or backup synced with it, and leave it out when they list none",
            c.len
        ),
        HotClause::SeatReplaced => {
            let ps = p_seat.map_or_else(String::new, |s| s.to_string());
            format!(
                "seat @{h} is the hot seat and its parent {p} (seat @{ps}) is replaced: the successor takes a first hot child of {q}, seat @{ps}'s new seed, never another child of {p}, {src}"
            )
        }
        HotClause::NewParent => format!(
            "seat @{h} is the hot seat and its parent {p}, which fills no seat, is replaced: the successor takes a first hot child of the new parent seed {q}, never another child of {p}, {src}"
        ),
        HotClause::Room => at18_hot_line(h, j, c),
    }
}

/// AT47's AT17 \<what\> (spec §5f *AT47*, Letters): "seat @\<i\>" for each
/// seat of `seats` (the seats the letters step could not give a letter, in
/// seat order), then "the hot seat's new parent seed" when `new_parent`
/// (H-N's \<P'\> got none), then "the hot seat's new child" when
/// `hot_child` (`@<h>` in \<R\> and no letter left for the successor's new
/// hot child; J3 plan review r1 S I-1), joined by " and ".
pub fn at47_short_what(seats: &[u8], new_parent: bool, hot_child: bool) -> String {
    seats
        .iter()
        .map(|i| format!("seat @{i}"))
        .chain(new_parent.then(|| "the hot seat's new parent seed".to_owned()))
        .chain(hot_child.then(|| "the hot seat's new child".to_owned()))
        .collect::<Vec<_>>()
        .join(" and ")
}

/// AT47's line 9, the root line (spec §5f *AT47*, *The root line*; review
/// r8 N-2): `seats` \<list\> (ascending), `letters` the letters the step
/// gave them (in seat order), `map` §5e's part 3 \<map\> (`None` for
/// `hot`), `root_letters` part 1b's \<rl\> (any order), `hot_parent`
/// `Some(<P'>)` when `@<p>` is in \<list\>.
pub fn at47_root_line(
    seats: &[u8],
    letters: &[u8],
    map: &[Option<u8>],
    root_letters: &[u8],
    hot_parent: Option<u8>,
) -> String {
    let list = seats_list(seats);
    let ls: Vec<char> = letters.iter().map(|&l| letter_char(l)).collect();
    let items: Vec<String> = map
        .iter()
        .map(|x| x.map_or_else(|| "hot".to_owned(), |l| letter_char(l).to_string()))
        .collect();
    let tail = hot_parent.map_or_else(String::new, |q| {
        format!(
            "; the hot seat's new parent {} is then the new root's child: `create` derives it; give no seed and no records for it",
            letter_char(q)
        )
    });
    format!(
        "Or, to give seats {list} a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters {}, and run the same command with `--root - --root-first-card --seat-map {}` added after `--root-letters {}` (and after `--room 16` when the command has it), KEY and WORD1 of seats {list} then from the new root's children{tail}",
        crate::seeds::and_list(&ls),
        items.join(","),
        letters_csv(root_letters)
    )
}
````

#### Edit S2: `crates/mr-codec/src/lost_text.rs` (append)

````rust

// ---- step S: AT47's lines (spec §5f *AT47, the successor command*) ----

/// §5f *AT47*, line 1.
pub const AT47_NEXT: &str = "next:";

/// §5f *AT47*, line 2: a live base card without the path convention.
pub const AT47_NO_PATH_CONVENTION: &str =
    "this card has no path convention: its successor is a full move, every seat at a new round";

/// §5f *AT47*, line 2a: line 3 or 4 prints and the run was given no
/// `--sibling` (J3-PLAN-OPEN Q7, C+; its mr1 and md1 clauses: J3 plan review
/// r1 `front` I-1).
pub const AT47_SIBLING_HINT: &str = "these letters leave out only what the cards given to this run name: if you have another mr1 card on these origin paths (one the command below takes as `--sibling`), run this again with each such mr1 card as `--sibling` before you make any seed; an md1 card names no letter: give it to the command below only";

/// §5f *AT47*, line 3: seat `i` of \<R\> but `@<h>`, its new `letter`
/// (AT16's one-letter form, §5d).
pub fn at47_seat(i: u8, letter: u8) -> String {
    format!("seat @{i}: {}", crate::chain_text::at16_one(letter))
}

/// §5f *AT47*, line 4 (H-N): the new parent seed's `letter` \<P'\>.
pub fn at47_new_parent(letter: u8) -> String {
    format!(
        "the hot seat's new parent seed, which fills no seat: {}; list it in your creator role",
        crate::chain_text::at16_one(letter)
    )
}

/// §5f *AT47*, line 5: when line 3 or 4 printed.
pub const AT47_LOAD: &str = "load each new seed's words on a clean signer (never one that was at the scene); `mr` never derives a cold seat's key from words";

/// §5f *AT47*, line 10: when the run was not given `--root-letters`
/// (FOLLOWUPS `mr-fold-j2-spec-r3-deferred-minors`, its design concern).
pub const AT47_ROOT_LETTERS_HINT: &str = "if a root made any seed of this set, add `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) after `--no-other-addenda` or the last `--card`: `create` then prints the root's move check, which runs before the card is engraved";

/// §5f *AT47*, *When no command can be printed*: chain-wide check 3 warned
/// at step 6 (FOLLOWUPS `mr-fold-j3-spec-carried`).
pub const AT47_CHECK3: &str = "this chain fails a chain-wide check (above): no successor can absorb it; start a new seed set, giving every card of this set as `--sibling`: see `mr procedure a-new-set-when-letters-run-out`";

/// §5f *AT47*, *When no command can be printed*: the positional card `d`
/// is an addendum of set `parent_set_id` whose base card is not given
/// (J3-OPEN Q6; review r1 I-4).
pub fn at47_addendum_alone(d: &str, parent_set_id: &str) -> String {
    format!(
        "card {d} is an addendum of set {parent_set_id}: a successor replaces its base card's seats too: give the base card and every other card of this set with `--card`, and run again for the successor's command"
    )
}
````

#### Edit S3: `crates/mr-cli/src/lost_or_stolen/succ.rs` (replace)

````rust
use super::{Out, Run};

/// Step S: AT47 (spec §5f *AT47, the successor command*).
pub(crate) fn at47(run: &Run, out: &mut Out) {
    let _ = (run, out);
}
````

````rust
use std::collections::{BTreeMap, BTreeSet};

use mr_codec::Network;
use mr_codec::card::Card;
use mr_codec::chain_text::{self, ChainCmdHead, HotClause, HotClauseIn, SuccessorCmd};
use mr_codec::header::{AccountSeed, BundleEntry, CardLink, letter_char};
use mr_codec::lost::Item;
use mr_codec::lost_text;

use super::{Out, Run};

/// Step S: AT47 (spec §5f *AT47, the successor command*). Nothing when
/// \<R\> (`Analysis::replaced`) is empty; else "next:", then the first
/// form that applies: AT7's text (step 6 warned AT7); chain-wide check 3's
/// line; the addendum line (the positional card is an addendum whose base
/// card is not given); AT17 (the letters step is short); else lines 2 to
/// 10, each when its condition holds.
pub(crate) fn at47(run: &Run, out: &mut Out) {
    let a = &run.analysis;
    if a.replaced.is_empty() {
        return;
    }
    out.push(lost_text::AT47_NEXT);
    if let Some(t) = &run.at7 {
        out.push(t.clone());
        return;
    }
    if run.check3 {
        out.push(lost_text::AT47_CHECK3);
        return;
    }
    let Some(base) = a.live_base else {
        // `Analysis::live_base` is `None` only for an addendum given
        // without its base card (step L).
        if let Some(CardLink::Addendum { parent_set_id, .. }) = run.cards[0].header.link {
            out.push(lost_text::at47_addendum_alone(
                &run.cards[0].digest().to_hex(),
                &bitcoin::hex::DisplayHex::to_lower_hex_string(&parent_set_id[..]),
            ));
        }
        return;
    };
    let input = run.input();
    let cards = &run.cards;
    let live = &cards[base];
    let next_seat = run.chain.next_seat();
    let letter_at = |i: u8| a.live_letter(&input, i);
    // The kind (spec §5f *AT47*, the kind; §5d).
    let room = !live.header.path_convention;
    // <R> but `@<h>`, ascending.
    let hot = a.live_hot;
    let h = hot.map(|x| x.seat);
    let seats: Vec<u8> = a
        .replaced
        .iter()
        .copied()
        .filter(|&i| Some(i) != h)
        .collect();
    // The hot clause and the parent's fate (spec §5f *AT47*, the parent's
    // fate; §5d part 5): `@<p>` the lowest live chain seat but `@<h>` with
    // the parent's letter.
    let p_seat = hot.and_then(|x| {
        (0..next_seat).find(|&i| Some(i) != h && letter_at(i) == Some(x.entry.parent))
    });
    let clause: Option<HotClause> = hot.and_then(|x| {
        if a.replaced.contains(&x.seat) {
            Some(match p_seat {
                Some(p) if a.replaced.contains(&p) => HotClause::SeatReplaced,
                Some(_) => HotClause::Kept,
                None => {
                    let gone = a
                        .seeds
                        .iter()
                        .find(|s| s.key.letter == x.entry.parent)
                        .is_some_and(|s| s.compromised || s.no_carrier_left);
                    if gone {
                        HotClause::NewParent
                    } else {
                        HotClause::Kept
                    }
                }
            })
        } else if room {
            Some(HotClause::Room)
        } else {
            None
        }
    });
    let new_parent = clause == Some(HotClause::NewParent);
    // Letters (spec §5f *AT47*, Letters): the free letters, then the A skip
    // when the root line's conditions (i) and (ii) hold and B … P give
    // every letter the step needs (condition (iii)).
    let used: BTreeSet<u8> = cards
        .iter()
        .chain(run.siblings.iter())
        .flat_map(letters_named)
        .collect();
    let fresh: Vec<u8> = (0..16u8).filter(|l| !used.contains(l)).collect();
    // The successor's new hot child needs a fresh letter too when `@<h>` is
    // in <R> (J3 plan review r1 S I-1; §5d *Fresh letters*).
    let hot_replaced = h.is_some_and(|h| a.replaced.contains(&h));
    let need = seats.len() + usize::from(new_parent) + usize::from(hot_replaced);
    let root_named = run.plain.contains(&Item::Root) || run.destroyed.contains(&Item::Root);
    let root_made: BTreeSet<u8> = a
        .live_cards
        .iter()
        .flat_map(|&c| a.cards[c].root_made.iter().copied())
        .collect();
    let list: Vec<u8> = seats
        .iter()
        .copied()
        .filter(|i| root_made.contains(i))
        .collect();
    let conditions = root_named && root_made.is_subset(&a.replaced) && !list.is_empty();
    let skip_a = conditions && fresh.iter().filter(|&&l| l != 0).count() >= need;
    let pool: Vec<u8> = fresh
        .iter()
        .copied()
        .filter(|&l| !skip_a || l != 0)
        .collect();
    let took: BTreeMap<u8, u8> = seats.iter().copied().zip(pool.iter().copied()).collect();
    let short: Vec<u8> = seats.iter().copied().skip(pool.len()).collect();
    let p_new: Option<u8> = match clause {
        Some(HotClause::NewParent) => pool.get(seats.len()).copied(),
        Some(HotClause::SeatReplaced) => p_seat.and_then(|p| took.get(&p).copied()),
        _ => None,
    };
    if pool.len() < need {
        let used: Vec<u8> = used.into_iter().collect();
        out.push(chain_text::at17_for(
            &chain_text::at47_short_what(&short, new_parent && p_new.is_none(), hot_replaced),
            &used,
        ));
        return;
    }
    // Line 2.
    if room {
        out.push(lost_text::AT47_NO_PATH_CONVENTION);
    }
    // Line 2a (J3-PLAN-OPEN Q7, C+): line 3 or 4 prints and no `--sibling`
    // was given.
    if (!seats.is_empty() || new_parent) && run.siblings.is_empty() {
        out.push(lost_text::AT47_SIBLING_HINT);
    }
    // Lines 3 to 5.
    for &i in &seats {
        out.push(lost_text::at47_seat(i, took[&i]));
    }
    if let (true, Some(q)) = (new_parent, p_new) {
        out.push(lost_text::at47_new_parent(q));
    }
    if !seats.is_empty() || new_parent {
        out.push(lost_text::AT47_LOAD);
    }
    // Line 6: AT76, at each seat's round over the cards given.
    let path = |i: u8| seat_path(i, new_round(cards, i, run.network), run.network);
    let exports: Vec<u8> = if room {
        (0..next_seat).filter(|&i| Some(i) != h).collect()
    } else {
        seats.clone()
    };
    for i in exports {
        let l = took.get(&i).copied().or_else(|| letter_at(i));
        out.push(chain_text::at76(i, l, &path(i)));
    }
    // Line 7, the hot line, and part 5's input.
    let hot_in = match (hot, clause) {
        (Some(x), Some(c)) => {
            let hc = HotClauseIn {
                clause: c,
                parent: letter_char(x.entry.parent),
                new_parent: p_new.map_or_else(String::new, |q| letter_char(q).to_string()),
                len: x.entry.length.words(),
                parent_fills_seat: p_seat.is_some(),
                path: path(x.seat),
                retire_index: (c == HotClause::Kept).then(|| "I".to_owned()),
            };
            out.push(chain_text::at47_hot_line(
                x.seat,
                x.entry.index,
                p_seat,
                &hc,
            ));
            Some((x.seat, hc))
        }
        _ => None,
    };
    // Line 8, the command: <card strings> the live base card's; <chain
    // flags> every other card given (a copy of a card given once, at its
    // first copy), in the order given; part 1b the run's `--root-letters`.
    let others: Vec<usize> = (0..cards.len())
        .filter(|&c| c != base && run.chain.dup_of(c).is_none())
        .collect();
    let base_set = *live.set_id().as_bytes();
    let head = ChainCmdHead {
        card_strings: run.strings[base].clone(),
        other_cards: others.iter().map(|&c| run.strings[c].clone()).collect(),
        no_other_addenda: !others.iter().any(|&c| {
            matches!(cards[c].header.link, Some(CardLink::Addendum { parent_set_id, .. }) if parent_set_id == base_set)
        }),
        network: run.network,
        root_letters: run
            .root_letters
            .as_ref()
            .map(|l| l.iter().copied().collect()),
    };
    out.push(chain_text::at47_command_line(&SuccessorCmd {
        head,
        room,
        new_root_map: None,
        replaced: seats.clone(),
        added: Vec::new(),
        hot: hot_in,
    }));
    // Line 9, the root line: conditions (i) and (ii), and (iii) the letters
    // step gave its letters without A.
    if conditions && skip_a {
        let letters: Vec<u8> = list.iter().map(|i| took[i]).collect();
        let map: Vec<Option<u8>> = (0..next_seat)
            .map(|i| {
                if Some(i) == h {
                    None
                } else {
                    took.get(&i).copied().or_else(|| letter_at(i))
                }
            })
            .collect();
        let rl: Vec<u8> = run
            .root_letters
            .as_ref()
            .map(|l| l.iter().copied().collect())
            .unwrap_or_default();
        let hot_parent = p_seat.filter(|p| list.contains(p)).and(p_new);
        out.push(chain_text::at47_root_line(
            &list, &letters, &map, &rl, hot_parent,
        ));
    }
    // Line 10.
    if run.root_letters.is_none() {
        out.push(lost_text::AT47_ROOT_LETTERS_HINT);
    }
}

/// The letters `card` names (spec §5d *Fresh letters*: in a seat map or a
/// bundle-list entry): its seat map's, and each bundle entry's (an account
/// entry's letter; a child entry's parent letter and child letter).
fn letters_named(card: &Card) -> BTreeSet<u8> {
    let mut out: BTreeSet<u8> = card.seat_letters.iter().copied().collect();
    for e in card.header.bundle.iter().flatten() {
        if let BundleEntry::Account {
            seed: AccountSeed::Letter { letter, child },
            ..
        } = e
        {
            out.insert(*letter);
            if let Some(c) = child {
                out.insert(c.child_letter);
            }
        }
    }
    out
}

/// Seat `i`'s round on `card` (spec §5d *Changed seats and rounds*, as
/// `create`'s `chainrun::round_on` reads it): on a card with the path
/// convention, its rounds field's entry (0 when absent) for a seat the
/// card has; on a card without it, `r` when the seat's origin path is
/// `m/270028'/<coin>'/(32·r + i)'`, and none at any other path.
fn round_on(card: &Card, i: u8, network: Network) -> Option<u32> {
    if usize::from(i) >= card.seat_letters.len() {
        return None;
    }
    if card.header.path_convention {
        return Some(
            card.header
                .rounds
                .iter()
                .flatten()
                .find(|e| e.seat == i)
                .map_or(0, |e| e.round),
        );
    }
    let path = card.card_seats().paths.get(usize::from(i))?;
    let [purpose, coin, last] = path.components.as_slice() else {
        return None;
    };
    if !(purpose.hardened && coin.hardened && last.hardened)
        || purpose.value != mr_codec::layout::PURPOSE_NUMBER
        || coin.value != network.coin_type()
    {
        return None;
    }
    let n = last.value;
    let i = u32::from(i);
    (n >= i && (n - i) % 32 == 0).then(|| (n - i) / 32)
}

/// Seat `i`'s round on the successor (spec §5d *Changed seats and
/// rounds*): 1 + the highest round it has on any card given, else 0.
fn new_round(cards: &[Card], i: u8, network: Network) -> u32 {
    cards
        .iter()
        .filter_map(|c| round_on(c, i, network))
        .max()
        .map_or(0, |r| r + 1)
}

/// Seat `i`'s path at `round`, printed filled: `m/270028'/<coin>'/(32·r +
/// i)'` (spec §3; §5d *Keys and AT76*), as `plates::show_path` prints
/// `card::convention_path(i, round, network)`.
fn seat_path(i: u8, round: u32, network: Network) -> String {
    format!(
        "m/{}'/{}'/{}'",
        mr_codec::layout::PURPOSE_NUMBER,
        network.coin_type(),
        32 * u64::from(round) + u64::from(i)
    )
}
````

#### Step 7's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step S
```

Expected: `plan-edits: applied 3 edit(s) of step S to 3 file(s)`. Then run:

```sh
cargo build --locked --all-targets > target/gate/S-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/S-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/S-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/S-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/S.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/S.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
<the plan's step checker, step S, over target/gate/S.log>
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`, `nextest exit 100` (rows homed after S fail),
`trace-quote exit 0`, and the checker's last line `step-ok`. The lead
fills the assembled counts. Measured by this section's author on
`c54b294f` + `part_s` + R600 to R624 + E601, E602 + S1 to S3 (steps O,
G, H, K and P absent): see *Machine checks*; there `step-FAIL` is
expected for exactly the rows whose earlier legs need steps O and G
(listed there), and every row of this section passes its own legs. Any
`step-FAIL` in the assembled plan: fix this step's code; a failure this
step's text does not explain: stop and ask. Then:

```sh
git add -A crates
git status --short | grep -vE '^(A|M|D)  crates/'; echo "unexpected: $?"
git commit -m "GREEN S: fold J slice J3, AT47, the successor command" -m "Plan design/PLAN_build_fold-j3.md step 7. $(grep -E '^ +Summary' target/gate/S.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).

#### Stop questions

- S1's or S2's append lands after another step's section: expected
  (O, G, H and K append to `lost_text.rs` too; the order of sections
  does not matter). S3's FIND (the stub, from `use super::{Out, Run};`
  to its closing brace) does not apply: an earlier step changed
  `succ.rs`; stop and ask, never edit the stub by hand.
- A compile error naming `mr_codec::lost::Analysis`'s `replaced`,
  `live_base`, `live_cards`, `live_hot`, `seeds`, `cards[c].root_made`,
  `live_letter`, `SeedAnalysis::{compromised, no_carrier_left}`, or
  `lost::Hot`'s `seat`/`entry`: step L's API changed; stop and ask.
- A compile error naming `chain_text::{ChainCmdHead, SuccessorCmd,
  HotClause, HotClauseIn, successor_command, source_line, at18_hot_line,
  at16_one, at17_for, at76, letters_csv, seats_list}`: J2's composer
  changed; stop and ask (this step edits none of J2's items).
- A row of this section fails with a text other than its literal: do
  not edit the row or a text; stop and ask.
- `fj3_at47_hk_runs_retire_child` fails with a child other than 24/2:
  `create`'s child search moved (J1's); stop and ask.
- A row homed after S passes at S: report it, do not stop.

#### Decisions

- **S-D1.** Decided: <R> is step L's `Analysis::replaced` (AT41's seats
  and AT43's, each once), and every line and part that §5f gives "per
  seat of <R> but `@<h>`" reads it without `@<h>` (`@<h>` the live
  chain's hot seat, `Analysis::live_hot`). Rows `fj3_at47_r_sources`,
  `fj3_at47_hk_text`.
- **S-D2.** Decided: the parent's fate for a parent that fills no seat
  reads its seed's `compromised` (a plain letter item names it) or
  `no_carrier_left` (`ms1@<P>` and `signer@<P>` both destroyed, and not
  held), as §5f's two triggers; `@<p>` for a parent that fills a seat is
  the lowest live chain seat but `@<h>` whose live letter is <P> (as J2's
  `Step7::read`). Consequence: `--destroyed hot` alone, and one destroyed
  carrier of a seatless parent, leave the fate *kept* and put no `@<h>`
  in <R> (no AT47). Row `fj3_at47_fate_triggers`.
- **S-D3.** Decided: after "next:", the forms in the order §5f gives
  them, each alone: AT7's (step 6 warned AT7), chain-wide check 3's, the
  addendum form (`Analysis::live_base` is `None`), then AT17 when the
  letters run short; every form only when <R> is not empty (§5f *When*).
  Consequence: a run with both AT7 and check 3 prints AT7's text (no
  fixture; *Not covered*). Rows `fj3_at47_at7_form`,
  `fj3_at47_check3_form`, `fj3_at47_addendum_form`,
  `fj3_at47_letters_short`.
- **S-D4.** Decided: <chain flags>' cards are every card given but the
  live base card, in the order given, a card given again
  (`Chain::dup_of`) once, at its first copy (a copy is the same card,
  not another one, J1 plan review r2 s1-3 I-1); `--no-other-addenda`
  prints when none of them is an addendum whose `parent_set_id` is the
  live base card's set id (J2's `Step7::read` test). Row
  `fj3_at47_chain_flags`.
- **S-D5.** Decided: each seat's round on the successor is 1 + the
  highest round it has on any card given, retired cards included, else 0
  (§5d *Changed seats and rounds*), read as `create`'s `round_on` reads
  it; paths print `m/270028'/<coin>'/(32·r + i)'` (every v0.1 card
  carries purpose number 270028). Rows `fj3_at47_text_carry_over` (34'),
  `fj3_at47_room_successor` (round 0 on an `upgrade` card).
- **S-D6.** Decided: "no card given to this run names" a letter reads
  every card given, retired cards and copies included: its seat letters
  and each bundle entry's letter and child letter (`create`'s
  `letters_named`), and each `--sibling` card's the same way
  (J3-PLAN-OPEN Q7, option C+; S-Q1 below). Rows
  `fj3_at47_letters_short_new_parent` (E is named only by HS's bundle
  entry), `fj3_at47_root_line_conditions`.
- **S-D7.** Decided: line 6 on a room successor lists each live chain
  seat `0 … next_seat − 1` but `@<h>`, a kept seat with its live chain
  letter; <map> of the root line covers the same seats, `hot` at `@<h>`.
  Rows `fj3_at47_room_successor`, `fj3_at47_root_line_hot_parent`.
- **S-D8.** Decided: H-R prints on a room successor whenever `@<h>` is
  not in <R> (§3 rule 5: every card seat is used by a shape, so "whose
  shapes use `@<h>`" always holds on the live base card). No fixture has
  a hot seat on a card without the path convention (*Not covered*).
- **S-D9.** Decided: H-K's hot line reads <j> and <len> from the live
  chain's hot entry (`Analysis::live_hot`), never the positional card's
  (§5d *Inputs*: the predecessor's hot entry). Row
  `fj3_retired_hot_warning` (HN1's index 1).
- **S-D10.** Decided: the printed command parts (line 7's hot lines, line
  8 and line 9) are `chain_text` items beside J2's composer; the plain
  lines are `lost_text` items. AT47 adds no part to J2's items:
  `HotClauseIn::retire_index` (J1's) carries H-K's `--retire-child`, and
  no J1 or J2 text changes.

#### Candidate J3-PLAN-OPEN questions (decided)

- **S-Q1, decided** (J3-PLAN-OPEN Q7, option C+; §3.2): AT47's letters
  are fresh of every card given to the run, the `--sibling` cards
  included (`succ.rs`'s `used` chains `run.siblings`, S3), and AT47's
  line 2a ("these letters leave out only what the cards given to this
  run name: … give it to the command below only", `lost_text::AT47_SIBLING_HINT`,
  S2) prints right after line 2's place, before the first new seed's
  line, when line 3 or 4 prints and the run was given no `--sibling`
  (plan-owned errata, §5f *Letters* and *The lines*, 2a). Consequence
  here: the printed command runs as printed when the reader gives the
  verb the cards its "…" gives `create` as `--sibling`
  (`fj3_at47_sibling_letter`, run what you print), and a reader who did
  not is told before making any seed (`fj3_at47_sibling_hint`); the
  exact blocks of `fj3_at47_text_carry_over`, `…_hs_text`, `…_hn_text`,
  `…_root_line`, `…_part1b_without_root`, `…_room_successor`,
  `…_r_sources` (two), `…_root_line_conditions` (two plus its two
  index legs), `…_chain_flags` and `fj3_at47_fate_triggers`' H-N leg pin
  line 2a; `s_is_at47_line` learns line 2a's start (without it AT47's
  block ends at line 2a: the eleven rows and `fj3_at47_sibling_hint`
  fail, measured).

#### Deferred minors

- **`mr-fold-j3-spec-r1-deferred-minors` M-8, AT47's part** (no row runs
  H-K's command with a `--retire-child` value): decided with row
  `fj3_at47_hk_runs_retire_child` (I = 1: exit 0, child 24/2). Its other
  parts are steps H's (AT48's second-form command) and G's (`ms encode
  --phrase -`).
- **`mr-fold-j3-spec-asides` A2** (AT47's letter can be one a sibling set
  uses): re-graded Important by the likelihood test (a printed command
  failed as printed), asked as S-Q1, and decided J3-PLAN-OPEN Q7, option
  C+ (S-Q1 below): rows `fj3_at47_sibling_letter`, `fj3_at47_sibling_hint`.
- **`mr-fold-j3-spec-r3-deferred-minors` M-4, its `hot`-line half**:
  left Minor. AT47 reads the live chain's hot entry only after step 7;
  a retired positional card with no hot seat never reaches it with
  `hot`, AT79 refusing first (V's row `fj3_retired_hot_no_line`, passing
  at S, measured); AT47's H-K line names the live entry's index (V's
  `fj3_retired_hot_warning`, passing at S, measured).
- This step changes no spec text; no other deferred minor's text is
  touched.

#### New wordings

None: every printed text is §5f's, §5d's or §5e's, word for word (S1,
S2). The command's parts are J1's and J2's (`successor_command`,
`hot_flags`, `source_line`, `at18_hot_line`, `at16_one`, `at76`,
`at17_for`).

#### Not covered

- H-R (line 7's AT18 hot line and part 5's H-R clause on a room
  successor): no fixture has a hot seat on a card without the path
  convention; mutation M8 survives.
- A run where AT7 and check 3 both warn (S-D3's order between them).
- Steps O, G and H's lines around AT47: `fj3_at47_text_carry_over`'s AT46
  leg and `fj3_at47_hn_text`'s AT40 leg fail at S without step O
  (measured: each row fails at that last leg only); G's three rows homed
  at S were not run here.
- CI's macOS job; the toolkit manual (Build impact (11), not this step).

#### Machine checks (run by this section's author)

On `/scratch/code/shibboleth/mr-j3-sec-S`, a scratch worktree of
`c54b294f` (toolchain 1.85.0, clippy 0.1.85, `MR_REQUIRE_TOOLS=1`,
`CARGO_BUILD_JOBS=4`):

- Development: every block applied by hand from its source in this
  worktree (`target/sblk/`), then `cargo fmt`
  (the blocks are its output); `cargo fmt --check` 0; `cargo clippy
  --locked --all-targets -- -D warnings` 0. Against the stub `at47`
  (`c54b294f`'s `succ.rs` restored): `24 tests run: 0 passed, 24 failed`
  (the S rows filter).
- Gate (`gate.sh` on the development worktree, step S): `build exit 0`,
  `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, `doctest exit 0`,
  `nextest exit 100`, `Summary [ 218.823s] 4092 tests run: 4087 passed, 5
  failed, 35 skipped`; trace-quote `0 new, 194 allowlisted; 0 stale`;
  checker: `rows homed at or before S that fail: ['fj3_addendum_needs_base',
  'fj3_at47_hn_text', 'fj3_at47_text_carry_over',
  'fj3_flag_destroyed_one_value', 'fj3_refuse_both_forms']`, `other
  failing tests: none`, `later rows failing: 0`, `step-FAIL`. Each of the
  five needs a later-written earlier step absent here: O's AT41
  (`fj3_addendum_needs_base` fails at its "AT41:" assertion), O's AT46 and
  AT40 (this section's two rows fail at their last legs, "AT47 right
  after AT46:" and "AT40 names E:"), O's and G's lines (V's
  `fj3_refuse_both_forms` homed O, `fj3_flag_destroyed_one_value` homed
  G). Every other row of this section passes: 22 of 24, and V's
  `fj3_retired_hot_warning`.
- Replay on `/scratch/code/shibboleth/mr-j3-sec-S2` (a fresh worktree of
  `c54b294f`) from the parts files alone: `planowned.py --part s`:
  `planowned: applied 1 part(s)`, `grep -c '| FJ3 | fj3_'
  design/TRACE_mr_v0_1.md` 138 → 146, `design/FOLLOWUPS.md` +3 lines;
  `scripts/trace-quote-check.py`: `4098 rows with a Quote column: 3477
  quote spec text, 621 cite none; 192 rows with a quote the spec does not
  hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries;
  0 unparsed` (exit 0), the same after E601 and E602. `plan-edits.py
  S-red.md --step R --check`: `all 25 edit(s) of step R apply`; `--step
  R`: `applied 25 edit(s) of step R to 2 file(s)`; `--step E`: `applied
  2 edit(s) of step E to 1 file(s)`; `grep -c '^fn fj3_'
  crates/mr-cli/tests/fj3_at47.rs` 24. RED: `fmt exit 0`, `clippy exit
  0`, `Summary [ 128.052s] 4092 tests run: 4064 passed, 28 failed, 35
  skipped`: the 28 are this section's 24 rows and V's four later rows.
  GREEN: `plan-edits.py S-green.md --step S`: `applied 3 edit(s) of step
  S to 3 file(s)`; `cmp` of `succ.rs`, `chain_text.rs`, `lost_text.rs`,
  `fj3_at47.rs`, `fj3_common/mod.rs` against the development worktree:
  same; `gate.sh`: the same exits and `Summary [ 107.959s] 4092 tests
  run: 4087 passed, 5 failed, 35 skipped`, the same five, `section S: 16
  rows in the table, 16 ran` (the eight new rows wait for `rows.md`).
- Mutations (`target/sgen/mutate.py`, 42 one-line changes M1 to M42,
  each run over the S rows and V's two S-homed rows, kills counted among
  rows passing at S): first run 38 killed (M8, M11, M16, M32 survived);
  legs added to `fj3_at47_fate_triggers` (line 5 after line 4 alone) and
  `fj3_at47_root_line_conditions` ((i) failing with (ii) holding; a
  kept seat in <map>); re-run of the four: M11, M16, M32 killed, M8
  survives (H-R: *Not covered*). 41 of 42 killed.
- S-Q1's measurement (a probe test, not a row, removed after): a sibling
  first card on N's paths with letters A, K, L; `fj3_at47_text_carry_over`'s
  command filled as `fj3_at47_runs_carry_over` with `--sibling <its
  strings>` in place of `--no-other-cards-on-these-paths`: exit 1, "mr:
  seed letter A at seat @2 is already used by card c523903675fa4426 given
  to this run: … Make a new seed at a free letter. free letters: D =
  words copy … divide; …", no "card digest:".
- BIP-39 word ranges in the rows' literals read from the vendored list
  (`vendor/bip39/src/language/english.rs`): A abandon … avocado, C cactus
  … copper, D copy … divide, E divorce … exit, H hybrid … lend, P useless
  … zoo.
- Fix after the lead's trial replay (steps O and G printing after AT47):
  `s_after_next` returns AT47's block only (it read to the end of
  stdout, so `fj3_at47_root_line_conditions` and
  `fj3_at47_root_line_hot_parent` took AT51's line as the root line) and
  `s_block_is` compares that block exactly. Measured on
  `/scratch/code/shibboleth/mr-j3-sec-S3` (the trial's `abccb814`, GREEN
  G, with R600's two helpers replaced as now and S-green.md applied):
  `fmt exit 0`, `clippy exit 0`, `Summary [ 127.083s] 4184 tests run:
  4147 passed, 37 failed, 35 skipped`; checker: `rows homed at or before
  S that fail: ['fj3_at50_forms_order', 'fj3_out_at49_at50_at51']`
  (both homed G and failing already in the trial's `gG.log`, before
  step S), `other failing tests: none`, `later rows failing: 35`,
  `section S: 24 rows in the table, 24 ran`: every row of this section
  passes, `fj3_at47_text_carry_over`'s AT46 leg and
  `fj3_at47_hn_text`'s AT40 leg included.
