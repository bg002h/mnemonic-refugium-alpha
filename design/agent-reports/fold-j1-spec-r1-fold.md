# Fold J slice J1 spec, review r1: the author's fold

Input: `design/agent-reports/fold-j1-spec-r1.md` (1C/11I/18M/2N) at
`6db976d6`. Commits: `b25574c6` (spec and TRACE), `6f4942ec`
(FOLLOWUPS), pushed to `origin/spec/fold-j1`. Folded: 10 of the 12 C/I
(C-1, I-1, I-2, I-3, I-5, I-6, I-7, I-8, I-10, I-11), plus the owner's
kept-hot-child warning. Stopped: I-4 and I-9, and one residual of I-1
(Q3). M-1 to M-18, N-1 and N-2 are filed, not folded.

## Per finding

Spec lines are at `6f4942ec`.

| id | result | spec lines touched | TRACE rows |
|---|---|---|---|
| C-1 | folded (main fix text; the alternative "route a new person to J2" contradicts the design note §3.1, where the addendum is how a person is added) | L21028-21036 (*Kit sheets of a later card*) | added `fj1_add_kit_sheet_new_kit_part`; changed `fj1_add_kit_sheets_new_seats_only`, `fj1_add_at5_runs` |
| I-1 | folded (AT4: KIT_SEEDS, HOT_RECORD, `--keys` left out; AT5: SEAT_RECORD) | L20652-20670 (AT4), L20682-20691 (AT5) | changed `fj1_add_at4_runs`, `fj1_add_at5_runs` |
| I-1 residual | **stopped**, Q3 | marker L20692 | none |
| I-2 | folded | L19831-19835 (convention), L20673-20675 (AT4 <chain cards>), L20928-20929 (AT53), L20973-20974 (co-signer page) | added `fj1_add_at4_chunked_card_runs`; changed `fj1_kit_at53_runs` (quote) |
| I-3 | folded | L20755-20759 (<chain flags>) | changed `fj1_succ_rounds_computed` (commands spelled out, `--no-other-addenda` given, its absence pinned) |
| I-4 | **stopped**, Q1 | marker L20538 | none |
| I-5 | folded | L20583-20589 (§5d *`--seat-check` in a chain run*), L22740-22746 (§7 `--seat-check`) | added `fj1_verify_seat_check_in_chain_run`; changed `fj1_kit_at53_runs` |
| I-6 | folded | L19901-19907 (§5d *Its seat checks*), L26950-26954 (§7 `member`'s wallet half) | added `fj1_add_seat_check_wallet_half` |
| I-7 | folded | L21126-21131 | added `fj1_later_card_pubkeys` |
| I-8 | folded | L10636-10643 (§3), L19887-19890 (§5d) | added `fj1_hdr_addendum_m_is_highest_mapped_plus_one`; changed `fj1_hdr_addendum_m_from_shapes` (quote) |
| I-9 | **stopped**, Q2 | marker L20046 | none |
| I-10 | folded | L20200-20203 | added `fj1_hot_at85_compromised_forms` |
| I-11 | folded | L19982-19991 (*The shapes a room successor takes*), L21077-21079 (step 7) | added `fj1_succ_room_template_refused`; changed `fj1_succ_carry_over_shape_flags_usage` |
| design concern (owner: "J1 adds a warning") | folded | L20206-20219 (*The kept-hot-child warning*), L21098-21102 (step 9) | added `fj1_hot_room_keeps_child_warning`; changed `fj1_hot_at81_then_room_keeps_child` |
| status entry | Build impact (19) to (27) | L9746-9783 | none |
| M-1 … M-18, N-1, N-2 | filed | none | none; FOLLOWUPS `mr-fold-j1-spec-r1-deferred-minors` |

TRACE total: 9 rows added, 8 changed, all `fj1_`. No allowlist entry
added. FOLLOWUPS: the new deferred-minors entry, and
`mr-fold-j1-build` lines (19) to (27), each `owed-to-build`.

Sources for each decision the fold took beyond copying a fix text:
- C-1: design note §3.1 ("Adding a person (addendum)"; walk J-B1 = A)
  makes the addendum the way to add a person, which rules out the
  fix's alternative.
- I-11: `create.rs:75`, where `--shapes` already conflicts with
  `[template]` and `--template-preset` in clap. Checked by running
  `mr create --shapes x.shapes 'wsh(…)'`, which prints clap's
  conflict. So the room successor's custom text is reached only without
  `--shapes`, and the spec now says so.
- I-8: the existing rule-5 text, `error.rs:4370`, "malformed: card seat
  @{0} is used by no shape". The fix text gave none.
- I-5: the existing warning, §7 `--seat-check` ("`--seat-check` value
  <p> names no card given here, so it checks nothing").

## Stop questions

**Q1 (r1 I-4): how does a reader (`decode`, `export`, `verify`) tell a
given successor's kind?** The fix offers a reader rule ("S_total equals
its predecessor's and its first Σ S_k slots hold, in σ order, a shape
for every chain shape given, each with the same σ range") or a wire
bit. The reader rule does not say how a successor shape "is for" a
chain shape:
- By display id it fails S. Display ids hash P_k, which holds the
  Fingerprints TLV, so S's shape 0 changes id. S would then read as a
  room successor, and its carried shape 1 would print as "replaces …:
  sweep", which breaks `fj1_decode_report_carried_and_swept`.
- By σ position only, R2 reads as a carry-over. Its new shape 1 then
  prints as "replaces shape 1 of card N", which is the reviewer's own
  complaint.
- With either matching, a room successor that keeps every chain shape,
  appends one, and lowers `--room` to keep S_total reads as a
  carry-over. Its appended shape then prints "its chain card was not
  given" although every card was given.
- Options:
  - (A) The reader rule, matching by B_k with the Fingerprints and
    Pubkeys TLVs left out of P_k (the template, slots, flags and
    mapping). The appended-shape edge is documented as a known limit.
  - (B) The reader rule, matching by σ position only, and R2's row is
    re-pinned to the carry-over reading.
  - (C) A kind bit in the successor link. This changes the grammar the
    owner decided (design note §2.3, O3, O4: the link is pred_digest
    and pred_set_id only), so the owner must reopen O3/O4.
- **Recommendation: C.** It is the only option without a misread case,
  and J1 is the slice that decides wire bits (R-Q1). If the owner keeps
  O3/O4 closed, choose A.

**Q2 (r1 I-9): what round does a seat get on a room successor of a card
without the path convention (an `upgrade` card at explicit paths, which
has no rounds)?**
- Options:
  - (A) Round 0. The seat counts as round −1, which is the reviewer's
    text. Path `m/Pr'/coin'/i'`.
  - (B) Round 1, path `(32 + i)'`, as if the old card were round 0.
  - (C) Round 0, but refused when a seat's explicit path on the
    predecessor equals its round-0 path. That case is a reused key.
- **Recommendation: A.** BIP 48 explicit paths (`m/48'/…`) never equal
  the convention's paths, and A keeps "a seat on no card given gets
  round 0" uniform. Pin the paths in
  `fj1_succ_no_path_convention_then_runs`. If the owner worries about
  hand-typed explicit paths that equal the convention's, choose C.

**Q3 (I-1 residual): AT5 on a shape that uses the hot seat.** AT5
prints `--keys KIT_PLATES "SEAT_RECORD"`. A kit that lists the hot
parent holds no mk1 plate for the hot seat (§5c), so on such a shape,
`member --as policy` at that kit has no key for `@<h>`. Example: HN's
creator kit, B's seat @0, in the shape that uses @2. I-1's fix text
added a hot record to AT4 only.
- Options:
  - (A) Add `"HOT_RECORD"` to AT5, printed only when shape <k> uses the
    hot seat, with AT4's clause.
  - (B) Leave AT5 as is and print `--seeds "KIT_SEEDS"` too, so the
    parent seed derives the hot child. This needs `member` to derive a
    hot child from its parent seed, which is not checked.
  - (C) Print no AT5 line at a kit that lists the hot parent, for that
    shape, and point to the hot device's record in the kit notes.
- **Recommendation: A.** It mirrors AT4's fold exactly and adds no
  derivation rule.

## Wordings for owner approval

1. C-1, the kit-sheet heading: "if this kit is new to this set".
2. I-1, AT4 (in full at L20649-20670). The new parts are `--seeds
   "KIT_SEEDS"`, `"HOT_RECORD"`, "KIT_SEEDS this kit's seeds (words or
   ms1 plates, one quoted value each)", "HOT_RECORD the
   `[fingerprint/path]xpub` record the hot device exports at <hot
   path>", and "leaving `--keys` out when this kit holds no plate and no
   record". This is design note row AT4, already marked re-approve.
3. I-1, AT5: `"SEAT_RECORD"` and "SEAT_RECORD the
   `[fingerprint/path]xpub` record this signer exports at <path>, seat
   @<i>'s path".
4. I-2, the AT53 and co-signer-page gloss: "(one `--card MR1_CARD` each,
   MR1_CARD one quoted value each, a chunked card's strings together)".
   The co-signer page is printed by `mr procedure for-a-co-signer`.
5. I-8, reused text: "malformed: card seat @<i> is used by no shape",
   with <i> = m − 1.
6. I-11:
   - "mr: a positional template: a carry-over successor takes its shapes
     and fields from the cards it absorbs; give `--room` and `--shapes`
     for a room successor (a full move)"
   - "mr: `<flag>`: a room successor takes every shape from `--shapes
     <file>`, in card seats"
   - "mr: a positional template: a room successor takes every shape from
     `--shapes <file>`, in card seats"
7. The kept-hot-child warning (stderr, exit 0):
   "warning: seat @<h> keeps hot child <P>/<len>/<j> at round <r>, as
   card <d> names it: if the hot device, or a device or backup synced
   with it, was ever lost or stolen, this is the thief's key: rerun with
   `--retire-child <P>/<len>/<j>` (or `--compromised <id>`), which then
   names the way to a new child".
   - Its style follows AT85 ("this is the thief's key") and §7a ("a
     device or backup synced with it").
   - Checked against `mr create --help` from `cargo build --locked`:
     `--retire-child <letter/12|24/i>` and `--compromised <set-id>`
     exist, and both parse at clap. A run of `mr create --network
     testnet --retire-child B/24/0 …` and of `--compromised
     0123456789abcdef …` gets past the argument parser.
   - The TRACE row runs each remedy. Each lands on AT85, exit 1, as the
     warning says ("which then names the way to a new child"). Each is
     then run with `--replace @2` and exits 0.

## Gate output (`6f4942ec`)

```
$ python3 scripts/trace-quote-check.py
exit 0
3845 rows with a Quote column: 3224 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
$ python3 scripts/test_trace_quote_check.py
exit 0
Ran 22 tests in 0.008s

OK
$ cargo build --locked
exit 0
    Finished `dev` profile [optimized + debuginfo] target(s) in 0.04s
$ grep -c 'J1-OPEN-R1' design/SPEC_refugium_mr1.md
3
$ git diff | grep "^+" | grep -icE "claude-|opus|sonnet|fable|haiku|<email pattern>"
0
```

The three quotes the edits stranded (`fj1_hdr_addendum_m_from_shapes`,
`fj1_add_at5_runs`, `fj1_kit_at53_runs`) were fixed in their rows, not
allowlisted. The last grep ran on the uncommitted diff, before the
commits. An earlier run of it matched one line, the owner's quote in
the FOLLOWUPS "Why deferred" line, which named a model family. That
line was reworded, and the run shown above came after.

## Choices the owner might read differently

- **C-1 "every other seat".** Read as every seat the sheet's main list
  does not already give. Alice's sheet lists @3 in the main list and @1
  and @2 under the heading. The fix's phrase "A kit whose role name no
  card given to the run's kits held before is not known to `mr`" was
  reworded for grammar as "Whether a kit held this set's cards before
  the run is not known to `mr` (…)", with the same meaning.
- **I-5 scope.** Applied to `verify`, `member` and `address`, the verbs
  the fix names. `export` keeps §7's rule that a run of several cards
  needs every value prefixed.
- **I-1, AT4's `--seeds "KIT_SEEDS"`.** Printed always, as the fix
  gives it. A helper's kit, which holds no seed, never receives AT4,
  since `create` prints it to the creator.
- **I-11, room successor with a positional template.** That refusal sits
  in step 7 before "room successor without `--shapes`". So R's command
  without `--shapes` and with a template gets the template text, not
  the missing-`--shapes` text.
- **The warning's placement.** It prints at the end of step 9. A run
  that step 10 later refuses has already printed it.
- **I-7 row.** `create --addendum-to UK` is given `--keys @0=` although
  UK's Pubkeys TLV keys @0, following "takes a key for every seat its
  shapes use". Whether a keyed seat may be left out of `--keys` on an
  addendum is not decided by r1 and is not touched.
- **Fixture risks the build may meet (from M-7, not folded).**
  - `fj1_hot_carry_over_kept_hot_key` replaces D while `bob=heir:D`
    stays. So AT4's hot case uses HN1, the successor of
    `fj1_hot_at80_flags_run`, instead.
  - X2, in `fj1_hot_at85_compromised_forms`, relies on §5c's search
    giving index 3 above `--retire-child B/24/2`, and the fixture
    asserts it.
