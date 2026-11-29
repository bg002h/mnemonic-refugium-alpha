# M15 cc-sugared review r1 — commit 0641365 (branch m15-cc-sugared)

Reviewer: independent adversarial (Opus), read-only. Scope: `git diff origin/claude/project-thread-o0042a..HEAD`,
`scripts/signet-rehearsal/{run.sh,selftest.sh}`. Work copies and proofs under `/scratch/m15-offline/rev-sugar/`.

**Verdict: 0 Critical / 1 Important / 3 Minor / 2 Nit.** No file with a script different from the member's was
produced in any case tried; the same-script check fails closed on real Core. The Important is a silent fallback to
the refused `and_v(v:older(N),1)` spelling.

## What was verified (by running it)

- Firmware `tag-miniscript.py:1171` `WRAPPERS = [A, S, C, T, D, V, J, N, L, U]`: all ten wrappers, so every
  rust-miniscript sugar wrapper (`t:` = and_v(X,1), `l:` = or_i(0,X), `u:` = or_i(X,0)) is accepted. The parser
  (`read_from`, 174-193) splits `tv:older` into wrappers `tv` and applies them in reverse, which is correct.
- The extracted `sugared_desc` python run on the real outputs, checksummed by privsignet Core (tip 190):
  - q13-addwait → `...tv:older(3)...#h0lp7rh8`; the full `coldcard_file` run (harness.sh with real Core) is
    **byte-identical** to `m15-7581-tv.txt`.
  - q13-twoseat → `#u9auglmt`, identical to `m15-d5ce-e2s0.txt`. This covers two keys sharing fingerprint
    9a6a2580 at different paths: the mapping is by full origin, so they are not confused.
  - work/tr (NUMS internal key, origin-less) → the bare-key branch maps the NUMS xpub, which is the same text in
    card and device form. Output matches the existing coldcard-0-1.txt body.
- Adversarial desc variants through the real `coldcard_file` with real Core:
  - A, origins swapped between seats → **dies**: "sugared descriptor's receive 0 (...) is not the policy's (...)".
  - B, a different template (`older(4)`) → **dies**, same message.
  - D, F, G, C → see I-1 below.
- `addr0` against real Core on a `<M;N>` descriptor returns the nested array; the jq picks receive index 0. A
  forced `deriveaddresses` failure (CORE wrapper) exits non-zero under errexit and writes no file.
- h vs ' normalisation is applied on both sides. An uppercase fingerprint or an origin with no path fails closed
  (`exit`), because the origin-less branch requires an exact match in `bare`.

## Important

### I-1 Silent fallback to the refused spelling when `sugared_desc` fails on a present desc file (run.sh:346-353)

`if [ -s "$df" ] && sd=$(sugared_desc ...) && sinfo=...; then ... elif [ -n "$info" ]; then echo "$d#..."`: any
python failure falls through to the policy-text branch. That branch writes `and_v(v:older(3),1)` with rc=0, and
`stage_register` then copies the file to the device name and asks the operator to register it. The comment says
the fallback is meant for "without --as descriptor text", but `stage_register` always writes a non-empty desc
file (or dies), so in practice the fallback fires only when mr's two outputs disagree or mr's format drifts.
Those are exactly the cases that should refuse.

Proof (real Core, `harness.sh`, q13-addwait policy and a mutated desc). Each case printed rc=0 and a
`coldcard-1-1.txt` containing `and_v(v:older(3),1)`:
- D, receive chain 8 vs policy 6: python prints "receive chain 8 is not the policy's 6". This is an mr
  inconsistency, swallowed.
- F, no `receive:` line (format drift): python raises `AttributeError: 'NoneType' object has no attribute 'group'`.
- G, a seat key without its origin: "an origin-less key that is not one of the policy's".
- The same path covers a template with more than one `<M;N>` pair.

Impact: the script is still the member's, so no funds risk. The Coldcard refuses the import on the device, but
the run.sh step has already reported success, which defeats the commit's purpose (no bare 0/1 file). The
selftests cannot catch format drift because they use stubs.

Fix: when `[ -s "$df" ]`, a failure of `sugared_desc` or of `getdescriptorinfo "$sd"` should `die` with the
python message. Keep the `$d` branch only for a missing or empty desc file, and make it warn that the file uses the
policy spelling. Add a selftest: addwait stub with a wrong receive chain → `coldcard_file` must fail.

## Minor

### M-1 The same-script check and the chain check survive mutation: no test can fail on them (selftest.sh:26, 594-609)

The stub `deriveaddresses` always returns `["tb1qx"]`, so `a1 = a2` always holds in tests. Mutations on copies
(`/scratch/m15-offline/rev-sugar/m-*`, full selftest each run):

| mutation | selftest result |
|---|---|
| nocheck: delete the `die` on address mismatch | **71/71 passed** |
| nochain: `if chain != m:` → `if False:` | **71/71 passed** |
| noswap: keep card-form keys | t_cc_file fails, 70/71 |
| swapseat: shift keys one seat | t_cc_file fails, 70/71 |
| mm: `<m;m>` | t_cc_file fails, 70/71 |
| nodesc: drop `--as descriptor` from register | t_register fails, 70/71 |
| fallback: `sugared_desc` always false | both new tests fail, 69/71 |

The check works live (A and B above), so this is coverage only. Still, it is the one guard against a wrong key in
a seat, and a refactor could silently break it. Fix: give the stub an env var such as `STUB_DERIVE_SEQ` that
returns different addresses for the sugared and policy descriptors, and add a test that `coldcard_file` dies on
it. Add a wrong-chain test as well (also needed for I-1).

### M-2 The same-script check is skipped whenever Core cannot parse the policy text (run.sh:345-351)

If `info` is empty but `sinfo` is not, `$sd` is written unchecked. `info` is empty when `$d` still contains `@`,
when Core rejects it, or when a transient RPC error hits the first `getdescriptorinfo` but not the second. No
real template reaches this today: the tr preset's template carries the NUMS xpub, so Core parses it (verified on
work/tr). This is a latent hole, not a live one. Fix: require `[ -n "$info" ]` before taking the sugared branch.
For example, die with "cannot check the sugared descriptor against the policy text" when `sinfo` is set and
`info` is not. The BIP 388 template fallback stays for the case where neither parses.

### M-3 BIP 388 template fallback still carries the bare 0/1 template (run.sh:354-355)

When neither text parses (e.g. Core down), the file is `template: wsh(andor(...,and_v(v:older(3),1),...))` with
keys, again rc=0. This existed before the commit; the commit's header comment now claims "no bare 0/1" without
qualifying this branch. Fix: die rather than write a file when Core is unreachable, or at least warn.

## Nit

- N-1 run.sh:336: if no key matches the `tpub...` regex, `re.sub` returns `rec` unchanged: card-form keys,
  single-path `/6/*`, no `<M;N>`. The address check would then pass, because the pubkey and chaincode are the same
  and receive 0 is equal. This cannot happen while `mr()` hard-codes `--network signet` (keys are always tpub),
  but an assertion would make it fail closed under any prefix. Suggestion: count substitutions against
  `len(keys)` (or the number of keys in rec) and assert that `rec` contains no `/\d+/\*` after substitution.
- N-2 Nothing in run.sh asserts at runtime that the written file has no bare `0`/`1` terminal. Only the selftest
  checks `no_bare_01`. A one-line `grep -qE '[(,][01][),]'` → warn in `coldcard_file` would catch a future mr
  sugar that keeps a bare terminal (e.g. `andor(X,1,Y)`). The spec PR owns the shape question; this is just a
  tripwire.

## Not findings (checked)

- A key appearing in several seats: same origin and same key, so the dict collision is harmless.
- Two different keys claiming one origin: last-wins in `by_origin`, but the address check dies (case A class).
- An xpub that is a substring of another: the lookup is an exact dict/set match on the full token; no substring
  matching.
- The change chain is not N = M+1: N is read from the template's single pair, not computed.
- errexit/pipefail: `sd=$(...)` inside the `if` condition is exempt. An `addr0` failure in the body exits
  non-zero (Core's message on stderr, no file written). If errexit is suppressed by a caller, the
  `[ -n "$a1" ]` guard dies instead.
- Register stage / Jade route: unchanged except for the extra mr call, which uses the same `HAND`/`TIP` args. The
  real q13 desc files show the tip line, so the args are accepted. The Jade route reads only the policy file.
