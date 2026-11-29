C=0 I=0 M=2 N=2

Review of 6bb567d0..15dc4c7b (RED 1b947c1b, GREEN 4b831061, docs bd89a781, report 15dc4c7b) and toolkit cb3d724c. Read-only; probes ran in scratch copies under my own target dir, since deleted.

## Critical

None.

## Important

None.

## Minor

**M1. Carried (a) is claimed more widely than built: a record of a plate-filled seat's key with a foreign fingerprint is still accepted silently on an unkeyed card.**
- Where: `crates/mr-codec/src/seating.rs`, `finish()`, the second loop (about L4283-4310). It acts only on a record that is in `skipped_records`, and a record lands there only when some keyed seat at its path skipped it. Manual `45-mr.md`, the `--keys "[fp/path]xpub"` row, says a record "of the key a seed or a plate fills a seat with, at that seat's path, that carries another fingerprint … is refused … (it is not set aside as "no seat of this card", nor confirmed silently)". E57 "Nits" carried (a) and the FOLLOWUPS entry say the same without the keyed-card condition.
- Scenario (probe, `Fx::new(MULTI)`, unkeyed card, one origin path per seat): seeds for seats 0 and 1, plate and `--seat-check` for seat 2, plus `[deadbeef/<path of seat 2>]<seat 2's xpub>`. `member` and `address` exit 0 with no line about the record. The seed-filled half is refused, because the first loop is unconditional. The row `jf7_n_c_a_..._plate_filled_..._is_disputed` uses `keyed(&[0])` with `shared_path = true`, which is the one shape that reaches it.
- Severity: the record only repeats the plate's key, so the output is right. Silence is no worse than telling the user nothing, so no code change is earned. The manual, E57 and FOLLOWUPS should say "on a card that keys a seat at that path", or drop the plate half.

**M2. The new J7 N-1 note is printed for `upgrade`, where it is false.**
- Where: `crates/mr-cli/src/common.rs`, the `MissingRequiredArgument` arm (about L1815-1825). The condition is `--passphrase` in args and a missing `--hot-record…` in the clap list. `upgrade` has the same `requires = "hot_record"` flags and takes `--passphrase` legitimately (`upgrade.rs:166-169`).
- Scenario (run on the GREEN binary): `mr upgrade md1… --hot-parent-passphrase yes --passphrase 1=x`, with `--hot-record` forgotten. clap's list appears, followed by "note: `verify`'s card form takes no passphrase; … leave a seed that has one out …". That is the wrong verb, and it tells an upgrader to drop a passphrase `upgrade` accepts. Exit 2, no wrong result, but it is a false statement about the user's command.
- Fix: gate the note on the verb being `verify` (the usage line, or the subcommand in args). The row's negative case covers only `verify --hot-record A/24/0`.

## Nit

**N1. The manual's spend-line example labels the card digest prefix as the set id.** `45-mr.md`, new paragraph after the `mr member … --for-spend` example: "`--seat-check 01a0adbd…:@0=sc:…` (the card's set id, as the kit notes print it)". The example's card is `[card 01a0adbd]`, and `[card …]` is the digest prefix (`verify.rs:154-156`). The set id and the digest are never equal, as J1 N-3 itself shows. Use a different example prefix.

**N2. J6 N1 disposition.** The parentage pass line says "seed C, with its passphrase, has master fingerprint …" after `--hot-parent-passphrase no`. "No change, spec-thread" is defensible because the spec pins the text (§7 `verify`). It is the one "no change" Nit that prints a false claim rather than a missing hint, so the spec thread should take it first.

## Verified

**Gate and counts**
- Full suite once, at 15dc4c7b, `cargo nextest run --locked`, fresh target dir: 3116 run, 3116 passed, 31 skipped, 73 s. This matches the implementer's gate.
- TRACE: each of the 8 `jf7_n_` names appears exactly once as a fn in `jf7_nits.rs` and exactly once as a TRACE row. By script, the Counts table's per-row columns sum to each row's Rows. Rows sum to 2440, and the Total row says 2440, P 839. JF7 is 99.
- The Nit tally in E57 recounts: 17 Nits = 5 changed + 12 no change (6 of them spec-thread: J1 N-4, J1 N-5, J4 N2, J5 N1, J6 N1, J7 N-3). This matches FIXLIST-r7's 17 (J1 6, J2 1, J4 2, J5 1, J6 3, J7 4).

**RED rows**
- Built 1b947c1b separately (`git archive`, its own target dir) and ran `jf7_nits`: 6 failed, 1 passed (7 tests; the 8th row is added at GREEN).
- Each failure is at its own assertion:
  - j1n1: the spend line lacks `--seat-check`.
  - j1n3: missing the swapped-id text.
  - j1n6: the old map text.
  - j7n1: the list has no note.
  - j7n2: no next step.
  - (a) plate row: the RED expected warning text is absent (silent exit 0).
- The (b) row passes at RED, as declared: it pins behaviour that already held.

**(a) record with a foreign fingerprint**
- Spec citation:
  - §4 "Admission" says recovery verbs warn and use the card's fingerprint, and every other verb fails the rule with "conflicting fingerprint" (`SPEC_refugium_mr1.md` L8962-8975).
  - L9025-9028 says "a plate or record whose fingerprint no seat at its path declares is refused outside the recovery verbs".
  - The citation holds, and a keyed seat's record already refuses the same way (`fingerprint_differs`), so refusal over warning is the consistent reading. The brief's "warning" was the weaker reading.
- Only `member` and `address` gain a refusal. `verify` already refused this record, as probed (the key-twice or conflicting-fingerprint rule). `export` and `--for-spend` take no confirmer records.
- It cannot refuse a valid run, by probe:
  - The seat's true record with its true fingerprint draws nothing, in `member` (rows) and `verify` ("confirmed by record 2", "verify: passed").
  - A `--no-fingerprints` card has `seat_fp = None`, so `fingerprint_differs` returns Ok before any comparison. The suite's records-on-no-fingerprints rows all pass.
  - A card declaring 00000000 for a seat: `member` and `address` already refuse a seed on it before records are read ("declares master fingerprint 00000000 … matches no seed (§4)"), so the new check adds no false refusal there. `verify` already refused the true-fingerprint record.
  - A `[00000000/…]` record of a seed-filled seat on a fingerprinted card is refused as "carries fingerprint 00000000, but the card declares X". That equals the pre-existing keyed-seat behaviour, so it is not new.
- Mutations in a scratch copy, each failed its row: dropping the seed-loop dispute fails the seed row, and dropping the plate-site dispute fails the plate row.

**(b) the single-candidate arm**
- Scratch-copy mutations of `export.rs`, each failed `jf7_n_c_b_export_single_candidate_arm_refuses_by_half`:
  - `if n_all == 1` to `if false`.
  - Swapping the key and wallet half selection.
  - `leave_out` to `false`.
- So the row fails if the arm's refusal is broken. The "reachable" correction in E57 and FOLLOWUPS is supported.

**(c) the manual's "checks nothing" wording**
- The two forms named are the two the candidate path emits: `no_key_warning` ("checks nothing: seat @j has no key in this run") and `candidate_warnings` ("seat @i: nothing fills it, so … checks nothing"). A third form, "undecided", belongs to `apply_seat_checks`, outside that paragraph. The wording is accurate.

**(d) E57 Choice 2**
- The note is accurate. `mr` prints `--seeds SEEDS` only as a lone value. Every other printed `--seeds` placeholder holds a `_` (`SEEDS_YOU_HOLD`, `THEIR_OWN_SEED`, `HOT_CHILD_WORDS`), which the `_` test catches anywhere (`guard.rs:2822`). Documentation is the right disposition.

**Fixes and dispositions**
- J1 N-1 spend line:
  - `spend_command` has one caller (`export.rs:1215`), so the stdout line and the heir-file lines agree.
  - It keeps the value only for seats bound to a plate and given a value, with the full set id.
  - A value that checked nothing at export is ignored again at spend with the same keys, so the spend run cannot newly fail.
- J1 N-3: it compares full-length ids only. A value that is neither id keeps the plain text (the row's third case).
- J1 N-6, J7 N-2: text only. The jf4 row re-pin matches the new text.
- "No change" claims spot-checked as true:
  - J1 N-2: `horizon: 9 years (--horizon)` and `epochs 0 … 4` are printed (`export.rs:1078-1080`).
  - J4 N1: post-parse usage errors print `mr:` (probe output).
  - J6 N3: the refusal names the paths to give (`hotrecord.rs:250-256`).
  - J4 N2, J5 N1, J7 N-3: all spec-pinned (J1 N-4 and N-5 are spec-§5c/§7-text items; each still refuses and the refusal names a remedy).
- Carried (e), importants-r1 N2-N5: folded in `jf7-importants-r1-fold.md` (N2 spec cite, N3, N4, N5 `SeatingRulePlate`). The "already folded" claim is true.
- Under the rule "a change is earned only if the wrong outcome is worse than telling the user nothing", I found no disposition to overturn. N2 above is the closest.

**Manual vs binary**
- The new text matches the binary for the spend line, the swapped ids, the `tr` map route, and the `--passphrase` note. The carried (a) sentence matches in the keyed shared-path shape only (M1). I did not rerun `make lint` (settled).
