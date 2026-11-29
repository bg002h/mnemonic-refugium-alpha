# Build addendum: fold J, slice J3 (loss and theft)

**What this is.** The plan for building spec "Fold J, slice J3"
(`design/SPEC_refugium_mr1.md`, status entry **Fold J, slice J3** and its
**Build impact** (1) to (<NITEMS>); §5f, the texts it rewords in place in
§5c *Root mode* and its procedures, §7 `create` (the J11 line), the new
§7 entry `mr lost-or-stolen`, §7a *Hot device lost or stolen* and §9
Q28), with the three plan must-decides and the cross-verb audit this
plan decides (§3.1 D1 to D4). `design/IMPLEMENTATION_PLAN_mr_v0_1.md` is
frozen at M15; by Brian's ruling of 2026-10-11 every later build gets
its own addendum, authored and reviewed on Opus, which the implementer
(Haiku, high effort) follows with **no judgement of its own**. The spec
is normative: where this plan and the spec disagree, this plan is
wrong, and the implementer stops and asks.

**Status.** Draft for an Opus review. The build starts only after this
PR has passed its review at 0 Critical / 0 Important, every
`J3-PLAN-OPEN` question (§3.2) is answered and the answers' plan fold
has merged (the answers are folded: §3.2, 2026-10-18). Every citation is by file and function, with the line at
the base `1ae6382c` (master; the code of this branch's head); step 0
re-resolves the main ones before anything is edited.

**How to read it.** §1 scope, base and inputs; §2 the items and where
each is built; §3 the decisions this plan made, the questions it leaves
open and the deferred minors it re-grades; §4 how tests are written
(every row, its file, its home step); §5 the steps, each with its
commands, expected output and edit blocks; §6 "Stop and ask"; §7 gate
coverage; §8 step 1's edit blocks (the GREEN steps' blocks sit in their
steps). **Every file change is an edit block**, applied by
`scripts/plan-edits.py` (its grammar is in its docstring) with the
step's letter; a new file is created by a `touch` line of its step's
run block first, and the generated files (`fold_j_pages.in`, thirteen
kit vectors) are written by committed generators whose output's sha256
the step pins (§3.1 D5). There is no change in prose.

**Reading this plan as its implementer.** Do exactly what each step
says, in order, and nothing else. Every command is given whole; every
expected output is given. When an output differs, or a step is silent
on what to do, **stop and ask** (§6); never choose.
