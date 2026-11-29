# Review r271: spec fold "Journeys round 8 build: final review A", with r265 to r270 folded

Diff reviewed: `git diff 9e0f0f87 7c7066b6` (branch `claude/spec-thread-4-vlz8ap`). The r270 fold itself is `9442bab9..7c7066b6`.
Build read at `d8d97828`.
Scope (owner ruling, 2026-10-06 21:25 UTC): Critical and Important only.

## r270 I-1: fixed

§7 `create` check (f), L15892 to L15935: where the md1 does not key the hot seat, (f)'s texts keep their "load the child on the signer" advice and gain a branch.
- **The branch:** if the records were exported with the child loaded, still carry <fp>, and @j's signer shows another fingerprint, re-encode with FP_j by the md route, plus <fp> at the hot seat in a swap.
- **Otherwise:** where @j's signer shows <fp> too, the guardrail's text and remedy stand.
- **Records actually exported from seed K:** following "load the child" first yields the child's records, which pass (f).
- **Wrong records sent down the re-encode branch:** they can reach it only where @j's signer shows another fingerprint than theirs. The witness, which an md1 with an unkeyed seat requires, and the (0, 0) proof check the records' key at the hot seat.

**Citations:** the §4 entry's lines are accurate: L12456 to L12476, L10619 to L10624, L10625 to L10663, L14215 to L14219, L15892 to L15935, L18554 to L18562, L20163 to L20187, L20243 to L20278, L20291 to L20296, L20310 to L20344.

## The hot-seat rows re-walked at 7c7066b6

Outcomes: **(a)** an issued, correct card; **(b)** a refusal whose advice, followed, reaches (a) or, in the true guardrail case, the guardrail's remedy, the correct outcome for that wallet.

| Hot seat | Case | Records' key at @j's path | Outcome |
|---|---|---|---|
| keyed, derived child | E1 at the hot seat; G copied to the hot seat from cold F_j | n/a | b (`hot_seat_check` route, G) |
| keyed, derived child | G copied onto cold @j, or hot and @j swapped | n/a | b (*Keys*' "has seat @<j>'s fingerprint" two-branch text, the child counted as a seed; swap then fixed in two rounds) |
| keyed, derived child | the child truly fills cold @j | n/a | b (`create`'s letter guardrail, "move this md1's funds") |
| unkeyed, derived child | E1 / copy / swap at the hot seat | n/a | b (`hot_seat_check` unkeyed form with its branch; the witness and proof catch a wrong child) |
| keyed, record | E1 at the hot seat | n/a | b (`hot_seat_check` record form, two branches) |
| keyed, record | G copied onto @j, or swapped | none, or not the md1's key | b ((f) `upgrade` form: route, or re-export, then guardrail) |
| keyed, record | the child truly fills @j | is the md1's key for @j | b (guardrail, as before) |
| keyed, record | the child truly fills @j | none | b (two rounds: re-export, same <fp>, guardrail) |
| unkeyed, record | E1 at the hot seat | n/a | b (`hot_seat_check` unkeyed record form with its branch; witness) |
| unkeyed, record | G copied onto @j, or swapped | none, or not the md1's key | b ((f) text plus the r270 branch; witness) |
| unkeyed, record | the child truly fills @j | is the md1's key for @j | b (guardrail) |
| unkeyed, record | the child truly fills @j | none | b (@j's signer shows <fp>: guardrail) |
| unkeyed, record | wrong records (seed K's keys under the child's word 1) | any | b ("load the child", then the child's records pass (f)) |

The non-hot rows of r268 to r270 are untouched by this fold.

## Critical

None.

## Important

None.

## Rest of the diff

I found no other new Critical or Important in `git diff 9e0f0f87 7c7066b6`.

r271: C/I = 0/0
