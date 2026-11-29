## 6. Stop and ask

Stop, write what you ran and what it printed, and ask the coordinator,
when any of these happens; never choose, never "fix" a block by hand:

- a command's output differs from the expected output the step gives
  (an exit code, a count, a Summary line, a SHA-256, a checker line, a
  `plan-edits` line);
- an edit block does not apply (`plan-edits` exits 1): never edit the
  file to make it apply;
- a test fails that its step does not expect, or a row passes at RED
  that step 1.6 does not name (its test does not check its rule);
- `cargo clippy --version` is not `clippy 0.1.85 (4d91de4e48 2025-02-17)`;
- the Core binary of step 7 is missing (do not claim the regtest step);
- a step is silent on what to do, or two of its sentences disagree, or
  this plan disagrees with the spec (the spec wins; the plan is wrong);
- anything would make you edit `crates/*/src`, a test, the spec, TRACE or
  FOLLOWUPS other than through this plan's blocks and commands.

## 7. What the gate does not cover

**What the plan's own gate ran.** {{GATERAN}}

**What the gate does NOT cover.**

{{NOTCOVERED}}
