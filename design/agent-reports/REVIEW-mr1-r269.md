# Review r269: spec fold "Journeys round 8 build: final review A", with r265 to r268 folded

Diff reviewed: `git diff 9e0f0f87 e28a7e88` (branch `claude/spec-thread-4-vlz8ap`). The r268 fold itself is `f09933bd..e28a7e88`.
Build read at `d8d97828`.
Scope (owner ruling, 2026-10-06 21:25 UTC): Critical and Important only.

## r268 items

**r268 I-1: fixed for real fingerprints.** §5c *Checking the letters at `create`*, L12412 to L12428, has the `upgrade` form with two branches.
- With a fingerprint copied onto a keyed seat, both seats' signers show different fingerprints. The re-encode branch with FP_a and FP_b gives an md1 that issues.
- With one seed truly holding both seats, the signers agree. The "give them one letter" branch issues a correct card.
- The text as folded does not exclude `00000000`; see I-1 below.

**r268 I-2: fixed for a mistyped md1.** Check (f), L15844 to L15864: with a fingerprint copied or swapped, @j's signer shows another fingerprint, and the route (FP_j, plus G at the hot seat in a swap) issues. The fold also drops the guardrail "whatever @j's letter"; see I-2 below.

**Citations:** the §4 entry's lines are accurate: L12412 to L12428, L10575 to L10580, L10581 to L10619, L14167 to L14171, L15844 to L15864, L18483 to L18491, L20092 to L20116, L20172 to L20207, L20220 to L20225, L20239 to L20273.

## The r268 table, re-walked at e28a7e88

Only the cells the two new texts touch changed. Every other cell is as in r268: (a), (b), or the ruled residual (r).

| Seat kind | Error / case | Input | r268 | r269 |
|---|---|---|---|---|
| keyed cold | E2 (copied), letters given, no seed | N | c | b (the letter refusal's re-encode branch) |
| keyed cold | one seed truly in both seats, letters wrongly different | N | (not tabled) | b (the "one letter" branch) |
| keyed cold | two seats the md1 declares `00000000` for, different letters | N, or S at neither | (not tabled) | **c, I-1**: refused as "hold one seed", re-encode offered over a Q38 declaration |
| hot, public record, keyed | a cold @j copies G, or hot and @j swapped | any | c | b (check (f)'s route) |
| hot, public record, keyed | the hot child truly fills cold @j too (the guardrail's case; md1 right) | any | b (guardrail: "move this md1's funds with `create`") | **c, I-2**: two branches, neither the guardrail; the "records copied wrong" branch loops |
| hot, derived child | the same cases | any | b | b (unchanged: *Keys*' text, `create`'s letter guardrail) |

## Critical

None.

## Important

### I-1. The new `upgrade` letter refusal fires on two seats the md1 declares `00000000` for, and tells the user they "hold one seed" and to re-encode over a declaration Q38 keeps

**Location.**
- §5c *Checking the letters at `create`*, L12415 to L12428: "in `upgrade`, where one of two equal fingerprints is the md1's declared one at a seat no given seed fills, the refusal reads 'seats @<a> and @<b>: the md1 card declares master fingerprint <F> for both, so they hold one seed and need one letter, …: re-encode it, giving each of the two seats the master fingerprint its signer shows …'".
- Build: d8d97828 `seating.rs` L5450 to L5468 compares `x == y` with no `00000000` exemption, and `fps` holds the md1's declared `00000000` (`create.rs` L2346 to L2348).

**Problem.**
- Take an md1 whose TLV declares `00000000` at two seats. This is legitimate: §9 Q38, the owner's ruling that `00000000` "identifies no seat and is not compared" in `mr`'s own tests, the letter-reuse checks among them. PR 69 (3) and r263 I-2 keep such seats, checked by xpub.
- With different letters and no seed at either seat, the run is refused, and the new text now prescribes the wording "so they hold one seed". That is false: `00000000` decides nothing.
- The text offers a re-encode that replaces the two `00000000` values with FP_a and FP_b, against §5c's own route rule ("`00000000` kept") and Q38.
- The "give them one letter" branch, followed, issues a card that says one seed holds two seats it does not. That is a wrong card.
- So the refusal rejects legitimate input, and one of its branches leads to a wrong card.

**Fix text.**
- In the bullet, change "where one of two equal fingerprints is the md1's declared one" to "where one of two equal fingerprints, neither `00000000`, is the md1's declared one".
- Add to the bullet's rule: "`00000000` is not compared here, in `create` or `upgrade` (it decides nothing, §9 Q38): two seats that declare or carry it may take any letters (*default*, review r269 I-1)".
- Build impact (1): skip `00000000` in the pairwise loop at L5450 to L5468.
- Test: an md1 declaring `00000000` at two keyed seats, `--seat-map AB`, issued with no refusal.

### I-2. Check (f)'s new `upgrade` form drops the hot/cold guardrail "whatever @j's letter": an md1 whose cold seat truly is the hot child now gets a loop instead of the guardrail's refusal

**Location.**
- §7 `create` *Minting from the hot child's public record*, check (f), L15844 to L15864: "a match with another md1 seat @<j>'s declared fingerprint is not another seed's keys, whatever @<j>'s letter, and is refused instead '…: if seat @<j>'s signer shows another master fingerprint, the md1 was encoded with a wrong one …; if it shows <fp>, the records were copied wrong: export them again from the child on its signer'".
- The guardrail it replaces is §5c *Hot/cold guardrail* (L14679 onward) with §7 `upgrade` *The guardrail's remedies* (L20412 onward): "a BIP-85 child may fill only the hot seat; … move this md1's funds with `create`".

**Problem.**
- The md1 can be right. Take an existing wallet whose hot child also fills cold seat @j, the case the guardrail exists for (owner, r21: a hot child never fills a cold seat, no override). There @j's signer shows the records' G.
- The new text then says "the records were copied wrong: export them again". Re-exported records carry the same G, and the rerun is refused alike: a dead end.
- The guardrail's safety refusal and its "move this md1's funds" remedy, the only correct outcome for that wallet, are no longer printed.
- Before this fold, the case with @j of the child's letter reached the guardrail (r268 table: b).
- "If it shows <fp>" has two causes, the records copied wrong or the child on a cold seat, and the text names only one.

**Fix text.** In check (f)'s `upgrade` form:
- Replace "whatever @<j>'s letter" with: "where the records' key at seat @<j>'s path, if they give one, is not the md1's key there".
- Replace the second branch with: "if it shows <fp>, the hot child also fills seat @<j>, or the records were copied wrong: export them again from the child on its signer, and if they still carry <fp>, hot child <len>/<i> of seed <L> fills seat @<j>: a BIP-85 child may fill only the hot seat; `upgrade` keeps the md1's hot child, so move this md1's funds with `create`".
- Add: "where the records give a key at seat @<j>'s path and it is the md1's key for @<j>, the guardrail's text and remedy stand, as before (*default*, review r269 I-2)."
- Build impact: `check_not_other_keys` compares the records' key at @j's path with `md1.keyed_xpub(j)` where both exist.
- Test: an md1 whose keyed cold seat is the hot child's key at that path, a record run, refused with the guardrail's "move this md1's funds".

## Rest of the diff

I found no other new Critical or Important in `git diff 9e0f0f87 e28a7e88`.

r269: C/I = 0/2
