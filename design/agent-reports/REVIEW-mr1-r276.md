# REVIEW-mr1-r276: spec fold "Seat advice simplified", after the r275 fold

- Diff reviewed: `git diff cac9fa0b 1fe2e93f` (design/SPEC_refugium_mr1.md,
  design/FOLLOWUPS.md, scripts/trace-quote-allowlist.txt), branch
  `claude/project-thread-2nr09c`. The r275 fold is commit `1fe2e93f`
  (read with `git diff c45d597f 1fe2e93f` and its commit message, which
  lists the author's *defaults*).
- Previous reviews: `design/agent-reports/REVIEW-mr1-r274.md` (C/I = 1/4)
  and `REVIEW-mr1-r275.md` (C/I = 0/2).
- Inventory: `/mnt/project-files/handoffs/r8/seat-advice-inventory.md`
  (65 texts; rows C1 and C2 now note that r275 I-2 keeps the seat check
  printed as data).
- Build read at `d5e3616f` with `git show`:
  - `crates/mr-codec/src/plates.rs`: `check` L1287 to L1430 (the order
    is conflicts, then missing, then surplus; the foreign arm is L1340 to
    L1385, the fingerprint-less arm L1391 to L1420), `compare_text` L2156
    to L2177, and the seating L1600 to L1696;
  - `crates/mr-codec/src/seating.rs` L3166 to L3215 (the `seat_check`
    closure);
  - `crates/mr-cli/src/seat.rs` L540 to L610 (the `verify --keys`
    fingerprint-less form, which runs before seating);
  - tests `jf3_items.rs` L1662 and `jf7_spec59.rs` L814 to L869, which
    show both plate refusals firing at a seat's path.
- md-cli 0.20.3 and md-codec, read from source in
  `/home/claude/descriptor-mnemonic/crates`:
  - md-cli: `parse/keys.rs` `parse_key` (the 65-byte payload is
    `bytes[13..78]`, depth must be 3 or 4, version per `--network`),
    `cmd/encode.rs` `run`, `parse/template.rs` L2731 to L2992 (a
    `--fingerprint` needs no `--key`; an unreferenced binding is
    refused), `format/json.rs` L413 to L430 (`JsonTlv.pubkeys:
    Option<Vec<(u8, String)>>`);
  - md-codec: `identity.rs` `compute_wallet_policy_id` L191 to L285 (it
    hashes fingerprint values).
- Owner ruling 2026-10-06 21:25 UTC: Critical and Important only. r275's
  Notes 1 to 8 (FOLLOWUPS `mr-r275-deferred-minors`) are not re-reported.
- Line numbers are of the spec at `1fe2e93f` unless marked.

## Checks that passed (no finding)

### r275 I-1 is fixed

The fix asked for comparing keys, never xpub text. It is in place:

- **Step 2** (L16795 to L16803) reads "Compare the keys, never xpub
  text". It gives the reason: md leaves the parent fingerprint
  `00000000`. This matches md-codec `derive.rs`, where `md descriptor`
  rebuilds a stored key with `parent_fingerprint` zero. An md1 is
  compared through step 3's `md inspect --json` `pubkeys` check, with
  the export's xpub at the seat. A plate or record is compared by its
  seat check.
- **Step 3's md1 bullet** (L16822 to L16839):
  - it no longer carries the "while its key there … is the export's"
    guard;
  - it takes the export's xpub at the seat being fixed, and the md1's
    own xpub at every other keyed seat.
- **Why the export's xpub works.** `md encode --key` reads only
  `bytes[13..78]`, the chain code and the compressed key
  (`parse/keys.rs`). So a correct export's depth, parent fingerprint and
  child number cannot reach the new md1. The `pubkeys` comparison is
  then a comparison of 65-byte keys, for each index.
  - A correct export passes the comparison.
  - A wrong one fails it, and so does a passphrase-less one. Both are
    discarded.
  - Step 1 (L16786 to L16791) now names that check.
- **Step 3's third bullet** (L16840 to L16847) finds "whose export at
  that path it is" with the same check. This is a *default*.
  - Followed in r275's main cell (a fully keyed md1, with a correct
    export from the holder), the procedure reaches the re-encode and
    then the rerun. A correct card is issued.
  - It also handles a swap (`SeedKeyOtherPath`). Seed A has seat @i's
    fingerprint but derives seat @k's key. A's export at seat @i fails
    the check, and so goes to the third bullet. There B's export at
    seat @i passes, and bullet 2 then re-encodes with B's fingerprint.
    The rerun with A and B issues a correct card.
- **§4 entry.** Item (2) reads "the keys (never xpub text)", and item
  (13) records the replacement.
- No normative text still says "compare the xpubs". The phrase survives
  only in history (L8660 to L8725).

### r275 I-2 is fixed

- **Fingerprint-less plate text** (L11113 to L11140). It now prints
  "its seat check at seat @<s> is sc:<x>" before the pointer, in both
  places:
  - `verify --keys`;
  - the seating refusal.
- ***Foreign plates*** (L11252 to L11287) does the same. Its shared-path
  form prints one value per seat at the path. That is a *default*.
- **Step 2's heir** (L16803 to L16806) is pointed at the value
  "`mr`'s refusal prints".
- **Buildable.** `compare_text` already computes the value through the
  `seat_check` closure (`seating.rs` L3174 to L3205). The closure takes
  the card's xpubs, the plates the rule seats, and seeds by fingerprint
  or letter.
  - The tests at `jf3_items.rs` L1662 and `jf7_spec59.rs` L814 and L869
    show the refusal firing at a seat's path.
  - For the `verify --keys` form, which runs before seating, the build
    impact (6b) says to compute it from the same inputs.
- **r274 I-3's case**, an heir with the seat's true key on a plate whose
  fingerprint is missing or mistyped, now runs to its end:
  1. `verify --keys` refuses and prints sc:<x>.
  2. Its key half, and its wallet half too when the run's other keys are
     the kit's, equals the kit notes' `--seat-check` value. The key half
     hashes only the set id, the seat index and this key (§7 `member`,
     L22066 to L22072).
  3. "If the values match", `mr export` takes the plate with the
     fingerprint-disputed warning (§4 L11155 to L11163).
  - Another wallet's plate gives a key half that differs. Step 2 then
    sends the heir to another kit's plate or to the seed.
- **New risk from printing the value: none.**
  - Feeding the printed value back as `--seat-check` would tie only
    untied seats.
  - It cannot pass *Foreign plates* or the fingerprint-less refusal.
    Those fire outside the recovery verbs whatever value is given.
  - In the recovery verbs the plate is already taken with a warning.
  - The untied-seat line printed the same sc:<x> before the fold
    (L14596 to L14603).

### Refusals unchanged

`1fe2e93f` touches the advice text of two refusals and the procedure.
Each keeps its condition, its place and its exit code:

| Refusal | Old (`cac9fa0b`) | New (`1fe2e93f`) | Change |
| --- | --- | --- | --- |
| Fingerprint-less plate, `verify --keys` and seating | L10744 to L10758 | L11113 to L11140 | text after the reason only |
| *Foreign plates*, one-seat and shared-path forms | L10873 to L10905 | L11252 to L11287 | text after the reason only |

The other refusals that r275 listed are untouched by `1fe2e93f`, except
for the line shifts:

- the mixed md1 at admission, L14640 to L14664;
- *Keys*, L20798 to L20830;
- the binding refusals, L20856 to L20878;
- the hot seat, L20919 to L20938.

### Rulings

The fold's *defaults* override none of these rulings:

- Q38 (`00000000` is kept in step 3, L16818 and L16834);
- "Refuse mixed md1", with its condition and admission unchanged;
- R8-1 (L16772 to L16775, L16848 to L16855);
- R7-1 (seat checks for keyless seats);
- "On the label";
- "Keyed seats only";
- the hot/cold guardrail (L16844 to L16846);
- "Keep uncapped".

I-1 below shows that one *default* makes part of the stated *reason*
for "Refuse mixed md1" untrue in one case. The ruling's condition is
untouched.

### §4 entry citations

Every line range cited in the entry lands on the cited text at
`1fe2e93f`:

- the rule, L16756 to L16768;
- the procedure, L16770 to L16864;
- the kept list, L16889 to L16925;
- the md route, L16927 to L16957;
- §4, L11115 to L11140, L11231 to L11234, L11249 to L11252, L11260 to
  L11287, L11386 to L11442 and L11470 to L11473;
- §5c, L12932 to L12946, L14640 to L14664 and L15223 to L15235;
- §7, L16340 to L16367, L19185/6, L19612 to L19615, L20257 to L20262,
  L20798 to L20826, L20856 to L20878, L20919 to L20938, L21043 to
  L21049, L22166 to L22183 and L23337/8.

The FOLLOWUPS N-2 cite has moved to L9532, which reads "Engrave those
same cards".

### Trace quotes

`python3 scripts/trace-quote-check.py` reports "0 new, 196 allowlisted;
0 stale allowlist entries; 0 unparsed".

### FOLLOWUPS

- `mr-seat-advice-simplified` gains (4b) and the r275 build lines.
- `mr-r275-deferred-minors` holds r275's Notes 1 to 8.

## Critical

None.

## Important

### I-1. On an md1 that keys every seat, a seat whose holder cannot export (a lost or sealed seed) can no longer be encoded again. The mixed-md1 refusal's procedure, the only way past it, is then a dead end for a correct, funded md1.

- **Location.**
  - Step 3's md1 bullet, L16828 to L16835: "XPUB_i, for the seat being
    fixed, the xpub of its holder's export, and for every other seat the
    md1 keys the md1's own as `md descriptor` … prints it … or no
    `--fingerprint` at all".
  - Step 2, L16798 to L16801: "For an md1, the comparison is step 3's:
    encode it again with the export's xpub at this seat".
  - The mixed-md1 refusal, L14640 to L14664. Its reason (ruled, owner,
    2026-10-06 19:55 UTC) says "nothing is lost, since a card without
    fingerprints is fully supported", and that the procedure re-encodes
    the md1 "from the holders' own exports, **or with no fingerprint at
    all**".
- **What happens.**
  1. Take a 2-of-3 md1 that keys every seat and is funded. Its
     Fingerprints TLV leaves out seat @2, a mixed md1. Seat @2's seed is
     lost, or is an heir's seed sealed away from the user.
  2. `mr upgrade` refuses at admission and points to the procedure
     (L14640 to L14645). The refusal names seat @2.
  3. Step 1: seat @2's holder cannot load a seed, so there is no export.
     Step 3's lead excuses only "an heir without one".
  4. Step 3's md1 bullet applies, since the fingerprint is missing.
     Since `1fe2e93f` it takes XPUB_2, "for the seat being fixed", from
     "the xpub of its holder's export". There is none.
     - The md1's own xpub for seat @2 is printed by
       `md descriptor MD1_STRINGS --network NETWORK`.
     - Before `1fe2e93f` that xpub was the bullet's only source:
       "XPUB_i the md1's own xpub for that seat as `md descriptor`
       prints it, never one taken from an export" (`c45d597f`).
     - The bullet now allows it only "for every other seat". "or no
       `--fingerprint` at all" removes the fingerprints and still needs
       XPUB_2.
  5. No branch is left. The user cannot write the `md encode` line, and
     so cannot make the md1 `upgrade` takes ("one that declares one for
     every seat or one without the TLV").
  6. The md1 is correct and the funds are spendable by the 2 remaining
     holders. Yet the procedure cannot issue the card.
     - A no-fingerprint re-encode from the md1's own keys is safe here.
     - Every key is the md1's, so the `pubkeys` check is equal by
       construction.
     - The card declares no fingerprints, which the spec fully supports.
- **Why it matters.**
  - It is a dead end on a correct key, in the procedure behind a ruled
    refusal.
  - It makes untrue, for this case, the ruling's own reason "or with no
    fingerprint at all".
  - The case is a common one: a lost or sealed seed is the usual reason
    a seat has no fingerprint. A cosigner who cannot load their seed is
    also the usual reason anyone moves to a recovery card.
  - It is a regression made by `1fe2e93f`. r275's sweep reached a
    correct card in this cell ("S3b 'or no `--fingerprint` at all' with
    md1 xpubs → correct card without fingerprints"). r275 Note 7 covers
    only the partly keyed md1, where md prints no xpub at all.
- **Fix text.**
  - Step 3, md1 bullet: replace "XPUB_i, for the seat being fixed, the
    xpub of its holder's export, and for every other seat the md1 keys
    the md1's own" with this text: "XPUB_i, for the seat being fixed,
    the xpub of its holder's export (where its holder cannot export, a
    lost or sealed seed, the md1's own, and then no `--fingerprint` at
    all), and for every other seat the md1 keys the md1's own".
  - Step 1, at its end, add: "A holder who cannot load the seat's seed
    (lost, or sealed for an heir) exports nothing. In `mr upgrade` of an
    md1 that keys the seat, step 3 encodes the md1 again with its own key
    there and no `--fingerprint` at all. On an md1 that does not key the
    seat, nothing replaces the export: the seat's plate fills it, and
    the witness checks it."
  - Step 2, after "encode it again with the export's xpub at this seat",
    add: "(at a seat whose holder cannot export, with the md1's own:
    nothing is compared there, the key being the md1's)".
  - Neither change gives the user a typed value. The xpub comes from md,
    from the md1 being upgraded. The new md1 has the old one's
    `pubkeys`, which the check confirms. So no wrong card can follow.

## Sweep table: §5c *If a seat's key is in doubt* (procedure L16770 to L16864)

Steps:

| Step | Lines |
| --- | --- |
| S1 | L16777 to L16791 |
| S2 | L16792 to L16812 |
| S3a (plate or record) | L16815 to L16821 |
| S3b (md1 fingerprint) | L16822 to L16839 |
| S3c (md1 key) | L16840 to L16847 |
| S3d (`create`) | L16848 to L16855 |
| S4 | L16856 to L16858 |
| S5 | L16859 to L16864 |

Commands, as the spec gives them:

- **S3b:**
  `md encode "TEMPLATE" --key @i=XPUB_i --fingerprint @i=FP_i … --network NETWORK`,
  then `md inspect --json` on the old and the new md1, comparing
  `descriptor.tlv.pubkeys`.
- **S3a:**
  `mk encode --xpub XPUB --origin-fingerprint FP --origin-path "PATH" --policy-id-stub STUB`,
  or "give the export in its place".
- **S4:** rerun `mr` with `--keys "@j=RECORD"` or `--seeds`.
- **S5:** each holder's `mr verify` line, plus
  `mr verify MR1_CARD --digest DIGEST`.

Outcomes are read literally at `1fe2e93f`. Note 1 below marks the cells
where S2's plate or record comparison needs a card that does not exist
yet. S4 always reruns with the export, so that comparison changes no
outcome.

### `mr upgrade`: fully keyed md1

`md descriptor` prints every xpub for this md1.

| Seat kind | Seed typed (`--seeds`) | Device xpub export | mk1 plate | `@i=` binding |
| --- | --- | --- | --- | --- |
| cold keyed seat | 1 | 2 | 3 | 4 |
| hot seat | 5 | 6 | 7 | 7 |
| heir or sealed seat | 8 | 9 | 9 | 9 |
| foreign seat, mk1 plate | 10 | 10 | 11 | 10 |
| seed filling several seats | 12 | 12 | 12 | 12 |
| passphrased seed | 13 | 13 | 13 | 13 |

1. *Correct card.* The `SeedKeyOtherPath` form points to the procedure
   (L20814 to L20819).
   1. S1: the export.
   2. S2 and S3b: re-encode with A's export at seat @i. `pubkeys`
      differ, so the new md1 is discarded.
   3. S3c: B's export at seat @i matches, so B holds the seat.
   4. S3b: re-encode with B's fingerprint. `pubkeys` match.
   5. S4: rerun with A and B.
2. *Correct card, or no card for a passphrase-less export.* *Keys*'
   "another key" (L20800 to L20801) points here.
   1. S1: the holder's export.
   2. S3b: re-encode with the export at seat @i and the md1's other
      xpubs. `pubkeys` match, so the md1 is kept.
   3. S4: rerun.
   - A passphrase-less export makes `pubkeys` differ. S3c then finds no
     holder: "do not upgrade". No card.
3. *Correct card.* *Foreign plates* or the binding refusal (L20856 to
   L20878).
   1. S1.
   2. S2, the md1 part, by `pubkeys`. The plate part names `mr verify
      --keys`, which has no card (Note 1).
   3. S3a: the export in the plate's place. S3b if the md1's
      fingerprint differs.
   4. S4.
4. *Correct card.* The binding refusal. Same as cell 1, steps 2 to 5.
5. *Not reached.* The derived child's form is kept (L20919 to L20923);
   `mr` derives G.
6. *Correct card.* The record form (L20923 to L20930).
   1. S1: the BIP-85 child exported at the hot path.
   2. S3b with the child's xpub and its fingerprint G′. `pubkeys` match.
   3. S4.
   - A child's key at a cold seat goes to S3c: the guardrail, then "move
     with `mr create`". No card.
7. *Correct card.* As cell 6.
8. *Correct card when the holder can export.* As the cold keyed seat.
9. **Holder cannot export: dead end (I-1).** Mixed md1 (L14640 to
   L14664): S3b has no source for XPUB_i. After the I-1 fix, S3b with the
   md1's own xpub and no `--fingerprint` issues a correct card without
   fingerprints.
10. *Correct card.* As the cold keyed seat.
11. *Correct card.*
    - S3a's STUB does not exist before a card (r275 Note 4).
    - "Give the export in its place" leads to S4.
12. *Correct card.*
    - S1 exports at each seat's path.
    - S3c: "one seed in two seats takes one letter".
    - S4 with the seed.
13. *Correct card with the passphrase; no card without it.*
    - S1 with the passphrase.
    - A passphrase-less export makes `pubkeys` differ, and S3c finds no
      holder.

### `mr upgrade`: partly keyed md1

`md` prints no xpub for this md1.

| Seat kind | Seed typed (`--seeds`) | Device xpub export | mk1 plate | `@i=` binding |
| --- | --- | --- | --- | --- |
| cold keyed seat | 14 | 14 | 14 | 14 |
| cold unkeyed seat | 15 | 15 | 15 | 15 |
| hot seat | 16 | 16 | 16 | 16 |
| heir or sealed seat | 17 | 17 | 17 | 17 |
| foreign seat, mk1 plate | 18 | 18 | 18 | 18 |
| seed filling several seats | 19 | 19 | 19 | 19 |
| passphrased seed | 20 | 20 | 20 | 20 |

14. *Correct card, or no card.* S3b takes every keyed seat's xpub from
    its holder's export (L16831 to L16833).
    - Correct exports make `pubkeys` match. S4 then issues the card.
    - A wrong export makes them differ, and S3c follows.
15. *Correct card, or refused by the witness.*
    - S2: fingerprint only (L16800/1).
    - S3b with no `--key` and the FP from the export.
    - S4 with the export bound. The witness (L20681 to L20686) checks the
      key.
16. *Correct card, or refused by the witness.*
    - Keyed: as the cold keyed seat.
    - Unkeyed: the G form (L20930 to L20935). S1 is the child's export,
      and the witness checks it.
17. *Correct card for an unkeyed seat.*
    - Unkeyed: no FP, so "no `--fingerprint` at all". The seat's plate
      fills it and the witness checks it.
    - Keyed with no export: **dead end** (r275 Note 7, deferred; I-1's
      fix makes no source here, since md prints no xpub of this md1).
18. *Correct card.* As cold keyed or unkeyed; S3a "give the export".
19. *Correct card.* As fully keyed.
20. *No card, as it should be.*
    - Keyed: `pubkeys` discards a passphrase-less export.
    - Unkeyed: the witness refuses it.

### `mr upgrade`: keyless md1

The md1 has no Pubkeys TLV.

| Seat kind | Seed typed (`--seeds`) | Device xpub export | mk1 plate | `@i=` binding |
| --- | --- | --- | --- | --- |
| any cold seat | 21 | 21 | 22 | 21 |
| hot seat | 23 | 23 | 23 | 23 |
| heir, foreign, several seats, passphrased | 24 | 24 | 24 | 24 |

21. *Correct card, or refused by the witness.*
    - S2: fingerprints only.
    - S3b with no `--key`. Both `pubkeys` are absent, so they are equal.
    - S4 with the exports bound. The witness checks each key.
22. *Correct card, or refused by the witness.* As cell 21, with S3a
    "give the export".
23. *Correct card, or refused by the witness.*
    - The G form points here.
    - S1: the child's export.
    - The witness checks it.
24. *Correct card, or refused by the witness.*
    - As any cold seat.
    - A seat with no export leaves out its FP: "no `--fingerprint` at
      all".
    - A passphrase-less export is refused by the witness.

### First `mr create` (no md1, no card)

| Seat kind | Seed typed (`--seeds`) | Device xpub export | mk1 plate | `@i=` binding |
| --- | --- | --- | --- | --- |
| cold seat | 25 | 26 | 27 | 28 |
| hot seat | 29 | 30 | 30 | 30 |
| heir or sealed seat | 31 | 32 | 32 | 32 |
| foreign seat | 31 | 32 | 32 | 32 |
| seed filling several seats | 33 | 34 | 34 | 34 |
| passphrased seed | 33 | 35 | 35 | 35 |

25. *Correct card.* The seed derives at its own path. The tie refusals
    point here, and S4 gives the seed's letter.
26. *Correct card if the plan is right.* The off-path refusal (L11386 to
    L11442) points here.
    1. S1: the export at "this seat's path".
    2. S2's `mr verify --keys` has no card (Note 1).
    3. S3d: bind `@j=` by the typed number.
    4. S4, then S5 against the role table.
27. *Correct card.* A holder-minted plate: S3a "give the export", then
    S4.
28. *Correct card if the plan is right.* A wrong typed binding: S3d binds
    the holder by the typed template. This is the accepted exposure
    (L11348 to L11356, `cac9fa0b` numbering).
29. Not applicable: `mr` derives the child.
30. *Correct card.* S1: the child's export.
31. *Unreachable.* The creator does not hold that seed.
32. *Correct card.* S1: the holder exports.
33. *Correct card.* S4 with the seed.
34. *Correct card.* S1 exports at each seat's path.
35. *Card for the key exported.*
    - A passphrase-less export gets its card for that key (L16789 to
      L16791).
    - S5: the holder's `verify` with the passphrase refuses before any
      deposit.

### `mr create`: re-mint from the kit (the card exists)

| Seat kind | Seed typed (`--seeds`) | Device xpub export | mk1 plate | `@i=` binding |
| --- | --- | --- | --- | --- |
| any | 36 | — | 37 | — |

36. *Correct card.* S3d uses the seat map in stored order; S5 checks
    `--digest`.
37. *Correct card.* S2 runs, since the card exists. The kit plate is bound
    by its kit line's typed number; S5 checks `--digest`.

### Recovery (`verify`, `export`, `member --for-spend`)

| Seat kind | Seed typed (`--seeds`) | Device xpub export | mk1 plate | `@i=` binding |
| --- | --- | --- | --- | --- |
| heir or sealed: fingerprint-less or foreign plate | 38 | — | 39 | 40 |
| other seats | 41 | 41 | 41 | 41 |

38. *Correct.* The seed proves its key.
39. *Correct reading (r275 I-2 fixed).*
    - S2's heir branch: the refusal prints sc:<x> (L11117, L11265).
    - Compare it with the kit's `--seat-check`.
    - If they match, `export` takes the plate with a warning. If the key
      halves differ, use another kit or the seed.
    - Edge cases: Notes 2 and 3.
40. *Unreachable.* The recovery verbs' kept "undecided" text applies, and
    no card is minted.
41. *Correct.* The holder is present: S1 to S4.

Unreachable cells and why:

- The hot seat with a seed typed in `upgrade`: `mr` derives the child
  and proves G.
- Heir or foreign seeds in a first `create`: the creator does not hold
  them.
- `@i=` in recovery: those verbs mint no card.
- Exports in a re-mint from the kit: the kit carries the plates.

## Notes (below the reporting bar)

1. Step 2's plate or record comparison (L16801 to L16803) names "the
   one `mr verify --keys` prints for the export". `mr verify` needs
   MR1_CARD, and a first `create` or an `upgrade` has none yet. It is
   moot, since S4 reruns with the export anyway. Suggest "(in `mr
   create` or `mr upgrade`, where there is no card yet, give the export
   in its place, step 3)".
2. The plate refusals' second form, "needs every seat's key: rerun with
   seat @<j>'s plate or seed", is a remedy that §5c's kept list
   (L16889 to L16925) does not name. It cannot produce a wrong card.
   At a shared path with two failing plates, though, it asks for a plate
   already given, so the heir loops (the `seat_check` closure counts
   only seated keys).
3. Step 2's heir reading covers two cases: "key halves differ" and
   "values match". A key half that is equal with a wallet half that
   differs gets no branch. §7 `member` (L22118 to L22125) gives it: a key
   at another seat, another kit's value, or a copy error.
4. Step 3 does not say how to tell seat @i's xpub in `md descriptor`'s
   output, which has no `@i` labels. The keys follow the template's
   placeholders in the order `md inspect` prints them. A wrong mapping
   is discarded by `pubkeys`, but ends at S3c's "do not upgrade".
5. Step 3's md1 bullet speaks of "the seat being fixed" in the singular.
   Where a refusal names several seats (the mixed md1, the letter
   refusal), a second re-encode from the original MD1_STRINGS undoes the
   first. Suggest "each named seat's XPUB_i from its holder's export, in
   one encode".
6. The preamble's list of things that are no evidence of a seat (L16772
   to L16775: fingerprint, letter, `@j=`, seat map) leaves out a seat
   check `mr` printed. The plate refusals now print sc:<x> in
   `--seat-check`'s own form. Suggest adding ", or a seat check `mr`
   printed".

r276: C/I = 0/1
