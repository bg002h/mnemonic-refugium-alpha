Verdict: 0 Critical, 1 Important, 6 Minor, 3 Nit

# R0 r4: `design/IMPLEMENTATION_PLAN_mr_v0_1.md` + `design/TRACE_mr_v0_1.md`

Reviewer: R0 r4 adversarial reviewer (subagent), 2026-09-28.

**Inputs:**
- the plan and TRACE at `bbf92f2`;
- the r3 report and the plan's §9 fold map;
- the spec, `git show 764aba8:design/SPEC_refugium_mr1.md`;
- ms-codec 0.9.0 source (crates.io download).

**Method:**
- I parsed TRACE by script, with `\|` escapes handled. It has 1,014 data rows, each with 8 fields, and every test-row prefix matches its Phase column.
- Rows per phase: M10a 159, M10b 46, M13a 149, M13b 81, M3 61. The other phases are unchanged.
- I scripted keyword scans for cross-phase dependencies over every row:
  - M10a rows mentioning hot-on, floor, retire, history, compromised, first-hot-child, reservation or Q25;
  - M13a rows mentioning upgrade;
  - M11, M12 and M14 rows mentioning floor or history machinery;
  - rows in M3-M11 whose rule names a later verb.
- I read every hit against the spec text.

## 1. r3 folds

| r3 | Resolved? | Note |
|---|---|---|
| I1 (a) base search in M10b | **Yes** | L3409 and L3841 are now M10a, and the plan's M10 text says M10a runs the search with floor 0. They keep the Q25-note gate, which is correct: spec L5917 puts "free excludes the parent's own letter" in the note. |
| I1 (b) `upgrade` parity in M13a | **Yes** | L4826 is now `m13b_upgrade_create_parity`. |
| I1 / m2 "every `--hot-on` row to M10b" | **No, incomplete** | Two `--hot-on` rows are still in M10a (**I1** below). |
| m1 create prints in M13b | Deferred to re-anchor | Acceptable. It is not a forward dependency. |
| m3 per-verb Liana rows | **Partly** | Only a plan bullet was added. There are no TRACE rows, and the bullet puts `export` in M11 (m4). |
| m4 r2 m4 vector halves | Deferred to re-anchor | Acceptable. The same class recurs in m3 below. |
| m5 Needs column | **Yes** | See §3. |
| m6 repeated `@j` row | **Partly** | `m3_lexer_repeated_placeholder_refused` was added. D4 still does not say that the lexer certifies shape only (m5). |
| m7 counts | **Partly** | The plan header's 1,014 is right, and TRACE has a note saying its counts are stale. The plan's M10 text still says "M10a 161 rows, M10b 44" (it is 159/46). TRACE "How to read" still names `m<N>_` and `m13_create_removed_flags_rejected` (m6). |
| m8 spec copy on branch | Yes (wording) | The §8 m9 text is now accurate. The stale 702-line file is still there with no banner (n2). |
| m9 Mnem language map | Yes | See n1 for one detail. |
| n1 D9 usage error | Yes | |
| n3 Q25 row gates | Yes | §5 now reads "M10b and M13a", but see m1. |

## 2. Partition check

### Important

#### I1. Two `--hot-on` rows are still in M10a and depend on M10b

**(a) L3393 `m10a_hoton_parent_mismatch_refused`.**
- Spec L3388-3399 is one sentence, "It also refuses (r22 M6), with no override: …". Its subject is `--hot-on`'s taking of the other card's hot entry. It has four clauses:
  - letter/length mismatch (L3389);
  - parent xpub/fingerprint mismatch (L3393);
  - cannot confirm (L3395);
  - conflicting cards (L3396).
- The fold moved L3389, L3395 and L3396 to M10b but left L3393 in M10a.
- The refusal compares the derived child against "the other card's hot seat" named by `--hot-on`. That intake is `m10b_hoton_card_given_and_test` (L3333, M10b).
- So the M10a implementer cannot bring this row GREEN without building M10b's `--hot-on` intake.

**(b) L3339 `m10a_kitnote_device_sets`.**
- The rule is "`create` prints the sets sharing the hot device into the kit notes, on that device's line".
- The sets sharing the device are the `--hot-on` cards. Spec L3593: "device <name>: child <len>/<i> of seed <L>; sets <id>, … (the `--hot-on` cards included)".
- The device line itself is `m10b_kitnote_device_line` (L3593, M10b, Q25 note).
- So the row needs both the `--hot-on` intake and a line that M10b builds.
- This also contradicts §9's "every `--hot-on` row to M10b".

**Fix:**
- Move both rows to M10b as `m10b_hoton_parent_mismatch_refused` and `m10b_kitnote_device_sets`.
- The recount is M10a 157, M10b 48.
- After the move, no M10a row needs anything that only M10b provides. The scan found no other hit. `m10a_retired_list_not_on_card` (L3602) states only that the card has no field for the list, and it is testable without `--retire-child`.

### Other partition results (no finding)

- **M13a against `upgrade`.** No M13a row needs `upgrade`. The six rows in M13a that mention `upgrade` (L1669, L1727, L1874, L2446, L2580, L4660) are "`create` and `upgrade`" rules, and their `create` half is complete at M13a. The `upgrade` half is covered by `m13b_upgrade_create_parity`.
- **M11, M12 and M14 against M10b.** None of M11 or M12 needs M10b:
  - M11's `--compromised` rows are `member`/`address` read-side rules;
  - M12's `--history` is the scan mode;
  - M12's three Q25-note rows are about child entries, not floors.
  M14's hot-lost rows need M10b, which M14 has through M13a.
- **M10b against M13a.** No M10b row needs M13a. Given cards come in as decoded cards at library level.

## Minor

- **m1. The Q25-note gate is under-reported in the plan.**
  - M10a now has two Q25-note rows (L3409 and L3841), but §2 gives M10a's Gate as "Q20 (ms1 rows)" only.
  - §5 says Q25 gates "M10b and M13a re-validation". TRACE also has Q25-note rows in:
    - M4 (1: `m4_hdr_bundle_child_eq_parent_refused`);
    - M12 (3);
    - M13b (6);
    - M14 (3).
  - A contrary owner ruling on Q25 would re-open M4 and M10a. The table and §5 should list both.
- **m2. M10b's mandatory history input changes M10a's vectors after the fact.**
  - L3462 `m10b_history_input_mandatory`: every `--hot-child` refuses without a history input.
  - The M10a vectors predate r28 and give none. They run the search with floor 0:
    - L3816 `m10a_hot_vec_r20i1_index_search`;
    - L3841 `m10a_hot_vec_parent_own_letter`;
    - L2836 `m10a_kit_vec_r21i3_hot_kit`;
    - L2899 `m10a_c1_vec_creator_ABH`;
    - L3879 `m10a_hot_vec_no_cold_owner_key`.
  - They go RED when M10b lands, unless M10b adds `--first-hot-child <L>` (floor empty) to them.
  - This is not a forward dependency, but M10b's phase close must edit M10a tests. Say so in the M10 text, or have M10a's search API take a history-input set from the start, with the first-hot-child attestation as the M10a default.
- **m3. Row halves that need a later phase.** This is the r3 m4 class, deferred to re-anchor; it is listed so the re-anchor pass catches these rows too.
  - L3816's "i = 1 variant with reservation print": the print is `m13a_create_print_reservation` (L3736, M13a).
  - L2836 includes "export `--child` seating" (M12 verb). The seating is library-testable.
  - L3780 `m10a_hot_parent_shared_letter_refused` is an `upgrade` vector (r24 M1). The check is library-testable, but the verb run is M13b's.
  - Three M11 rows include a `create` print (M13a):
    - `m11_address_print_check_signer` ("create closing checklist step");
    - `m11_member_policy_bare_nums_refused` ("create warns");
    - `m11_member_migrate_on_spend_text` ("create checklist").
- **m4. The r3 m3 fold is text only.**
  - The per-verb Liana rows are an M11 bullet, but TRACE has no `m11_*_liana_*`, `m12_*_liana_*` or `m14_*deriveaddresses*` row. The row-scoped count therefore never includes them, and "RED rows = TRACE rows" does not require them.
  - The bullet also puts `export` outputs in M11, although `export` is M12.
  - **Fix:** add these TRACE rows:
    - `m11_address_liana_c_ge2`;
    - `m11_member_descriptor_liana_c_ge2`;
    - `m12_export_liana_c_ge2`;
    - `m14_regtest_liana_deriveaddresses`.
  - Move `export` out of the M11 bullet.
- **m5. The r3 m6 second half is not folded.** D4 still does not say that the lexer and the `descriptor_from_text` round trip certify shape only, so `create` relies on M6's and M9's checks run on its own mint.
- **m6. Stale counts and prefixes that the plan itself quotes.**
  - The plan's M10 text says "M10a 161 rows, M10b 44". It is 159/46 now, and 157/48 after I1.
  - TRACE "How to read" still describes `m<N>_` prefixes with M10/M13 phases, and it names `m13_create_removed_flags_rejected` (now `m13a_`).
  - TRACE's note defers its tables to re-anchor, but the plan's phase text has no such note, and the phase gate quotes counts.

## Nit

- **n1. D8(a) language mapping.** ms-codec's table is `consts::MNEM_LANGUAGE_NAMES` (public). It is an array of names, not `bip39::Language` values. Its order (english, japanese, korean, spanish, …) differs from bip39's enum order, so the pin test should map by name, never by index.
- **n2. The stale spec copy.** `design/SPEC_refugium_mr1.md` on this branch is still the 702-line round-2 draft, with no banner. The fold's wording is now true, but a one-line banner would stop a worktree reader from using it.
- **n3. Blank line.** The plan's §3 M10 text has a double blank line before the first bullet.

## 3. The §2 "Needs" column

I checked every entry against its rows. I found no forward dependency and no missing dependency at phase granularity. Transitive dependencies hold:

- M6 reaches M2 through M4.
- M8's cross-chunk repair reaches M2 through M6.
- M11's "M2-M9, M10a" includes M8 for chunked decode.
- M13a names M10b, which the floor, history, `--hot-on` and `--compromised` flag rows need.
- M14 names M13a and M13b.
- M15 needs only M13a.

There is one wrinkle, which is not a finding: M1 needing "P0 rev" makes M2-M7 wait on P0, although only M8 uses `split_unadmitted`. The vendored rev must exist before M1, so this is consistent.

The table becomes wrong only if I1 is not folded. As tagged, M10a's two rows need M10b, and the table does not show that.
