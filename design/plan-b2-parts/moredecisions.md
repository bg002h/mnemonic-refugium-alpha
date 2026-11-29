- **D13. TRACE Rule cells: the measured value wins.** Seven Rule cells are
  rewritten at step 1 (E) where a section's measurement or a disposition
  of §3.3 differs from the cell (§4.4 names them and why); no Quote changes
  but the four stranded rows'. No row is added: each input, order and
  disagreeing leg the sections found uncovered became a leg of an existing
  row (E3 and E4 in `p13s_seatmap_closed_heir_text`, the plate leg of
  `p13s_upgrade_witness_wrong_key_text`, CL1's "if not" leg of
  `p13s_create_coin_lead_runs`), so TRACE keeps the spec's 32 B2 rows.
- **D14. Helpers, and tests read and kept.** Made `pub(crate)` and used, not
  copied (TRACE **File**): `jf8_runprint.rs`' `kit_plates` and
  `kit_values`, `b1_items.rs`' `hot_card` and `compromised`, and, beyond
  TRACE's list, `jf_items.rs`' `THREE_OF_FIVE_HEIRS` and `fj1_kits.rs`'
  `at53`, `at53_helper` and `at53_run` (the spec's AT53 literals that the
  changed tests hold). S2's `s2_kit_plates` is not a copy of `kit_plates`
  (that takes an `Output` and runs `mk`; S2's reads a `Made`'s kit lines
  and mints in process). Read and kept unedited, each measured passing at
  RED and at C: `jf5_q3r1_n6_create_other_coin_remedy_is_said_once_when_the_lead_has_it`
  (its strings are substrings of the new lead, which still says the remedy
  once), `m13b_upgrade_unspecified_origin_refused` (refused on the origin
  path before any witness check) and `m13b_upgrade_witness_seating_refused`
  (its witness fits a permutation, the arm item 9 leaves unchanged).
- **D15. `closed_heirs_holding`'s open-holder guard is kept, unkilled.**
  Build impact (2) states the function's contract ("when seat i's seed is
  held by the kit of an open holder and by …"), so the guard stays; no CLI
  input reaches it (a seat whose seed only closed heirs hold never enters
  `letters.unverified`, `seating.rs:5934`, which S1.M6 pins), so no row
  kills its mutation (§4.5, §7).
- **D16. The two r3 I-2 tests are homed at F.** They pass at RED (their old
  line prints no "HOT_RECORD" on a shape without the hot seat) and at every
  step after; their home is F, the step whose text they guard, and step 1.5
  names them as the table's only rows passing at RED.
