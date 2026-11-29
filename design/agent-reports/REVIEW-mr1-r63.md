# REVIEW-mr1-r63 — adversarial review of the E46 fold (uncommitted)

Scope: `git diff` of `design/SPEC_refugium_mr1.md` (E46, M12 `export`),
`design/agent-reports/FOLD-e46.md`, erratum E46 (scratchpad
`errata.md` from line 2356), build `origin/claude/project-thread-o0042a`
at `2f793a1` (`crates/mr-codec/src/seating.rs` `stray_fills`,
`crates/mr-cli/src/export.rs`, `crates/mr-codec/src/export.rs`, the
M12 tests, `design/agent-reports/whole-diff-mr-M12-r2.md` and `-r4.md`).

**Counts: 0 Critical, 1 Important, 5 Minor, 5 Nit.**

Checked and found right: the two pre-agreed defaults (narrow discovery
skip; stray seed only as a whole fill, plus the TLV-fingerprint
extension) match the erratum and `stray_fills` (seats grouped by an
identical seat set, factor `1 + strays.len()`, undecided and
Pubkeys-TLV seats excluded); the §7 count sentence composes with the
existing n!/(n − k)! and K! text; the `--next` k ≥ 0 erratum and the
hit command match the §7 grammar (`<L>/<12|24>/<i>:<p>:<n>`) and the
build (`m12_export_discovery_not_in_history` runs `--history --next
0:A/12/3:84:0` and gets one import of 2 descriptors); the heir file,
repeated `--next`, member/entry targets, k bound, h-form, `--card`,
`--child`, batches all match the build; no reading contradicts an owner
ruling (Q8's §9 text is "`mr export --heir-file` … prints a privacy
warning on every run", whose subject is the flagged command, so the
"every run given `--heir-file`" reading is supported; Q25, Q27, Q32,
C1, I1, E28 §1, "Require a flag", E32, "keep the flag" are untouched).
Every test name in the status entry exists exactly once on the build
ref. All 14 '-' lines are intentional (each is rewritten, no reflow
loss); no added line exceeds 80 columns (the one 81-column line is a
removed pre-existing line).

## Critical

None.

## Important

### I-1: the new seed-in-group candidate fills the group's other seats by a coin flip, so it misses the wallet it is written to find

§5c (new paragraph) and §7 (count), status (c), Build impact (6):
"the seed fills every seat of the group it could fill, and the group's
other seats take the plates left by the canonical order (§4 step (3)).
The group's factor is its plate seatings plus those seeds … so a wallet
whose plates at that path are all wrong but whose seed is given is
still emitted".

Three defects:

1. **Ill-defined.** §4 step (3) seats "the remaining keys that satisfy
   the remaining slots … lowest key to the lowest `@i`" and then *fails*
   unless "every key is used once". Once the seed takes m of the
   group's k seats, the group still has its g ≥ k plates for k − m
   seats: surplus plates, the very case step (3) fails on. "The plates
   left by the canonical order" can only mean "the lowest keys", which
   is an arbitrary byte-order pick, not a rule.
2. **It misses the wallet in the build's own vector.** The m-r4-1 card
   (`whole-diff-mr-M12-r4.md`): MULTI, letters A, B, A; seat 0 on its
   own path, seats 1 and 2 sharing a path; plates: a wrong plate at
   seat 0, B's real plate b1 and a foreign c2 at the shared path; seed
   A; `--try-seatings`. Seed A takes @2; the one remaining seat @1 gets
   the lower of b1 and c2. The wallet (A@0, b1@1, A@2) is emitted only
   when b1 < c2 bytewise: half the time. Build impact (6)'s vector "the
   wallet emitted" then passes or fails with the key bytes.
3. **The claimed guarantee is false in general.** "A wallet whose
   plates at that path are all wrong but whose seed is given" is
   emitted only when the seed fills every wrong seat of the group; any
   other group seat still takes a plate, which by hypothesis is wrong.
   And a group plate equal to the key the seed derives at its seat (a
   right plate) stays in the pool, so step (3) can seat the same key a
   second time: a duplicate key, which BIP 388 refuses (§4).

The fix is the brief's alternative: the seed's candidate fixes only
its own seats, and the group's remaining seats take **every** seating
of the group's remaining plates. The count stays small (the group is
already under K!), and it covers the residual m-r4-1 describes.

**Proposed wording**, §5c, replacing from "as one extra labelled
candidate seating per such seed per group:" to "the ordinary seating
still gives such a seat to no seed (above).":

> in that group: the seed fills every seat of the group it could fill,
> a plate of the group whose key equals one the seed derives there is
> dropped from the group, and the group's remaining seats take every
> seating of its remaining plates (§7's g!/(g − k)!, g and k counting
> the plates and seats left; one seating when no seat is left), each a
> labelled candidate seating. The group's factor is its plate seatings
> plus, for each such seed, the seatings of the plates it leaves,
> seatings that give the same scripts counting once (§7), under the
> same K! bound. So a wallet whose seed is given is still emitted when
> the plates at that path miss the seed's seats, provided the group's
> other seats' keys are among its plates (vector: the card of letters
> A, B, A, seats 1 and 2 on one path, a wrong plate at seat 0, B's
> plate and a foreign plate at the shared path, seed A: 2 × (2 + 2) =
> 8 seatings, the wallet among them). The ordinary seating still gives
> such a seat to no seed (above).

§7, replacing "(§5c: the group's factor is its plate seatings plus
those seeds, *default*, E46)" with:

> (§5c: the group's factor is its plate seatings plus, for each such
> seed, the seatings of the plates it leaves at the group's other
> seats, *default*, E46)

Status entry (c): replace "one extra labelled candidate seating per
such seed per group (the group's other seats taking the plates left by
the canonical order), its factor being the group's plate seatings plus
those seeds under the same K! bound" with "the seed filling its seats
of the group and the group's other seats taking every seating of the
plates left (a plate the seed derives dropped), its factor being the
group's plate seatings plus those, under the same K! bound".
Build impact (6): after "adds a vector" add "(… the wallet emitted
among 8 seatings)" and replace "adds each such seed as one labelled
seating per group" with "adds each such seed's seatings of the
group's remaining plates".

(If the spec thread prefers one seating per seed, the only coherent
form is to offer the seed only when it fills every seat of the group
it would otherwise leave to plates, and then the "all wrong plates"
sentence must be narrowed to "the seed's seats' plates wrong and the
group's other seats all the seed's"; I do not recommend it.)

## Minor

### m-1: §5c says the whole fills "add 1 + that number of seatings", and "one set of such seeds" is undefined

§5c: "and the seats one set of such seeds would fill add 1 + that
number of seatings." It is a factor, not an addend (§7 says "give one
factor of 1 + that number of seeds"), and "one set" is the build's
grouping by identical seat set (`stray_fills`: `groups.iter_mut().find(|g|
g.0 == seats)`): strays of different letters are different groups
whose factors multiply. Proposed §5c wording:

> Seeds whose whole fills cover the same seats (without a Fingerprints
> TLV, the stray seeds of one letter) give those seats one factor of 1
> + their number; the factors of different such seat sets multiply.

and in §7 replace "so the seats one set of such seeds would fill give
one factor of 1 + that number of seeds" with "so seeds whose whole
fills cover the same seats give one factor of 1 + their number".

### m-2: the vector "4 plated seats and 2 such seeds, 3 seatings, not 81" is wrong as the build runs it

`m12_export_stray_seed_whole_fill_count` uses letters A, B, C, A with
two strays of letter A: two seats of their letter, so the per-seat
reading gave 3² = 9, not 81 (r2's 81 is (1 + 2)⁴ for a letter on four
plated seats, `whole-diff-mr-M12-r2.md` m-r2-5). Proposed §7 text:

> vector: a card of letters A, B, C, A, plates at all four seats and
> two seeds of letter A that disagree with them, 3 seatings (not the
> 9 a per-seat reading gives)

(Status entry (b) does not quote the vector; the fold report does and
should follow.)

### m-3: `--history` "leaves them out" is unqualified, yet the hit command relies on a target bringing a discovery account back, with its Core rescan

§7: "except that **`--history` leaves them out** (r26 M4)" and the
`--next` paragraph: "emits window k in the run's mode (quick: main and
probe calls; `--history`: the address-index window)". The hit command
`--history --next 0:<letter>/<len>/<i>:<p>:0` works only because (build
`export.rs:477-482`) a target keeps discovery accounts in `--history`,
and `history_calls` prints the Core import at k = 0. Proposed:
discovery paragraph, "except that **`--history` leaves them out**
unless a `--next` target names one (r26 M4; *default*, E46)"; `--next`
paragraph, "`--history`: the address-index window, and at k = 0 also
the Core rescan of the targeted descriptors".

### m-4: the new group candidate multiplies with a stray's whole-fill factor into the mixed fills §5c calls impossible

Under I-1's card the stray factor (plate at @0, or A's whole fill of
@0) multiplies with the group factor, so seatings with A at @2 and the
disagreeing plate at @0 are counted and scanned, though §5c says "one
seed fills every seat of its letter … so a mixed fill cannot be the
wallet". Overscan only, not a miss; say so rather than leave the two
paragraphs at odds. Add after the group paragraph's factor sentence:

> The factors multiply as every factor does, so a seed's seating in a
> group also meets the rule's fill of that seed's other seats; those
> seatings cannot be the wallet but are scanned and counted.

Also state the merged case: "never a derived child" leaves open a
given seed merged with a derived child (§5c: "a seed identical to the
derived child is that child"), e.g. a `hot` kit's child ms1 at a hot
seat in a group. Proposed: "(never a derived child; a given seed
merged with one counts as given)", or the reverse, with the reason.

### m-5: "every seating counted is emitted … a seating that leaves a seat missing emits nothing"

§7's new sentence contradicts itself. Proposed: "every seating counted
is enumerated and labelled, the rule's own among them, and one that
leaves a seat missing emits no descriptor, which the count line says
(*default*, E46)".

## Nit

- **n-1** §7 heir file: `"Every run" prints the privacy line means
  every run given --heir-file (on stderr)` glosses a quoted phrase.
  Edit the original sentence instead: "Every run given `--heir-file`
  prints on stderr, once the file is written, "privacy: …"" and drop the
  gloss (the build prints it after a successful write).
- **n-2** §5c: "So no seed fills a seat an undecided plate group holds
  (§4) in the ordinary seating" — "ordinary seating" is used nowhere
  else. Proposed: "in the rule's seating or any candidate seating".
- **n-3** Status, Build impact (9): "`export.rs` `h_form`" is
  `crates/mr-codec/src/export.rs`, not `mr-cli`'s; write
  "(`mr-codec` `export.rs` `h_form`…".
- **n-4** §7 count: "that seed's whole fill of its letter's seats"
  omits §5c's Fingerprints-TLV case; add "(with a Fingerprints TLV, of
  its fingerprint's)".
- **n-5** §7 `--next`: the bound is stated for quick windows; the
  build (`MAX_WINDOW`, `mr-codec/src/export.rs:42`) applies it under
  `--history` too, whose windows of 20 then stop at index 42,949,659.
  Add "the same bound applies under `--history`".
