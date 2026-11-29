# Fold J: walk findings folded into DESIGN_fold_J.md (author report)

Date 2026-10-12. Branch `spec/fold-j`, base head `0b7c6da0`. Inputs:
`fold-j-journey-walk-1.md` (J-A, J-B), `fold-j-journey-walk-2.md` (J-C to
J-H). Output: `design/DESIGN_fold_J.md`, 1115 → 1573 lines (uncommitted).

## Counts

- Approval table (§7.2): **73 rows**, AT1-AT73. Every AT id is referenced
  from the body and every body reference resolves (checked by script).
- New open items (§7.3): **3** (O28, O29, O30).

## Finding → section map

| finding | landed in | table rows |
|---|---|---|
| J-A1 | §5.1 (co-signer kit line) | AT52 |
| J-A2 (APPROVED) | §1 (J3 scope; binding rule amended for one new verb), §4.5 (verb); `--stolen`/`--lost` superseded by J-E8 | AT45, AT46, AT47 |
| J-A3 | §3.2 "Choosing the fresh letter" | AT16, AT47 |
| J-A4 | §4.2 proc. 2 step 4, §4.5 | AT47 |
| J-A5 | §4.2 proc. 2 step 1, §4.5 output 8 | AT49 |
| J-A6 | §4.2 proc. 2 step 4 | AT47 |
| J-A7 (APPROVED) | §5 (page 1; journal must reach heir), §5.1, §4.2 proc. 1 | AT68, AT73 |
| J-A8 (APPROVED) | §4.5 (`--held`, adapted output) | AT33, AT37, AT48 |
| J-B1 (A ruled) | §3.1 | AT20, AT21 |
| J-B2 | §3.1 | AT21 |
| J-B3 | §3.1 "After the run", §5.1; pointer form → O30 | AT32, AT58 |
| J-B4 | §3.1, §5 (journal entries) | AT59, AT69 |
| J-B5 | §2.2 | AT3, AT4, AT58 |
| J-C1 | §2.4, §5.1 | AT13, AT54 |
| J-C2 | §2.4 (checked, see below) | AT11, AT12, AT52 |
| J-C3 | §5.1 | AT53 |
| J-C4 | §2.4, §5.1, §8 J-C step 3 corrected | AT55, AT56 |
| J-C5 (= A) | §1, §2.2 (checked, see below) | AT3, AT5, AT55 |
| J-C6 | out of fold J: §1, FU `mr-cli-verb-clarity` | none |
| J-D1 | §3.2 "No room" | AT18 |
| J-D2 | §2.1 (room successor = roll-over; `--supersedes --room` is a room successor, P), §3.2 | AT18 |
| J-D3 | §3.2 (checked, see below) | AT17, AT18, AT19 |
| J-D4 | §3.2, §5.1 | AT19 |
| J-E1 | §4.5 (verdict leads); `root` expansion needs O29 | AT38, AT39 |
| J-E2 | §5.1 (manual entries by item), §4.2 proc. 1 | AT57 |
| J-E3 | §4.5 output 1 | AT36 |
| J-E4 (A ruled) | §4.2 proc. 2 step 3 (refines O26) | AT60 |
| J-E5 | §4.2 proc. 3 step 6 (author proposal: keep labelled until export finds nothing, then destroy) | AT64 |
| J-E6 | §4.2 proc. 3 step 5 | AT63 |
| J-E7 | §3.2 letters exhausted; open O28 | AT17 |
| J-E8 (APPROVED) | §4.1 "Only destroyed is said differently", §4.2 proc. 5, §4.5 | AT41, AT42, AT44 |
| J-E9 (APPROVED) | §4.1, §4.5 (ITEM vocabulary, carrier rule) | AT35, AT50, AT51, AT57 |
| J-E10 | §4.2 proc. 5, §5 (setup page) | AT65, AT70 |
| J-E11 | §4.2 proc. 5, §4.5 | AT43 |
| J-F1 | §4.2 proc. 2 step 3, §4.5 output 4 | AT40 |
| J-F2 | §4.2 proc. 2 | AT61 |
| J-F3 | §3.2, §4.2 proc. 2 step 4 (keypad mashing: not our concern) | AT16, AT62 |
| J-F4 (A ruled) | §3.3 | AT22 |
| J-G1 | §4.2 proc. 6, §5.1 | AT66 |
| J-G2 | §4.2 proc. 6 | AT66 |
| J-G3 | §4.4, §4.2 proc. 7, §5 (Retired material page, yearly scan) | AT56, AT71, AT72 |
| J-H (root has no spare letters; new set shares nothing) | §8 J-H note | none |
| J-H1, J-H2 | out of fold J: §1, FU `mr-create-shapes-from-card` | none |

§8: every journey now says "Walked 2026-10-12" with its finding ids and
sections. J-C steps 1 and 3 rewritten (co-signer: verify, keep both,
register; heir alternative via procedure 7). J-A step 1 and J-E2 step 1
show the `mr lost-or-stolen` invocation.

## Step-4 checks (evidence)

**J-C2: does `mr verify` already name the shapes a seat sits in? No.**
- Seat lines: "seed <L> → seat @<i>" (`crates/mr-codec/src/seating.rs:428-436`),
  "record <k> → seat @<i>, sc:…", "seat @<i>: filled by …".
- Only per-shape line: "shape <k>: own wallet: …"
  (`crates/mr-cli/src/verify.rs:646-653`).
- Literal stdout `VERIFY_J1_STDOUT` (`crates/mr-cli/tests/fi4_shapes.rs:1280-1289`)
  has no seat-to-shape line. Test `fi_verify_one_shape_card_output_byte_unchanged`
  and `fi_verify_warns_per_shape_only_shape_1_trips` run with nextest on
  2026-10-12: 2 PASS.
- J1 adds AT11, AT12.

**J-D3: can `create`'s sibling check catch a new first card from the same
seeds at round 0, without state? Only when the old card is given.**
- Given `--sibling OLD`, the (letter, origin path) test refuses
  (SPEC:22434-22441, 22452-22454). Tests in
  `crates/mr-cli/tests/m13a_create_sibling.rs`:
  `m13a_create_one_card_per_keyset` ("this card's seat @0 collides with
  set "), `m13a_create_sibling_collision_test` ("(the same seed letter at
  the same origin path)"), `m13a_create_flag_sibling`. nextest 2026-10-12:
  "3 tests run: 3 passed".
- `--no-other-cards-on-these-paths` is accepted with no check: the
  sibling question gate is only
  `if a.sibling.is_empty() && a.bundle_card.is_empty() && !a.no_other_cards_on_these_paths`
  (`crates/mr-cli/src/create.rs:1908-1911`). A false attestation is not
  caught.
- Carried by text: AT17 and AT18 end with "Never make … at round 0 from
  these seeds: that repeats this set's keys"; AT19 and the manual's
  new-set entry. No new `create` line (it would print on every honest
  first card).

**J-C5: does `mr member --as policy` accept `--for-spend` today? Yes.**
- The only `--for-spend` form refusal is `--as md1`
  (`crates/mr-cli/src/member.rs:84-88`). Policy branch prints "policy
  (for registration on a signer holding seat {one}):" (`member.rs:445-447`).
- Test `jf8_d_r8_23_for_spend_names_its_own_policy_map_run`
  (`crates/mr-cli/tests/jf8_d_items.rs:295-328`) runs `member … --seeds …
  --for-spend --as policy`, exit 0, output contains "policy key @";
  nextest 2026-10-12: PASS.
- Required inputs: `--epoch`, `--slot` (`member.rs:37-46`), `--height`,
  `--time` (`crates/mr-cli/src/handout.rs:15-21`), keys. A co-signer
  lacks epoch and slot.
- J1 must add: no flag. (1) The J1 spec states the `--kits-updated` gate
  and the retired-card refusal never apply to `--for-spend`, `--as
  policy` included. (2) `create` for an addendum/successor prints the
  filled registration command per shape per seat (AT5, member (0, 0);
  other members' epoch/slot from the creator), repeated in co-signer
  kit notes. (3) The gate refusal points co-signers to it (AT3).

**J-E7: letters run out → new set.** Proposed as O28 with three options;
recommendation B: uncompromised seeds carry, keeping letters, on rounds
above every round they had in the old chain (SPEC:12376-12388), every
old-chain card given as `--sibling`; new seeds take free letters, a
retired letter may return (today's warning, SPEC:12403-12405); root-made
seeds carry only as ordinary seeds. Not decided.

**J-E9: item vocabulary.** §4.5 table: `@<i>`, `ms1@<i>`, `signer@<i>`,
`root`, `mk1@<i>`, `card`, `journal`. Plain = lost/stolen/compromised/
unknown, urged as stolen. `--destroyed` must name a carrier: `--destroyed
@<i>` is refused (AT35); `ms1@<i>` or `signer@<i>` (one per seed a signer
held). J-E11's `--destroyed @1` is written `--destroyed signer@1`.

## New open items

- **O28** (J-E7): what carries into a new set when letters run out. A
  nothing / B uncompromised seeds on new rounds (rec.) / C as B with new
  letters.
- **O29**: how `root` learns the root's letters. Found while designing
  §4.5: no card records them; only the creator's kit notes ("root <n>
  made letters …", `crates/mr-codec/src/error.rs:604-616`, via
  `root_head_notes`, `crates/mr-codec/src/kits.rs:2879-2894`). A
  `--root-letters` required (rec.) / B wire field in J1 / C assume all
  unheld seats (wrong verdicts).
- **O30** (J-B3): the procedure-page pointer. `mr help procedure` does
  not exist: run on this branch's build, it exits "error: unrecognized
  subcommand at position 2". A sections in `mr --help` / B `mr procedure
  <name>` verb (rec.) / C take over clap's `help`.

## Author decisions (P) a reviewer should look at

- §1 binding rule amended: J3 adds one verb (`mr lost-or-stolen`), which
  is outside "texts only" but needs no wire.
- `--held <seats>|none` required (AT33), the stateless form of "runner
  states seats held" (J-A8).
- A `--supersedes` run given `--room` is a room successor (§2.1), so
  AT18 can print one exact command.
- AT5 prints member (0, 0) per shape; other members' epoch and slot come
  from the creator.
- Verb reuses `single_key_lines_of` / `spend_path_lines`
  (`crates/mr-codec/src/handout.rs:371`, `:515`) for verdicts; relative
  locks get "<n> blocks after each deposit" forms (AT38, AT39).
- Inline proposed texts in §2-§3 were replaced by AT references, so the
  table is the single copy.
- Model names removed from the status block and §1 (no model names in
  repo files).

## Not placed

- J-A2 "GUI mirrors it": noted in §4.5 as fork-side, not designed here.
- Nothing else unplaced.
