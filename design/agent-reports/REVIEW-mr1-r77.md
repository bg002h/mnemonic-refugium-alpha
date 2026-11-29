# REVIEW mr1 r77: the Q38 "only warn" owner ruling (uncommitted diff)

Scope: `git diff design/SPEC_refugium_mr1.md` (5 hunks), recording the owner
ruling (Brian, 2026-10-01 03:42, "Re: Q38 — only warn") that closes §9 Q38. A
`create` record whose master fingerprint is `00000000` is warned about and never
refused. Line numbers are from the working tree.

**Counts: Critical 0, Important 0, Minor 2, Nit 5.**

## Checks

1. **Consistency.** Every Q38 mention (2587, 2629, 2791, 2845, 2850-2851, 2908,
   3312, 3323, 4546, 9648, 11671) and every mention of the `00000000` record
   warning (2586, 2627, 2849-2855, 3317-3323, 11671-11677) now agrees with
   the ruling. Nothing says a refusal may come. The other mentions (2791, 3312,
   4546, 9648) cite Q38 for the fact that seeds cannot be seated by a
   `00000000` fingerprint, and that fact is unchanged. One spot, 2587, still
   says "is *open*" in the present tense (Minor-1).
2. **The new status entry (2849-2855).**
   - **Accurate:** yes. The claim that `upgrade` "runs `create`'s checks" is
     supported by E48 (a) at 2699 ("`upgrade` is `create` over the md1's
     descriptor") and by 9667 ("warned on as in `create`").
   - **Placement:** right after "Owner rulings: refusal texts and `00000000`"
     (2832-2847) and before the E47 amendment.
   - **Kept separate from the "decides nothing" ruling:** yes. 2845-2847 say
     that Q38 "is another question, closed by the next ruling". The new entry
     says nothing about cross-card or history tests.
3. **Lost content.** None. Every '-' line was either kept (the (l) clause and
   the Q38 question wording "asking for the seed or a record with the real
   fingerprint") or replaced on purpose because the ruling settles it ("§9 Q38
   may change it", "stays *open*", "whether to refuse it instead is *open*",
   and the "(*default*)" tag on the warning in Q38).
4. **§9 form.** It does not quite follow the convention for closed entries
   (Minor-2).

## Findings

**Minor-1 (2586-2588).** "(§2; refusing it is *open*, new §9 Q38; closed
2026-10-01 by owner ruling: only warn)". This calls Q38 open in the present
tense and then calls it closed in the same parenthesis. Fix:
"(§2; refusing it was left *open* as new §9 Q38, since closed 2026-10-01 by
owner ruling: only warn)".

**Minor-2 (11671).** "38. (Closed, Brian 2026-10-01: "only warn".)" Every other
§9 entry closed by the owner uses the form "(Closed, owner <date>: **<verdict>**
...)": Q2 **yes**, Q18 **warn**, Q34 **yes, by letter**, Q37. The person's name
and the time appear only in the status-block entry. Fix:
"38. (Closed, owner 2026-10-01: **only warn**, never refuse.)"
Optionally shorten the body's "(owner ruling; the question was …)" to
"(the question was …)", because the header already gives the ruling.

**Nit-1 (2854-2855).** "No text or behaviour changes". The spec text did change
in this edit (2587, 2629, 2845, 3322-3323, Q38). What did not change is the
warning itself. Fix: "The warning, its text and the build's behaviour are
unchanged: warning was already the *default* (E47)."

**Nit-2 (3317-3318).** "`create` warns on such a record (*default*, E47)". The
choice of warning over refusal is now an owner ruling, and only the wording of
the text is still a *default*. The parenthesis added at 3322-3323 covers this,
but the tag at 3318 could be made precise: "(its text *default*, E47)".

**Nit-3 (2850).** "in the Merging PRs thread". This provenance is not in the
ruling quoted in the brief (author, time, words). Confirm the thread name, or
drop it.

**Nit-4 (2627-2630).** The lines break unevenly ("matches the build" / "default;
… so it stays." / "(11) the texts, the seed count, the"). "so it stays" is also
vague. Fix: reflow to "(10) the `00000000` warning: matches the build default,
now an owner ruling (§9 Q38 closed: only warn). (11) the texts, …".

**Nit-5 (2696).** The E48 list of rulings it does not contradict says "the
2026-10-01 refusal-text and `00000000` rulings". There are now two
2026-10-01 `00000000` rulings (01:17 "decides nothing" and 03:42 "only warn").
The E48 readings agree with both, so nothing is wrong, but the list is
ambiguous. Optional fix: "the 2026-10-01 01:17 refusal-text and `00000000`
rulings".
