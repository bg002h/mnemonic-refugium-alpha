r1 claims: 166 claims, TRUE 161, FALSE 2, UNCHECKABLE 3

Claims check of review r1 (wire, journey, create-advice, trust) of design/DESIGN_w14_refugium_roles_seeds.md at 89b52fd7. Scope: the measurable claims inside each C and I finding (the 2 C, the I findings, and the known-item rows the lenses graded I). Minors and nits not checked. Nothing edited; this file is the only output and is uncommitted.

Bases: spec, TRACE and crates are byte-identical to origin/master 6b210222 (`git diff 6b210222 HEAD -- design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md crates` is empty). mr = /scratch/code/shibboleth/w14-regtest-probe/target/debug/mr, `mr 0.1.0-dev (b79a7883)`, not rebuilt. GUI spec = refugium-wallet f081c7b. RF = coordinator/status/design-q-cold-seat-derivation.md.

| # | Finding | Claim | Verdict | Evidence |
|---|---|---|---|---|
| 1 | W1 | Design cites say what W1 quotes: L1041-1063 and L1044 ('re-printed in full in every sitting's kit notes'), L1066-1069 (seat parent's index line), L1079-1082 ('child at BIP-85 index <i>'), L2317 (Recovery-without-mr row reads the newest card's notes) | TRUE | read at 89b52fd7: L1044, L1066-1069, L1080, L2317 match |
| 2 | W1 | RF L175 (C5) rules that every sitting's kit notes re-print the full index line | TRUE | RF L175: 'C5 RULED ... every sitting's kit notes re-print the full index line' |
| 3 | W1 | GUI never sets `root` or `seeds` (GUI spec L1397, L4299) | TRUE | GUI f081c7b L1397 lists `root` among fields no request sets; L4298-4299 'seed, root and passphrase fields stay empty'; L4812-4813 lists `root`, `seeds`, `passphrase` as defaulted |
| 4 | W1 | No flag supplies a BIP-85 index; `--root-added` carries dates only | TRUE | grep of the design: no index-carrying flag; `--root-added <L>=<YYYY-MM-DD>` at L1052 |
| 5 | W1 | Deriving I by walking forward from BASE makes step 4's letter check pass for any passphrase | TRUE | S L20142-20157: step 4 checks only that word 1 lies in L's block; a walk-2b child of letter L satisfies that by construction (D 4.1) |
| 6 | W1 | Fold tags: index line r2 f5f4fdd6, regrow line r0 bae22626, L2317 row r3 e488eafa | TRUE | git blame of the cited lines gives the fold the finding names: L1044 f5f4fdd6; L1066-1069 f5f4fdd6; L1079-1082 bae22626; L2317 e488eafa |
| 7 | W1 | A CLI addendum with `--root-letters B,D` and no `--root -` has no input from which its kit could print index <i> (an implementer must invent output) | TRUE | no text in the design supplies it (grep); inputs per D L387-388 are letters only |
| 8 | W2 | D L1013-1018 reads: 'Expected = a seat whose letter the plate names, or a letter a `creator` role lists that no `--seeds` seed has' | TRUE | L1013-1016 verbatim |
| 9 | W2 | Fixture j3b: roots FX3 {B,C,D,G,H} and FX4 {E,F}, `alice=creator:B,C,D,E,F,G,H`, no `--seeds` (`root_fixtures/mod.rs:597-603`) | TRUE | mod.rs:589 (roles), :596-602 (j3b = j3 with roots FX3, FX4), :584-594 (no extra_args); FX3 letters BCDGH, FX4 letters EF |
| 10 | W2 | Seat @2 is letter E, FX4's child, fingerprint 83f839cc | TRUE | fj2_base/runs.json j3b stdout '@2 ... letter E, fingerprint 83f839cc'; `childcheck.sh` FX4 --letters E,F: seat @2 letter E matches at index 274128, exit 0; FX3 with E: exit 2 'mask does not list E' |
| 11 | W2 | Master accepts this run | TRUE | fj2_base/runs.json j3b code 0 |
| 12 | W2 | T20c refusal text 'seat @2 (letter E) is root 1's child E, but the key given is not its key ...' | TRUE | crates/mr-codec/src/error.rs:508 template |
| 13 | W2 | Scenario 2 premise: D 2.3 Advanced allows 'a seat seed as the parent of others' | TRUE | D L358 |
| 14 | W2 | Fold tags: L1013-1018 r0 bae22626, `--grown root` clause r2 f5f4fdd6 | TRUE | git blame of the cited lines gives the fold the finding names: L1013-1015 bae22626, L1016-1017 f5f4fdd6 |
| 15 | W2 | Outcome: read per root, the expected set puts E in root 1's set and T20c refuses master's accepted j3b | TRUE | derived from L1013-1018 plus T20c (error.rs:508); not runnable, the design rule is unbuilt |
| 16 | W3 | GUI never gives `create` the root (GUI spec L1397, L4299) | TRUE | see W1 row 3 |
| 17 | W3 | T8, the root rehearsal line and the root index line print only for `card.roots` (`kits.rs:3165-3181`), i.e. only in a `--root -` run | TRUE | kits.rs:3173-3181 loop over card.roots; `kc.roots` set only from `roots` (create.rs:3581), filled only `if root_mode` (create.rs:2122-2124) |
| 18 | W3 | D 7.2 row 7 passes `--root-letters` 'on a later card' only | TRUE | D L2077; mr-cli create.rs:109 `--root-letters` has `requires = "later_card"` |
| 19 | W3 | D 3.6: `in/<seed>.passphrase` is 'one line'; S4 takes the passphrase once | TRUE | D L738 'a passphrase, one line (empty = none)'; D L2088 S4 row |
| 20 | W3 | AT28's <root n's letters> = letters in root n's `--root-letters` value or that this run's root n grows, plus letters grown from a seat of those (L1444-1448) | TRUE | L1444-1448 verbatim |
| 21 | W3 | `--grown @i=root` with the parent not given is accepted, printed G2, not checked | TRUE | D L407, L457 |
| 22 | W3 | Master's CLI root mode catches a retyped-passphrase slip at day 0 (T20c, passphrase typed again at `create`) | TRUE | create --root prompts 'root 1's passphrase again' (fj2_base j3b stderr); T20c text error.rs:508 |
| 23 | W3 | Nothing in the design compares a Sitting-grown child with the root typed a second time | TRUE | grep: no such step in D 3.6, 7.3, 4.4 |
| 24 | W3 | Fold tags: row 7 current text r4 d3d893d1, S4 r2 f5f4fdd6, AT28 text r4 | TRUE | git blame of the cited lines gives the fold the finding names: L2077 d3d893d1; L2088 f5f4fdd6; L1444-1448 d3d893d1 |
| 25 | W4 | Cites: D L1385-1413 (per-root `--root-letters`), L1057-1060 (one index line per value), AT26b row (D L2479; S L22295-22306) | TRUE | read; L2479 sits in 8.11 (starts L2447) |
| 26 | W4 | Later cards copy 'per line ... in the kit notes of this set's newest card' (MD37 (a)) | TRUE | D L1094-1095, L1146-1149, L1378-1380 |
| 27 | W4 | AT26b's text ('names a letter not in root <n>'s value') does not literally name a missing root | TRUE | D L2479 |
| 28 | W4 | `mr lost-or-stolen` reads `--root-letters` from the same lines (AT34) | TRUE | D L1539-1543 |
| 29 | W4 | Master copied from 'every line ... in the kit notes of this set's cards', so one slip did not propagate | TRUE | S L22301-22306 (AT26b text: 'any line ... in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)') |
| 30 | W4 | Fold tags: all r4 d3d893d1 | TRUE | git blame of the cited lines gives the fold the finding names: L1385-1413 x29 d3d893d1; L1057-1060 x4 d3d893d1 |
| 31 | W4 | Outcome: `lost-or-stolen root --root-letters 2:E,F` marks only E,F; root 1's seats stay | TRUE | derived from D L1407-1411 (union of values) and L1551-1552 |
| 32 | wire/2.12 | With a card, a letter on no seat prints 'letter <L> is on no seat of this card' and exits 1; the spec's 'Words printed without a card' says never to use the printed words | TRUE | child.rs:231-233 (sets failed); test fi_mr_child_t17_letter_on_no_seat (fi3_root_child.rs:994-1020) asserts code 1 and the line, no words for C; S L20032-20044 |
| 33 | wire/6.8 | An addendum alone gives an unused root seat no fingerprint: the yearly line's seat is 'not checked' | TRUE | built addendum RA' (see notes): `mr child --check --network testnet --letters B,D <RA'>`: 'seat @1: no fingerprint on the card (or `00000000`): not checked', only B matched; D matched only with `--card <j1>` |
| 34 | wire/6.8 | That yearly line (`--letters <root letters> MR1_CARD`, MR1_CARD the addendum) exits 1 every year | UNCHECKABLE | needs D 4.4's proposed exit rule (L910: every letter of `--letters` matched); the built binary exits 0 on this run (reproduced). Premise row above is TRUE |
| 35 | wire/6.9 | Regrow line for a root-made seed an addendum re-lists but does not use fails as printed; `child.rs:247-256` is the unchecked branch; `--card` needs `--check` (`child.rs:53`) | TRUE | run on RA': `mr child --network testnet --letters D <RA'>` prints 'seat @1: no fingerprint ... not checked', D's words under the caveat, exit 1; adding `--card <j1>` exits 2 'required arguments were not provided: --check'; child.rs:53 `requires_all = [check, card]` |
| 36 | wire/6.10 | `making-a-lettered-seed`'s grown route prints `mr child ... --letters <L> MR1_CARD`; for a letter on no seat it exits 1 with no words (`child.rs:231-233`) | TRUE | D L765-768 text; child.rs:231-233; fi_mr_child_t17 asserts exit 1, C's words absent |
| 37 | wire/6.11 | On the new-root successor path the next card meets two 'root 1' lines; the new root's number and whether old lines print is undecided | TRUE | D L1057-1060 (one line per value), L1171 (S L22261-22266 requires old roots' `--root-letters`); grep 'numbered\|root number' finds no rule |
| 38 | wire/MD39 | `child.rs:98-109` takes an addendum's unused parent seats' fingerprints from `--card` | TRUE | child.rs:98-111 comment and code |
| 39 | T1 | D L1548-1552 and L1683-1688 say what T1 quotes ('from the seed of a seat already in T_c'; closure 'every seat grown from a root-made seat') | TRUE | read; L1687 'every seat grown from a root-made seat' |
| 40 | T1 | Threat-table row L1568-1569 says 'every seat grown from a root-made seed' | TRUE | L1568-1569 |
| 41 | T1 | Spec cites: L22288-22290 (no live seat root-made from a retired letter); L22896-22897 ('a letter stays used while its plates are kept, retired seats included'); L23138-23139 (a retired card's seed is named by giving that card positionally); L20796-20800 (a letter no seat uses is refused) | TRUE | S L22288-22291, L22896-22897, L23138-23139, L20794-20799 verbatim |
| 42 | T1 | G26 accepts `--grown @5=D` because D is on a retired card given (D L403) | TRUE | D L402-403, L408 |
| 43 | T1 | Fold tag r2 f5f4fdd6 for both texts | TRUE | git blame of the cited lines gives the fold the finding names: L1548-1552 x5, L1683-1688 x6 f5f4fdd6 |
| 44 | T1 | Outcome: K (grown from the replaced parent's seed) is added to neither T_c nor any closure | TRUE | derived from L1548-1552 (parent must be a seat already in T_c) and L1683-1688; live card has no seat of letter D |
| 45 | T2 | D L426-427: 'An unchecked declaration can only widen a closure.' | TRUE | L426-427 verbatim |
| 46 | T2 | A later card re-prints the grown-from line 'from its `--grown` input, `--root-letters` and its own detection' (L1076-1077) | TRUE | L1076-1077 verbatim |
| 47 | T2 | AT34 and the first-steps page send the holder to the newest card's notes | TRUE | AT34 L1539-1543 'newest card'; pages row D L2337 reads the root line 'of the newest card' |
| 48 | T2 | G26 accepts any letter a seat has; G2 prints 'not checked' | TRUE | D L407-408 |
| 49 | T2 | Master's O31 limit (spec L22295-22296): root lines copied from the first card's notes | TRUE | S L22295-22296, L22301-22302 (first card's and each `--root -` successor's notes; T2's 'first card's' is a shortening) |
| 50 | T2 | Fold tags: 'only widen' r3 e488eafa, 'newest card' r4 d3d893d1 | TRUE | git blame of the cited lines gives the fold the finding names: L426-427 e488eafa; L1539-1543 d3d893d1 |
| 51 | T2 | Outcome: leaving out `--grown @5=D` drops K from A2's grown-from line and from later T_c | TRUE | derived from L1076-1077 and L1548-1552 |
| 52 | T3 | D 2.4 step 4 gives a regrower to 'every grown seat'; D 2.5 says seats are one signer 'when their regrowers are equal (both known)' and a parent seat and its child are one signer | TRUE | D L416, L436-438 |
| 53 | T3 | D 8.2: `SeatKey` gains `regrower: Option<Regrower>` | TRUE | D L2167 |
| 54 | T3 | Today's `same_seed` falls back to fingerprints/letters (`hot.rs:438-444`) | TRUE | hot.rs:438-444 |
| 55 | T3 | Fold tag r2 f5f4fdd6 | TRUE | git blame of the cited lines gives the fold the finding names: L416-420 x4, L436-438 x2 f5f4fdd6 (rest bae22626) |
| 56 | T3 | Outcome: an independent parent seat B has regrower None, so (B, child C) falls back to fingerprints and G8 does not fire | TRUE | derived from L416-418 (only grown seats get one), L2167, hot.rs:438-444 |
| 57 | T4 | Fixture j3: `alice=creator:B,C,D,E,F,G,H`, shapes `multi(2,@0,@1,@2)` and `multi(3,@0,@1,@2,@4,@5)`; every seat a root child | TRUE | mod.rs:577-590 (J3_SHAPES, roles, FX2 letters BCDEFGH, seat_map B,C,E,D,F,H,G) |
| 58 | T4 | `fj2_base/runs.json` j3 and j3b exit 0 today | TRUE | runs.json: j3 code 0, j3b code 0 |
| 59 | T4 | j3b has B and C of root 1 in one `multi` | TRUE | seat_map B,C,E,...: @0 B, @1 C in multi(2,@0,@1,@2); FX3 owns B and C |
| 60 | T4 | GUI 4.6.3 item 3 (L3390-3392): same-seed guardrail refused 'in Guided always'; GUI L4200 plans 'the creator's signing seeds' | TRUE | GUI L3388-3392; L4200 'than the creator's signing seeds' |
| 61 | T4 | D cites L436-441, L358 (MD7 (a)), L2135 (7.7) | TRUE | read |
| 62 | T4 | D 8.8 has no row for the changed j3/j3b fixtures | TRUE | grep of L2371-2420: no root_fixtures/j3/fj2_base row |
| 63 | T4 | Fold tag r2 f5f4fdd6 | TRUE | git blame of the cited lines gives the fold the finding names: L358, L2135 f5f4fdd6; L436-441 x5 f5f4fdd6 |
| 64 | T5 | D 2.4 step 2 (L394-396): 'grown from P iff every one of the seat's known key facts matches g' | TRUE | L394-396 verbatim |
| 65 | T5 | Spec L20483-20516: an addendum's unused parent seat has no Fingerprints entry ('need no key') | TRUE | S L20483-20516 content; the heading 'need no key' is L20517, one line past the cited range |
| 66 | T5 | Spec L2867: a `00000000` record is warned, not refused | TRUE | S L2867 |
| 67 | T5 | Fold tag r1 or earlier (bae22626) | TRUE | git blame of the cited lines gives the fold the finding names: L394-396 x3 bae22626 |
| 68 | T5 | Outcome: a seat with no known fact is vacuously found 'grown' from every given parent | TRUE | derived from L394-396 |
| 69 | T6 | A new-root successor must give `--root-letters` and prints one index line per value (two 'root 1' lines); MD38 (a) refuses 'root <n> is given twice' | TRUE | D L1056-1060, L1171 (S L22261-22266), L1405-1406 |
| 70 | T6 | Own-root check counts a match on 'a seat of a chain card given' (retired cards included when given) | TRUE | D L1318-1320; AT87c text S L22284-22286 sends a retired seat's letter to `--card` |
| 71 | T6 | G20 prints only on `--supersedes` | TRUE | D L1163-1164 |
| 72 | T6 | Fold tag r4 d3d893d1 | TRUE | git blame of the cited lines gives the fold the finding names: L1056-1060 x4 d3d893d1; L1318-1320 x3 d3d893d1 |
| 73 | T6 | Outcome: keeping the old line + old plate + retired card passes G21/G22 and AT28 | TRUE | derived from L1318-1320, L1163-1164 |
| 74 | T7 | D 2.4 step 4 (L416-420): seats declared grown from `root` with no root given share the regrower 'a root of this set'; D 5.5 L1686 'roots are one regrower, MD19 (a)' | TRUE | L417-418, L1686 |
| 75 | T7 | The guardrail runs per shape in `create` (`app/create.rs:3244`, `:3261`) | TRUE | create.rs:3244 `same_seed_guard`; :3261 per-shape call |
| 76 | T7 | Seats named only by `--root-letters` (no `--grown`) get the shared regrower by step 4 | UNCHECKABLE | step 4's text names only `--grown @i=root` seats; L424-425 says root-made seats come from `--root-letters` but does not give them a regrower; only 5.5's closure line names them |
| 77 | T7 | Fold tag r2 f5f4fdd6 | TRUE | git blame of the cited lines gives the fold the finding names: L416-420 x4, L1686 x1 f5f4fdd6 |
| 78 | trust/6.5 | Omitted root value: new card prints no index line for that root; later steps copy from the newest card | TRUE | D L1057-1060, L1146-1149, L1539-1543 |
| 79 | trust/6.11 | Two 'root 1' lines after a new-root successor; MD38 (a) 'root 1 is given twice' | TRUE | see wire/6.11 and T6 |
| 80 | J1 | Cites: `rootrun.rs:933-935` and `kits.rs:3176-3181` produce T8 and the rehearsal line only for roots | TRUE | app/create/rootrun.rs:933-935 `for r in roots { t8_line }`; kits.rs:3176-3181 |
| 81 | J1 | GUI L3437-3438: 'A passphrase, if any, is set on the signer first' | TRUE | GUI L3437-3438 verbatim |
| 82 | J1 | D cites §7.2 rows 6-7 (L2076-2077), §2.4 step 3 (L403-405), §4.6 (L1056-1057) | TRUE | read |
| 83 | J1 | The design never says what a rootless Guided first card prints or checks | TRUE | grep of 4.4-4.6 and 7.2: no text; D L1056-1057 covers only later cards |
| 84 | J1 | Failure step 4: `mr child --network signet --letters D MR1_CARD` with the root plate gives 'letter D: not grown from this plate', exit 1 | FALSE | exit 1 is right, the text is not. Reproduced on j1 card with a wrong passphrase: stdout 'seat @1 letter D: not a child of this root' and 'letter D (seat @1): not a child of this root as read: no words printed' (spec L29213, L29221). 'letter <L>: not grown from this plate' is D L908's line for a card letter outside `--letters` |
| 85 | J1 | Fold tags: §7.2 r0 bae22626, §2.4 GUI sentence r3 e488eafa | TRUE | git blame of the cited lines gives the fold the finding names: L2076 bae22626; L404-405 e488eafa (row 7's `--grown` flow is in r0 too: bae22626 row 7) |
| 86 | J2 | Cites: D L358 (MD7 (a) creator seats from the root), L2135, L436-438; RF L104 ('2-of-3 with independent seeds kept under different backup strategies') | TRUE | read; RF L104 verbatim |
| 87 | J2 | Predicted refusal text '(grown from one plate root)' | UNCHECKABLE | D L439-440 fixes only the form '(grown from one plate <P>)', <P> the regrower; the label printed for a root regrower ('root 1' / 'a root of this set') is not fixed, so 'plate root' is a paraphrase of unbuilt text |
| 88 | J2 | Outcome: two creator seats grown from one root in one `thresh` are refused by G8 unless `--same-seed` | TRUE | derived from L436-441 |
| 89 | J2 | Fold tag r2 f5f4fdd6 | TRUE | git blame of the cited lines gives the fold the finding names: L358, L2135 f5f4fdd6 |
| 90 | J3 | Run: `mrc.sh '<template>' --delta-blocks 52560 --role bob=cosigner:A` prints 'mr: two `--role` values for bob: one per participant', exit 1 | TRUE | reproduced with a real 2-key template (the report's '<owner-heir>' is a placeholder): identical message, exit 1 |
| 91 | J3 | `--role eve=heir:G,K` fails with 'heir eve's kit would hold every seat: the heir never holds every seed' (`kits.rs:2526-2527`, no override) | TRUE | kits.rs:2526-2527 `HeirEverySeat`; message error.rs:2799; `holds_every_seat` (kits.rs:1263-1266) is also true when the heir holds every seat of one shape (a single-seat gift); no override text |
| 92 | J3 | `--heir-card` refuses an executor naming no helper role (spec L16204-16210) | TRUE | S L16204-16211 'the executor names no helper role' |
| 93 | J3 | RF L96: alone-spend table 'per person' | TRUE | RF L96 |
| 94 | J3 | D cites §2.1 L309-311, §7.2 row 1 L2071, §5.5 L1683-1688 | TRUE | read |
| 95 | J3 | Fold tag r0 bae22626 | TRUE | git blame of the cited lines gives the fold the finding names: L309-311, L2071 bae22626 |
| 96 | J4 | Cites: D L1041-1063, L1066-1069, L1079-1083; §8.6 row L2317; spec L20167 'Signer menus do not reach index 270,028' | TRUE | read; S L20167 |
| 97 | J4 | §4.6 says what a run without the root leaves out ('its plate names letters') but not the index | TRUE | D L1053-1056 |
| 98 | J4 | Fold tags r2 f5f4fdd6 / r4 d3d893d1 (§4.6), r3 e488eafa (§8.6 row) | TRUE | git blame of the cited lines gives the fold the finding names |
| 99 | J5 | Cites: D L400-410, L1070-1078, L1150-1153, L1548-1552 | TRUE | read |
| 100 | J5 | A seed replacement keeps the seat index and takes a fresh letter (AT15) | TRUE | D 2.7 ('a grown seed replacement takes a fresh letter'); S L20494-20495 |
| 101 | J5 | `lost-or-stolen` applies `--grown @<i>` on every card given, retired included | TRUE | S L23363 'Over every card given'; D L1548-1550 |
| 102 | J5 | G4 refuses two declarations for one seat | TRUE | D L409-410, L460 |
| 103 | J5 | Fold tags r3 e488eafa, r4 d3d893d1 | TRUE | git blame of the cited lines gives the fold the finding names: L1070-1078 x8 e488eafa; L1150-1153 x4 e488eafa; L1146-1149 d3d893d1 |
| 104 | J6 | Cites: D L1079-1088 ('the line names this card alone' L1088), L1103-1110 (G15), L533-534 | TRUE | read |
| 105 | J6 | Every addendum must list each carried seat by a role: spec L20794-20797 and `kits.rs:2415-2422` (SeatUnlisted, no override) | TRUE | kits.rs:2415-2422; error.rs:2786-2789 has no override; run: addendum with alice=creator:B only exits 1 'no kit holds seed D' |
| 106 | J6 | Unused parent seat has no fingerprint on the addendum (spec L20483-20516) | TRUE | S L20483-20516 |
| 107 | J6 | Failure step 3: `mr child --network <net> --letters D MR1_CARD` (addendum) prints 'seat @1: no fingerprint on the card (or `00000000`): not checked' and D's words under a caveat, then exits 1 | TRUE | run on RA': exactly that, caveat 'not checked against this card (no fingerprint) ...', exit 1 |
| 108 | J6 | Fold tags r0 bae22626, r2 f5f4fdd6, r4 d3d893d1 (L1088) | TRUE | git blame of the cited lines gives the fold the finding names: L1079-1082 bae22626; L1107-1110 f5f4fdd6; L1088 d3d893d1 |
| 109 | J7 | Cites: §6.6 FIXED L1931-1932, §6.7 birthday series L1972-1973, §7.2 row 4 L2074, §7.6 L2116-2118; pinning is Advanced only | TRUE | read; L1884 heading, L2074 'pinned epoch (Advanced)' |
| 110 | J7 | Numbers: H0 = 1,028,631; epoch 0 opens between 2027-10-26 and 2027-12-03; epoch 1 (block 1,081,191) between 2028-10-06 and 2028-12-20 | TRUE | recomputed: tip 973,352 at 1,793,000,000, birthday 2027-10-26, 570/630 s: H0 = tip + ceil(...) = 1,028,631; e1 = +52,560 = 1,081,191; dates equal; `giftband.py` agrees |
| 111 | J7 | `mr address --epoch <e>` hands out any epoch today | TRUE | `mr address --help`: `--epoch <E>` required |
| 112 | J7 | Fold tags r0 bae22626 / r2 f5f4fdd6 | TRUE | git blame of the cited lines gives the fold the finding names |
| 113 | J8 | Cites: D L1185-1187, §8.6 pages row L2337 (stops at spec L24063), spec L24063 and L24066-24068 ('Do not give it to `--root` (T10 refuses it)') | TRUE | read; S L24066-24068 |
| 114 | J8 | Master's T10 refuses an old root whenever a card it made a seat of is given | TRUE | S L22240-22241 |
| 115 | J8 | 'Adding a person (addendum)' says to give `--root -` without `--root-first-card` 'when the root grows a seed there' | FALSE | the words are in the procedures' 'Later cards' paragraph of 'Restoring from the root plate' (D L1283-1287); the 'Adding a person (addendum)' rewrite (D L1140-1149) gives `--root-letters` and `--grown` only |
| 116 | J8 | Own-root check accepts any root whose listed letters match chain seats, retired cards included | TRUE | D L1316-1320 |
| 117 | J8 | Fold tags r2 f5f4fdd6 (§4.8), r3 e488eafa (§8.6 row) | TRUE | git blame of the cited lines gives the fold the finding names: L1185-1187 x3 f5f4fdd6; L2337 e488eafa |
| 118 | journey/6.8 | Under MD39 (a) an addendum repeats every parent seat (spec L22682-22683) so a root's letters are always on its card; with MR1_CARD alone unused root seats have no fingerprint | TRUE | S L22682-22683; premise reproduced (wire/6.8). The 'exits 1 every year' part is UNCHECKABLE as in wire/6.8 |
| 119 | journey/6.10 | The grown route exits 1 with no words for every free letter | TRUE | see wire/6.10 |
| 120 | journey/6.7 | Step 3's 'runs for any plate, a `--letters none` root's included' is false: empty LETTERS exits 2 | TRUE | D L936 text; run: `mr child --network testnet --letters none` exit 2, `--letters ''` exit 2 |
| 121 | A1 | D L1103-1112 reads: 'Refused, exit 1, when L is not a grown letter of the run ... (found or `--grown`)' | TRUE | L1110-1112 verbatim |
| 122 | A1 | Cites: §2.3 L376-381 (handover), §7.2 row 3 ('parent plate only = `--no-plate`') | TRUE | L376-381; L2073 |
| 123 | A1 | GUI spec 8.3 (L4290-4302) and L4812-4813 leave `root`, `seeds`, `passphrase` empty | TRUE | GUI L4298-4299; L4812-4813 |
| 124 | A1 | Passphrase is typed once at S4 (D 3.6) | TRUE | D L738 |
| 125 | A1 | Years later `mr child --network main --letters D MR1_CARD` with the root plate and the right passphrase prints 'seat @1 letter D: not a child of this root' and exits 1 | TRUE | reproduced (j1, wrong vs right passphrase): stdout 'seat @1 letter D: not a child of this root', exit 1 |
| 126 | A1 | Fold tags bae22626; G15 grandchild form f5f4fdd6 | TRUE | git blame of the cited lines gives the fold the finding names: L1103-1112 x6 bae22626, x4 f5f4fdd6 (L1107-1110) |
| 127 | A1 | Outcome: `--no-plate D` is accepted for a seat grown only by `--grown`, with no check ever printed | TRUE | derived from L1110-1112 ('found or `--grown`') and L407 (G2 not checked) |
| 128 | A2 | Cites: D L404-407, L422-427, L934 (T8 row), L1444-1448, L1021 (MD35 (b) 'the card that first grows a seat from it checks it (AT28)') | TRUE | read |
| 129 | A2 | Master prints the root index line, root-plate note, T8, rehearsal line and later-card line only in a `--root` run | TRUE | kits.rs:3173-3185 and 3250-3258 all loop over/read card.roots; create.rs:2122-2124 `if root_mode` |
| 130 | A2 | Fold tags r3 e488eafa (L404-405) | TRUE | git blame of the cited lines gives the fold the finding names: L404-405 x2 e488eafa |
| 131 | A2 | Outcome: seats declared `=root` without `--root -` are in no <root n's letters>, so AT28 never names them | TRUE | derived from L1444-1448 |
| 132 | A3 | Cites: D L1041-1069, L1079-1082; spec L20136-20141 (step 3 reads 'the index the first card's notes list') | TRUE | read; S L20136-20141 |
| 133 | A3 | No `--root-added` twin exists for seat seeds; `--grown @i=root` carries no root number | TRUE | grep: `--root-added` is roots-only (L1052); D L400-404 |
| 134 | A3 | Fold tag r2 f5f4fdd6 | TRUE | git blame of the cited lines gives the fold the finding names |
| 135 | A4 | Run: `mrc.sh 'wsh(or_d(pk(@1/**),and_v(v:pkh(@0/**),after(1000000))))' ...` prints 'numbering: stored @0 = typed @1, stored @1 = typed @0' | TRUE | reproduced, stdout line 6 |
| 136 | A4 | Spec cites L12735-12748 (`--keys`/`--word1` typed), L20684-20687 (card seats), L12731-12736 (backticked flag value typed), L12722-12730 ('typed @j' after stored seat) | TRUE | S read |
| 137 | A4 | The design decides none of: seat not on the card, letter A, `<P>` = own letter, cycle | TRUE | D L400-413 lists no refusal for them; L368-370 says A is never grown without a refusal |
| 138 | A4 | G19's text names three distinct seeds | TRUE | D L471 (P, Q, R) |
| 139 | A4 | Fold tag r2 f5f4fdd6 (L400) | TRUE | git blame of the cited lines gives the fold the finding names |
| 140 | A5 | Cites: D L1146-1150 ('and `--grown` with each value of its grown-from line'; 'the same `--root-letters` and `--grown` sentence') | TRUE | read |
| 141 | A5 | G20 only warns; AT47 part 1c leaves out seats in <R>, the pages do not | TRUE | D L472, L1576-1578 |
| 142 | A5 | Fold tags r3 e488eafa / r4 d3d893d1 | TRUE | git blame of the cited lines gives the fold the finding names: L1146-1149 d3d893d1; L1150-1151 e488eafa |
| 143 | A6 | Cites: D L390-410, L422, L1015-1017; G3 does not fire when P is not given, G4 covers only two declarations | TRUE | read; L406-410 |
| 144 | A6 | Fold tag r1 or earlier (bae22626) | TRUE | git blame of the cited lines gives the fold the finding names: L390-410 mostly bae22626 (L404-405 r3) |
| 145 | A7 | Cites: §1 L299, §4.6 L1070-1075, §4.9 L1534-1535 and L1579-1586 (GROWN_FROM 'the `--grown` values of the grown-from line') | TRUE | read |
| 146 | A7 | Run: `mr lost-or-stolen <j1 card> root @1=root --root-letters B,D --network testnet --height 2800000 --time 1793000000` prints 'mr: `@1=root` is not an item: ...', exit 2 | TRUE | reproduced: exit 2, 'mr: `@1=root` is not an item: name `root`, `@<i>`, ...' |
| 147 | A7 | D 2.4 makes `--grown` 'repeatable' | TRUE | D L400 |
| 148 | A7 | Fold tag r3 e488eafa | TRUE | git blame of the cited lines gives the fold the finding names |
| 149 | A8 | None of L1256-1275, L1276-1288, L1299-1304, L1146-1150 names `--root-added`; §4.6 tags a letter 'named on the plate' unless `--root-added` gives a date | TRUE | grep: `--root-added` at L221, 1052, 1055, 1361-1367, 2077, 2229, 2429 only |
| 150 | A8 | G25 (usage, exit 2) text: 'letter <L> is not named on root <n>'s plate: give the date it was grown, `--root-added <L>=<YYYY-MM-DD>` ...' | TRUE | D L1359-1364 |
| 151 | A8 | Fold tag r2 f5f4fdd6 | TRUE | git blame of the cited lines gives the fold the finding names |
| 152 | A9 | The later-card line (L1256-1275), 'Later cards' (L1276-1288) and G24 (L1299-1304) leave out `--grown`; §2.4 says a declaration 'can only widen a closure' | TRUE | grep of those ranges: no `--grown`; L426-427 |
| 153 | A9 | Fold tag r4 d3d893d1 | TRUE | git blame of the cited lines gives the fold the finding names: L1263-1265 x3, L1283-1287 x5 d3d893d1 |
| 154 | A10 | Cites: D L1385-1413 and AT26b L1375-1384 | TRUE | read |
| 155 | A10 | AT26b's condition names a letter not in a root's value, not a missing root; AT34 reads values from the lines | TRUE | D L2479; L1539-1543 |
| 156 | A10 | Fold tag r4 d3d893d1 | TRUE | git blame of the cited lines gives the fold the finding names: L1385-1413 x29 |
| 157 | A11 | Run: duplicate `--role` name is refused 'mr: two `--role` values for bob: one per participant', exit 1 (`kits.rs:2287-2293`) | TRUE | reproduced with cosigner; kits.rs:2287-2293 is name-based. Today's binary rejects `gift:K` earlier as an unknown role, which is the unbuilt token |
| 158 | A11 | Cites: D L309, L2071 ('several per person'), L1683 | TRUE | read |
| 159 | A11 | Fold tags bae22626, with f5f4fdd6 (§5.5) | TRUE | git blame of the cited lines gives the fold the finding names |
| 160 | A12 | `mr current` requires `--lead <L>` | TRUE | `mr current --help`: 'Usage: mr current [OPTIONS] --height <H> --time <T> --lead <L> <mr1>...'; bare run lists --lead as required |
| 161 | A12 | D defines a single `--pin-epoch <e>` for `create` and `current`; row 4 pins 'per refuge'; row 7 writes `--pin-epoch` | TRUE | D L1886, L1911, L2074, L2077 |
| 162 | A12 | Fold tag r2 f5f4fdd6 | TRUE | git blame of the cited lines gives the fold the finding names: L1886-1914 x16 f5f4fdd6 (x13 bae22626) |
| 163 | create/6.7 | Step 3's printed `mr child ... --letters LETTERS` fails (exit 2) for a `none` root | TRUE | reproduced: `--letters none` exit 2 'invalid value for --letters'; `--letters ''` exit 2 |
| 164 | create/6.8 | Under MD39 (a) the yearly line exits 1 as printed with the right plate when the addendum's shapes leave a root seat unused; today it would pass with that seat unchecked | TRUE | the 'today passes unchecked' half is reproduced (exit 0, D 'not checked'); the 'exits 1' half is the unbuilt rule: see wire/6.8 |
| 165 | create/6.9 | The regrow line of a re-listed level-1 seed fails (exit 1); `--card` cannot fix it in a words run (`child.rs:53`) | TRUE | reproduced, see wire/6.9 |
| 166 | create/6.10 | Grown-route command prints no words for a free letter (exit 1) | TRUE | see wire/6.10 |

## FALSE claims, with the real values

- #84 J1: exit 1 is right, the text is not. Reproduced on j1 card with a wrong passphrase: stdout 'seat @1 letter D: not a child of this root' and 'letter D (seat @1): not a child of this root as read: no words printed' (spec L29213, L29221). 'letter <L>: not grown from this plate' is D L908's line for a card letter outside `--letters`
- #115 J8: the words are in the procedures' 'Later cards' paragraph of 'Restoring from the root plate' (D L1283-1287); the 'Adding a person (addendum)' rewrite (D L1140-1149) gives `--root-letters` and `--grown` only

## UNCHECKABLE claims, why

- #34 wire/6.8: needs D 4.4's proposed exit rule (L910: every letter of `--letters` matched); the built binary exits 0 on this run (reproduced). Premise row above is TRUE
- #76 T7: step 4's text names only `--grown @i=root` seats; L424-425 says root-made seats come from `--root-letters` but does not give them a regrower; only 5.5's closure line names them
- #87 J2: D L439-440 fixes only the form '(grown from one plate <P>)', <P> the regrower; the label printed for a root regrower ('root 1' / 'a root of this set') is not fixed, so 'plate root' is a paraphrase of unbuilt text

## Reproduction notes

- Addendum RA' (for wire/6.8, 6.9 and J6): a copy of builder r4's fixture RA built without a rebuild. Card j1 (`childcheck.sh card j1`, root FX1 {B,D}); `mr create --network testnet --addendum-to <j1> --no-other-addenda --shapes <file: template wsh(multi(2,@0,@2)), slots none> --seeds "<B's 24 words from mr child>,<12-word seed 'legal winner ... yellow', letter H>" --accept-12-word 2 --keys @0=<B key record> @2=<H key record> --role alice=creator:B,D --role bob=heir:D --role hank=cosigner:H --root-letters B,D --no-other-cards-on-these-paths --height 2800000 --time 1793000000`, exit 0, 1 card string. Key records from a stdlib BIP-32 script checked against mrc.sh's published tpub for the same seed (equal). Runs of `mr child` on RA' then give the outputs quoted in the table.
- A run in which the same addendum omits bob's role exits 1 with 'no kit holds seed D' (J6's premise).
- J1's wrong-passphrase check: root FX1 words typed, passphrase 'hunter2' twice, card j1, `--letters D`: exit 1, stdout 'seat @1 letter D: not a child of this root'.
- Fold tags were checked with `git blame -s` on 89b52fd7; fold commits bae22626 (r0), 8ad7d480 (r1), f5f4fdd6 (r2), e488eafa (r3), d3d893d1 (r4).
