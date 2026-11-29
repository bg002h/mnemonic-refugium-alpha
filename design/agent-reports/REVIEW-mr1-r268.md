# Review r268: spec fold "Journeys round 8 build: final review A", with r265 to r267 folded; class sweep

Diff reviewed: `git diff 9e0f0f87 f09933bd` (branch `claude/spec-thread-4-vlz8ap`). The r267 fold itself is `cfed1647..f09933bd`.
Build read at `d8d97828`: `create.rs`, `create/uprun.rs`, `mr-codec/src/seating.rs`, `plates.rs`, `upgrade.rs`, `hotrecord.rs`, `error.rs`.
Scope (owner ruling, 2026-10-06 21:25 UTC): Critical and Important only.

## r267 I-1: fixed

§7 `upgrade` *Keys* (inside L20105 to L20140) now gives the swap text where the seat @<j> that "bind it" would name is keyed with another xpub.
- Followed with FP_<j> from @<j>'s signer, the re-encoded md1 declares F at @i and F_j at @j.
- B's record at @i then satisfies its slot, and the rerun issues.
- The §4 entry's item (2) and build impact (2) match.

Citations at this fold are accurate: L10542 to L10547, L10548 to L10586, L14121 to L14125, L18416 to L18424, L20025 to L20049, L20105 to L20140, L20153 to L20158, L20172 to L20206.

## The class sweep

### The order of checks in `upgrade`

The order below is the spec's, with the build's order where the spec leaves it open. Each step's refusal pre-empts the later ones.

1. Admission: the mixed-md1 refusal.
2. Each binding's own check, before seeds are read:
   - **Keyed seat:** the xpub is checked. Then PR 69 (4): F, present and not `00000000`, against C, not `00000000`, refused with two branches and the route.
   - **Unkeyed seat:** `check_satisfies_in` checks the path, then the fingerprint.
     - At a `00000000` slot, the tail asks for a `00000000` record.
     - Where F is declared at another seat at that path, "bind it" if that seat is unkeyed or keyed with this key; the r267 swap text if it is keyed with another xpub.
     - Otherwise, review A I-2's tail.
   - **Unkeyed seat with no binding:** "has no key".
3. Hot-record runs: online checks (a) to (i) of §7 *Minting from the hot child's public record*, including (f) "Not another seed's keys" against the md1's TLV, the hot seat excluded.
4. The hot seat against the md1 (`hot_seat_check`):
   - keyed, derived child: the route;
   - keyed, from a record: two branches;
   - unkeyed: "check `--hot-child`" plus the branch.
5. Before the letter checks: "has seat @<i>'s fingerprint" (`SeedKeyOtherPath`). The derived hot child counts as a seed here. The r266 two-branch text applies where the seed derives another seat's key.
6. The letter checks (`create_letters`), including "a seat map that disagrees with the keys' origin fingerprints" (§5c L12379), where equal fingerprints need one letter. At `upgrade`, a seat's fingerprint is the seed's where a seed fills it, else the md1's declared one.
7. Once the letters are known: §5c's seed refusal (review A I-1, r265 I-1).
8. The rule on the card, then the (0, 0) proof and the witness.

### The table

Each cell is the outcome the user reaches:
- **(a)** an issued, correct card;
- **(b)** a refusal whose printed advice, followed, reaches (a);
- **(c)** a dead end or a wrong card;
- **(r)** a wrong card that no given input can disprove. This is ruled residual: a keyed seat given no binding is checked by nothing (r262 M-1; the fold's "otherwise passes"), and the later `mr verify` with the seed refuses and re-mints.

Abbreviations:
- **Errors:** E1 a wrong value; E2 a value copied from another seat @j; E3 @i and @j swapped; E4 one seed in several seats, one or more declared wrong.
- **Inputs:** S the seat's seed; B the seat's true record bound; SB both; N neither; X the record bound at another seat (as "bind it" asks).

| Seat kind | Error | S | B | SB | N | X |
|---|---|---|---|---|---|---|
| keyed cold | E1 | b (step 7) | b (PR 69 (4)) | b (step 2 first) | r | n/a: the keyed seat's "another key" refusal; no text asks for it |
| keyed cold | E2 | b (S_i: step 7; S_j only: step 5 two-branch) | b | b | **c, finding I-1** (letters known, no seed: step 6 "equal master fingerprints need one letter"); r without letters | n/a |
| keyed cold | E3 (both keyed) | b (one seed: step 5; both: step 7) | b (two rounds, one seat each) | b | r (step 6 passes: different fingerprints, different letters) | n/a |
| keyed cold | E4 | b (step 7 compares every seat, r265 I-1) | b | b | r | n/a |
| unkeyed cold | E1 | b ("has no key" asks for the binding, then the I-2 tail) | b (review A I-2 tail) | b | refused "has no key", whose text asks for the record: b | b |
| unkeyed cold | E2 | b (binding first) | b | b | "has no key": b | b |
| unkeyed cold | E3, the other seat unkeyed | b ("bind it", then witness or proof) | b | b | b | b |
| unkeyed cold | E3, the other seat keyed at the same path | b (r267 swap text) | b | b | b | b |
| unkeyed cold | E3, the other seat keyed at another path | b (I-2 tail fixes @i); r at keyed @j unless S_j | b | b | b | b |
| unkeyed cold | E4 | b | b | b | b | b |
| `00000000`-declared | a real F typed as `00000000` | a by ruling (Q38: the card keeps `00000000`, warned) | b (tail asks for the `00000000` record) | b | b | b |
| `00000000`-declared | a real wrong C where `00000000` was meant | as E1 above (C is compared) | as E1 | as E1 | as E1 | as E1 |
| hot, derived child, keyed | E1 / E2 (hot copies a cold F_j) | b (step 4 route, G) | n/a (no binding at the hot seat) | n/a | b (the child is always derived) | n/a |
| hot, derived child, keyed | E3 (hot and cold @j swapped) | b: step 4 gives G at the hot seat; the rerun hits step 5 (child G is @j's declared value) or step 7 with S_j, and the route gives FP_j | n/a | n/a | b | n/a |
| hot, derived child, keyed | a cold @j copies G | b (step 5: the child is a seed that derives the hot seat's key, two-branch) | b (binding at @j, PR 69 (4)) | b | b (step 5) | n/a |
| hot, derived child, unkeyed | E1 / E2 / E3 | b (step 4 plus the branch; a wrong child taking the branch is refused by the proof or witness) | n/a | n/a | b | n/a |
| hot, public record, keyed | E1 / E2 (hot copies cold F_j) | b (step 4 two-branch, r266 I-2) | n/a | n/a | b | n/a |
| hot, public record, keyed or not | a cold @j copies G, or hot and cold @j swapped | **c, finding I-2** (step 3 (f): "… these keys are that seat's seed's, not child …: load the child on the signer …", or with @j's letter "move this md1's funds"; steps 4 and 5 never reached) | **c** (same) | **c** | **c** | n/a |

Notes on the (b) cells that rely on two rounds (keyed E3 with both records, hot-derived E3): each round fixes one seat and the rerun refuses the next with the route again, as the fold states. I found no loop.

## Critical

None.

## Important

### I-1. An md1 that copies one seat's fingerprint onto a keyed seat that no seed fills, with letters given, is refused by the letter check: "equal master fingerprints need one letter", with no md1 branch, and following it issues a wrong card

**Location.**
- §5c *Checking the letters at `create`*, L12379 to L12382: "a seat map that disagrees with the keys' origin fingerprints, when they have them: equal fingerprint must go with equal letter, …, except as `upgrade` admits below".
- §7 `upgrade` runs `create`'s letter checks with the md1's declared fingerprint for any seat that no seed fills.
- Build: d8d97828 `seating.rs` L5450 to L5468, `Error::LetterFingerprintDisagree`: "seats @a and @b: equal master fingerprints need one letter, not A and B".

**Problem.**
- Take E2 at a keyed seat: the md1 declares, for keyed seat @i, the fingerprint F_j of seat @j, from FP_j copied into FP_i in the mixed-md1 route. The letters come from `--seat-map` or `--word1`, with no seed for @i and no binding there.
- The two equal fingerprints under different letters are refused at step 6. That is before step 7, which never runs here because no seed derives @i's key.
- The text names the letters as the fault and gives no route. Following it means making the letters equal. `upgrade` admits that, and issues a card telling an heir that one seed of one letter fills @i and @j, declaring F_j at @i: a wrong card from printed advice.
- The other reading, that the md1 is wrong, is never offered.
- The same refusal is reached where a cold seat copies the hot child's G and the hot seat is from a record, since a record child is not a seed in step 5 (I-2 below covers the step-3 refusal that comes first there).

**Evidence.** In `create_letters`:
- `fps` is initialized from `seats[i].fingerprint`, the md1's at `upgrade` (`create.rs` L2346 to L2348).
- It is replaced only where a seed fills the seat (L5264).
- The pairwise check at L5450 to L5468 then returns `LetterFingerprintDisagree` whenever `x == y && letters[a] != letters[b]`.

**Fix text.** In §5c *Checking the letters at `create`*, at that bullet, add:

"In `upgrade`, where one of the two equal fingerprints is the md1's declared one at a seat no given seed fills, the refusal reads 'seats @<a> and @<b>: the md1 card declares master fingerprint <F> for both, so they hold one seed and need one letter, not <A> and <B>: if their signers show different master fingerprints, the md1 was encoded with a wrong one: re-encode it, giving each of the two seats the master fingerprint its signer shows (FP_<a>, FP_<b>) and every other seat its declared fingerprint: <the md route>; if one seed holds both, give them one letter' (*default*, review r268 I-1: the bare text named only the letters, and following it issued a card declaring one seed at two seats)."

Further changes:
- Build impact (1) gains `seating.rs` L5450 to L5468.
- Test: a keyed md1 with FP_0 copied into FP_1, `--seat-map AB`, no seeds. It is refused with the route, followed with FP_1 from @1's record, and issued.

### I-2. From a public record, a cold seat that the md1 declares with the hot child's fingerprint (copied, or swapped with the hot seat) is refused by check (f) as "another seed's keys", a dead end, before the hot-seat and seed checks that carry the route

**Location.**
- §7 `create` *Minting from the hot child's public record*, check (f), L15779 onward: "The record's fingerprint is compared with every master fingerprint this run knows but a hot seat's: … and, in `upgrade`, of the md1 it reads, the md1's seat that `--hot` names excluded (r177 M-1)". It refuses "the record's fingerprint <fp> is seat @<j>'s (seed <K>): these keys are seed <K>'s, not child <len>/<i> of seed <L>: load the child on the signer before exporting its keys", or, where @<j>'s letter is the child's, the guardrail with "move this md1's funds with `create`".
- Build: d8d97828 `hotrecord.rs` `check_not_other_keys` L439 to L478.

**Problem.**
- Take a record run of `upgrade` with `--hot`. The md1 keys the hot seat with the child's key, and the records carry its true G. The md1 declares G at a cold seat @j, either copied from the hot seat's FP or swapped with it.
- Check (f) refuses at step 3, before step 4, which now has the route.
- The advice "load the child on the signer before exporting its keys" cannot be followed. The records are the child's, and the md1 carries that very key at the hot seat. Re-exported records are refused alike: a dead end.
- With @j's letter equal to the child's, the advice instead tells the user to move the wallet's funds with `create`, for an md1 whose only fault is one typed fingerprint.
- §5c's seed rule and r266 I-2 give the record form a route; this earlier check does not.
- For a derived child the same md1 reaches step 5 instead: the child is a seed there, and its two-branch route fixes it. So only the record form is a dead end.

**Fix text.** In check (f), after "(r177 M-1)", add:

"In `upgrade`, where the md1 keys the hot seat with the record's key at that path, a match with another md1 seat @<j>'s declared fingerprint is not another seed's keys: the refusal reads 'seat @<j>: the md1 card declares master fingerprint <fp> for it, which the records of hot child <len>/<i> of seed <L> carry, and their key is the md1's at the hot seat: if seat @<j>'s signer shows another master fingerprint, the md1 was encoded with a wrong one for seat @<j>: re-encode it, giving seat @<j> the master fingerprint its signer shows (FP_<j>) and every other seat its declared fingerprint: <the md route>; if it shows <fp>, the records were copied wrong: export them again from the child on its signer', the route §5c's, with G kept for the hot seat, or set where step 4 also disproves the hot seat's declared fingerprint (*default*, review r268 I-2: the 'load the child' text, and the guardrail's 'move this md1's funds', were dead ends or needless fund moves for an md1 with one mistyped fingerprint)."

Where the md1 does not key the hot seat, (f) keeps its text, since no key ties the record to the md1's hot child there.

Further changes:
- Build impact (1) gains `hotrecord.rs` `check_not_other_keys` (L439 to L478), which needs the md1's keyed hot xpub.
- Tests: a keyed-hot md1 with G copied onto cold @1, a record run, refused with the route, followed, issued; the same with hot and @1 swapped.

## Rest of the diff

I found no other new Critical or Important in `git diff 9e0f0f87 f09933bd`.

r268: C/I = 0/2
