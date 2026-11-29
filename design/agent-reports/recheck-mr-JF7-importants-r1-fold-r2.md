C=0 I=0 M=0 N=1

# Re-check r2 of the JF7 importants r1 fold M1 (3002d270..5fca3b12)

## Critical
None.

## Important
None.

## Minor
None.

## Nit
- N1 crates/mr-codec/src/seating.rs:4015-4019. The new clause compares key and path only, not the record's fingerprint. A record with a plate-filled seat's key but a fingerprint foreign to that seat (`[<other fp>/path]<seat 1's xpub>`) now draws neither "no seat of this card" nor a fingerprint-dispute line in `member` or `address`. The key is the seat's, so this is not a foreign record. It matches the existing seed-confirmation loop at :3998-4005, which also ignores the fingerprint. A keyed seat's `fingerprint_differs` (:2967) would warn or refuse for the same record, so the behaviour is inconsistent. Before the fold the output was the "no seat" warning, which was not accurate either. Not worse than telling the user nothing, so documentation only or leave.

## Verified
- Foreign key at the seat's path is still warned. Probe on the new fixture (keyed [0], shared path, seed 2, plate 1, seat-check 1), `member` and `address`:
  - A, foreign key and foreign fingerprint: warns.
  - C, foreign key and seat 1's own fingerprint: warns.
  - B, seat 1's key with a foreign fingerprint: silent (N1).
- Path guard: the clause requires `self.paths[i] == r.path`, so a record at another path is not suppressed. The record is also only a candidate if `skipped_records` holds it, which requires its path to equal a keyed seat's path.
- RED is real. On a throwaway worktree at 3002d270 with only 5fca3b12's test file overlaid, `jf7_i_r1f_m1_record_of_a_plate_filled_seat_has_no_warning` fails at jf7_importants.rs:962 with `unexpected "no seat of this card"`. The 7 other `jf7_i_r1` rows passed there.
- On 5fca3b12 the whole `jf7_importants` file is 27/27 under nextest. That includes `jf7_i_r1_m1_keyed_shared_path_foreign_record_named_in_member_and_address`, which still asserts the warning in `verify`, `member` and `address`. It is not weakened: the diff touches only `finish`'s skip condition and adds one row.
- TRACE: the new row is present with the correct name. JF7 count 27 matches the 27 tests in the file. The arithmetic in the totals paragraph (Total 2,368, P 769) is consistent with the row deltas.
- Errata E57 "Re-check r1 fold" matches the code: it skips a record whose key equals the key of a seat at its path. It names the RED commit 181a052a, and the GREEN commit is the one after it (e99013b3). N1 is recorded as documentation only.
- Cleanup: throwaway test file and probe worktree removed. Scratch target dir /scratch/code/shibboleth/review-target-jf7i-r2b was left because the rm -rf hook blocked its removal, so delete it manually.
