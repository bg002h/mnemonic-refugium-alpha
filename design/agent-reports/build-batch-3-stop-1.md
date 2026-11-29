# mr-batch-3 build: stop 1 (gate step 12 fails from RED 5 on)

Implementer: Sonnet 5.5. Branch `build/batch-3`, head before this file `692a31af`
(GREEN 5 code, committed so the head is clean; RED 5 is `871b7c7b`). Steps 1 to 4
are closed (GREEN 1 `5138ae48`, GREEN 2 `8b05791f`, GREEN 3 `82d287b4`, GREEN 4
`ecaba353`); every gate step but 12 passes at this head.

## Where

Plan step 5, RED 5, its TRACE instruction (`design/PLAN_build_batch-3.md`
L288-L293):

> TRACE: `p13s_hot_key_coin_runs`' Quote becomes «in `create` the part after
> "this record's path" reads» (Line: the spec line holding it), its
> quote-allowlist entry dropped; `p13s_hot_key_coin_text`'s Rule clause from
> «`verify`'s parentage check keeps» to «(`jf8_pr64_codec.rs`' rows unchanged but
> for the call)» becomes "`verify`'s parentage check: `b3_verify_hot_key_coin_text`
> (mr-batch-3 item (6))".

Spec §13 Build impact (9) (`design/SPEC_refugium_mr1.md` L35219-L35221): "and
`p13s_hot_key_coin_text`'s rule, "`verify`'s parentage check keeps …", is
rewritten to name `b3_verify_hot_key_coin_text`".

Plan §8 (`design/PLAN_build_batch-3.md` L824-L826) and the gate
(`scripts/plan-gate-batch-3.sh` L252-L296, step 12): "(12) the plan: every TRACE
B3 row is in §5's list, every «…» quote of this plan occurs in the spec or
TRACE" (the script reads the plan's `«(.*?)»` spans and requires each, whitespace
collapsed, in the spec or in `design/TRACE_mr_v0_1.md` as they stand in the
working tree).

## What I ran and saw

I did the plan's TRACE edit exactly (the Rule cell of `p13s_hot_key_coin_text`,
TRACE L7458, now reads "...; `verify`'s parentage check: `b3_verify_hot_key_coin_text`
(mr-batch-3 item (6))"). The old clause occurs in TRACE once before (`git show
871b7c7b~1:design/TRACE_mr_v0_1.md | grep -c "rows unchanged but for the call"`
prints 1) and nowhere after, and it is in no other file. Then
`bash scripts/plan-gate-batch-3.sh` (exit 1):

```
[gate] FAIL 12: plan: 21 TRACE B3 rows, 51 gate rows, 87 quotes;BAD «…» quote in neither the spec nor TRACE: "(`jf8_pr64_codec.rs`' rows unchanged but for the call)";
```

Every other step passes or is owed as the plan says (2: 4350 tests run, 4350
passed; 3: 51 rows, 40 PASS at their counts, 11 MISSING; 10: 7 owed lines).
The plan's other quote of that clause, «`verify`'s parentage check keeps», is
still found (the spec's Build impact (9) holds it). This is the only edit in
the plan that deletes text the plan quotes; I checked every other TRACE edit the
plan lists (steps 2, 5, 8) and the new quotes all exist.

## The question

The plan's step 5 deletes a TRACE clause that the plan's own gate step 12 then
cannot find, so step 12 cannot pass at any head from RED 5 on, and plan §4 says
the gate exits 0 after GREEN 6c. How should the build make step 12 pass?

## Options

- **A. Change the plan.** The coordinator reworded plan L291-L293 so the removed
  clause is not in «...», the build base then moves to that plan head (a merge of
  `plan/batch-3`, never a rebase). No code or TRACE change on my side beyond the
  text the plan already directs.
- **B. Change the gate.** A process commit on `build/batch-3` edits
  `scripts/plan-gate-batch-3.sh` step 12 so a plan quote that the plan's own steps
  direct the build to remove is not required to exist: one literal exemption list
  in the script (the single string "(`jf8_pr64_codec.rs`' rows unchanged but for
  the call)"), the check unchanged for every other quote. Its own commit, before
  GREEN 5's follow-up.
- **C. Keep the old clause in TRACE.** The Rule cell of `p13s_hot_key_coin_text`
  gets the plan's new wording and, after it, the old clause as history: "(was:
  `verify`'s parentage check keeps "...: rerun with `--network main`"
  (`jf8_pr64_codec.rs`' rows unchanged but for the call))". Spec Build impact (9)
  only says the rule "is rewritten to name `b3_verify_hot_key_coin_text`", which C
  satisfies; it departs from the plan's word "becomes".
- **D. Leave step 12 failing** and record it. This contradicts the brief ("exit 0
  once nothing is owed").

My recommendation is B: step 12 checks a plan against the spec and TRACE as they
stand before the build, which is the only reason a quote of text the build
deletes can fail; the exemption is one named string, and nothing else changes.

Nothing else is blocked on this stop except step 5's close (its follow-up
commit and the final gate); steps 6a to 8 do not depend on the answer, and I
will continue them from the answer's head.
