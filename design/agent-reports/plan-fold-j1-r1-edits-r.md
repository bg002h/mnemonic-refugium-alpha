r1-edits-r: 1C/2I/7M/6N

# J1 build plan, review r1, slice `edits-r` (§8.3, plan L11695-14353)

Reviewer: Opus, high effort. Read-only on `plan/fold-j1` @ `9b9763c3`.
Scope: edits R1-R11 (fixtures, test-file headers), R21-R25 and R31-R57
(TRACE), R41-R44 (`chain_text.rs` texts). The one C is outside the slice
(step H), reported in one line at the end, as the brief asks.

## What I ran (scratch worktree `scratch-j1-r1-edits-r` off `9b9763c3`, removed)

- Step 1.1-1.3 applied as printed: L 1, the Header script `total 20`, D 31,
  R 43, E 8, U 1, each "OK". FJ1 rows by kind after the edits: A 25, D 11,
  F 12, O 73, P 65, V 2, W 5 = 193, which matches step 1.6's `add` list.
- Text check: every literal fragment (20+ characters) of R41-R44's format
  strings searched in the spec at `9b9763c3` (whitespace and `\"`
  normalised). Every fragment is in the spec, except the plan-owned texts
  (Q4, Q5, Q8, Q17) and AT53's deliberately quoted `--seeds "THEIR_SEEDS"`
  (Q13 / K-D1; spec §7 L26137-26147 requires the quoting).
- Fixture probes (an ad-hoc test using `fj1_common`, deleted afterwards):
  - N's set id is `90ecb16b70a1bf19` and its digest `f79525197a3787c2`, as
    R1 states; N is 2 strings.
  - NP, X, N1P, HN, HNE, HS, HSP and X2 all exit 0. HSP is 1 string.
  - Child letters: X0 (B/24/0) is J, X1 (B/24/1) is F, B/24/3 is J, B/24/4
    is G. Y0 (E/24/0) is G, and E/24/1 is P.
  - N's kits give seat-check values for the other seats only: alice @1/@2,
    bob @0/@2, carol @0/@1. Each value is the same in every kit.
- First-card legs of R37, R38, R56 and R57, measured at base:
  - NT `create` prints "horizon: 20 years: … covers epochs 0 … 23 (".
  - `export NT` prints "epochs 0 … 23 (the default scan: …)" (one line per
    card).
  - `address NT --epoch 23` exits 0. `--epoch 24` exits 1 with exactly
    "mr: epoch 24 is beyond the heir's default scan: e_hi = 23 at the tip
    less 180 days (horizon 20 years)".
  - `current NT --lead 30y` prints "shape 0: slot 0: epoch 23" and "shape 0:
    lead 20.6 years: the most the heir's default scan covers".
  - N with `--horizon 20` exits 1 with R38's line. `mr decode NT` prints
    "horizon: 20 years".
  - With `--horizon 25`, NT's line reads "0 … 29 (".
  - First-card analogues: Δ 26280 with horizon 20 gives export "0 … 46",
    and `address --epoch 45` exits 0. `--epoch 46` exits 1 with "e_hi = 45
    … (horizon 20 years)" plus the `export`-scans-46 line. Δ 52560 with no
    horizon gives export "0 … 12", `--epoch 12` exits 0, and `--epoch 13`
    exits 1 with "e_hi = 12 … (horizon 10 years)".
  - NT at horizon 31 with `--lead 30y` gives "slot 0: epoch 34" (R57's
    uncapped value). NT at `--epoch 45 --beyond-horizon` exits 0 with only
    the horizon warning, so no other guard fires at 45.
  - So R56 and R57 derive their numbers correctly from first cards.

## Critical / Important

### I-1 [fold-Q1-15, eba86fb9; Opus high]: following AT80's H-K half on the no-free-letter chain cannot work (Q6 = B rests on a false premise)

- **Where:** edit R52, plan L13061-13071 (row
  `fj1_hot_at80_seatless_no_free_letter`); step H item 5, L4474-4483; Q6
  rationale, L452: "the H-K half of AT80 stays true".
- **Failure:** on the 16-letter chain over HS, R52's run prints AT80's
  seatless form. Its first sentence says: "If only the hot device was
  taken, give `--hot-child E:24`, with seed E in `--seeds`, …". The second
  line says only the *new parent* has no letter.
  - Spec §5d L20774-20775: "The hot seat takes the new child's own letter
    on the successor's seat map, and the child search counts every letter
    any card given to the run names as taken."
  - On that chain all 16 letters are named (HS names B, D, E and G; the
    addenda name the other 12). So no child of E at any index can take a
    letter, and the H-K remedy, followed literally, is refused by the child
    search (today's `ReservedChildNoFreeLetter`, whose text speaks of
    "index 16 on").
  - AT80 prints a remedy that cannot run, and the second line wrongly
    suggests the old parent's route is open. The row only pins the text, so
    nothing catches it. Under the plan's own "as today" search (see the C
    below) the run would instead reuse letter G, which is worse.
- **Likelihood:** the run fails closed, but a printed remedy fails as
  printed, so the grade stays I.
- **Fix:** stop and ask Brian to re-decide Q6 with this fact. Recommended:
  Q6 = C. When no letter is fresh, `--replace @<h>` on a seatless hot parent
  refuses with AT17's first sentence alone, in place of AT80, with `<what>`
  "the hot seat's new child". R52's expected text becomes:
  > `… --replace @2 --keys @0=B0r0 @1=D1r0`, roles as that row's): exit 1,
  > stderr exactly "mr: no letter is free for the hot seat's new child: a
  > set has 16 letters (A to P), and the cards of this set's chain have used
  > A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats
  > included; a used letter stays used while its plates are kept."
  - `NoLetterFor` gains `HotChild` ("the hot seat's new child").
  - Step H item 5's seatless branch returns it when no letter is fresh.
  - `at80_seatless`'s doc drops the AT17 alternative.
  - If Brian keeps B, the H-K half must be dropped from that form, because
    it is false there.

### I-2 [fold-Q1-15, eba86fb9; Opus high]: Q14's new `--sibling` sentence is never run in the one case it exists for

- **Where:** edit R50, plan L13037-13047 (row
  `fj1_hot_at85_compromised_forms`, part (ii)).
- **Failure:** Q14 added "and give every card of another set that holds a
  child of B as `--sibling`: the new child must sit above that set's
  children too". It was graded Important because it does not fail closed
  (§3.3 L576: a new hot child can silently land at an index another set
  uses).
  - The only fixture with another set holding a child of B is X2 (B/24/3),
    in R50's (ii). There the row pins AT85's below-form text and stops.
  - The parts that do run the remedy ((i), `fj1_hot_at85_then_runs`,
    `fj1_hot_at85_child_below_a_retired_child`) have no other set, so the
    new sentence is a no-op in each of them.
  - The guarantee this fold added is untested: "run what you print" (RULES)
    is not met for it.
- **Fix:** append to R50's replacement, after "… given with
  `--compromised`: … that set's children too"":
  > ; run as it says (`--replace @2` added, `--sibling X2` and
  > `--compromised <idX2>` kept), stdin the device name: exit 0, and the
  > decoded card's hot entry is B/24/4 (above X2's B/24/3; its letter G is
  > free)
  - Measured: B/24/4's letter is G. The run's named letters are B, D, J, K
    and L, so G is free.
  - Add the same leg to step H's row table for this row.

## Minor

- **M-1 [author e35a06a9]:** `printed_command` (L12495-12499) takes the
  *first* backticked text on a line. On AT4's line that is `mr verify
  --digest <d>`, not the `mr address …` that `fj1_add_at4_runs` and
  `fj1_add_at4_chunked_card_runs` run. Add an index parameter, or a doc line
  saying AT4's command is the second backticked text. (A wrong pick fails
  loudly, so this is Minor.)
- **M-2 [fold-Q1-15]:** `remint_letter_seats` (L14338-14351) prints
  "`--word1 @<i>=`" in a kit note. Spec §7 L26137-26140 says a printed
  placeholder is CAPITALS, "never `<…>`, which is a redirection". Print
  "`--word1 @3=WORD1`" for one seat, and "`--word1 @I=WORD1`, I each seat"
  for several. It fails closed: a shell error, on the re-mint of a lost
  later card.
- **M-3 [author e35a06a9 / pre-existing spec]:** R23 (L12817-12825) says
  "run as it says", but changes `--role carol=cosigner:F` to `H`, which
  AT6's text does not say.
  - Followed literally, AT6's remedy is refused by the role check ("role
    carol lists seed F, which no seat of this card uses …"). That refusal
    names the fix, so the run fails closed.
  - Say "run as it says, then as the role refusal says" in the row, or
    accept it as a two-step.
- **M-4 [author / pre-existing spec AT81]:** on a predecessor without
  fingerprints (HSP), AT81 offers H-R's seed route and record route. Both
  are refused (Q8's and Q17's texts), and each names `--replace @2`, so it
  is a two-step that fails closed. The conditions are a `--no-fingerprints`
  hot predecessor, and a room successor given no `--hot-child`.
- **M-5 [author e35a06a9]:** X2 (L12517-12539) is not "made exactly as TRACE
  writes" it (§8.3 L11697).
  - It drops X's `--hot-cold-seed`, `bob=heir:L` and `carol=cosigner:M`,
    and uses `alice=creator:K,L,B`.
  - TRACE's literal X2 would fail: M fills no seat.
  - Either correct R49/R50's (ii) wording to the fixture's roles, or say
    there that the fixture's roles are used.
- **M-6 [author]:** R36 needs `<n0>`, `<n1>` and `<n2>`, but §4.1's
  `<card>.seat_check_args("<kit>")` gives only one kit's values, and no N
  kit holds all three (measured: alice @1/@2, bob @0/@2). State that each
  `<n_i>` comes from any N kit that prints seat @i's value. The values are
  equal in every kit (measured). The same applies to R35's `<a0>` and
  `<a3>`, and to R39's `<s0>` … `<s2>`.
- **M-7 [author]:** R32's Z-plate needs `<Z>`, the template id of
  `wsh(pk(@0))`, but `fj1_common` has no helper for it. Name its source,
  for example N1P's printed (0, 0) stub, since N1P is that template and
  keyless.

## Nit

- **N-1:** R22 defines NP but leaves "A's command on N0", "S's command on
  N0" and "N0's" in the row. This is the r4 fix as written, and step S's
  table says to read them as NP.
- **N-2:** R25's list "`--accept-stub*`; `--supersedes`, removed until fold
  J, slice J1 defined it (§5d), `--hot-on-lower`, `--no-retired-child`"
  reads as if the last two were part of the `--supersedes` clause.
- **N-3:** TRACE's `record_at(seed L, seat i, round r, testnet)` takes four
  arguments. R1's `record_at(seed, seat, round)` takes three, yet its
  names are declared binding.
- **N-4:** R42's AT84 and AT85 docs cite "spec L20893-20915" with Q14's
  text. At `53113fef` (the line base R41 and R42 declare) those lines have
  the pre-Q14 text; at `9b9763c3` the text is at about L20924-20950.
- **N-5:** R56 defines `<dAE>` and `<dA>` and uses neither.
- **N-6:** `hot_children`'s collision list is TRACE's (B, C, D, E, F, G, H,
  J, K at their seats). It omits H at seat 0, L, M, B′ and F′. A collision
  is impossible in practice.

## Run what you print (check 4)

- **Rows in the slice that run the printed remedy:**
  - R23: AT6, in `create`; it adds a role change (M-3).
  - R39: AT6's hand-out form.
  - R47 and R48: AT85's `--replace @2`.
  - R50 (i).
  - R51: each AT84 remedy.
  - R53: Q8's and Q17's remedies, both measured as derivable. E/24/1 has
    letter P, which is free, and `floors_by` counts an unconfirmed
    `owner_own` card as history, so the `--replace @2` run plans E/24/1.
  - R54: Q5's remedy.
  - R37, R38 and R57: the guard texts, where the run is the refusal.
- **Rows that pin text only:**
  - R50 (ii): I-2.
  - R52: I-1.
  - R31: "ask the sender", which has no command.
  - R33: the stub-check refusal.
  - R38's first-card `--horizon` refusal, which has no remedy.

## Deferred minors whose text is in this slice

- **r1 M-2** (AT80 seatless with no fresh letter): decided by Q6 = B in
  R52. Re-graded **Important** (I-1).
- **r2 M-7** (AT85's `--sibling` sentence): decided by Q14 in R47-R51. The
  text matches spec L20924-20950. Its remedy has no run in the case it
  covers (I-2).
- **r6 M-1** (AT53's pointer): closed by D1. R44's text matches the spec.

## Outside the slice (Critical, one line)

- **C-1 [author e35a06a9, step H]:** H5's `NewChild` row (L4521)
  plans the new hot child with `hotrun::plan(..)` "as today", whose
  `taken` is only the new card's other seats and bundle entries. It does not
  apply spec L20775-20776's "the child search counts every letter any card
  given to the run names as taken". So, for example, HN's carry-over
  `--replace @2 --hot-child B:24 --seeds "<B words>" --retire-child B/24/1
  --retire-child B/24/2` mints B/24/3 with letter J. That is X0's letter,
  still on HN, so the letter is reused within the chain (measured: B/24/0
  and B/24/3 are both J). The spec's card takes the next index whose letter
  is free, so this is a wrong card with no refusal, and about 1 in 16
  ordinary hot replacements meets it. Add every letter named by the chain
  cards and `--sibling` cards to the successor's search `taken`, with a row.

1 / 2 / 7 / 6
