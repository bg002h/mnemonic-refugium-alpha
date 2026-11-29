#### Rows homed here

Every mutation named was run (`H-src/mutate.py` on the integration
worktree, one exact find/replace each, the row run against it; *Machine
checks* gives the output). "Killed" = the row fails under it.

| Row | What makes it pass | The one-line mutation of the code it kills |
|---|---|---|
| `fj3_at48_text` | `at48_line`'s first form (`Form::Relative`), `h_path_words` "D"/"B", the shortfall's "With B", `command`'s `--shape 1`, `e_and_s` right after | M2 (first form never: `first = false`); M9 (`could_change` always true: an older-epoch line where HN has no other epoch); M16 (`--shape` never); M22 (`shortfall_at` without its `Form::Now` filter: the relative D path counted); M1b (now to old deposits read as now) |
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
| `fj3_od_e_s_past_slot_end` | step G's AT43 at e_s = E_s (no older-epoch line) | step G's mutations (G's `could_change`); none of step H's code but `older_epoch` is reached |
| `fj3_compute_renumbered_shape` | <path> in card seats from the tree ("2 of {B, F}"); no AT48 line for shape 0 (<U> = {@0} opens it now); the codec leg | M18 (`multi` as letters: "B and F"); M3 |
| `fj3_at48_time_and_both_forms` | "100 days" (`Rel::Time`'s days), the both-parts opening, the full "E and S" text, the older-epoch line after shape 1's line (the first it could change), not shape 0's | M2; M7b; M8; M9; M11; M24 ("E and S" text cut); M26 (the relative part of a both-parts opening dropped); M27 (units for days); M29 (the search skips e > e_s) |
| `fj3_at48_chain_cards_order` | <chain cards> with the positional card, in the order given; AT48 in the sweep order | M13 (the positional card left out); M14 (card `c` itself included); M17; M25 (lines in card, then shape, order) |
| `fj3_at48_older_epoch_once` | the older-epoch line once over two lines that qualify; after a line only an earlier epoch changes, and after a line with no command, "E and S" after it | M8; M12; M10c (both "once" guards dropped: a second older-epoch line after shape 1's); M28 (the search skips e < e_s) |
| `fj3_at48_r_empty_destroyed_rerun` | the re-run the warnings print exits 0 and judges S's seat @2 gone (step G's line) | none of step H's code: a "run what you print" row for step V's warning, homed here with `fj3_at48_r_empty` |

Equivalent mutations (not killed, by construction): M1 (the early
`Form::Now` return dropped: `at48_line`'s later `Form::Now => return None`
arm still returns), M10 (`older_epoch`'s own guard dropped: `at48` checks
`older_epoch_printed` before calling it, and step G calls it once), M4 on
`fj3_compute_renumbered_shape` (RV's `T_c` seat signs no path that is open
now), "draw keeps <U>" (*Not covered*).
