# Merge origin/master (efb98457) into fix/xr-create-shapes

Merge commit 1a2908b0 (parents 10b8fe36 and efb98457). Files touched by hand: only the two conflicted files.
`ci/toolkit-manual.rev` came in from master unchanged by me.

## design/FOLLOWUPS.md (one hunk, no base lines)
Kept ours in full (`### xr-create-shapes-fix`), one blank line, then theirs in full
(`### xr-lost-bound-at38-exact-lowest-seats`). The blank line is the only text added.

## crates/mr-codec/src/app/create.rs (two hunks)
Both `seating::create_letters(&seats, &li)` call sites (hot record run pre-pass, main call) now read
`.map_err(|e| no_fp_unlever(letter_follows(e, tlv_follows)))?`. `tlv_follows` is defined at L1670, before both.

Variants each mapper changes:
- `letter_follows` (mr#176): only `LetterNotComparedNoFingerprints`, and only its `follows` field; every other variant passes through unchanged.
- `no_fp_unlever` (this FIX): only `SeatNoFingerprintKnown(i)` when `!no_fp_lever` (to a Failure with the shortened text); every other variant goes through `e.into()`.
The variants differ, so neither mapper's text depends on the other having run. No STOP.

## Results
- Rows by name (R1-R10, the four s2 rows, mr#176 rows 1-25 of its RED table): `Summary 39 tests run: 39 passed, 4694 skipped`.
- Gate (`build-gate.sh ... origin/master --no-mutation`):
  - header: `== build-gate: wt-mr-fix-create-shapes @ 1a2908b0 (repo mnemonic-refugium) ==`
  - PASS toolchain 1.85.0, PASS fmt, PASS clippy, PASS nextest 4699 tests run, 4699 passed, 34 skipped, PASS doc, PASS vendor, PASS trace
  - SKIP mutation (--no-mutation: the gate is incomplete)
  - out: /scratch/cache/build-gate/wt-mr-fix-create-shapes-1a2908b0

No test or snapshot edited. STOPs: none.
