# Review r270: spec fold "Journeys round 8 build: final review A", with r265 to r269 folded

Diff reviewed: `git diff 9e0f0f87 9442bab9` (branch `claude/spec-thread-4-vlz8ap`). The r269 fold itself is `e28a7e88..9442bab9`.
Build read at `d8d97828`.
Scope (owner ruling, 2026-10-06 21:25 UTC): Critical and Important only.

## r269 items

**r269 I-1: fixed.** §5c L12438 to L12458:
- `00000000` is not compared by the letter check (P), in `create` or `upgrade`, per Q38.
- The `upgrade` form requires "neither `00000000`".
- Two seats declaring `00000000` under different letters now issue. No "hold one seed" text, and no re-encode over a Q38 declaration.

**r269 I-2: fixed.** §7 `create` check (f), L15874 to L15902:
- The `upgrade` form applies only where the records' key at @j's path, if they give one, is not the md1's key there.
- Its second branch names both causes, and ends at the guardrail's remedy after one re-export.
- Where the records' key at @j's path is the md1's key, the guardrail text stands.

**Citations:** the §4 entry's lines are accurate: L12438 to L12458, L10601 to L10606, L10607 to L10645, L14197 to L14201, L15874 to L15902, L18521 to L18529.

## Table cells re-walked at 9442bab9

| Seat kind / case | Input | r269 | r270 |
|---|---|---|---|
| two seats the md1 declares `00000000` for, different letters | N, or S at neither | c | a (not compared, Q38) |
| a real fingerprint mistyped as `00000000` at one of two seats | any | a by ruling | a by ruling (Q38: the card keeps `00000000`; nothing compares it; the binding at an unkeyed seat must carry `00000000`, whose tail names it) |
| a fingerprint copied onto a keyed seat, letters given, neither `00000000` | N | b | b (unchanged) |
| hot seat keyed, records; hot child truly fills keyed cold @j, records give a key at @j's path | any | c | b (the guardrail: move this md1's funds) |
| hot seat keyed, records; hot child truly at @j, records give no key at @j's path (or @j unkeyed) | any | c | b (two rounds: re-export, same G, guardrail remedy) |
| hot seat keyed, records; G copied onto @j, or swapped | any | b | b (@j's signer shows another fingerprint, then the route) |
| hot seat keyed, records; records give no key at @j's path, G copied | any | b | b (same) |
| **hot seat not keyed, records; G copied onto cold @j, or swapped with @j** | any | c (r268 table) | **c, I-1 below**: (f) keeps "load the child on the signer", a loop when the records are the child's |
| hot seat, derived child, any of the above | any | b | b (unchanged: *Keys*' two-branch text; `create`'s letter guardrail) |

## Critical

None.

## Important

### I-1. At an md1 hot seat that the md1 does not key, records of the right child against an md1 that copies or swaps G onto a cold seat still get (f)'s one-branch "load the child on the signer", which loops

**Location.**
- §7 `create` check (f), L15891 to L15893: "where the md1 does not key the hot seat, no key ties the records to its hot child, and the texts above stand".
- The texts: "the record's fingerprint <fp> is seat @<j>'s (seed <K>): these keys are seed <K>'s, not child …: load the child on the signer before exporting its keys", or with @j's letter the guardrail's "move this md1's funds with `create`".
- Build: d8d97828 `hotrecord.rs` `check_not_other_keys` L439 to L478.
- This is the "keyed or not" row of r268's table, which r268's fix text, and so the folds since, narrowed to a keyed hot seat.

**Problem.** Take a partly keyed md1 that does not key its hot seat. A record run gives the child's true records, which carry G. There are two cases:
1. **Copy.** The md1 declares G at the hot seat and, copied, at cold @j.
2. **Swap.** The md1 declares F_j at the hot seat and G at @j.

In both, (f) refuses at @j before `hot_seat_check` or the proof runs:
- Re-exporting with the child loaded gives the same records, and the run is refused alike: a dead end.
- With @j's letter equal to the child's, the guardrail's remedy moves the funds for one mistyped fingerprint, the outcome r268 I-2 removed at a keyed hot seat.

**Evidence that `mr` holds, without a key.**
- In the copy case, the md1's own declaration at the hot seat equals the records' G. That ties the records to the md1's hot seat by fingerprint, and the md1 then declares one fingerprint at two seats.
- In both cases, after a re-export with the child loaded, a repeat of the same G rules out "seed <K>'s keys under the child's word 1" only by the user's word.
- So two branches are needed here too. The witness and the (0, 0) proof still run afterwards, so a wrong record taken down the re-encode branch is caught there.

**Fix text.** After "where the md1 does not key the hot seat, no key ties the records to its hot child, and the texts above stand", add:

", except that their advice gains a branch: '; if these records were exported with the child loaded and they still carry <fp>, and seat @<j>'s signer shows another master fingerprint, the md1 was encoded with a wrong one for seat @<j>: re-encode it, giving seat @<j> the master fingerprint its signer shows (FP_<j>) and every other seat its declared fingerprint: <the md route>', with <fp> given for the hot seat where the md1 declares another fingerprint there (a swap). Where seat @<j>'s signer shows <fp> too, the guardrail's text and remedy stand. The witness and the (0, 0) proof then check the records' keys at the hot seat (*default*, review r270 I-1: with a copied or swapped fingerprint and an unkeyed hot seat, 'load the child on the signer' looped on the child's own records)."

Further changes:
- Build impact (1)'s `check_not_other_keys` item gains this branch for the unkeyed hot seat.
- Test: an md1 that does not key the hot seat, declaring G at the hot seat and at cold @1, a record run. It is refused with the branch, followed with FP_1 from @1's record, and issued, the witness passing.

## Rest of the diff

I found no other new Critical or Important in `git diff 9e0f0f87 9442bab9`.

r270: C/I = 0/1
