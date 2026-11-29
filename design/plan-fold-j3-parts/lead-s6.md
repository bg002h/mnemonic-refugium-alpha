## 6. Stop and ask

"Stop and ask" means: stop, write what you saw in the status file
`/scratch/code/shibboleth/refugium-coordinator/coordinator/status/mr-fold-j3-build.md`
(its format: `README.md` in that directory; commit it and push it to the
branch `coordinator`, as step 13's block does), and ask Brian; do not
choose. Stop when:

1. Step 0's checks print anything but their expected lines (a citation
   moved, a `J3-PLAN-OPEN` question unanswered, the toolchain not 1.85.0,
   the baseline not green).
2. An edit block does not apply (`plan-edits` exits 1): never edit the
   block or the file by hand to make it apply.
3. A step's run prints `step-FAIL`, or any line of its expected output
   differs (a count, an exit code, a hash).
4. A row passes at RED (its test does not check its rule), or a row
   homed at or before the current step fails only because a later
   step's code is missing (§4.2).
5. A row cannot be run as its text says (a fixture command refused for
   a reason the row does not name; a value no output prints; two
   readings): never adapt the row (§4.1).
6. A printed command (a refusal's remedy, AT47's or AT48's command, the
   older-epoch line's, a page's) fails when run as the row fills it.
7. Any count differs from the expected one (tests run, rows matched,
   TRACE rows, edits applied), or a gate run exits non-zero.
8. Any choice the plan does not make: a name, a text, an order, an edge
   case, a file. The plan's texts are the spec's; a spec text that reads
   two ways is a question, never a choice.
