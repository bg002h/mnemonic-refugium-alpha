fold: 2ba0040c gate pass

# Fold J1, review r5 I-1 to I-3 (owner-directed 2026-10-13)

Source commit `3f96d253` (r5 persisted). Fold commit `2ba0040c` on `spec/fold-j1`,
touching SPEC, TRACE and FOLLOWUPS only. Not pushed. Author: Opus, effort high.
r5 I-4 goes to the build, as the owner directed.

## Applied

- **I-1** (SPEC §5d, the **For a co-signer** body). The THEIR_KIT_SEAT_CHECKS gloss now
  uses owner-approved wording 4 in the page's "your kit" voice: "the `--seat-check`
  arguments your kit's notes give and those the kit sheet that came with the new card
  gives, each with its flag". Nothing else on the page changed apart from the I-3
  clause below. `fj1_proc_page_cosigner` follows automatically.
- **I-2** (SPEC §5d, the addendum check line; Build impact (35)). r5's replacement,
  verbatim:
  - `--card PARENT_CARD` becomes `--card CHAIN_CARD`, "with every other card of this
    set in this kit as `--card` (one `--card CHAIN_CARD` each)", with CHAIN_CARD's
    gloss;
  - THEIR_KIT_MK1_PLATES is now "this kit's mk1 plates (one quoted value each)".

  The sentence head "names the parent too" and "Without the parent, a parent seat's
  plate meets AT10" stay. In TRACE, `fj1_kit_addendum_check_line_names_parent`'s
  pinned line was re-pinned, and its AP run now says "CHAIN_CARD NP, her kit's one other
  card of this set". The row also gained r5's two A2P runs, and fixture **A2P** was
  added (A2's command with `--addendum-to NP --card AP`).
- **I-3** (SPEC AT53, kit notes and the co-signer page in lockstep). r5's fix,
  verbatim, goes after THEIR_KIT_MK1_PLATES' "(one quoted value each),": "and, where the
  kit sheet that came with the new card gives this kit no `--seat-check` value, your
  signer's `[fingerprint/path]xpub` record at the path of each of your seats that a
  shape of the new card uses (one quoted value each)," ("your kit" on the page).
  - The O-3/O-4 rationale sentence gains one clause giving the reason, citing §7
    `verify` "Every seed-supplied seat must be confirmed" and r5 I-3.
  - New Build impact **(37)**.
  - New fixtures **N1P** (one seat, `wsh(pk(@0))`, `--no-fingerprints`, room 16) and
    **S1P** (its carry-over successor, `--replace @0 --word1 @0=H1 --keys @0=H0r1`,
    mirroring S).
  - New RED row `fj1_kit_at53_record_where_sheet_gives_no_value`.
- **How "everything in your kit" was decided.** It is applied through r5's concrete fix,
  as the coordinator's direction said ("Concretely: … adds the signer's record (r5's
  fix)").
  - The direction's condition "no `--seat-check` value for a seat the kit holds a seed
    for" is always true read literally. §5c leaves a kit's own seats out of its
    values. So the operative condition is r5's: the new sheet gives the kit no value.
  - A changed seat's record at its new round is in no kit before the new card arrives.
    The gloss therefore names its source ("your signer's") and does not say "in your
    kit".
  - Not a STOP: the phrase as written is exact for every case below.
- **r5's literal I-3 example is unreachable as stated.** A carry-over successor in which
  B still fills @0 would be a successor with no `--replace`, which Q6 refuses (exit 2).
  The row therefore uses the reachable carry-over, which replaces @0 with H.

## FOLLOWUPS added

- `mr-fold-j1-build`:
  - Surfaced now records "(35) re-cut and (37) added by the review r5 fold";
  - (35) re-cut to the CHAIN_CARD line;
  - new **(37)** line, `owed-to-build`;
  - X2R O-4 now names "the For a co-signer page's copy (review r5 I-1, numbered as
    Build impact (37))";
  - new **r5 I-4** line, `owed-to-build`, with r5's exact TRACE replacement: AT53 for
    Alice and Carol only, and Bob's sealed kit holds AT1 and AT54 with no AT53. The
    target string was checked present once.
- `mr-fold-j1-spec-r4-deferred-minors`: Surfaced cites r5 (persisted `3f96d253`). r5
  M-1 to M-5, N-1 and N-2 were appended by id (`deferred-minor`). No duplicates: there
  were no r5 entries before.

## Gate output

- `python3 scripts/trace-quote-check.py`: exit 0, "3863 rows with a Quote column: 3242
  quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194
  pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed". This is
  baseline + 1 row (the new I-3 row), with 0 new misses. The allowlist is unchanged
  (`git diff --quiet`).
- `python3 scripts/test_trace_quote_check.py`: "Ran 22 tests in 0.008s / OK".
- `grep -c J1-OPEN`: SPEC 0, TRACE 0.
- `cargo build --locked`: exit 0. `target/` is in the worktree (`/scratch/...`), and
  `CARGO_TARGET_DIR` is unset.

## Flag table

From `cargo run -q --locked -p mr-cli -- <verb> --help` at head.

| command (new/changed) | flag | in `--help` | note |
|---|---|---|---|
| AT53 (kit notes, page) `mr verify` | `--card` | no | J1-defined |
| | `--network`, `--seeds`, `--keys`, `--seat-check` (THEIR_KIT_SEAT_CHECKS) | yes | |
| addendum check line `mr verify` | `--card` | no | J1-defined |
| | `--network`, `--seeds`, `--keys`, `--seat-check` | yes | |
| TRACE A2P / N1P / S1P runs `mr verify` | `--card` | no | J1-defined |
| | `--network`, `--seeds`, `--keys`, `--seat-check` | yes | |
| fixture `mr create` (N1P) | `--network --shapes --seat-map --keys --role --no-fingerprints --accept-typed-letter` | yes | |
| fixture `mr create` (S1P, A2P) | `--supersedes`, `--no-other-addenda`, `--replace`, `--addendum-to`, `--card` | no | J1-defined (as in fixtures S, A, A2) |
| | `--network --keys --role --word1` | yes | |

## Case table

**Not executed.** Every outcome below is derived from the spec, because addenda and
successors are unbuilt. Quotes are from the SPEC at `2ba0040c`.

**I-2, the addendum check line.** It is printed only on a card without the
Fingerprints TLV, to "each co-signer and open heir whose seed fills a seat" (§5c).

| case | printed command | expected | spec line |
|---|---|---|---|
| Carol (cosigner:F) at AP; @2 in no shape of AP; other card in kit NP | `mr verify <AP> --card <NP> --network testnet --seeds "<F words>" --keys <B@0, C@1 of NP> <G@3 of AP> <AP+NP values>` | exit 0, "verify: passed" (row pins) | "with every other card of this set in this kit as `--card`" |
| Dan (cosigner:G) at AP; @3 used; AP notes give @0 value | `mr verify <AP> --card <NP> … --seeds "<G words>" --keys <NP's plates> <his values>` | exit 0: G confirmed by the @0 value's wallet half; F@2 plate at U is "not an untied seat" | same; "a value that matches in both halves … confirms each seat a given seed … fills" |
| Carol at A2P (uses AP's new seat @3, n_new 0); other cards NP, AP | `mr verify <A2P> --card <NP> --card <AP> … --seeds "<F words>" --keys <B@0, C@1 of NP> <G@3 of AP> <A2P+AP+NP values>` | exit 0 (new row run) | "THEIR_KIT_MK1_PLATES this kit's mk1 plates" |
| same, without `--card <AP>` and G's plate (old line's reach) | — | exit 1 "seat @3, letter G: no seed and no plate given" (new row run) | "without its plates a parent seat a shape of the addendum uses is "no seed and no plate given"" (and @3 is in A2P's shape) |
| Dan at A2P; @3 used; A2P notes give @1 value | `mr verify <A2P> --card <NP> --card <AP> … --seeds "<G words>" --keys <his NP and AP plates> <his values>` | exit 0 | as above |
| Alice (creator:B), Bob (heir:C, sealed) | no check line | — | §5c "each co-signer and open heir" |
| TLV addenda (A, A2, AX) | no check line | — | §5c "On such a card" (`--no-fingerprints`) |
| no-TLV addendum whose notes give the holder no value | the line with ` "THEIR_DEVICE_RECORD"` | the record confirms | "printed where today's rule prints them" |

**I-3, AT53 and its co-signer page copy.**

| case | sheet gives kit a value? | printed command (filled) | expected | spec line |
|---|---|---|---|---|
| creator's N1P kit; S1P (`--replace @0`, H, round 1) arrives | no (one seat, the kit's own) | `mr verify <S1P> --card <N1P> --network testnet --seeds "<B words>" "<H words>" --keys "<H0r1>"` | exit 0, "seat @0: confirmed by …" (new row) | "where the kit sheet … gives this kit no `--seat-check` value, your signer's … record at the path of each of your seats that a shape of the new card uses" |
| same without the record (AT53 before r5) | — | `… --seeds "<B words>" "<H words>"` | exit 1 "seat @0 is not confirmed" (new row) | §7 `verify` "Every seed-supplied seat must be confirmed" |
| creator's N1P kit; a room successor with `--no-fingerprints` (B at round 1) | no | `… --seeds "<B words>" --keys "<B record at m/270028'/1'/32'>"` | exit 0 (B at N1P is not positional, *Seating in a chain run*) | same |
| r5's literal "carry-over successor, B fills @0" | — | unreachable: Q6 refuses a carry-over successor with no `--replace`, exit 2 | — | "A successor that changes nothing" |
| Carol's NP kit; AP arrives | yes (@0, @3) | X-3 run (no record) | exit 0 (row pins) | wording 4 |
| Carol's NP kit; AXP arrives (O-4) | yes (@1) | `… --seeds "<F words>" --keys <B@0, C@1 of NP> <NP values> <AXP values>` | exit 0 (X2R O-4 build row) | wording 4 |
| Alice's NP kit; AXP arrives (@0 is U) | yes (@1, @2) | no record | exit 0; @0 needs no key | wording 4; *Its unused parent seats need no key* |
| Dan's AP kit; A2P arrives | yes (@1) | no record | exit 0 | wording 4 |
| Carol's N kit (TLV); S arrives | yes (@0, @1) | `fj1_kit_at53_runs` | exit 0 (row pins) | unchanged |
| a TLV kit whose sheet gives no value | no | record added | exit 0: the record agrees, so it is harmless | — |
| a card keying every seat (Pubkeys TLV) | no (no untied-possible seat) | record added | exit 0: confirmed by the Pubkeys TLV, and the record agrees | — |
| helper kit | yes, unless every seat is keyed | the record clause names "your seats", and a helper has none, so nothing is added | exit 0 (`fj1_kit_helper_at53_runs`) | — |
| sealed or executor heir | no AT53 | — | — | "carries AT1 or AT2 and AT54 only" |
| co-signer page | as in the kit notes | as in the kit notes | as in the kit notes | the page body, same clauses |

## Derivation table

| edit | r5 finding | gate check covering it |
|---|---|---|
| co-signer page THEIR_KIT_SEAT_CHECKS = wording 4 | I-1 | quote check: page row quote unchanged, 0 new; `fj1_proc_page_cosigner` pins the page text at build |
| check line `--card CHAIN_CARD` with its gloss; plates gloss | I-2 | quote check 0 new (row's quote "names the parent too" unchanged); flag table |
| (35) re-cut (SPEC and FOLLOWUPS) | I-2 | `grep -c PARENT_CARD` = 0 in SPEC, TRACE and FOLLOWUPS |
| `fj1_kit_addendum_check_line_names_parent` re-pin, A2P runs, A2P fixture | I-2 | quote check; flag table; case table |
| AT53 record clause (kit notes and page), rationale clause | I-3 | quote check (the new row's quote matches the new SPEC text); flag table |
| (37), FOLLOWUPS (37) | I-3 (and I-1's page copy) | J1-OPEN 0; manual inspection |
| N1P, S1P fixtures, new RED row | I-3 | flag table; case table |
| FOLLOWUPS r5 I-4 line | I-4 (owner: to the build) | target string present once (`grep -c` = 1) |
| FOLLOWUPS r5 M-1 to M-5, N-1, N-2 | Minors and Nits | manual inspection |

## Not covered

- **Nothing was executed.** The A2P, N1P/S1P and AT53 outcomes are derived, because
  addenda and successors are unbuilt. The "seat @0: confirmed by" line format and the
  absence of other refusals in the S1P run are inferred from §5c (a) and *Seating in a
  chain run*.
- **The record's path is not printed filled.** The gloss says "at the path of each of
  your seats that a shape of the new card uses". The path follows the convention
  `m/270028'/<coin>'/(32·r + i)'`, and `verify`'s refusal names it. Neither AT53 nor
  the new sheet prints it filled in. The existing check line's THEIR_DEVICE_RECORD
  has the same property. Worth a reviewer's look.
- **A TLV later card declaring `00000000` at the holder's own unkeyed seat** would refuse
  a real-fingerprint record. A seed alone is refused there too, before this fold.
  Within J1, `create` is not shown to declare `00000000`.
- **The helper kit still prints the record clause.** It is empty for a helper, who has
  no seats, so it was left as printed and not excluded.
- r5's ungraded design line (Pubkeys at an unused parent seat) and r5 I-4 were not
  touched; I-4 is now a build line.
- The quote check does not check TRACE line numbers. The new row's L21243 was
  read from the file.

## Wordings for owner approval

1. AT53 kit notes, new clause in THEIR_KIT_MK1_PLATES' gloss: **"and, where the kit sheet
   that came with the new card gives this kit no `--seat-check` value, your signer's
   `[fingerprint/path]xpub` record at the path of each of your seats that a shape of the
   new card uses (one quoted value each),"**
2. "For a co-signer" page, the same clause: **"and, where the kit sheet that came with the
   new card gives your kit no `--seat-check` value, your signer's `[fingerprint/path]xpub`
   record at the path of each of your seats that a shape of the new card uses (one quoted
   value each),"**
3. "For a co-signer" page, THEIR_KIT_SEAT_CHECKS: approved wording 4 with only the voice
   changed: **"and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments your kit's notes give
   and those the kit sheet that came with the new card gives, each with its flag"**
4. Addendum check line: **"your check: `mr verify MR1_CARD --card CHAIN_CARD --network
   <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"
   THEIR_KIT_SEAT_CHECKS`, with every other card of this set in this kit as `--card` (one
   `--card CHAIN_CARD` each), MR1_CARD being this card's strings, CHAIN_CARD another
   card's strings (one quoted value each; a chunked card's strings together),
   THEIR_OWN_SEED your seed's words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1
   plates (one quoted value each), THEIR_DEVICE_RECORD your signer's record and
   THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its
   flag"** (` "THEIR_DEVICE_RECORD"` and its gloss printed where today's rule prints them).
