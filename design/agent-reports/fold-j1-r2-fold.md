# Fold J slice J1, review r2: the fold of I-1 to I-4

Branch `spec/fold-j1`, from `0c84d798`. Fold commit `619207f3` (spec and
TRACE), FOLLOWUPS commit `a84dd0bb`. Inputs: `fold-j1-spec-r2.md` (I-3,
I-4 fix texts), `fold-j1-r2-consensus-text.md` (S1 to S5, its §2
FOLLOWUPS and §3 TRACE: I-1, I-2, M-5, points A to D, pt5, pt6) and
`fold-j1-r2-consensus-ratify.md` (A to D accepted, errata E1 to E3).

**How it was applied.** A script (kept outside the repo) extracted each
old and new text from the consensus file by line, so nothing was
retyped. Each old text was matched exactly once, with whitespace and
blockquote `> ` prefixes normalised, and re-wrapped at 72 columns. Each
match count was asserted, and the re-wrap was checked for lines that
would open a markdown block. E1 to E3 and the I-3 and I-4 texts were
applied as string edits on top. Spec and TRACE line numbers below are at
`619207f3`.

## Per item

| item | source text | changed |
|---|---|---|
| I-1 / A (passphrase clause in AT5) | consensus S2 | SPEC AT5 bullet, L20755-20798: the whole bullet replaced (SEAT_RECORD, KIT_RECORDS, AT5's `<hot path>` and "with the same test run…" removed). The kit-notes line ("Each co-signer's kit notes … carry AT5's lines") is unchanged, as S2 says |
| I-1 / B (hot-child gloss in AT4 and AT5; closes M-5) | consensus S1 (AT4), S2 (AT5) | SPEC AT4 gloss L20730-20732, AT4 print condition L20740-20746; AT5 gloss in the bullet above |
| I-1, KIT_SEAT_CHECKS (round A) | consensus S2 | in the AT5 bullet |
| I-1 TRACE | consensus §3 | `fj1_add_at4_runs` L6263 (E1 quote, M-5 append); `fj1_add_at5_text` L6265 (append); `fj1_add_at5_runs` L6266 and `fj1_add_at5_hot_shape_runs` L6267 (replaced); new `fj1_add_at5_passphrase_route` L6268 and `fj1_add_at5_seat_checks_no_fingerprints` L6269 |
| I-2 / C (Pubkeys-keyed keys listed, copy-or-mint, never filled from the entry) | consensus S4 | SPEC *Kit sheets of a later card*, L21140-21221 (the new-kit part, replaced from "each sheet also lists" to the end of its "Making a lettered seed" sentence) |
| I-2 / D (card order of the run, new card last; stubs) | consensus S4 | same paragraph |
| pt5 (a successor's new hot child's ms1 plate to a `hot` kit) | consensus S4, last sentence | same paragraph, end |
| I-2, order step 1 | consensus S3 | SPEC order of a successor, step 1, L20999-21001 |
| I-2 TRACE | consensus §3 | `fj1_add_kit_sheet_new_kit_part` L6273 (replaced); new `fj1_succ_kit_sheet_new_kit_retired_seat` L6274, `fj1_hot_kit_sheet_new_kit_part` L6328, `fj1_kit_sheet_new_kit_keyed` L6335 |
| pt6 (fixture N needs `--hot-cold-seed`) and the new fixtures | consensus §3 "Fixtures" | TRACE preamble L6093-6103; bullets NP/AP/B′ L6136, SE L6142, HNE/HN1E L6155 |
| S5 Build impact | consensus S5 | SPEC (19) L9747-9760, (20) L9761-9763 and its row list L9767, (30) L9803-9811, (31) pointer L9814-9816 |
| E1 | ratify E1 | TRACE `fj1_add_at4_runs` quote column (the new AT4 gloss quote) |
| E2 | ratify E2 | TRACE `fj1_add_at5_passphrase_route`, hot-parent case: "stderr holds "mr: record 2:"" |
| E3 | ratify E3 | SPEC S4: "two lines, and a third where the rule below gives one"; the third-line sentence inserted after `"if this kit is new to this set: mk1 plates: none".` (L21165-21172); "prints none of them". TRACE: the third lines in `fj1_add_kit_sheet_new_kit_part`, `fj1_succ_kit_sheet_new_kit_retired_seat` and `fj1_hot_kit_sheet_new_kit_part` (main lists "exactly "ms1 plates: hot child 24/1 of seed B""); `fj1_kit_sheet_new_kit_keyed` "the same seats and the same ms1 lines as A's". Build impact (19) and FOLLOWUPS (19): "the third part line for a listed seed's ms1 plate" after "the two part lines" |
| I-3 | r2 I-3 Fix | SPEC AT53 gloss L21038-21039; co-signer page gloss L21084-21085. TRACE `fj1_kit_at53_runs` L6330: H's @2 plate of S named among THEIR_KIT_MK1_PLATES, and the addendum case added |
| I-4 | r2 I-4 Fix | SPEC AT12 L20640-20644. TRACE `fj1_add_order_commands_run` L6271: Carol's seat @2 line pinned; stop Q1 |

No Build impact item was added for I-3 or I-4. r2's fixes name none, and
the rows they touch are already under (7) (AT12), (13) and (20)/(21)
(`fj1_kit_at53_runs`).

## Stops

One stop, in TRACE (the spec has none).

**J1-OPEN-R2 Q1**, TRACE `fj1_add_order_commands_run` (L6271), marked
`<!-- J1-OPEN-R2 Q1 -->`. r2 I-4's TRACE fix says that Carol's run
(`mr verify A --card N --seeds "<F words>" --keys B-plate C-plate
G-plate`) prints "seat @2 (letter F): still live on card <dN>, in shape
0" "and no AT12 line naming <dA>". Under AT12 as folded, AT12 reports
plates too. G's @3 plate fills A's @3, which A's shape 0 uses, so the
run prints "seat @3 (letter G): still live on card <dA>, in shape 0".
B's @0 plate may print a <dA> line too, if the chain-wide stub check
passes it on A. So the clause as written pins an output the spec
contradicts. It is kept verbatim, with the marker.
- (a) Narrow it to "no AT12 line for seat @2 naming <dA>". This is the evident intent of I-4.
- (b) Pin every AT12 seat line of the run exactly (@0 on N and A, @1 on N, @2 on N, @3 on A). This needs a decision on whether Carol's N-kit B plate passes the chain stub check on A.
- (c) Drop the negative clause and keep only the seat @2 line.

## Gate (at `619207f3`)

1. `python3 scripts/trace-quote-check.py`:
   `3853 rows with a Quote column: 3232 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed`.
   That is 0 new and 0 stale. No allowlist entry was added.
2. `grep -c 'J1-OPEN' design/SPEC_refugium_mr1.md`: 0. TRACE: 1 (Q1 above).
3. `cargo build --locked`: `Finished dev profile`, ok.
4. `--help` check (`cargo run --locked -q -p mr-cli -- <sub> --help`):
   - `member`: `--network --shape --epoch --slot --for-spend --as --height --time --seeds --keys --seat-check` are real, and `policy` is a listed `--as` value.
   - `address`: `--network --shape --epoch --slot --index --seeds --keys --seat-check --height --time` are real.
   - `verify`: `--network --seeds --keys --seat-check --digest` are real.
   - `export`: `--network --seeds --keys --card` are real.
   - `create`: `--network --shapes --no-fingerprints --accept-typed-letter --role --hot-cold-seed --keys --hot-key --seeds --word1 --no-other-cards-on-these-paths` are real.
   - Not in `--help`, all J1-declared (r2 check 1): `--card` on member, address, verify and create; `--kits-updated`; `--addendum-to`; `--supersedes`; `--no-other-addenda`.
   - Also real: `mk encode --xpub --origin-fingerprint --origin-path --policy-id-stub --privacy-preserving` and `ms encode --phrase`.
   - **No mismatch.**

## FOLLOWUPS (`a84dd0bb`)

- Added `mr-fold-j1-spec-r2-deferred-minors` (`deferred-minor`). It holds r2 M-1 to M-13 and N-1, N-2 verbatim. M-5's line is the consensus text's closure line. R2C-1 and R2C-2 are there, graded by the ratification.
- Added `mr-member-policy-depth0-xpub` (`deferred-minor`, pre-existing, not J1-blocking), from the ratification's R2C-3. It includes the open point on `upgrade`'s mint lines.
- Changed `mr-fold-j1-build`: Surfaced, (19) (with E3), (20) and (30), as consensus §2 gives them.
- Closed `mr-fold-j1-spec-r1-deferred-minors` consensus note 2, as r2 directs (check 5). Consensus note 1 is marked re-graded as r2 M-5 and closed with it.
- Not filed: the ratification's Nit inside E2 ("stderr begins" in Dan's two record pins, unmeasured on a chain run; "writer's call"). The brief's list does not include it. It is the owner's call whether to file it.

## Observation for the re-review (not a stop; the approved text is applied as written)

r2 I-3's S case names "H's @2 plate of S" among Carol's
THEIR_KIT_MK1_PLATES. In fixture S, Carol's role is `cosigner:H`, so her
S sheet gives her H's ms1 plate, not an mk1 plate for @2. Whether that
mk1 plate "came with the new card" to her kit is not stated. Read
literally, the new gloss may leave her N-kit AT53 run without a key for
@2.

## Wordings for owner approval

These are texts I wrote rather than copied:
1. SPEC co-signer page: "THEIR_KIT_MK1_PLATES your kit's mk1 plates and those that came with the new card (one quoted value each)". r2 gives "this kit's" for both places. The page's own voice ("your kit's") is kept.
2. SPEC AT12 (I-4): r2's "…" is expanded to the existing line form. Its parenthetical is placed right after that quoted form, before ", <list> that card's shapes…".
3. TRACE `fj1_kit_at53_runs`:
   - "THEIR_KIT_MK1_PLATES her kit's (B's @0 and C's @1 plates of N) and H's @2 plate of S, which came with S (review r2 I-3), and THEIR_KIT_SEAT_CHECKS her kit's".
   - The appended addendum case: "; (review r2 I-3) the addendum case: Carol's N kit's AT53 command with NEW_CARD A, MR1_CARD N, THEIR_OWN_SEED F's words, THEIR_KIT_MK1_PLATES B's @0 and C's @1 plates of N and G's @3 plate of A, and THEIR_KIT_SEAT_CHECKS her kit's: exit 0; the same without G's @3 plate: exit 1, stderr holds "seat @3, letter G: no seed and no plate given"".
4. TRACE `fj1_add_order_commands_run`: "; (review r2 I-4) the second run prints exactly "…" and <!-- J1-OPEN-R2 Q1 --> no AT12 line naming <dA>".
5. E3 row edits:
   - E3's "… seed C" shorthand is written out as full lines ("if this kit is new to this set: ms1 plates: seed C").
   - "and no third line (G's ms1 plate is in his main list)".
   - "Carol's (H) …, and no third line".
   - "Erin's the same two lines as Bob's".
   - Eve's "…, and no third line".
6. FOLLOWUPS:
   - The consensus note 1 and note 2 closure sentences.
   - The new entries' Surfaced, Where, Why, Owning phase and Tier lines.
   - The suffix "Graded deferred Minor by the ratification (…)" on R2C-1 and R2C-2.
   - In `mr-member-policy-depth0-xpub`, the Where and What composition around the brief's sentence, and "Owning phase: none (pre-existing; batched with the ownerless Minors)".
7. Placement, not wording:
   - The hot row goes after `fj1_hot_room_successor_without_hot_seat` (the last `fj1_hot_` row).
   - The keyed row goes after `fj1_kit_upgrade_room_lines` (the last `fj1_kit_` row).
   - The NP/AP/B′ bullet goes before the SE bullet, both after X.
