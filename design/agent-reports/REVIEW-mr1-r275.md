# REVIEW-mr1-r275: spec fold "Seat advice simplified", after the r274 fold

- Diff reviewed: `git diff cac9fa0b c45d597f` (design/SPEC_refugium_mr1.md,
  design/FOLLOWUPS.md, scripts/trace-quote-allowlist.txt), branch
  `claude/project-thread-2nr09c`. The r274 fold is commit `c45d597f`.
- Previous review: `design/agent-reports/REVIEW-mr1-r274.md` (C/I = 1/4).
- Inventory: `/mnt/project-files/handoffs/r8/seat-advice-inventory.md`
  (65 texts: 28 REPLACE, 37 KEEP, section F added for r274 I-4).
- Build read at `d5e3616f` / code `e85efe53` with `git show`:
  `crates/mr-codec/src/plates.rs` (`check` L1287 to L1430, `compare_text`
  L2156 to L2177) and `crates/mr-cli/src/verify.rs` (`run`, L592 to L870).
- md-cli 0.20.3 and md-codec read from source in
  `/home/claude/descriptor-mnemonic/crates`: `md-cli/src/cmd/inspect.rs`,
  `cmd/descriptor.rs`, `cmd/encode.rs`, `parse/keys.rs`, `format/json.rs`
  (`JsonDescriptor`, `JsonTlv`), `main.rs` (`CliNetwork`), md-codec
  `to_miniscript.rs` (`assemble_origin_and_xkey` L159 to L198,
  `to_miniscript_descriptor_multipath_with_network` L336),
  `derive.rs` (`xpub_from_tlv_bytes` L49 to L64), `encode.rs`
  (`is_wallet_policy` L88), `error.rs` (`MissingPubkey` L436 to L446),
  `identity.rs`.
- Owner ruling 2026-10-06 21:25 UTC: Critical and Important only.
- Line numbers are of the spec at `c45d597f` unless marked.

## Checks that passed (no finding)

- **r274 C-1 is fixed as asked.** Step 2 (L16707 to L16711) now names
  `md descriptor MD1_STRINGS --network NETWORK` for the md1's xpub, and
  says md prints none for a partly keyed md1. From source:
  `md descriptor` renders every key through
  `to_miniscript_descriptor_multipath_with_network`, which fails with
  `MissingPubkey` ("missing xpub for @<i>") when any `@N` has no Pubkeys
  entry, and refuses a keyless md1 (`descriptor.rs` "requires
  wallet-policy mode"). Step 3's md1 bullet (L16730 to L16747) takes
  XPUB_i from the md1 and never from an export, with the export standing
  in only on a partly keyed md1. It then runs `md inspect --json` on
  both md1s and compares `descriptor.tlv.pubkeys`. That field exists
  (`JsonTlv.pubkeys`, hex of chain code ‖ compressed key, 65 bytes), and
  `json` is a default feature (`md-cli/Cargo.toml` L23). The comparison
  ignores depth, parent fingerprint and version, so a correct export that
  stands in passes, and a passphrase-less one is discarded.
  `md descriptor`'s xpub has depth equal to the origin path's length
  (`to_miniscript.rs` L185), and `md encode --key` admits depth 3 or 4
  (`parse/keys.rs`). Both Refugium's `m/Pr'/coin'/(32·r + i)'` and BIP 48
  paths therefore re-enter `md encode`.
  - With the r274 Evidence case (mixed md1, @1 export without its
    passphrase) the new md1 is discarded, because X1′ is not the md1's
    key. No wrong card is issued.
  - Step 2's wording about comparing the keys is the new I-1 below.
- **r274 I-1 is fixed.** Step 1 (L16693 to L16696) takes the path from
  the refusal ("this seat's path", which `create`'s off-path line prints,
  L11313 to L11315), the role table or `md inspect`. The `create` bullet
  (L16754 to L16757) takes it from the refusal. `mr units` is kept only
  for the stored order. R8-1's case (holder-minted plates at their typed
  paths, template out of order, first `create`) now runs as follows: each
  holder re-exports at path′, the user binds `@j=` by the typed number,
  and the rerun issues the planned card.
- **r274 I-2 is fixed** (L20161 to L20166): the tie marks are dropped,
  and "seed and letter where a given seed derives it" agrees with §4
  L11316 to L11318.
- **r274 I-3: the text is fixed** (L16712 to L16722). It says what the
  comparison means and that an heir without an export stops at step 2.
  Whether the heir can do the comparison is the new I-2.
- **r274 I-4 is fixed.** The sibling hot child's refusal, its reverse form
  and the warning (L15137 to L15149), `create`'s undecidable
  `--sibling-keys` (L19516 to L19519) and `upgrade`'s md1 given back
  (L20947 to L20953) now end with the pointer. They are listed in §5c
  (L16783 to L16787), with inventory rows F1 to F4. `export`'s
  "undecided" text is kept with a reason (L16826 to L16829, row F5).
- **Refusals unchanged.** Every touched refusal keeps its condition, its
  place and its exit code. Only the text after the reason changed.
  | Refusal | Old (`cac9fa0b`) | New (`c45d597f`) |
  | --- | --- | --- |
  | Fingerprint-less plate | L10744 to L10758 | L11050 to L11056 |
  | *Foreign plates* | L10873 to L10905 | L11183 to L11201 |
  | Off-path and tie refusals | L10999 to L11180 | L11298 to L11356 |
  | Letter refusal | L12668 to L12693 | L12845 to L12860 |
  | Mixed md1, still at admission | L14383 to L14465 | L14553 to L14578 |
  | Sibling guardrail, no override flag kept | L15019 to L15033 | L15135 to L15149 |
  | Check (f) | L16139 to L16193 | L16258 to L16281 |
  | `--sibling-keys` | L19230 to L19237 | L19513 to L19522 |
  | *Keys* | L20415 to L20484 | L20702 to L20730 |
  | Binding refusals | L20508 to L20577 | L20757 to L20785 |
  | Hot seat | L20614 to L20643 | L20822 to L20843 |
  | md1 given back | L20745 to L20752 | L20947 to L20957 |
- **Rulings.** None is overridden by a *default*. These stand:
  - Q38 (`00000000` decides nothing; kept at L16742 and L16818)
  - "Refuse mixed md1" (L14553 to L14562)
  - "Keyed seats only" (the bag step is kept)
  - "On the label" (seat checks are kept)
  - "Keep uncapped" (untouched)
  - the hot/cold guardrail (kept at L16273 to L16281)
  - R8-1 (L16686 to L16689)

  The replaced plate texts C1 and C2 were *defaults* (R7-1 "as agreed
  with the fix-list thread"), not rulings.
- **§4 status entry cites.** Every spec line cited in the new entry
  (L8506 to L8811) lands on the cited text at `c45d597f`:
  - the rule L16670 to L16682
  - the procedure L16684 to L16770
  - the kept list L16793 to L16829
  - the md route L16831 to L16861
  - §4 L11052 to L11065, L11156 to L11159, L11174 to L11177, L11185 to
    L11201, L11300 to L11356, L11384 to L11387
  - §5c L12816/7, L12824/5, L12846 to L12860, L14554 to L14578, L15137
    to L15149
  - §7 L16254 to L16281, L19089/90, L19516 to L19519, L20161 to L20166,
    L20702 to L20730, L20760 to L20782, L20823 to L20842, L20947 to
    L20953, L23241/2

  The renumbered cites in older entries were spot-checked and land. The
  md-cli claim "missing xpub for @<i>" matches `md-codec/src/error.rs`
  L440.
- **Trace quotes.** `python3 scripts/trace-quote-check.py` reports
  "0 new, 196 allowlisted; 0 stale allowlist entries; 0 unparsed". The
  8 allowlist additions each quote text the fold removed from normative
  spec text: "naming the path to export it at", "it is the path of typed
  @<j>: bind it", and "and compare the seat check `mr verify` then prints
  with theirs". The first survives only as a quotation in the §4 history
  entry (L8573, L8797).
- **FOLLOWUPS.** The superseded parts are advice only. Every refusal,
  check and non-advice item stays owed. `mr-seat-advice-simplified` is
  new and carries the PR 70 check's M-3 and N-1.

## Critical

None.

## Important

### I-1. Step 2's "Compare the xpubs" compares two texts that differ for the same key, so on a keyed md1 the procedure calls every correct export "not the md1's key" and ends in "do not upgrade with this md1".

- **Location.**
  - Step 2, L16706 to L16712: "the md1's own key … `md descriptor
    MD1_STRINGS --network NETWORK` prints its xpub … Compare the xpubs,
    not only the fingerprints."
  - Step 1, L16701 to L16702: "in `mr upgrade` step 2's comparison with
    the md1's own xpub shows it".
  - Step 3's guard, L16730 to L16732: "while its key there, if it has
    one, is the export's".
  - Step 3's third bullet, L16748 to L16753.
  - §4 entry item (2) (L8531 to L8533), "the xpubs and not only the
    fingerprints".
- **What happens.**
  1. An md1 stores a key as 65 bytes (chain code ‖ compressed key) with
     no depth, parent fingerprint or child number. `md descriptor` rebuilds
     the xpub with `parent_fingerprint` left at zero, "a truthful
     unknown" (md-codec `derive.rs` L56 to L63, `to_miniscript.rs` L193
     to L195). It sets depth and child from the origin path.
  2. A device's export of the same key at the same path carries its real
     parent fingerprint. The two base58 texts therefore differ in every
     character after the first few, though the key is the same.
  3. The spec already says this elsewhere:
     - §7 `member` (L22068 to L22071): the card's xpub text "will not
       match seat @i's mk1 plate or another participant's policy, by
       design".
     - L22084 to L22087: "between participants, and against a plate, the
       seat check, **never** xpub text".
  4. Followed literally, take a mixed md1 that keys every seat, refused
     at admission. The holder of the named seat exports correctly, with
     the passphrase. The user compares the export's xpub with the one
     `md descriptor` prints, and they differ.
  5. Bullet 2's guard fails, so the user goes to bullet 3: "find whose
     export at that path it is". No holder's export matches as text,
     because every device writes its own parent fingerprint. So the user
     reads "a key no holder's export gives is another wallet's: do not
     upgrade with this md1".
  6. The same happens from every pointer at a keyed seat in `upgrade`:
     - *Keys*' "another key" (L20704 to L20706)
     - `SeedKeyOtherPath` (L20718 to L20726)
     - the binding refusals (L20760 to L20780)
     - the hot seat's record form (L20825 to L20835)
  7. Step 1's promise that "step 2's comparison … shows" a passphrase-less
     export therefore cannot be kept. The comparison "shows" a difference
     for the right export and the wrong one alike.
- **Why it matters.** The procedure's main case cannot be followed to its
  correct end. A correct md1 is declared another wallet's, which pushes
  the user towards moving funds or abandoning the upgrade. No wrong card
  is issued: the `pubkeys` check still guards bullet 2. This is the dead
  end class, at the step every keyed-seat refusal points to, and the
  build would print the text word for word in `mr --help`.
- **Fix text.**
  - Step 2: replace "`md descriptor MD1_STRINGS --network NETWORK` prints
    its xpub where the md1 keys every seat (md prints no xpub of an md1
    that keys only some). Compare the xpubs, not only the fingerprints."
    with this text: "Compare the keys, never xpub text: one key's xpub
    text differs from device to device and from md's (md prints
    00000000 where a device prints its parent's fingerprint). For an
    md1, the comparison is step 3's: encode it again with the export's
    xpub at this seat and compare the `pubkeys` `md inspect --json`
    prints. For a plate or record, compare the seat check `mr` prints
    for it with the one `mr verify --keys` prints for the export."
  - Step 3, md1 bullet: change the condition to "an md1 whose
    fingerprint for the seat is missing or differs from the export's".
  - In the same bullet, replace "XPUB_i the md1's own xpub for that seat
    as `md descriptor` prints it, never one taken from an export (on an
    md1 that keys only some seats, …)" with "XPUB_i, for the seat being
    fixed, the xpub of its holder's export, and for every other seat the
    md1 keys the md1's own as `md descriptor MD1_STRINGS --network
    NETWORK` prints it (on an md1 that keys only some seats, which md
    prints no xpub of, each such seat's holder's export)".
  - Keep the `pubkeys` check as written. Its discard branch is then the
    only test of "the md1's key for the seat is not the export's", and
    it compares 65 bytes, not text.
  - Step 1: change "step 2's comparison with the md1's own xpub shows it"
    to "step 3's `pubkeys` check shows it".
  - §4 entry item (2): change "the xpubs and not only the fingerprints"
    to "the keys (never xpub text) and not only the fingerprints".

### I-2. The heir's comparison in step 2 needs the refused plate's seat check, and after the fold nothing prints it: the two plate refusals dropped the value, and `mr verify --keys` prints no plate line when the seating fails.

- **Location.**
  - Step 2, L16712 to L16720: "An heir who cannot ask the holder compares
    the seat check `mr verify --keys` prints for the seat with the
    `--seat-check` value the kit notes or bag sheet give."
  - Step 3, L16721 to L16722: "an heir without one stops at step 2's
    reading".
  - §4 fingerprint-less plate text, L11052 to L11056.
  - *Foreign plates*, L11186 to L11201.
- **What happens.**
  1. The two texts that send an heir here are seating refusals (§4 rule
     step (1)). In `verify --keys` they stop the run: `verify.rs` L720
     `seat::run(&run, r)?` returns the `SeatingRulePlate` error before
     any plate or seed line.
  2. The spec says the same:
     - plate seat checks are printed "per plate the seat it filled"
       (L21036 to L21041);
     - "when §4's rule fails no seed is seated and no seed line is
       printed" (L21064 to L21066).
  3. Before the fold, *Foreign plates* printed the value inside the
     refusal: "compare its seat check at seat @<i>, sc:<x>, with the seat
     holder's", or "its seat check needs every seat's key: rerun with …"
     (old L10879 to L10890, built as `plates.rs` `compare_text` L2156 to
     L2177, called at L1360). The fold removed it (new L11186 to L11191).
  4. The fingerprint-less plate text never printed one. Its "compare the
     seat check `mr verify` then prints" meant after a re-mint, which the
     heir cannot do.
  5. So an heir who follows step 2 runs `mr verify --keys` and gets the
     same refusal and the pointer, with no seat check. Step 3 says to
     stop at step 2's reading, so the heir stops with no reading. The
     line "`mr export` and `mr member --for-spend` take it with a
     warning" is gated on "If the values match", which cannot be
     reached.
  6. That covers r274 I-3's own case: an heir with a plate whose
     fingerprint is missing or mistyped, of the seat's true key. The
     recovery verbs would take that plate, and the procedure never lets
     the heir get there.
- **Why it matters.** An advice text, followed literally, gives an
  unrunnable step, for the heir, the one user the r274 I-3 fold was
  written for. No fund loss results, since `export` still takes the plate
  with a warning. But the documented path to it is closed.
- **Fix text.**
  - *Foreign plates* (L11189 to L11191): "… or the seat's seed exported
    without its passphrase; its seat check at seat @<i> is sc:<x>; <the
    seat-key pointer>". When the run holds no key for another seat, it
    reads "…; its seat check needs every seat's key: rerun with seat
    @<j>'s plate or seed; <the seat-key pointer>". Here <x> is the seat
    check of this key placed at seat @<i> beside the run's other keys,
    as built (`compare_text`). Add, in the parenthesis: "the value is
    data, not a remedy, and step 2 of the procedure compares it".
  - Fingerprint-less plate text (L11053 to L11054): the same insertion,
    "…: md cannot seat it, and it may be another wallet's plate; its seat
    check at seat @<s> is sc:<x>; <the seat-key pointer>".
  - Step 2: "An heir who cannot ask the holder compares the plate's seat
    check, which `mr`'s refusal prints (or `mr verify --keys` beside the
    plate's seat where it is seated), with the `--seat-check` value the
    kit notes or bag sheet give."
  - Build impact (1)/(2): `plates.rs` L1360 and L1414 keep
    `compare_text`'s value, and only its "compare … ask the holder" tail
    becomes the pointer.

## Sweep table: §5c *If a seat's key is in doubt* (procedure L16684 to L16770)

Steps:

| Step | Lines |
| --- | --- |
| S1 | L16691 to L16705 |
| S2 | L16706 to L16720 |
| S3a (plate or record) | L16723 to L16729 |
| S3b (md1 fingerprint) | L16730 to L16747 |
| S3c (md1 key) | L16748 to L16753 |
| S3d (`create`) | L16754 to L16761 |
| S4 | L16762 to L16764 |
| S5 | L16765 to L16770 |

Outcomes are read literally as the spec stands. "(I-1)" marks a cell
where the literal xpub-text comparison misroutes a correct export. The
outcome after I-1's fix follows the arrow.

### md1 states (`mr upgrade`)

**Fully keyed md1** (`md descriptor` prints every xpub)

| Seat kind | Seed typed (`--seeds`) | xpub export from device | mk1 plate | `@i=` binding typed |
| --- | --- | --- | --- | --- |
| cold keyed seat | `SeedKeyOtherPath` → pointer (L20723 to L20726). S1 export; S2 text compare → differs (I-1) → S3c "another wallet's: do not upgrade". Refused or dead end → after fix: S3b `md encode` with md1 xpubs, FP_i from exports, `pubkeys` match, S4 rerun with seed → correct card | *Keys* "another key" (L20704 to L20706). Same path. Dead end (I-1) → correct card, or a discard where the export lacks the passphrase | Bound like a record; same path. Dead end (I-1) → correct | Binding refusal (L20760 to L20780). Same path. Dead end (I-1) → correct |
| hot seat | Derived child form is kept (L20813 to L20825; `mr` fills G and the md route). Procedure not reached | Record form → pointer (L20825 to L20835). S1 BIP-85 child export (L16692); S2 (I-1); S3b FP from the child export. Dead end (I-1) → correct; a child at a cold seat → guardrail (L16273 to L16281) | A plate at the hot seat behaves as the export does | As the export |
| heir or sealed seat | As cold keyed | As cold keyed. If the holder cannot export: S3b "or no `--fingerprint` at all" with md1 xpubs → correct card without fingerprints | As cold keyed | As cold keyed |
| foreign seat, mk1 plate | As cold keyed | As cold keyed | S3a re-mint needs STUB from `mr decode`, which has no card yet; "give the export in its place" works. Correct (I-1 aside) | As cold keyed |
| seed in several seats | S1 export at each seat's path; S3c "one seed in two seats takes one letter" → S4. Card as the md1 is funded (see Note 6) | Same | Same | Same |
| passphrased seed | S1 with passphrase. A passphrase-less export differs; after fix, S3b discards and S3c "no holder's export" → no card | Same | Same | Same |

**Partly keyed md1** (no xpub from md)

| Seat kind | Seed typed (`--seeds`) | xpub export from device | mk1 plate | `@i=` binding typed |
| --- | --- | --- | --- | --- |
| cold keyed seat | S2 has no md xpub; S3b the export stands in for XPUB_i (L16739 to L16741); `pubkeys` check passes (correct export) or discards (wrong one) → S4 → correct card or no card | Same | Same | Same |
| cold unkeyed seat | Witness required (L20586 to L20590). S3b FP from export, no `--key`; S4 export bound; the witness ties the key → correct, or refused by the witness | Same | Same; S3a STUB unavailable, "give the export" works | Same |
| hot seat | Keyed: as cold keyed. Unkeyed: G form → pointer (L20836 to L20843); S1 child export; witness → correct or refused | Same | Same | Same |
| heir or sealed seat | Keyed and the holder cannot export: no XPUB_i source → dead end, no card (Note 7). Unkeyed: no FP → "no `--fingerprint` at all" → witness → correct | Same | Same | Same |
| foreign seat, mk1 plate | As cold keyed or unkeyed | Same | Same | Same |
| seed in several seats | As fully keyed | Same | Same | Same |
| passphrased seed | Keyed: the `pubkeys` check discards a passphrase-less export. Unkeyed: the witness refuses it | Same | Same | Same |

**Keyless md1** (no Pubkeys TLV)

| Seat kind | Seed typed (`--seeds`) | xpub export from device | mk1 plate | `@i=` binding typed |
| --- | --- | --- | --- | --- |
| any cold seat | S2 compares fingerprints only (I-1 not reached). S3b with no `--key`; `pubkeys` both absent → equal; S4 exports bound; the witness ties each key → correct card, or refused by the witness | Same | Same; S3a "give the export" | Same |
| hot seat | G form → pointer; S1 child export; witness → correct or refused | Same | Same | Same |
| heir, foreign, several seats, passphrased | As any cold seat; a passphrase-less export is refused by the witness (r274 Note 3) | Same | Same | Same |

### No md1

**`mr create`, first run** (no md1)

| Seat kind | Seed typed (`--seeds`) | xpub export from device | mk1 plate | `@i=` binding typed |
| --- | --- | --- | --- | --- |
| cold seat | Seed derives at its own path; tie refusals → pointer; S4 seed gives letter → correct | Off-path refusal (L11313 to L11321); S1 export at "this seat's path"; S3d bind `@j=` by typed number → correct (role table S5) | Same; holder-minted plate → S3a give the export → correct | Typed binding wrong → S3d holder by typed template → correct if the plan is right (Accepted exposure L11348 to L11356) |
| hot seat | Child derived by `mr` | S1 child export → correct | Same | Same |
| heir or sealed seat | — (heir seeds not given) | S1 the heir exports → correct | Same | Same |
| foreign seat | — | S1 the foreign holder exports → correct | Same | Same |
| seed in several seats | S4 → correct | S1 per seat path → correct | Same | Same |
| passphrased seed | S4 | Passphrase-less export → card for that key (L16703 to L16705); S5 holder `verify` with passphrase refuses before deposit | Same | Same |

**`mr create`, re-mint from kit** (no md1)

| Seat kind | Seed typed (`--seeds`) | xpub export from device | mk1 plate | `@i=` binding typed |
| --- | --- | --- | --- | --- |
| any | Seat map in stored order (S3d) → correct; S5 `--digest` | — | Kit plate bound by kit line's typed number → correct; S5 digest | — |

**Recovery** (`verify`, `export`, `member`; no md1)

| Seat kind | Seed typed (`--seeds`) | xpub export from device | mk1 plate | `@i=` binding typed |
| --- | --- | --- | --- | --- |
| heir or sealed (fingerprint-less or foreign plate) | Seed proves its key | — | S2 heir branch: no seat check printed → unrunnable (I-2) → after fix: correct reading; `export` takes it with a warning | Unreachable: the recovery verbs' kept "undecided" text, no card minted |
| other seats | Holder present: S1 to S4 → correct | Same | Same | Same |

Unreachable cells and why:

- The hot seat with a seed typed in `upgrade`: the derived child is kept,
  and `mr` proves G.
- Heir or foreign seeds in a first `create`: the creator does not hold
  them.
- `@i=` in recovery: those verbs mint no card.

## Notes (below the reporting bar)

1. NETWORK in steps 2 and 3 is defined nowhere in the procedure. md takes
   only `mainnet|testnet|signet|regtest` (`md-cli/src/main.rs` L21 to
   L27), while the md route says "`mainnet` for `main`". A literal
   `--network main` fails loudly.
2. "When the `pubkeys` match, this changes no script" (L16746) claims
   more than the check shows. `pubkeys` does not cover the tree, the
   use-site paths or the origins. Adding "and `md inspect` prints the
   same `wallet-descriptor-template-id` and `origins:` paths, but for
   fingerprints" would make it exact.
3. Step 3's TEMPLATE drops the md route's "and without a bracketed
   fingerprint" (L16735 against L16840). A literal `@0/[fp/48'…]` fails
   to parse loudly.
4. S3a's STUB "the one `mr decode` prints for the card" does not exist
   before a card, in a first `create` or `upgrade`. "Give the export in
   its place" is the working branch.
5. S3b takes every FP_i from exports, not only the named seats'. An
   unchecked seat's wrong export puts a wrong fingerprint on the card,
   which S5's `mr verify` refuses before deposit.
6. S5 checks the role table against the plan only for a first `create`.
   After S3c's "the seed whose export it is holds that seat" in
   `upgrade`, holders can differ from the plan. Suggest "an `mr upgrade`
   likewise" in S5.
7. On a partly keyed md1, a keyed seat whose holder cannot export has no
   XPUB_i source (md prints none). This is a dead end, with no card.
8. The §4 entry still carries the placeholder "Reviews @REVIEWS" (L8803).

r275: C/I = 0/2
