C=0 I=0 M=1 N=1

# Recheck: JF7 Importants review r1 fold (`d119d468..d27d1a7e`, toolkit `5035ee76`)

Worktree `mnemonic-refugium-recheck-jf7i` at `d27d1a7e`. Scope: whether each ruling (M1, M2, M3, N1..N5) was done as ruled, with no regression or false PASS. No fresh audit of the JF7 Importants diff.

## Critical

None.

## Important

None.

## Minor

**M1. The new M1 warning is false for a record that is a plate-filled seat's own key, on a partly keyed shared-path card.**
- Where: `crates/mr-codec/src/seating.rs` step (a0), `self.skipped_records.insert(r.position)` at about L2365, and the new loop in `finish` at about L4006-4031.
- Scenario, probed on `Fx::new(MULTI).keyed(&[0])` with `shared_path = true`:
  - Inputs: `--seeds <seat 2's seed> --keys <plate 1> <record 1> --seat-check <seat 1's value>`, where record 1 is seat @1's own key, the same key as plate 1.
  - `member` and `address` exit 0 and now print "record at m/…: no seat of this card".
  - Plate 1 fills seat @1 and the record is that seat's key, so "no seat of this card" is wrong.
  - Before the fold this was silent. `verify` on the same input refuses it as "plate 1 and record 2 carry the same key: the same key is given twice; drop one".
- Why it happens: the record is skipped at keyed seat @0's shared path, and `member`/`address` do not treat a record as a confirmer at an unkeyed seat that a plate fills.
- Impact: a wording inaccuracy only. Exit codes are unchanged, no wrong key is used or accepted, and it needs a redundant plate plus record for one seat.
- Fix, if wanted: suppress the line when the record's key equals a key some seat's filler uses. Otherwise accept it.

## Nit

**N1. The route in the M2 texts needs the other seats resolved.**
- Where: `crates/mr-codec/src/plates.rs:1985` and `crates/mr-cli/src/seat.rs:641`: "the seat check `mr verify --keys` prints for the holder's device record".
- The route is true when every seat is resolved: on a passphrase-seat card, `verify --seeds <seats 0 and 2> --keys <plate 0> <record 1> <plate 2>` prints "record 2 → seat @1, sc:0c26-…" and exits 0.
- A holder who gives the record alone gets exit 1 ("seat @0, letter A: no seed and no plate given") and no seat-check line.
- This is the same precondition as the existing sealed-heir clause, so I treat it as documentation only.

## Verified

- **Gate.** `cargo nextest run --locked --workspace` at `d27d1a7e`: 3043 run, 3043 passed, 31 skipped.
- **RED (`a21ec646`, `git archive` built in its own target dir).**
  - I ran `jf7_importants`, `m11_address`, `m11_member` and `pr34_journeys_r4`: 168 run, 164 passed, 4 failed.
  - Each failure has its own reason:
    - `m1_keyed_shared_path_foreign_record…`: `member` output lacks "record at m/48'/1'/0'/2': no seat of this card" (jf7_importants.rs:913).
    - `m2_untied_refusal_names_device_record_route`: refusal lacks the route text (:956).
    - `m2_fingerprint_remedies_name_device_record_route`: the plate-wrong-fingerprint remedy lacks the route text (:979). The third (fingerprint-less) assertion of this row was not reached at RED. The only emitter of that text is `plates.rs:1985`, so it can only pass post-fold.
    - `n5_record_conflicting_fingerprint…`: "unexpected `--try-seatings`" (:1027).
  - The 3 guards pass at RED, as declared.
  - `m11_address_flag_keys`, `m11_member_flag_keys` and `pr34_j7_md1_declared_zero_plate_as_printed` pass at RED. They are hardening, not rows.
- **M3 mutation.**
  - I made `check_bindings` return `Ok(())` at its top, in a scratch `git archive` copy under the target dir. The worktree was not touched.
  - In `m11_address` plus `m11_member` (126 tests) exactly `m11_address_flag_keys` and `m11_member_flag_keys` fail. The bad halves now detect removal of the binding check.
- **M1 as ruled.**
  - The warning is a warning, not a refusal: exit codes are unchanged.
    - `verify`, `member`, `member --as md1` and `address` exit 0 with and without the record.
    - `member --as policy` exits 1 both with and without the record, so the warning does not change it.
  - The warning prints once:
    - `verify` has 1 occurrence. The new loop dedups against `set_aside`.
    - `member` and `address` have 1 occurrence, including two foreign records at the shared path, the same record twice, and a right record plus a foreign one.
  - No false warning for the card's own key at the shared path. `jf7_i_r1_m1_keyed_shared_path_right_record_has_no_warning` and the seed-confirming guard pass, and `met_records` covers a record that is another keyed seat's key.
  - The one false-warning case I found is Minor M1 above.
- **Manual L65 narrowing** matches `unique || same || by_fp`:
  - a record with the seat's fingerprint, or at a path no other seat shares, is checked and refused;
  - a record that is neither, at a shared path, is only named.
- **M2 route.**
  - The route text is true of the binary on a passphrase-seat card, within Nit N1's precondition. The guard row asserts the "record 2 → seat @1, sc:…" line.
  - The manual texts at L98-99 and L490 match `compare_text` and `untied_refusal` character for character. The L104 and L269 forms abbreviate with "(…)".
  - E57 spec-thread item 6 covers existing kits.
- **N1.** The doc comment reads "some seat the card does not key".
- **N2.** I checked the citations against the spec at `0dd86e2e`:
  - L8343-8356 holds the old remedy "re-mint the card and plates with fingerprint <fp> … `mk encode --origin-fingerprint <fp>`";
  - L16247-16248 and L16660-16662 hold the minting check.
- **N3.** `kit_block` scopes to alice's block. The row asserts @1 and @2 are present and @0 is absent, and it passes.
- **N4.** `sc1 = sc(&up.xpub(1))`. `up.xpub` derives from the fixture seed and `sc` is the library formula. The row passes at GREEN, so the value agrees with the binary and was not read from it.
- **N5.** `fingerprint_differs` returns `SeatingRulePlate` for a record and `SeatingRule` for a plate. The new row asserts no `--try-seatings` in `verify`, `member` and `address`.
- **TRACE, by script.**
  - Phase rows: every row's columns sum to its Rows; the rows sum to 2367 = Total; the columns are 99, 768, 125, 521, 226, 213, 415, equal to the Total row.
  - Names: the 7 `jf7_i_r1_` names each appear once as a `fn` and once as a TRACE row. All 26 `jf7_i_` fns and TRACE rows match.
  - No stale "2,360" Total remains except in the intentional history prose.
- **Manual `5035ee76`, added lines.**
  - No backtick run of length 3 or more; no double-backtick span ends in a backtick; every run pairs up.
  - No bare `<x>` outside code spans.
  - I did not rerun `make lint`; it is settled as rc 0.
- Probe files, the RED and mutation copies and their target subdirs, and the logs are removed. The worktree is clean. The main build output remains at `/scratch/code/shibboleth/review-target-jf7i-r1`.
