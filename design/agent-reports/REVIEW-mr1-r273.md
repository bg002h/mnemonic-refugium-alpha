# REVIEW-mr1-r273: the r272 fold into "Spec PR 70 prescription check"

**Scope.** I reviewed `git diff 413cac1d db1c826c`, concentrating on what
changed since r272: `git diff 261c9990 db1c826c`, commit "spec: fold r272
into the PR 70 prescription check". The build was read at `e85efe53`. Only
Critical and Important findings are reported, under the owner's stop rule
of 2026-10-06 21:25 UTC. Line numbers are at `db1c826c`.

**What the fold changed.** Apart from line-number citations, `261c9990` to
`db1c826c` changes only three things:
- the mixed-md1 refusal (§5c, L14380 to L14460);
- its §4 entry (items (7) and Build impact (6));
- the FOLLOWUPS `mr-pr70-prescription-spec-items` text.

I checked this by diffing the two spec texts with every `L<n>` normalised.
`python3 scripts/trace-quote-check.py --spec <db1c826c>` reports 0 new
misses and 0 stale entries.

## Critical

None.

## Important

None.

## r272 I-1: fixed

- **The lead.** It now reads "re-encode it with every seat's master
  fingerprint, the md1's own where it declares one and, for <list>, each
  from its device record's `[fingerprint/…]`". A declared seat's fingerprint
  is no longer typed from a record.
- **The gloss.** It now reads "FP_i that seat's master fingerprint, filled
  in by `mr` where the md1 declares one, as built". This matches `upgrade.rs`
  L340 to L356 and `md_route` L378 at `e85efe53`.
- **The override clause.** It reads "; and where you give a seat the md1
  keys another fingerprint than the one printed for it, give that seat's
  key the same way", printed wherever the md1 keys a seat outside <list>. A
  user who overrides a printed fingerprint therefore binds the key. Where
  the md1 is right, that binding is the md1's key carrying the new
  fingerprint, so it passes the xpub check and there is no dead end.

## Build impact (6): the new test's three outcomes, followed literally

The md1 is C-2's mix-up on a mixed md1:
- @1 is keyed with seed A's key;
- `472e815c` is declared at @0 and @1, and nothing at @2;
- the run is `--seat-map A,B,C` with no seeds.

Admission refuses it. The refusal names "seat @2's key" and prints the
override clause.

1. **FP_1 kept at the printed `472e815c`, `@2=` bound.**
   - The rerun md1 has a full TLV, so admission passes.
   - @0 and @1 have equal fingerprints, neither is filled by a seed, and
     their letters differ. The letter check's md1 form refuses (L12658 to
     L12688), as the test states.
   - Following that form means FP_0 `472e815c`, FP_1 `bb5fc9ca`, and `@0=`
     and `@1=` bound.
   - The xpub check then refuses at @1 in item (2)'s text.
   - Its one-seed reading points to the md1 it was re-encoded from, the
     full-TLV one. Rerunning that md1 without `@1=` and with `A,A,C` issues
     an accurate card.
2. **FP_1 overridden with `bb5fc9ca`, no `@1=`.** This is issued, and the
   card is wrong. The text now prescribes neither the override without the
   binding nor the typing of a declared seat's fingerprint, so this is the
   user deviating from printed advice. The fold records it honestly as
   such, and it is not a finding.
3. **FP_1 overridden, `@1=` set to seed B's record.**
   - The xpub check refuses. The binding carries <C> (`bb5fc9ca`, now
     declared), so the extended text prints.
   - Its one-seed reading says to rerun with "the md1 you re-encoded it
     from". That is the original mixed md1, which admission refuses again.
   - Following that refusal (declared fingerprints kept), with one letter
     for @0 and @1 and `@2=` bound, issues the accurate card.

   This takes one more run than necessary, but it is neither a loop nor a
   wrong card.

## The 16-row sweep, re-walked at `db1c826c`

| # | Text (line at `db1c826c`) | Fingerprint and its source | Bound and checked in the rerun? | Verdict |
|---|---|---|---|---|
| 1 | §5c *A seed that disproves …* (~L10835 to L10861) | seed-proven | seed re-given | SAFE |
| 2 | §5c letter refusal, md1 form (L12663 to L12688) | FP_a and FP_b, typed | `@<a>=` and `@<b>=` | SAFE |
| 3 | mixed-md1 refusal, seats in <list> (L14380 to L14420) | typed from a device record | keyed: <keyed> sentence; unkeyed: binding check and witness; hot seat: *The hot seat against the md1* | SAFE |
| 4 | mixed-md1 refusal, declared keyed seats | the md1's own, filled in by `mr` | an override binds the key (the new clause) | SAFE (r272 I-1 fixed) |
| 5 | check (f), keyed-hot two-branch (L16133 to L16151) | FP_j typed, G proven | `@<j>=`, xpub check | SAFE |
| 6 | check (f), unkeyed-hot branch (L16152 to L16160) | FP_j typed | `@<j>=` | SAFE |
| 7 | *Keys*, the xpub check's new text (L20414 to L20429) | none typed | not applicable | SAFE |
| 8 | "has seat @<i>'s fingerprint", first form | no re-encode | not applicable | SAFE |
| 9 | `SeedKeyOtherPath` (L20456 to L20478) | FP_i typed | `@<i>=` | SAFE |
| 10 | keyed-seat binding refusal | <F> from a binding whose key the xpub check proves | already bound | SAFE |
| 11 | unkeyed-seat binding refusal | <F> from a binding, checked by the witness | already bound | SAFE |
| 12 | swap text (L20553 to L20572) | <F> bound; FP_j typed | `@<j>=` beside the binding | SAFE |
| 13 | hot seat, derived child | G proven | not applicable | SAFE |
| 14 | hot seat, public record, keyed | G from records whose key is the md1's | not applicable | SAFE |
| 15 | hot seat, unkeyed, G branch | G checked by the witness and the (0, 0) proof | not applicable | SAFE |
| 16 | bag step `mk encode --from-md1` (R7-21, L13249 to L13256) | not a re-encode | not applicable | SAFE |

## Rulings and citations

**Rulings.** All of these still hold:
- Q38: fingerprints of `00000000` are untouched.
- "Refuse mixed md1": the refusal and its admission order are unchanged;
  only its remedy text grew.
- R8-1, R7-1 and the hot/cold guardrail.
- R7-21, recorded as ruled.

**Spec citations.** The §4 entry's ranges were all checked at `db1c826c`:
L6779 to L6794, L12658 to L12688, L13249 to L13256, L14380 to L14460,
L16133 to L16188, L20413 to L20448, L20456 to L20478 and L20553 to L20572.

**Build citations.** These are unchanged and were verified at `e85efe53`
in r272. The new `upgrade.rs` L340 to L356 citation matches the build's
filled-fingerprint gloss.

**Open placeholder.** "Reviews @REVIEWS" (L8502) is still a placeholder,
to be filled in at merge.

r273: C/I = 0/0
