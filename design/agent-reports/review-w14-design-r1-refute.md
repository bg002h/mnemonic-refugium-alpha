r1 refute: upheld 2C/16I; downgraded 1; refuted 0; duplicates 12

# W-14 design r4, review r1: refute pass

Reviewer: Opus, read-only (this file is the only write, uncommitted). Design
`design/DESIGN_w14_refugium_roles_seeds.md` at 89b52fd7 (draft r4). Lens reports:
`review-w14-design-r1-{wire,journey,create-advice,trust}.md`. Rulings: RF from "Rulings on
Fable's 9 decisions" to the end; MD11/MD19 option texts from the r1 design (8ad7d480).
Master spec, code and TRACE at 6b210222 (= this branch). GUI spec refugium-wallet f081c7b.
`mr` = `/scratch/code/shibboleth/w14-regtest-probe/target/debug/mr`.

Runs and reads made for this pass:
- `mrc.sh '<owner-heir>' --delta-blocks 52560 --role bob=cosigner:A` (bob is already
  `heir:H`): "mr: two `--role` values for bob: one per participant" (J3, A11).
- `mr lost-or-stolen <j1 strings> root @1=root --root-letters B,D --network testnet
  --height 2800000 --time 1793000000`: "mr: `@1=root` is not an item: …", exit 2 (A7).
- `kits.rs:2415-2422`: every non-hot seat must be listed by a role or `SeatUnlisted`
  (J6, 6.9): an addendum re-lists every carried heir.
- `root_fixtures/mod.rs:584-603`: j3 = `alice=creator:B,C,D,E,F,G,H`, one root, shape
  `multi(2,@0,@1,@2)` over B, C, E; j3b = the same from FX3 {B,C,D,G,H} and FX4 {E,F}
  (T4, W2). The design has no j3/j3b or G8 fixture row (`grep -n "j3\b\|G8"`).
- `app/create.rs:3237-3265`: `create` runs `same_seed_guard` per shape on every run, so a
  successor re-checks the shapes it carries (T7).
- GUI spec f081c7b L1396-1398: "no request this round sets a field that makes mr prompt
  (`root`, …)"; design §7.3 S1-S6 has no `create` call (J1, A2, W3).
- spec L12731-12736: a flag value "between backticks … which the user types in the typed
  numbering" (A4).
- spec L24066-24068: "Do not give it to `--root` (T10 refuses it)", outside §8.6's pages
  row (L24042-24063) (J8).
- spec L2866-2870: a `00000000` record is only warned about (Q38) (T5).
- `corpus_m4.rs:272-276`: the floor-flag vector `floor` has shape block 0 after the flag,
  a complete header (builder 2.11; the wire lens is right, the builder's "truncated" is
  the test's second assertion, `m4_header.rs:765-771`).
- r1 option texts: MD11 (a) "Seats whose letter the plate names, plus letters a creator
  lists with no `--seeds` seed" (no split across roots); MD19 (a) "every seat declared
  grown from a root not given shares one regrower … (more refusals, never fewer)", (b)
  "one regrower per root" not chosen.

## 1. Every C and I in the four reports

| Finding | Lens grade | Verdict | Final | Reason |
|---|---|---|---|---|
| W1 | I | DUPLICATE-OF A3 | I | Same defect (no index source for a run without the parent); W1's `--grown-index` text is carried in A3's fix. |
| W2 | I | UPHELD | I | MD11 (a)'s ruled text has no per-root split; §4.5 "Expected = a seat whose letter the plate names, or a letter a `creator` role lists that no `--seeds` seed has" makes E, F expected of root 1 on j3b (`alice=creator:B,…,H`, no `--seeds`), so T20c refuses master's own two-root journey; one unusual condition (two roots), and its level-2 case (K grown from alice's B) also refuses a valid set. |
| W3 | I | DUPLICATE-OF A2 | I | Same hole (the online mint never has the root, so declared root seats are never checked); W3's extras (S4 passphrase typed once, `in/<seed>.passphrase` "one line"; a later `--grown @i=root` letter in no value) go into A2's fix. |
| W4 | I | DUPLICATE-OF T2 | I | The root-value half of T2. Not Minor: `lost-or-stolen root --root-letters 2:E,F` gives a wrong `T_c` (keeps root 1's seats), not a refusal. |
| J1 | I | DUPLICATE-OF A2 | I | Same as A2 (rootless Guided first card: no T8, rehearsal, index or later-card line). |
| J2 | I | DUPLICATE-OF T4 | I | Same as T4 (Guided creator seats in one quorum, all from the root, meet G8). |
| J3 | I | UPHELD | I | Run: "two `--role` values for bob: one per participant"; §2.1 "A person may hold several roles" and §7.2 row 1 "several per person" have no `mr` form; `eve=heir:G,K` hits the every-seat refusal; two names split the per-person table (RF L96). |
| J4 | I | DUPLICATE-OF A3 | I | Same defect; J4's no-flag alternative is listed in A3's fix. |
| J5 | I | UPHELD | I | "Replacing a seat" gives "the same `--root-letters` and `--grown` sentence" ("`--grown` with each value of its grown-from line"), so the replaced seat's value names the new ordinary seed; G2 accepts it unchecked and G20 only warns; the grown-from line then records a false parent (wrong data, not a refusal). |
| J6 | I | DUPLICATE-OF builder 6.9 | I | 6.9's defect; `kits.rs:2415-2422` confirms it is every addendum, not a fixture choice. Graded in §2. |
| J7 | I | UPHELD | I | §6.6 "deposits keep going to the pinned epoch", but the pin is Advanced only (§6.5, §7.2 row 4) and nothing says which epoch a Guided Receive gives a FIXED gift or a series; the default first receivable epoch puts prefunded birthdays 2-5 in epoch 0 (D5 "one epoch per birthday" unmet); a wrong lock date, not a refusal. |
| J8 | I | DUPLICATE-OF T6 | I | Same mechanism (the own-root check matches a replaced root through retired cards); its spec-sentence fix (L24066-24068) goes into T6's fix. |
| A1 | C | UPHELD | C | §4.7 refuses `--no-plate` only when L is "not grown from a parent this run knows (found or `--grown`)", so a declaration alone admits it; with the passphrase typed once at S4 and no check of plate P before deposit, G15's only backup can be false and the seed is lost with its device: a wrong result with data loss, one typo after an Advanced choice. |
| A2 | I | UPHELD | I | §2.4 "each is checked wherever its parent is given" checks nothing in the GUI (GUI L1396-1398: no request sets `root`; §7.3 has no `create`); §2.4 L422 assumes "a first card" has the parent; T8, the rehearsal line, the index and later-card lines are root-run outputs. Wrong backup claims stay hidden; I, not C, because every Guided seed keeps its own engraved plate by default (§7.7 "engraved ms1 plate (H2)"). |
| A3 | I | UPHELD | I | C5 (RF L175) rules the full index line on every sitting's notes, but a run without the parent cannot compute "(index <i>, …)", the regrow line's "child at BIP-85 index <i>", the root number of a `--grown @i=root` seat, or a seat seed's child's date; §8.6 points "Recovery without mr" step 3 at the newest notes. Undecided, and the recovery text fails as printed. |
| A4 | I | UPHELD | I | Narrowed: spec L12731-12736 makes a backticked flag value typed numbering on a first card, while later-card flags are card seats; the first card's grown-from line prints `--grown @<i>=…` for later cards, so a template typed out of order records the wrong seat as grown (wrong closure, regrow line, `T_c`). The four bad-value cells (not on the card, letter A, own letter, cycle) are Minor residue, folded into the fix. |
| A5 | I | DUPLICATE-OF J5 | I | Same defect (a copied `--grown` value for a replaced seat); A5's minimal fix is option (a) of J5's fix. |
| A6 | I | DOWNGRADED | M | §2.4 L422 decides the parent: "Where the parent is given, detection decides". The leftover G2 line fails safe. The mask sub-case fails closed at T20c with a named remedy, and needs two unusual conditions: (1) the plate names K, and (2) K was grown from D against the plan. |
| A7 | I | UPHELD | I | Run: `… root @1=root …` exits 2, "`@1=root` is not an item". The grown-from line prints "B grown from root 1 (seat @0)", not a flag. `the-root-plate-is-stolen`'s "` --grown GROWN_FROM`, GROWN_FROM the `--grown` values" fails as printed at the urgent step, and §1's "in a form `create --grown` … take" is false. |
| A8 | I | UPHELD | I | §4.6: a run without the root tags each letter "'added <date>' when `--root-added` gives it, else 'named on the plate'", which is false data for an added letter. None of the later-card line, "Later cards", G24 or the page sentences names `--root-added`. So "Later cards" fails as printed at G25 on the next own-root run, and G25's pointer leads to the mis-tagged line. |
| A9 | I | DUPLICATE-OF T2 | I | The printed-text half of T2: the later-card line, "Later cards" and G24 omit `--grown`, so following them narrows the closure and `T_c` (wrong `T_c` after a theft). |
| A10 | I | DUPLICATE-OF T2 | I | Same as W4. |
| A11 | I | DUPLICATE-OF J3 | I | Same defect, same run. |
| A12 | I | UPHELD | I | §6.5 `create … --pin-epoch <e>` is one value, while §7.2 row 4 pins "per refuge" on a card of up to 8 shapes. Which shape's member line names e is undecided, and a wrong member line sends CLI deposits to a lock years off. CHOSEN-1 (L207) accepted the name and texts, not the arity. The `current --lead`, past-e_hi and past-deadline cells are M residue. |
| T1 | C | UPHELD | C | §4.9 adds a seat "grown from the seed of a seat already in `T_c` (by its letter)", and §5.5's closure takes "every seat grown from a root-made seat". After a non-theft successor replaces D's seat and keeps K (MD23 (c) allows it; G26 takes D from the retired card), K is in neither. The successor keeps a seat the root's thief regrows, against the threat-table row "every seat grown from a root-made seed": an unmet guarantee and funds at risk. |
| T2 | I | UPHELD | I | §2.4 "An unchecked declaration can only widen a closure" is false: an omitted or mistyped `--grown`, or an omitted root value, narrows the closure and `T_c` with no refusal. The newest card's notes are the only source (§4.6, AT34), so the loss is permanent; master's O31 source (the first card's notes) was never rewritten. A wrong result, so not Minor. |
| T3 | I | UPHELD | I | §2.4 step 4 assigns a regrower only to "every grown seat", §8.2 makes it `Option<Regrower>`, and §2.5 compares "(both known)". So an independent parent and its child fall back to fingerprints and pass. That contradicts §2.5's own "A parent seat and its child … are one signer" (D4, "Grown ⇒ same signer"), and the run accepts rather than refuses. |
| T4 | I | UPHELD | I | MD7 (a) (L196) grows every Guided creator seat from the root, D4 makes them one signer, and the GUI refuses in Guided always. A creator with two keys in one quorum (RF L104's 2-of-3) is therefore refused by the Guided plan itself. j3/j3b (`multi(2,@0,@1,@2)` over root children) also become G8 refusals with no §8.8 row. That is a typical plan, not two unusual conditions. |
| T5 | I | UPHELD | I | §2.4 step 2 "every one of the seat's known key facts matches g" holds vacuously for a seat whose only fact is `00000000` (warned, not refused: spec L2866-2870). The run prints a false G1 and a false regrow line ("plate root 1 … regrow it"), which is wrong output, not a refusal. L1356's "Every seat … has a fingerprint (G9, T12)" does not cover `00000000`. |
| T6 | I | UPHELD | I | §4.8 "An old root is given again only in the own-root form", and its match counts "a seat of a chain card given", retired cards included. So a replaced or stolen root grows a new seed after AT87c's "give the retired card" pointer. The spec's "T10 refuses it" (L24066-24068) becomes false, and builder 6.11's two "root 1" lines lead the holder there. |
| T7 | I | UPHELD | I | With both roots given, the first card has regrowers root 1 and root 2. A later card has one: MD19 (a) as worded, and §2.4 step 4 has no per-root rule for `--root-letters <n>:` seats. `create` re-runs `same_seed_guard` per shape (`create.rs:3244`), so AT47's printed successor command fails as printed (G8). MD19 (a) ruled the shared regrower, not the first card/later card split, so the owner decides the fix. |

Counts: UPHELD 2 C + 16 I (W2, J3, J5, J7, A2, A3, A4, A7, A8, A12, T2, T3, T4, T5,
T6, T7); DOWNGRADED 1 (A6 → M); REFUTED 0; DUPLICATE 12 (W1, W3, W4, J1, J2, J4, J6,
J8, A5, A9, A10, A11). No finding is secret-handling only. Each upheld finding is a
wrong result, a printed command that fails as printed, or an undecided point a Sonnet
implementer must stop on. Every attempted likelihood-test downgrade failed because a
printed command fails or the output is wrong; A6's is the exception.

## 2. Known open items: one final grade each

| Item | wire / journey / create-advice / trust | Final | Reason |
|---|---|---|---|
| builder 2.6 | N / N / N / — | N | A Bases sentence names §6.6 for runs that sit in §5.2. |
| builder 2.10 | — / M / M / — | M | The role list in `--role` help and in "needs a --role per participant" is not updated. Every path fails closed; this is a site list. |
| builder 2.11 | N / M / M / — | N | The design's claim holds: `corpus_m4.rs:272-276` writes shape block 0 after the flag, so the vector is a complete header. The rest is unlisted doc-comment and generator sites, which compile and test find. |
| builder 2.12 | I / I / I / — | I | Merged with 6.10: on a later card a free letter's words exist only in a no-card run, and the heading at spec L20032-20043 / L29234-29241 says never to use them. No text names the check that does apply. |
| builder 5.2 | — / N / N / — | N | Pending marks only. |
| builder 6.5 | W4 (I) / M / A10 (I) / I | I | Folded into T2. The journey lens's M rests on "fails closed", but a later `lost-or-stolen root` with the narrowed values keeps root 1's seats, which is a wrong result. |
| builder 6.7 | M / M / I / — | I | The likelihood test fails at condition (2): step 3's printed `mr child --network NET --letters LETTERS` exits 2 for a `none` root, and the design claims "It runs for any plate, a `--letters none` root's included". The fix is trivial. |
| builder 6.8 | I / I / I / — | I | Under MD39 (a) the line uses MR1_CARD alone, and a root seat the addendum's shapes do not use has no fingerprint there. The line exits 1 every year (builder probe), and its own text then says "deposit nothing more". |
| builder 6.9 | I / I (J6) / I / — | I | The regrow line and G15 for a seed an addendum re-lists (`kits.rs:2415-2422`, every addendum) exit 1 as printed. `--card` needs `--check` (`child.rs:53`). |
| builder 6.10 | I / I / I / — | I | Merged with 2.12: `making-a-lettered-seed`'s grown route with MR1_CARD prints no words for a free letter, exit 1. |
| builder 6.11 | I / I / I / I | I | Folded into T6: a new-root successor prints two "root 1" lines, and either copy rule fails or leads to a replaced root. |
| §9 MD38 | I (open) / M / M / M | M | Pending a ruling. Items 1 and 2 fail closed under (a) and (b). Item 3 (ii)'s stated reason is too strong (trust lens): a wrong plate typed for a `none` root is typed again at AT28 and passes. Correct the reason sentence; rec (a) stands. |
| §9 MD39 | I / I / I / — | I | Rec (a) as written prints 6.8's failing command. Adopt (a) with AT28's `<new card strings> <chain cards>` in the line. (b) leaves root seats grown on an addendum with no yearly check. |

## 3. Surviving C and I, deduplicated, with fix text

Each fix is the lens text named, adjusted where the clusters meet. **Must-decide** marks a
point where the owner chooses (the fix offers options and a recommendation).

### C1 = T1 (C): a grown seed whose parent's seat was replaced escapes the closure and `T_c`
Fix (trust T1, as written):
1. §4.9 *The thief's keys*: replace "after today's seats, add every seat of `c` that a
   `--grown` value names as grown from the seed of a seat already in `T_c` (by its letter),
   or from `root` when `root` is named plain; then once more over the seats just added"
   with "after today's seats, add every seat of `c` whose seed a `--grown` value names as
   grown from a **compromised seed**. A compromised seed is: a seed a plain item names (by
   its letter, whether or not it fills a seat of `c`; a seed only a retired card carries is
   named by giving that card positionally); a root-made seed when `root` is named plain
   (any letter of `--root-letters`, retired or live); or `root` itself when `root` is named
   plain. Then repeat once with the seeds just added as parents (the second level, L192).
   `mr lost-or-stolen` reads each `--grown @<i>=<P>` by the letter of the positional card's
   seat @<i>, and on each card `c` the grown seed fills every seat of that letter."
2. §5.5 *Closure*: replace "plus every seat grown from a seed p lists, and every seat grown
   from one of those (…); plus, for a `creator` role, every root-made seat (…) and every
   seat grown from a root-made seat" with "plus every seat whose seed is grown, directly
   or through one grown seed, from a seed p lists; plus, for a `creator` role, every
   root-made seat (…) and every seat whose seed is grown, directly or through one grown
   seed, from a root-made seed; a parent is followed by its letter in the parent map
   whether or not it fills a seat of this card". After the table, add: for each parent
   letter that fills no seat of this card but grows a seat's seed, every kit's notes print
   "seed <K> (seat @<j>) is grown from seed <P>, which fills no seat of this card: whoever
   still holds a plate of <P> can regrow <K> and sign for seat @<j>".
3. §4.8 *Successor replacements*: a new warning (new id) on `--supersedes` when a replaced
   seat's seed is the parent (found or `--grown`) of a kept seat's seed: "warning: seat
   @<i>'s seed <P> is replaced, and seat @<j>'s seed <K>, which this successor keeps, is
   grown from <P>: every plate of <P> still regrows <K>. Replace seat @<j> too (`--replace
   @<j>`), or keep every plate of <P> as safe as plate <K> until you do". In §4.9's threat
   table, the "ms1 seed plate" row (lost, declined) adds: "…; a successor when convenient
   replacing that seat and every seat grown from its seed".

### C2 = A1 (C): `--no-plate` accepted on a seat grown only by declaration
Fix (create-advice A1):
- §4.7, after the existing refusal, add a second refusal, exit 1, when seat <L> is grown
  only by declaration (`--grown`, its parent not given to this run, G2): "`--no-plate
  <L>`: seed <L> is declared grown from <P>, and <P> is not given, so this run cannot
  check that plate <P> regrows seat <L>'s key: give <P> to this run (`--root -` or
  `--seeds`), or keep an ms1 plate of <L>".
- §2.3 and §7.2 row 3 add: "the GUI offers 'parent plate only' (H1) only when the mint is
  given the parent: the Sitting build's `create` call with `root` (or `seeds`) set".
- If A2's fix (below) adopts a Sitting-side check that blocks engraving and deposit on a
  mismatch, the refusal may instead read "… unless the Sitting's root check (S5a) passed
  for <L>". **Must-decide**: a CLI refusal, or the Sitting check. Recommended: the refusal,
  because the CLI has no Sitting.

### I1 = A2 (+ J1, W3): a first card minted without the root gets no root check, no rehearsal line and no root records
Fix (J1, A2 and W3 combined):
- §2.4, a new paragraph after step 4: "**A card whose seats are declared grown from
  `root` and that is given no `--root -`** (the GUI's mint, D13, on every card). The run
  treats the declared root as 'root 1' when the run has no per-root value for it (MD19
  (a)). It prints T8 and the root rehearsal line with `--letters` set to every letter
  declared grown from `root`, plus every letter declared grown from one of those,
  ascending. On a first card it also prints the later-card line, with `--root-letters
  <those letters>`, and root 1's index line in the form 'root 1: it has grown letters
  <L> (…), …' (index per A3's fix). For a seat declared grown from a seed <P>, it prints
  'with seed <P>'s plate, `mr child --check --parent - --network <net> --letters <its grown
  letters> MR1_CARD`' on stdout and in the rehearsal line of each kit whose role lists
  <P>. AT28's <root n's letters> also takes every seat declared grown from `root` ('with
  the root plate' when no value names its root)."
- §2.4 L422: "a first card" becomes "a first card given the root or the parent seed".
- §7.3: S4 asks for each parent's passphrase twice and refuses a mismatch (W3 (1)). A new
  row **S5a**, "Root check: before any plate is engraved, run T8's check for each root of
  the plan against the minted card's fingerprints from the plan stick, and refuse to
  engrave on a mismatch with T8's remedy". S6 opens step 12 (First address) only after
  every printed check exits 0.
- §7.2 row 7: on every card, the first included, the GUI passes one `--root-letters
  <n>:<letters>` per root (letters grown from that root so far), and `--root-added
  <L>=<date>` for each letter its plate does not name (W3 (2); this needs `--root-letters`
  opened on first cards, `create.rs:109`).
- §2.4 step 3: on a later card, `--grown @<i>=root` whose letter is in no `--root-letters`
  value is refused, usage, exit 2: "`--grown @<i>=root`: letter <L> is in no
  `--root-letters` value: add it to the value of the root that grew it, with `--root-added
  <L>=<date>`" (W3 (4)).

### I2 = A3 (+ W1, J4): a run not given a grown letter's parent has no source for its index, root number or seat-seed date
**Must-decide** between:
- **(a) recommended (W1, A3):** `--grown-index <L>=<i>` **(proposed)**, repeatable and
  public, copied from the newest card's index line (the GUI passes it from
  `out/grown-<P>-<L>.info`); and `--grown-added <L>=<YYYY-MM-DD>` **(proposed)** for a
  seat seed's child. A grown letter whose index is neither computed nor given is refused,
  usage, exit 2: "letter <L> is grown and its BIP-85 index is not given: copy
  `--grown-index <L>=<i>` from the kit notes of this set's newest card". With the parent
  given, a different value is refused, exit 1: "`--grown-index <L>=<i>`: <root <n>'s |
  seed <P>'s> child <L> is at index <j>: copy the index again". Add the flag to §8.3
  `create`, §8.9 and §2.4 step 3's inputs. A `--grown @i=root` seat names its root number
  through its letter's per-root value (I1's fix).
- **(b) (J4):** without the parent, each entry reads "<L> (index in the notes of the card
  that grew it, …)"; the regrow line reads "(… its index is in the notes of the card that
  grew it)"; §8.6 "Recovery without mr" step 3 reads the index from "the notes of the card
  on which L was grown". This re-rules C5's "full".

Do not derive the index by walking: step 4's letter check would then pass for any
passphrase (W1).

### I3 = T2 (+ W4, A9, A10, builder 6.5): later-card typed records narrow silently and the newest card propagates the loss
Fix (T2, W4/A10 and A9 combined):
- §2.4: replace "An unchecked declaration can only widen a closure." with "An unchecked
  declaration is trusted as typed: a value left out, or one naming a wrong parent,
  narrows the closure, the guardrail and `lost-or-stolen`'s `T_c` with no refusal. So a
  later card takes the grown-from line whole (<new id a>) and prints it back (<new id
  b>)."
- **<new id a>** (usage, exit 2, before any prompt) on `--addendum-to` and `--supersedes`:
  "`create` on a later card needs `--grown`: one `--grown @<i>=<root | P>` per value of the
  line \"grown-from: …\" in the kit notes of this set's newest card, or `--grown none` when
  that line says no seat of this set is grown". `none` is taken alone; the GUI passes
  `none` when it plans no grown seat.
- **<new id b>** (stdout, right after AT87c and AT26b): "grown-from given: <values | none>;
  root values given: <values | none>. If the lines \"grown-from: …\" and \"root <n>: …\"
  in the kit notes of this set's newest card name a seat or a root not here, stop and run
  `create` again with every value: a value left out is lost from this card's notes and
  from every later kit's".
- §4.8 *The per-root `--root-letters`*, usage refusals: values that skip a root number
  (an `<m>:` value with no `<n>:` value for some n < m) are refused: "`--root-letters`:
  root <n> has no value: give one value per root, 1 … <N> (`<n>:none` for a root that has
  grown no letter yet)". Every run given `<n>:` values prints in each `creator` kit's
  notes and on stdout: "this set has <N> roots: give one `--root-letters` value for each
  of roots 1 … <N> on every later card". AT26b's condition gains "or names a root <n>
  that has no value".
- The later-card line, the "Later cards" paragraph and G24 name `--grown` ("… and the
  `--grown` flags of the grown-from line, as printed"). Every card's creator notes print
  one literal line with all of the next card's typed inputs: "for every later card of this
  set, give: `--root-letters …` (each value) `--grown …` `--root-added …`". The texts above
  point to it.
- §4.9 *Pages*, first-steps text: "… each `--grown` value of that line in the notes of
  **every** card of this set you hold (each value once)".

### I4 = T6 (+ J8, builder 6.11): a replaced or stolen root is accepted again in the own-root form
Fix (T6 and J8 combined):
1. §4.6, after "**One line per root**": "A `--supersedes` run in the new-root form prints
   no index line for its `--root-letters` values: the roots they name are replaced (O22),
   and their letters stay only in part 1b and AT26b. It prints the new root's line."
   (Closes 6.11.)
2. §4.8 *The own-root check*: "'A listed letter matches' counts only a seat of the live
   chain (the live base card and each addendum of it given), never a seat that only a
   retired card has." New refusal **G27**, exit 1, no override, when root <n>'s value is
   not `none` and no letter of it is on a seat of the live chain: "root <n> fills no seat
   of the live chain: every seat it grew has been replaced, as `mr lost-or-stolen` does
   when a root plate is stolen; a replaced root never grows a seed again (O22; after a
   loss or theft, O26). Type the root plate the newest card's notes name, or grow from
   another seed of this set, or make an ordinary seed".
3. §8.6 pages row widened to L24042-24068: "Do not give it to `--root` (T10 refuses it)"
   reads "Do not give it to `--root` (`create` refuses it: T10 as a new root, G27 as this
   set's own root)". The theft page adds: "a root stolen while it has grown no letter
   leaves no trace `mr` can read: on later cards, never type that root at `--root`".

### I5 = J5 (+ A5): `--grown @<i>` is keyed by seat, and a replacement puts a new seed at that seat
**Must-decide** between:
- **(a) minimal (A5):** §2.4 step 3, on `--supersedes`: "`--grown @<i>` for a seat in
  `--replace`, its parent not given, is refused, usage, exit 2: \"`--grown @<i>`: seat
  @<i> is replaced on this card, so a grown-from value copied from earlier notes names its
  old seed: leave it out for an ordinary new seed, or give <P> to this run so `create`
  checks the new seed\"". §4.8, both pages: "… `--grown` with each value of its
  grown-from line, except a value for a seat this run replaces".
- **(b) recommended (J5):** the letter goes into each value, `--grown @<i>:<L>=<root |
  P>`. The grown-from line prints that form and keeps retired seats' entries. `create`
  applies a value only when seat @<i> has letter <L>, and otherwise prints "`--grown
  @<i>:<L>`: seat @<i> of this card has letter <M>: a retired seat's value, read only by
  `mr lost-or-stolen`". `mr lost-or-stolen` applies it to card c only when c's seat @<i>
  has letter <L>.

Either way, delete AT87c's tail "or leave <L> out", and "Replacing a seat" adds "for a seat
you replace, give its new seed's value only if you grew it".

### I6 = J3 (+ A11): a person with several roles cannot be passed to `mr`
Fix (J3): in §2.2 and §7.2 row 1, `--role` takes one NAME several times, once per role
token, each with its own letters. "two `--role` values for <name>" becomes "two `--role`
values for <name> as <role>: list every letter in one value". Each (NAME, role) pair gets
its role's kit. The closure S(p) (§5.5), the alone-spend rows, the @i table's Person column
and G13 are per NAME, over the union of its roles' letters. §2.2's per-role checks (MD9
(a)) read each (NAME, role) pair alone. A letter is still in one role only. `creator` stays
one person. `--heir-card <heir>=executor:<name>` takes a NAME that has a `helper` role or
an `executor` role without letters. §8.2 and §8.8 list `kits.rs:2287-2293`'s text change.

### I7 = T4 (+ J2): Guided creator seats in one quorum, all from the root, are refused by G8
Fix: new §9 **MD40 — creator seats in one quorum** (it bounds MD7 (a)). **Must-decide**:
- **(a) recommended:** "In Guided, a creator seat co-required with another creator seat in
  one `thresh`, multi or conjunction gets an ordinary seed with its own plate. MD7 (a)
  grows the creator's other seats from the root." §7.7's "How many independent seeds"
  default adds "and one for each of your own keys in a quorum beyond the first". Its help
  line adds "two of your seats that must sign together never grow from one plate: that
  plate alone would sign for both". The CLI keeps G8.
- **(b):** Guided grows them from the root and asks G8's consent (`--same-seed`).

Either way §8.8 gains a row: "root-mode fixtures whose co-required seats are one root's
children: j3, j3b (`root_fixtures/mod.rs`), and every journey built on them, are refused
by G8; re-record them with `--same-seed` or with ordinary seeds at those seats".

### I8 = W2: T20c's expected set is undefined across two roots and contradicts level-2 detection
Fix (W2): replace §4.5's "Expected = …" sentence with: "Expected of root n = a seat whose
letter root n's plate names. Three more kinds of seat are expected of the run's roots
together: a seat `--grown` declares grown from `root`, and a letter a `creator` role lists
that no `--seeds` seed has, that no root's plate names, and that is neither found (§2.4
step 2, either level) nor declared grown from another parent. T20c/T20r refuse such a seat
only when no root's child matches it, the text naming root 1. A seat whose letter two
roots' plates name is expected of whichever root's child its key is (the two-roots
warning)." This keeps MD11 (a)'s ruled clause and only splits it.

### I9 = A4: the numbering of `--grown @<i>` and of the grown-from line, and four bad values
Fix (A4, narrowed):
- "`@<i>` in `--grown` follows the spec's flag rule: typed numbering on a first card (spec
  L12731-12736), card seats on a later card and in `mr lost-or-stolen`. The grown-from
  line always prints card seats (stored numbering), inside backticks too, as the one
  exception to L12731-12736, because later cards read it. On a first card typed out of
  order, G1, G2 and the line print '(typed @<j>)' after each seat."
- Seat not on the new card: usage, exit 2, "`--grown @<i>`: the new card has no seat
  @<i>".
- Seat @<i> has letter A: usage, exit 2, "`--grown @<i>`: seat @<i> has letter A, the
  roots' letter: a grown seed has a letter B … P".
- <P> is the seat's own letter: usage, exit 2, "`--grown @<i>=<P>`: a seed is not grown
  from itself".
- Following the parents reaches one seat twice: usage, exit 2, "`--grown`: seats @<i>
  and @<j> are each grown, through the values given, from the other: one of them has
  another parent".
- These run before G4 and G19.

### I10 = A7: the grown-from line is not in `--grown`'s form; GROWN_FROM fails as printed
Fix (A7):
- §4.6: the grown-from line prints the flags literally: "grown-from: `--grown @0=root
  --grown @1=root --grown @5=D` (B grown from root 1, seat @0; D grown from root 1, seat
  @1; K grown from seed D, seat @5): give these flags, as printed, to `mr create` and `mr
  lost-or-stolen` on this set". Combine with I5's and I9's forms.
- §2.4: "`--grown` takes one value per flag".
- §4.9 pages: "GROWN_FROM the `--grown` flags of the grown-from line, as printed", and
  "… its `--grown` flags, as printed".

### I11 = A8: without the root, an added letter is tagged "named on the plate" and loses its date
Fix (A8):
- §4.6: "A later-card run without the root tags a letter 'added <date>' when `--root-added`
  gives it, and otherwise prints it with no tag. Only a run given the root prints 'named
  on the plate'."
- The later-card line, "Later cards", G24 and both page sentences add "and one
  `--root-added <L>=<date>` for each letter that line tags 'added <date>'" (or point to
  I3's literal next-card line).
- G25's pointer reads "… in the kit notes of the card that grew <L>, or of this set's
  newest card".

### I12 = A12: `--pin-epoch` is one value for up to 8 refuges
Fix (A12):
- §6.5: `create --pin-epoch <k>:<e>` **(proposed)**, repeatable, one per shape <k>. The
  bare `--pin-epoch <e>` is taken only on a one-shape card; otherwise usage, exit 2:
  "`--pin-epoch`: this card has <K> shapes: give `<k>:<e>` for each pinned shape". The GUI
  writes one value per pinned refuge, and each pinned shape's kit line names its member.
- `mr current --pin-epoch <e>` conflicts with `--lead`: usage, exit 2, "`--pin-epoch`
  answers the pinned epoch: give no `--lead`".
- A pinned epoch past e_hi needs `--beyond-horizon` (today's refusal otherwise).
- A pinned epoch whose deadline is at or before the tip prints "lead: none, the deadline
  has passed (block <H>, estimated between <early> and <late>)" and exits 0.

### I13 = J7: FIXED refuges and birthday series have no epoch rule in Guided
Fix (J7): §6.6 FIXED reads "deposits keep going to the refuge's fixed epoch: epoch 0 for
a single gift, and for a birthday series the epoch of the birthday the deposit is for. A
FIXED refuge's Receive asks 'for which date?' and lists the epochs whose lead is at least
the minimum lead. No pin is needed: `mr address --epoch <e>` hands them out today. An
epoch below the minimum lead needs D8's pin, which is Advanced only. Guided then says 'too
close to <date>: this deposit would open with the next gift (epoch <e+1>); Advanced can
still pin epoch <e>'." §7.6: "FIXED shows one flag per funded epoch (a series has one per
birthday)". The same for §7.2 row 4.

### I14 = T3: an independent parent seat has no regrower, so the guardrail misses parent and child
Fix (T3): append to §2.4 step 4: "A seat whose seed is the parent of a grown seat of this
run (found or declared) and that has no parent itself gets its own seed as its regrower;
every other seat that is not grown has none (today's rule decides)." §8.2: "`regrower` is
`Some` for every grown seat and every parent seat, `None` otherwise".

### I15 = T5: detection finds a seat with no known key fact grown from every given parent
Fix (T5): §2.4 step 2, first sentence: "A seat with no known key fact in this run (no
fingerprint, or `00000000`, and no xpub at its path) is never found grown: it is grown
only by a `--grown` declaration (G2)." Correct L1356's "Every seat of a chain with a grown
seat has a fingerprint (G9, T12)" to except a `00000000` record (spec L2866-2870) and a
seat that no shape of the card uses.

### I16 = T7: two roots are two regrowers on a first card and one on later cards, so AT47's successor fails as printed
**Must-decide** (it touches MD19 (a)):
- **(a) recommended, consistent with MD19 (a) "more refusals, never fewer":** the
  guardrail treats all roots of a set as one regrower on every card, the first included.
  A quorum of two roots' children then needs `--same-seed` from day 0, and AT47's
  successor command carries `--same-seed` whenever the run it supersedes was given it.
- **(b) (T7):** on a run without the roots, a seat whose letter is in root <n>'s
  `--root-letters` value has regrower "root <n>" (the bare list's is "root 1"). Only a
  `--grown @<i>=root` seat, which names no root, takes "a root of this set". This narrows
  MD19 (a) to unnumbered declarations and needs the owner's ruling.

### Known items at I (open, not lens findings)
- **builder 6.8 + MD39** (rule MD39 (a) with this change): the successor's rehearsal line
  prints AT28's literal operands, "`mr child --check --network <net> --letters <root n's
  letters> <this card's strings> --card <each other live card of the chain>`", not
  MR1_CARD alone (`--card` is allowed with `--check`, `child.rs:53`). §9 MD39 (a)'s text
  adds "with the chain cards, as AT28".
- **builder 6.9 (+ J6):** add to §4.6 and §4.7: "MR1_CARD in the regrow line and in G15 is
  this card only when seat @<i> has its fingerprint here. Otherwise the line reads 'your
  seed <L>'s regrow line is in your kit notes for card <set id>: seat @<i> has no
  fingerprint on this card', where that card is the first of the chain, base card first,
  on which seat @<i> has a fingerprint (AT29's rule, §4.8). When seed <P>'s seat is only
  on retired cards, the 'through seed <P>' clause reads '; so does plate <Q> (with its
  passphrase): regrow seed <P> first, with retired card <set id>, then <L> from <P> with
  the command above'."
- **builder 2.12 + 6.10:** §3.7's grown route uses the no-card forms, "`mr child --network
  <net> --letters <L>` with the root's plate, or `mr child --parent - --network <net>
  --letters <L>` with a seed's plate". Spec L20032-20043, `root_procedures.in:607`,
  `child.rs:162` and the no-card heading (L29234-29241) gain: "for a fresh letter on a
  later card, these words are checked by the `create` run that seats it: the own-root
  check's T20c/T20r with `--root -`, or G3 with the parent in `--seeds`; never use them
  before that run passes". Add the §8.6 rows and a `sites.py` pattern.
- **builder 6.7:** "The first sitting" step 3 gains step 7's sentence, "a root whose notes
  say it has grown no letter yet has no children to grow: skip it". Delete "It runs for
  any plate, a `--letters none` root's included" (§4.4 step-3 row and L1006-1008).
- **builder 6.5** is in I3; **builder 6.11** is in I4.

Minor residue noted here (filed by the controller as `deferred-minor`, not fixed): A6
(downgraded); A12's `current --lead`, past-e_hi and past-deadline cells (in I12's fix
anyway); A4's four bad-value cells (in I9's fix anyway); MD38 item 3 (ii)'s reason
sentence; builder 2.6, 2.10, 2.11, 5.2.
