#### Rows homed here

Mutation ids are *Machine checks*' (each one line of G3 or G2, each run
against this section's rows; the row named is one that failed).

| Row | What makes it pass | The one-line mutation of the code it kills |
|---|---|---|
| `fj3_destroyed_never` | `at43`: `at43_never` (no opening), the successor line, `gone_rerun` with `--held none` | M8 `let held_none = false;` |
| `fj3_destroyed_plate_only` | `NO_SEAT_GONE`; `seed_line`'s held form; `at46`'s list | M1 (`NO_SEAT_GONE` not pushed); M17 (`if seed.held` → `if false`) |
| `fj3_destroyed_root` | `NO_SEAT_GONE`; AT50's held form and root-made form | M1; M17 |
| `fj3_destroyed_signer_only` | `seed_line`'s signer form, both <source>s | M30 (the ", or its own ms1 plate …" clause dropped); M31 (`at50_source_ms1` → the root plate) |
| `fj3_destroyed_rerun_adding_held` | the counted-as-gone <rerun>; the re-run's `NO_SEAT_GONE` | M1 |
| `fj3_destroyed_root_letters_clause` | `gone_why_root_letters` on a run without `--root-letters`; <rerun> | M8 |
| `fj3_destroyed_held_is_carrier` | `NO_SEAT_GONE`; AT50's held and root-made forms | M1; M17 |
| `fj3_carriers_held_signer` | the re-run (`g_replace`): `NO_SEAT_GONE`, the held form | M1; M8; M17 |
| `fj3_at50_source_root_plate` | <source> without the clause when the seed's `ms1@` is destroyed | M19 (`if own_destroyed` → `if false`); M25 |
| `fj3_destroyed_item_lines` | `at44`'s `hot` (same child), `card`, `journal` lines after AT44 | M10 (`Item::Card` line dropped) |
| `fj3_destroyed_hot_parent_compromised` | `at44`'s `hot` line with `@<h>` in <R> | M9 (`a.replaced.contains(&h.seat)` → `false`) |
| `fj3_held_hot_seat_not_parent` | AT50's root-made form at seat @0, before seat @1's | M1; M15 (lowest seat → highest) |
| `fj3_carriers_held_hot_seat` | `NO_SEAT_GONE` (no seat gone: `@2` held) | M1 |
| `fj3_hot_counted_as_gone_line` | the shape line, sweep line, successor line, `hot_counted_as_gone`; its re-run | M2 (every shape printed); M8 |
| `fj3_destroyed_root_letters_rerun` | the clause's re-run: no seat gone, <source> without the clause | M19 |
| `fj3_destroyed_at43_time_forms` (new) | `at43_until_time`, `at43_after_days`, `at43_both`; `At::Es` on OD | M3 (`Form::Now` → `wait == 0` for the sweep line); M21 (days → units); M22 (`Both` printed as `frozen`); M23 (time as height); M24 (`At::Es` → `At::Zero`) |
| `fj3_destroyed_gone_why_forms` (new) | <why>'s ms1 form for a named root-made seed; the clause keyed on `--root-letters` | M6 (`root_made && !ms1_named` → `root_made`); M7 (clause keyed on `!root_made`) |
| `fj3_hot_gone_three_conditions` (new) | the hot seat not gone when one condition fails; G-Q1 A; G-D1 | M16 (the no-carrier guard dropped) |
| `fj3_at50_forms_order` (new) | AT50's order: named plain before the seed forms; lowest seat; root-made form keyed on `ms1@` | M14 (the `pos.thief.contains(&i)` test dropped); M15; M18 (`root_made && !ms1_named` → `root_made`) |
| `fj3_destroyed_at44_at46_forms` (new) | AT44's three-item <what>; `mk1_gone`; `at46`'s "none", gone clause, hot seat left out | M11 (hot seat kept in <list>); M12 (gone clause dropped); M13 (`&& !s.no_carrier_left` dropped); M29 (`mk1@<i>` line dropped) |
| `fj3_at46_both_kinds_order` (new) | the frame's order (`verdict::at45_at46`, then `gone::at46`), with step O's plain line | (needs step O's line; *Machine checks*) |
| `fj3_destroyed_lines_order` (new) | the order of item 5's lines and AT46 | M9; M12; M13 |
| `fj3_destroyed_at43_several_cards` (new) | `shape_name`'s several-card form; the cards' order | M20 (`run.cards.len() > 1` → `false`) |
| `fj3_destroyed_remedies_run` (new) | AT50's `mr procedure` runs; AT44's re-run reads the items plain | M25 (`!a.named.contains(&i)` → `false`) |
| `fj3_destroyed_at43_path_words` (new) | `path_key_words`: `and`, `thresh`, key and `multi`, `thresh` with a lock | M26 (k′ = k); M27 (no "k′ of" list); M28 (`and` read as `or`); M2 |
| `fj3_destroyed_successor_line_empty` (new) | the successor line only for a non-empty <list> | M4 (`!a.at43_seats.is_empty()` → `true`); M20 |
| `fj3_flag_destroyed_one_value` (V's) | AT44 names "the ms1 plate of F" (`destroyed_words`), with step O's privacy form | (V's row; its AT44 half pinned here; needs step O's line) |
| `fj3_out_at49_at50_at51` (O's) | AT50's "assumed safe" forms, the hot seat's, no line for a seat named plain (M-10) | M25; M14 (O's row; measured with step O's draft: *Machine checks*) |

Rows of this section homed at S (AT47 follows; their AT43, AT44, AT46
and AT50 lines pass at G, measured): `fj3_destroyed_at43`,
`fj3_destroyed_root_signer_gone`, `fj3_addendum_alone_gone_seat`.
