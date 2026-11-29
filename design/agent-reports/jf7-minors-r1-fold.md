# JF7 Minors, re-check r1 fold

Input: `agent-reports/recheck-mr-JF7-minors-r1.md` (C=0 I=2 M=6 N=2), persisted in `b81ed09b`. Branch jf7. Nothing pushed.

## Shas

| Repo | Commit | sha |
|---|---|---|
| mnemonic-refugium | RED rows | `5030c5dd` |
| mnemonic-refugium | GREEN (gate output in the message) | `c653502e` |
| mnemonic-refugium | E57 subsection, TRACE rows and counts | `f6efca13` |
| mnemonic-refugium | this report | the commit that adds this file (the head of jf7) |
| mnemonic-toolkit (`tk-worktrees/o0042a`) | manual `45-mr.md` | `f7f9a0f4` |

## Gate

`mr-gate` at GREEN, second run (after three test re-pins; the first run had exactly those 3 failures):
fmt 0; nextest 0, 3042 run, 3042 passed, 31 skipped; doctest 0; clippy 0; rustdoc 0; vendor 0.
Vectors: `mr vectors --out` plus `diff -r` against `crates/mr-codec/tests/vectors`: identical (437 files). No new `Error` variant. R5 and PE snapshots pass as pinned, so no re-pin. Code-ban grep over the src diff: no hit. Manual `make lint`: exit 0. TRACE counts by script: every phase row's columns sum to its Rows; the columns sum to the Total (2366, 99, 767, 125, 521, 226, 213, 415); 25 `jf7_r7_` names appear once as `fn` and once as a row.

## RED evidence (`5030c5dd`, jf7_items, 25 rows: 7 FAIL, 18 PASS)

| Row | Failed at |
|---|---|
| `jf7_r7_r1_8_…` (new, I-1) | a card with fingerprints and no xpubs offered `give it as the record "@1=[59ead534/…"` for the wrong kit's cut line |
| `jf7_r7_r1_14_…` (new, M-1) | "fills too" note on the right plates |
| `jf7_r7_r1_11_…` (new, M-3) | `--epoch E` gave clap's "invalid digit found in string" |
| `jf7_r7_r1_22_…` (new, M-4) | `--index 4294967296` said "not in 0 … 4,294,967,295" |
| `jf7_r7_r1_9_…` (new, N-2) | `[m/]` said "write `[FINGERPRINT/]`" |
| `jf7_r7_6_…` (tightened, I-2) | `dave`: "neither an mk1 plate nor a … record", not "looks like seed words" |
| `jf7_r7_16_…` (tightened, M-5) | the kit had no `mr verify … "THEIR_DEVICE_RECORD"` line |

`jf7_r7_8_…` was edited (its first half moved to a keyed seat) and passes before and after. The unquoted-line assertions of `jf7_r7_6` and the LEAD part of `jf7_r7_r1_11` sit after an earlier failing assertion in their rows, so RED shows no separate failure for them (the reviewer's probe showed the old texts). The LEAD part had a setup slip (card positional before `--lead`, so clap refused the card first), fixed at GREEN.

## Findings to changes

- **I-1**: `seatkey::CutFp` (`Printed`, `Keyed`). `seat::card_fingerprints` returns `Keyed(fp, xpub bytes)` only where the card has both the seat's fingerprint and its Pubkeys TLV key; `as_record` takes it only when the line's xpub equals that key, else `FAULT_CUT` (text now ends "`mr` takes no fingerprint for a line that it cannot check against a key on the card"). A card with no Fingerprints TLV keeps `Printed(00000000)` (`verify`, `member`, `address`, `export`, and `create`/`upgrade --no-fingerprints`). Reading of R7-9 and its test: the card itself prints no fingerprint there and its records are `[00000000/PATH]XPUB`; such a record is only "filled" (A9), so the R7-1 hole is not open. Recorded in E57.
- **I-2**: `keys::read_with` refuses a `seat` value followed by a `key:` value (also bound `@j=seat`) as the start of a seat-key line, "quote it whole". `plates::read_key_text`: a lone alphabetic word reads "looks like seed words (1 word, not echoed)".
- **M-1**: `SeatingFailure.seats`; `seat::plate_lines` is shared by the success path and the refusal path (Verify only). `seed_plate_notes` makes a note only while some seed-filled seat lacks a plate or record that agrees.
- **M-2**: manual and E57 rewritten to match the binary.
- **M-3**: `PRINTED_PLACEHOLDERS` gains ADDRESS, LEAD, DESCRIPTOR, CARD (the grep of printed command lines found no other bare word that a guard site reads). `printed_placeholder_for(value, letter)`; per-flag parsers `parse_height/time/epoch/slot/index`. The card guard now checks every card string. `--lead`, `--funded-address`, `--witness-descriptor` name a placeholder.
- **M-4**: the "not in 0 … N" test uses `s.parse::<i128>()` without trim, so padded or signed values keep clap's text (clap used `FromStr` at `dfd61e7a`). `parse_index` says 2,147,483,647 for any value past it.
- **M-5**: one more kit note, "your check: `mr verify MR1_CARD --network N --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"` …", after the device-record notes.
- **M-6**: E57 now says 19 rows at RED, 20 at GREEN, 25 after this fold (counted by `git show <sha>:… | grep -c "^fn jf7_r7_"`).
- **N-1**: unchanged. **N-2**: `[m]` and `[m/]` records say `[FINGERPRINT]` (and `[00000000]`).

Re-pins (intended): `m13a_fold_r6_not_echoed_holds_no_value`, `m13a_fold_r7_not_echoed_signed_padded` (the `--index` range text); `jf3_ml_seed_material_under_keys_is_named` (`qzqzqz` is now seed words; the old text is pinned with `qzqz1qz`).

## Judgment calls

1. **M-1 predicate.** The ruling says the note fires only for a plate that is not the plate of a seat the run needs. A plate that agrees with a seed is always of a seat a seed fills, so I could not read "needs" as a property of the plate alone, and FIXLIST R7-14's own case has the same shape as the review's probe G1. I used: the note is made only while some seed-filled seat has no plate or record given that agrees with it. FIXLIST's case (plate for one of two seed seats) still gets the note; G1 (a plate for each seed seat) gets none. If the coordinator meant another predicate, the change is `seating::seed_plate_notes`.
2. **Card with fingerprints and no xpubs** refuses every cut line, the right kit's too (the line's xpub cannot be checked). This follows the ruling ("everywhere else, refuse").
3. `CARD` added to the placeholder list (not asked); it is printed as `--sibling CARD` and cannot be a card string.

## Not done

- Snapshots were not re-pinned: none changed.
- N-2 has no manual sentence (the manual never described those forms); it is in E57 only.
- The two persisted-report commits and the FOLLOWUPS R6-9 line were not touched.
