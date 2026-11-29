C=0 I=0 M=2 N=3

# Whole-diff review: JF8-D, round 2 (re-review of the r1 fold)

Reviewer: independent adversarial re-review. Tree: worktree
`mnemonic-refugium-review-jf8d-r2`, detached at `cd5c1757`. Range
`17599065..cd5c1757` (RED `96d337f1`, GREEN `abe5c044`, docs `f64de8e9`,
report `cd5c1757`), plus toolkit `e80cc5aa` (`45-mr.md`). Binary: this tree's
`mr`, dev profile. mk 0.13.0 from `/scratch/cache/ci-tools/bin`. Shells: bash,
zsh, fish. Fixtures: the repo's own (`hotr_wrong()`, `oh_hot()`, `Fx`, `Cr`),
dumped by a throwaway probe test in a scratch copy, then run by hand through
the CLI. The probes, the scratch copies and the target dir have all been
deleted. Settled, so not re-run: gate green (3256), Core 31/31.

## Critical

None.

## Important

None. Both r1 Importants are closed:
- **I-1:** the R8-15(a) warning fires on J6's repro (a). It does not fire on
  the right passphrase, and it never echoes the passphrase.
- **I-2:** the I-2 text reaches a determination on HOTR_wrong, with no loop
  (advice table).

## Minor

**M-1. I-2's way out needs a transcript that no kit holds: "the mint's records, as `mr create` printed it".**
- Where: `crates/mr-codec/src/error.rs` `hot_parent_way`; the manual's quote of it.
- **When the lead fires.** This lead fires in `member --for-spend`, so possibly
  years after the mint. It sends the user to "the parentage check of the
  creator's closing checklist (`mr verify MR1_CARD … --hot-record A/24/0
  --hot-key …` with the mint's records, as `mr create` printed it)".
- **Where that command lives.** The closing checklist, with its five
  `--hot-key` records written inline, is only on `create`'s stdout.
  - Kit alice holds seed A's ms1 plate and seat @1's mk1 plate.
  - Kit bob holds the hot seat's mk1 plate. That is one key, the 270028' one.
  - Neither kit holds the four account records.
- **What breaks without it.** `verify --hot-record` refuses a partial
  `--hot-key`: "`--hot-key` has no record at m/86'/1'/0': give the hot
  child's record at each of …". So a creator without the `create` transcript
  is stuck, which the standing lens forbids ("no step may tell the user to
  give something no kit holds").
- **The check itself works.** I ran it with child 24/0's five records, as
  seed A's signer derives them, instead of the mint's. It reaches the same
  determination: "hot child 24/0 of seed A does not match this card and its
  record: its master fingerprint differs: … mint again and engrave again",
  exit 1. Only the wording is wrong.
- Fix: name a source the user has. For example: "with the hot child's
  records (the hot device's, or child 24/0's from seed A's signer)". Or name
  both, the transcript where it was kept. Keep the "mint again" determination.

**M-2. R8-10's third cause still gets no determination in `verify` and `address`.**
- Where: the `SeedNotHotParent` text in `verify` and `address`. This is R8-10's
  own scope: FIXLIST R8-10 Observed lists "alice's `verify` and `member`".
- **What the commands print.** On HOTR_wrong (rebuilt), run
  `mr verify CARD --network testnet --seeds "<seed A>,<seed B>"`, with or
  without seat @1's plate. The equivalent `mr address … --index 0` run gives
  the same line, exit 1: "seed 1 (letter A, fp f422b5bc) has the hot entry's
  parent letter, but its child 24/0 gives no seat's key: a wrong parent, a
  wrong passphrase, or another card's seed of letter A? drop it or fix it, …
  give the hot child's own words in its place".
  - It lists no "card minted from another child's record" cause.
  - It names no parentage check.
- **Following it literally.**
  - Child 24/0's words in `verify` give exit 1: "seat @0, letter C: no given
    seed has its fingerprint; seed 1 has this letter but fp 10f7771b, not the
    card's 75285ee0: a wrong seed or a wrong passphrase? (… if seed 1 has
    one, leave it out and give seat @0's mk1 plate …)".
  - For a seed with no passphrase, that clause offers nothing more.
  - Only `member` got the I-2 tail.
- **Why it is not a loop.** Bob's hot-seat plate makes `verify` pass ("seat @0
  is only filled"), and the closing checklist's own parentage step still
  catches the card. Hence Minor, not Important.
- Not changed by this fold, and missed by r1.
- Fix: give `SeedNotHotParent` the same fourth cause and parentage-check
  pointer as `hot_parent_way`. Or record it in E58/FOLLOWUPS against R8-10,
  owning phase JF8 Part D.

## Nit

**N-1.** The N-1 fix (`keys.rs` `split_plates`) creates a new file-versus-values
difference, in the opposite direction.
- Two whole plates on one `--keys-file` line now read as two keys: `verify`
  passes, exit 0, "seats @1, @2 are only filled".
- The same two plates in one `--keys` value are still refused, exit 1: "its
  strings belong to 2 plates: give each plate as its own quoted value".
- R8-17's Expected is "the file reads as the `--keys` values do".
- It is not unsound. Each plate is BCH-checked and matched. A leading `@2=`
  binds only the first plate and is checked: "plate 1 is at m/270028'/1'/1',
  not at seat @2's path …; bind it `@1=`".
- The manual's "strings that all verify and belong to two plates are read as
  two keys" documents it for files only.

**N-2.** TRACE has no "Counts per phase" paragraph for this fold.
- Every earlier fold has one, e.g. "JF8 Part D … adds 21 rows … the Total
  2,548 to 2,569".
- The counts themselves are right (Verified). Only the commit message records
  "JF8 97 to 106, Total 2569 to 2578".

**N-3.** The manual's own prose, outside the quote, still gives the reason "A
missing hot seat is named for what it is, since no kit holds an mk1 plate for
it" (`45-mr.md`, about L211).
- The fold rules that claim false (§5c: kit bob holds "the mk1 plate of hot
  seat @0", confirmed in HOTR_wrong's `create` output).
- E58 lists it as a spec-thread item. Quoting the pinned text is right; the
  manual asserting the reason in its own voice is not.

## Advice table

"3 shells" means the command text ran byte-identical under bash, zsh and fish:
the same exit, stdout and stderr (md5).

| Item | Text followed | How | Result |
|---|---|---|---|
| I-2 lead | HOTR_wrong rebuilt: `member --for-spend` with seeds A, B | probe args (bash) | exit 1; new lead, cause list starts "another seed of letter A in seed 1's place"; no "no kit holds" |
| I-2 step 1 | "give the hot child's own words with `--seeds`", child 24/0 | bash | exit 1, "a wrong seed or a wrong passphrase?": the lead's "when the child's words are refused too" applies |
| I-2 step 1, other child | child 24/1's words (the card's actual key) | bash | exit 0 (the card's key spends; not a loop) |
| I-2 step 2 | the checklist's printed parentage command; MR1_CARD = card, SEEDS_YOU_HOLD = seed A, KEY_1 = seat @1 plate (from the printed `mk encode`, 3 shells identical), KEY_2 dropped | 3 shells | exit 1, "does not match this card and its record: its master fingerprint differs … mint again and engrave again". Determination, no loop |
| I-2 step 2, no transcript | same check with child 24/0's records (seed A's signer) | bash | same determination |
| I-2 step 2, kit-held key only | `--hot-key` with only the 270028' record (bob's plate's key) | bash | refused, all five records needed (M-1) |
| R8-10 in verify/address | seeds A, B (± seat @1 plate) | bash | `SeedNotHotParent`, no card cause, no check; child words: no next step (M-2) |
| I-1 (a) | J6 repro (a) shape: cold card with seed A + "jf8d-true", hot `create --passphrase 1=jf8d-typo` | 3 shells | exit 0; "warning: hot child 24/0 is derived from seed 1 with the passphrase given here (master fingerprint 9b935005), but set 69c1feb70fa4f369's seat @0 has letter A with fingerprint 2e5b5696: … rerun with the right passphrase", before the letter line; "jf8d-typo" in neither stream |
| I-1 followed | rerun with `--passphrase 1=jf8d-true` | 3 shells | exit 0; no hot-child warning, no letter line; passphrase not echoed |
| I-1 identified key | same cold card `--no-fingerprints` (with `--accept-typed-letter`), given with `--sibling-keys` | bash | typo: "… has letter A and a key seed 1, with that passphrase, does not derive: …"; true: no warning |
| M-1 (card wrong) | `verify --seat-lines` on a `--seat-map A,B,D` card; `mr decode MR1_CARD --network testnet`; re-mint `--seat-map A,B,C` and `bob=heir:C` | 3 shells | decode prints `@2` = D; re-mint exit 0; new line passes, exit 0. `--seat-map` alone is refused, naming `--role` (as the text says) |
| M-1 (copy wrong) | right card, line edited to D; decode; the line as printed | 3 shells | decode prints C = `@2`; kit line passes, exit 0 |
| M-2 | letter-C seed's record at seat @1's path; the seat's own seed's record; "drop record 1" | 3 shells | `RecordNotAKey` (no "already fills"); "record 1 is seat @1's key, which seed 2 already fills: drop record 1"; dropped: exit 0 |
| M-3 | 6-chunk card, strings 0 and 1 swapped, first cut | 3 shells | clause reads "… in any order … it is chunk 0 when the strings are typed in the card's order"; no index promise |
| M-4 | real `BOB_PLATES`; absent `KEYS_FILE`; absent `THEIR_KIT_SEAT_LINES`; a directory `BOB_DIR` | 3 shells | read, exit 0; placeholder refusals kept; directory: "cannot read the file: Is a directory" |
| M-5 | wrong seed beside a good plate | 3 shells | "…; drop one or fix it (seed 2 has fingerprint 6c1d1082, not the card's 59ead534 for seat @1; plate 2 carries 59ead534) (…)": pinned text whole |
| N-1 | file `dave`; then the plates joined one per line | 3 shells | "… give the whole plate, its groups joined on one line"; joined file passes, exit 0; two plates on one line: N-1 above |
| N-2 | manual sentence | code (`history.rs:691`, `card.child.is_none() \|\| (hot_seat && …)`) | matches |
| N-3 | cause list | seen in I-2's lead | present |

## Verified

- **RED (Q2).** `96d337f1` built in its own source and target dirs, then run
  with `-E 'test(/(^|::)jf8_d_r1_/)'`: 9 run, 0 passed, 9 failed. Each failed
  on its own item's first assertion (RED line numbers):

  | Row | Line | What it asserts |
  |---|---|---|
  | i1 | 1129 | `find(&lead)` |
  | i2 | 1033 | the new tail |
  | n3 | 1090 | the cause list |
  | m1 | 1200 | the wrong-letter text |
  | m2 | 1259 | no "already fills" |
  | m3 | 1288 | the any-order clause |
  | m4 | 1316 | no "placeholder" for the real file |
  | m5 | 1357 | the order |
  | n1 | 1377 | "joined on one line" |

  - The 9 rows are byte-identical from RED to GREEN. GREEN changed only the
    R8-9 and R8-29 rows and `jf2_items.rs`, as the fold report says.
  - At HEAD, all 30 `jf8_d_` rows pass.
- **E58 item table (Q3).** It is now honest for R8-15.
  - "R8-14, R8-15(b): covered, PR 64 (14)" holds:
    - the spec's L7196 and L7327 and build impact (14) name (b) and its repros;
    - `verify/parentage.rs:368` is still unbuilt here, as "covered" means.
  - "R8-15(a): built (review r1 fold)" holds: the row, plus my run.
  - FOLLOWUPS matches.
- **Covered rows re-spot-checked.** Each is named in the spec's PR 64 text:
  - R8-2 (L7064);
  - R8-4 (L7079);
  - R8-6 (L7103);
  - R8-7 (L7118);
  - R8-11 (L7126);
  - R8-12 (L7143);
  - R8-13 (L7154);
  - R8-14 (L7192);
  - R8-19 (L7163).
- **The rest of the fix list.**
  - FIXLIST R8-1 to R8-30 are all in the table.
  - The only (a)/(b) items in the fix list are R8-12 (two alternative fixes,
    covered) and R8-15.
  - Nothing else is dropped, apart from M-2's verify/address half of R8-10.
  - R8-20 no longer "leads with the fingerprint" as its Expected asked. E58's
    row discloses the M-5 choice.
- **TRACE (Q4), by script.**
  - Every phase row's columns sum to its Rows.
  - The column sums equal the Total row: D 99, P 974, W 125, O 524, F 226,
    V 215, A 415.
  - The Rows sum to 2,578, which equals the Total.
  - JF8 106 = `jf8_items` 35 + `jf8_pr63` 25 + `jf8_d_items` 30 +
    `jf8_b_advice` 13 + `jf8_codec` 3.
  - All 115 `jf8_` fns in the tree (106 plus 9 `jf8_`-named fns in the
    `jf_items.rs` files) are TRACE rows. None is missing and none is extra.
- **Manual (Q4).** The changed quotes match the binary output seen above:
  - I-1's warning and its identified-key form;
  - I-2's tail and the parentage refusal;
  - N-3's cause;
  - M-1's text;
  - M-3's clause;
  - M-4's file rule;
  - M-5's order;
  - N-1's texts;
  - N-2's sentence (against code).
- **Bare `<x>` (Q4).** None in prose. Method: mask double-backtick spans
  (including multi-line ones) and single-backtick spans, then scan for
  `<…>`.
  - Manual: over the 19 changed lines.
  - Refugium: over the added lines of E58, FOLLOWUPS, TRACE and the fold
    report.
- **Code soundness of the fold's changes.**
  - M-2: the narrowed `RecordSeedFills` falls back to the existing refusal.
  - M-4: an existing file or directory is opened, never refused as a
    placeholder; an absent name still is.
  - N-1: `split_plates` splits only keys whose strings all verify and span
    more than one (set id, total) pair. Each part is still BCH-checked and
    bound-checked.
  - I-1: the warning is gated on `other == Some(true)`, so a true passphrase
    gives none (run).
  - The R5-7 no-passphrase text is unchanged byte for byte.
- **Observed but not in scope.** Seed-word inputs echo "seed 1 read as English:
  <words>" on stderr. That is pre-existing, not changed by this fold, and not
  blocking under the operator's ruling of 2026-08-27.
