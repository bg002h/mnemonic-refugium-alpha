# M15 cc-sugared review r2: fold 759e3e0 (branch m15-cc-sugared)

Reviewer: independent adversarial (Opus), read-only. Scope: `git diff origin/claude/project-thread-o0042a..HEAD --
scripts/signet-rehearsal`. Work copies are in `/scratch/m15-offline/rev-sugar2/`. `harness.sh` is r1's harness
pointed at the fold's `run.sh`, run against real privsignet Core (read-only `getdescriptorinfo`/`deriveaddresses`).

**Verdict: 0 Critical / 1 Important / 2 Minor / 1 Nit. I-1 is only partly closed:** the fold closes the
conversion-failure path, but the Core-rejects-the-sugared-text path still writes the 0/1 spelling with rc=0.

## Paths through coldcard_file (run.sh:340-364), each run with real Core on the q13-addwait policy

| desc file | conversion | Core on `$sd` | Core on `$d` | result |
|---|---|---|---|---|
| present (real) | ok | ok | ok | rc=0, sugared `tv:older(3)` file, **byte-identical to m15-7581-tv.txt** |
| present, A (origins swapped) | ok | ok | ok | dies: receive 0 mismatch |
| present, B (`older(4)`) | ok | ok | ok | dies: receive 0 mismatch |
| present, D (chain 8) | fails | — | — | dies: "cannot build ... receive chain 8 is not the policy's 6" |
| present, F (no `receive:`) | fails | — | — | dies with the python traceback |
| present, G (origin-less seat key) | fails | — | — | dies: "an origin-less key that is not one of the policy's" |
| **present, U (`tx:older(3)`)** | ok | **rejects** | ok | **rc=0, BIP 388 text with `and_v(v:older(3),1)`** (I-r2-1) |
| present but empty (E) | skipped (`-s` false) | — | ok | rc=0, policy text `and_v(v:older(3),1)` with no warning (m-r2-1) |
| absent | — | — | ok | rc=0, policy text `and_v(v:older(3),1)` (intended fallback) |
| absent | — | — | rejects | BIP 388 text (pre-existing; r1 M-3) |

- `sinfo` is in the `local` list (run.sh:341: `... info sd sinfo a1 a2`). A bare `local sinfo` creates an unset
  local, and `localvar_inherit` is off by default, so no value can leak from an earlier call or a caller. Under
  `set -u`, `${sinfo:-}` (353) is safe.
- `sd=$(...) 2>"$df.err" || die` (350): the `||` exempts the substitution from errexit, and `die` is an explicit
  `exit 1`. Cases D/F/G show the python message reaches die's text, so the redirection captures the
  substitution's stderr. Lines 345 and 351 are `&&`/`||` lists that cannot trip errexit. `addr0` failure handling
  is unchanged from r1 (verified there).
- Register stage (run.sh:269-270): when `mr member --as descriptor` fails, the stage prints its stderr and dies
  before `coldcard_file`, so no cp happens. On success, `desc-e-s.txt` is non-empty and the table above applies.
  In `crates/mr-cli/src/member.rs:266`, `Form::Descriptor` uses the same seating/`filled` as `Form::Policy`, with
  the same HAND/TIP args. I found no template that `--as policy` accepts and `--as descriptor` refuses, but I did
  not enumerate every one.

## Important

### I-r2-1 (residual of r1 I-1): Core rejecting the sugared descriptor still yields the 0/1 spelling with rc=0 (run.sh:351, 359-362)

Line 351 is `sinfo=$(cli getdescriptorinfo "$sd" 2>/dev/null) || sinfo=`. With a present desc file, line 359's
`elif` is false, so the `else` branch writes the BIP 388 text. That text carries the template, which is
`and_v(v:older(3),1)` here, and the function returns rc=0. Core's error is discarded. This happens even when Core
**parsed the policy text** (`info` is non-empty), which is the case where "Core cannot parse this template" is
false and the right answer is to stop. r1's I-1 fix named this explicitly ("a failure of `sugared_desc` **or of
`getdescriptorinfo "$sd"`** should die"). The comment at 346-348 says "never the policy's 0/1 spelling in its
place", which does not hold on this path.

Proof: case U (`tv:` → `tx:` in the real q13-addwait desc, so it converts but Core rejects it), via
`/scratch/m15-offline/rev-sugar2/harness.sh`. Result: `rc=0`, and the file is
`# BIP 388 policy ...` / `template: wsh(andor(pk(@0/<6;7>/*),and_v(v:older(3),1),...))` plus keys.
`stage_register` would then copy it to the device name and prompt for registration.

Triggers: mr's sugared output drifts into a form Core cannot parse, or a transient RPC failure hits the second
`getdescriptorinfo` but not the first. The impact class is the same as r1 I-1: no funds risk, but the step
reports success with a file the Coldcard refuses.

Coverage: the selftest stub's `STUB_GDI` is all-or-nothing, so no test can tell `$sd` and `$d` apart. Mutation
`m-elif` drops the `[ ! -s "$df" ]` guard, which reopens the old I-1 shape for this path, and it fails no new test.

Fix: on line 351, when `[ -n "$info" ]` and Core rejects `$sd`, die with Core's message (capture its stderr
instead of `2>/dev/null`). Allow the BIP 388 fallback only when both are unparseable. Add a test: give the stub
`getdescriptorinfo` a way to reject only descriptors containing `tv:`, then require `coldcard_file` to die and
write no file.

## Minor

### m-r2-1 Empty desc file silently takes the 0/1 policy spelling (run.sh:349, 359)

`[ -s "$df" ]` treats an existing but empty desc file like an absent one, and line 360 writes `and_v(v:older(3),1)`
with rc=0 and no warning (case E above). In `stage_register` this happens only if `mr member --as descriptor`
exits 0 with empty stdout. r1's fix also asked for a warning on the policy-spelling fallback; the fold has none.
Fix: in `coldcard_file`, die when `$df` exists but is empty, and `warn` when the policy spelling is written.

### m-r2-2 The new test covers the conversion path only (selftest.sh:607-618)

Mutations on copies (`/scratch/m15-offline/rev-sugar2/m-*`, full selftest each):

| mutation | t_cc_file_bad_descriptor_dies |
|---|---|
| nodie: `|| die` → `|| true` at 350 | **FAIL** (caught) |
| nochain: `if chain != m:` → `if False:` | **FAIL** (caught; closes r1 M-1's wrong-chain half) |
| noorig: unknown origin → `keys[0]` | **FAIL** (caught) |
| elif: drop `[ ! -s "$df" ]` from 359 | ok (not caught, see I-r2-1) |

Every mutant also failed `t_cc_named_sign_py_*` and `t_jade_py_exit_codes`, including `elif`. Those failures are
copy artifacts: the mutant directories lack the sibling `.py` files. So the new test can fail and does guard the
fold's die. The gap is the Core-rejection path, and fixing I-r2-1 fixes this too.

## Nit

- n-r2-1 run.sh:350/270: when `coldcard_file` dies, the previous run's `coldcard-e-s.txt` and device-named copy
  stay in `reg/`, and they may be 0/1 files from before this branch. An operator who reruns after a die could
  pick up the stale file. Suggestion: `rm -f "$out"` at the top of `coldcard_file`.

## Resolution of r1 I-1

**Partly closed.** Closed: a `sugared_desc` failure on a present desc file now dies with the python message
(D, F and G proven on real Core; the new test catches the reverted fold). **Still open:** a present desc file
whose converted text Core rejects falls through to the 0/1 BIP 388 text with rc=0, even when Core parses the
policy text (I-r2-1).

r1 M-1 to M-3 and the Nits are not made worse. The M-1 wrong-chain half is now covered by the new test.

**Verdict: 0 Critical / 1 Important / 2 Minor / 1 Nit — not green (I-r2-1 blocks).**
