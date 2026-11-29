# Build addendum: mr-batch-2 (twelve printed-command and wrong-data fixes)

**What this is.** The plan for building spec §12, "mr-batch-2: twelve
printed-command and wrong-data fixes" (`design/SPEC_refugium_mr1.md`, its
**Build impact** (1) to (14) and the sections its items name: §4
*Admission*, §5c, §5d, §6, §7 `create`, `upgrade` and `address`; errata
E60), with every point the spec leaves to the plan decided here (§3.1).
`design/IMPLEMENTATION_PLAN_mr_v0_1.md` is frozen at M15; by Brian's ruling
of 2026-10-11 every later build gets its own addendum, authored and
reviewed on Opus, which the implementer (Sonnet, xhigh effort) follows
with **no judgement of its own**. The spec is normative: where this plan
and the spec disagree, this plan is wrong, and the implementer stops and
asks.

**Status.** Ready for review. Written against the spec PR's frozen head
`c2a004aa` (branch `spec/batch-2`, mr PR #115: reviewed r1 to r3, frozen
by the thrash breaker, and not on master by design) plus this plan's
plan-owned edits (§3.4: review r3's three Importants); every line, row and
path cited here is read on this plan's branch `plan/batch-2`. This plan's
PR targets master, lands with the mr-batch-2 build PR and is never merged
alone; its CI is red on the 3 spec-reading tests (§1) by design. The
build starts only after this plan has passed its review at 0 Critical / 0
Important and every `B2-PLAN-OPEN` question (§3.2) is answered.
**Changed by the coordinator (Brian, 2026-10-28):** the plan author's own
commit series is the build (branch `build/batch-2`): no plan review and no
Sonnet transcription follow. This plan is that build's record and the
independent whole-diff review's map: §2 (each Build impact item and the
step that builds it), §4.3 (each row, its home and the mutations that kill
it) and §4.5 (the mutations).

**How to read it.** §1 scope, base and inputs; §2 the items and where
each is built; §3 the decisions this plan made, the questions it leaves
open, the deferred minors and the plan-owned edits; §4 the tests (every
row, its file, the step where it first passes, the one-line mutation it
kills); §5 the steps, each with its commands, expected output and edit
blocks; §6 "Stop and ask"; §7 what the gate does not cover; §8 step 1's
edit blocks (each GREEN step's blocks sit in its step). **Every file
change is an edit block**, applied by `scripts/plan-edits.py` (its
grammar is in its docstring) with the step's letter; a new file is
created by a `touch` line of its step's run block first. One output is
written by a command, never by hand, and pinned by its SHA-256:
`fold_j_pages.in` (step 4, the spec's generator, Build impact (5)). There
is no change in prose.

**Reading this plan as its implementer.** Do exactly what each step
says, in order, and nothing else. Every command is given whole; every
expected output is given. When an output differs, or a step is silent
on what to do, **stop and ask** (§6); never choose.
