# M15 cc-sugared — independent review r3 (after fold 657a1cd)

Scope: `git diff origin/claude/project-thread-o0042a..HEAD -- scripts/signet-rehearsal` at 657a1cd, branch
m15-cc-sugared. The question: are r1 I-1 and r2 I-r2-1 closed, and is there any new Critical or Important?
Work copy: `/scratch/m15-offline/rev-sugar3/` (HEAD run.sh/selftest.sh/*.py, `harness.sh` = r2's harness
repointed, real Core 31.1 on /scratch/bitcoin-privsignet, read-only RPCs only).

**Verdict: 0 Critical / 0 Important / 0 Minor / 2 Nit. I-1 and I-r2-1 are closed.**

## Paths through coldcard_file (run.sh:340-365), with real Core

`df` = desc file, `info` = Core on the policy text `$d`, `sinfo` = Core on the converted text `$sd`.

| case | df | conversion | sinfo | info | result (run) |
|---|---|---|---|---|---|
| q13-addwait real | present | ok | ok | ok | rc=0, `tv:older(3)` device-key file (live byte-identity to m15-7581-tv.txt already verified by controller) |
| A origins swapped | present | ok | ok | ok | dies: receive 0 mismatch |
| B `older(4)` | present | ok | ok | ok | dies: receive 0 mismatch |
| D chain 8 | present | fails | — | — | dies: "receive chain 8 is not the policy's 6" |
| F no `receive:` | present | fails | — | — | dies with the python traceback |
| G origin-less seat key | present | fails | — | — | dies: "an origin-less key that is not one of the policy's" |
| **U `tx:older(3)`** | present | ok | **rejects** | ok | **dies (rc=1): "Core rejects the Coldcard descriptor ... but parses the policy text"; reg/ holds no coldcard-1-1.txt** |
| P0+U (policy `after(0)`, desc `tx:`) | present | ok | rejects | rejects | rc=0, BIP 388 template with `and_v(v:older(3),1)`. Core parses neither form, so the target property allows it (r1 M-3, deferred) |
| P0 + real desc | present | ok | ok | rejects | rc=0, sugared text written without the receive-0 check (r1 M-2, deferred; unchanged) |
| E empty desc | empty | skipped | — | ok | rc=0, policy text `and_v(v:older(3),1)` (r2 m-r2-1, deferred; unchanged) |
| absent desc | absent | — | — | ok | rc=0, policy text (the intended fallback) |
| q13-twoseat real | present | ok | ok | ok | rc=0, sugared file, byte-identical to the recorded coldcard-2-0.txt |
| q13-pruned real | absent | — | — | ok | rc=0, policy text, byte-identical to the recorded coldcard-0-1.txt |
| work/tr (NUMS internal key) | present | ok | ok | ok | rc=0, sugared file with the address check, byte-identical to the recorded coldcard-0-1.txt |

So with a non-empty desc file, the function now does one of three things. It writes the converted text after
Core's receive-0 equality check. It stops the run. Or it writes the BIP 388 file, but only when `info` and
`sinfo` are both empty. The only remaining way to get the 0/1 spelling with descriptor text present is the
"neither parses" case, which the target property allows. The new line (353) is `A || B || die`: it cannot trip
errexit, and `die` is an explicit exit. `sinfo` is a function local, so `${sinfo:-}` stays safe on the
absent-desc path. Since the new die line, the `[ ! -s "$df" ]` guard at 360 is redundant for a present desc
file, but harmless.

## Mutation testing (full selftest per mutant, each a complete copy with the .py siblings; base 73/73)

| mutant | change | result |
|---|---|---|
| m-nodie2 | delete the new die line (353) | 72/73: **t_cc_file_core_rejects_sugared_dies FAIL** |
| m-invert | `[ -z "$info" ]` → `[ -n "$info" ]` | 65/73, incl. **core_rejects FAIL** |
| m-siinfo | `\|\| sinfo=` → `\|\| sinfo=$info` | 72/73: **core_rejects FAIL** |
| m-revert | run.sh at 657a1cd^ | 72/73: **core_rejects FAIL** |
| m-nodie1 | sugared_desc `\|\| die` → `\|\| true` | 72/73: **t_cc_file_bad_descriptor_dies FAIL** |
| m-skipdf | `if [ -s "$df" ]` → `if false` | 69/73: both new tests + added_wait_no_bare_01 + register_writes_descriptor_text FAIL |

Each new test fails on its own mutation. No copy artifacts this time: every mutant fails only the
expected tests. The stub's `STUB_GDI_REJECT` match works, because the addwait stub's desc text carries
`tv:older` and the policy text does not (m-nodie2 shows the test would otherwise see a written file).

## Critical
None.

## Important
None.

## Minor
None new.

## Nit

- **n-r3-1 run.sh:349 (and 303): the comment names a case that does not reach the fallback.** "only when Core can
  parse neither (an UNSPENDABLE(...) tr())". The real tr fixture (`/scratch/m15-offline/work/tr`, `script:
  tr(UNSPENDABLE(liana),...)`) has a NUMS tpub as `@0`, so Core parses both forms and it takes the sugared,
  address-checked branch. The BIP 388 fallback is reached only when Core rejects both texts (e.g. P0+U above, or
  Core down: r1 M-3). Fix: reword it as "only when Core parses neither text".
- **n-r3-2 run.sh:353: the die message says "refusing the policy's 0/1 spelling" for every template**, including
  ones without 0/1 terminals (twoseat, pruned). There the refused fallback would have been a plain BIP 388 file.
  Stopping is still right, because Core disagreeing with mr's own descriptor text is an inconsistency, but the
  message misdescribes it. Fix: "... refusing to fall back to the BIP 388 text".

## Resolution

- **r1 I-1: closed.** A conversion failure on a present desc file dies with python's message (D, F and G on real
  Core; m-nodie1 caught). The Core-rejection residue is closed by the line below.
- **r2 I-r2-1: closed.** When Core rejects `$sd` but parses `$d`, the run stops and writes no file (U on real
  Core: rc=1, no coldcard file). The new test catches deletion, inversion, the `sinfo=$info` substitution and a
  full revert.
- Deferred items r1 M-1..M-3, N-1..N-2 and r2 m-r2-1, m-r2-2, n-r2-1 are not made worse. m-r2-2 (coverage of the
  Core-rejection path) is in effect resolved by the new test.

**Verdict: 0 Critical / 0 Important / 0 Minor / 2 Nit. Green on this question.**
