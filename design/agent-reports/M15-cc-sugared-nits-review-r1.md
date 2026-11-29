# M15 cc-sugared nits fold: adversarial review r1

Scope: git diff 67ab15f..HEAD (run.sh coldcard_file/sugared_desc/stage_register, selftest.sh). Read-only.
Selftest: `bash scripts/signet-rehearsal/selftest.sh` = 82/82 passed. No bitcoind in the container, so Core behaviour below is reasoned, not run.

## Per-finding verdicts
- n-r3-1 (comment), n-r3-2 (die message): addressed; test t_cc_file_core_rejects_message_names_bip388 pins the message.
- M-1 (address-mismatch coverage): addressed. STUB_DERIVE_DIFF makes the tv:older text derive another address. Test asserts only "exit non-zero and no file", not that the mismatch die fired (see Minor 3).
- M-2 (sugared branch not unchecked): addressed in code, but see Important 1 (false-die on tr with UNSPENDABLE).
- M-3 (warn on BIP 388 fallback): addressed; test asserts WARNING.*BIP 388 and `template:` file.
- N-1 (fail closed): addressed for the no-tpub case; partial-swap clause untested and one gap (Minor 2).
- N-2 (bare 0/1 tripwire): addressed, but regex over-matches (Minor 1).
- m-r2-1 (empty desc file): addressed (run.sh `[ ! -e "$df" ] || [ -s "$df" ] || die`); test checks "empty" + no file.
- n-r2-1 (stale output): addressed (`rm -f "$out"` at top of coldcard_file; stage_register also rm -f "$D/reg/$ccn.txt"). Test is real: STALE file must vanish.
- stage_register reorder (cc_name_for before coldcard_file): correct. `ccn=$(...) || exit 1` is safe under set -e; a bad CC_WALLET now stops before any Core call and removes the old named copy. No ordering dependency on coldcard_file.

## set -e / pipefail
No pitfalls found. Every `[ ] || [ ] || die` chain ends in die (exit), so a false middle test cannot abort silently; `sd=$(...) || die`, `sinfo=$(...) || sinfo=` are guarded; `grep -qE ... "$out"` sits in an `if`, so a no-match does not trip -e; `[ -z "$sinfo" ] || [ -n "$info" ] || die` is fine when sinfo is unset because of the earlier `sinfo=` only inside the `if [ -s "$df" ]` block (later uses use `${sinfo:-}`; note line `[ -z "$sinfo" ]` is inside that block, where sinfo is always assigned, so no unbound-variable error).

## Findings

### Important 1 — new M-2 die can break a legitimate tr(UNSPENDABLE(liana)) template (run.sh:364)
`[ -z "$sinfo" ] || [ -n "$info" ] || die "... Core parses the Coldcard descriptor ... but not the policy text"`.
For the tr templates (spec 5390, 6953: `tr(UNSPENDABLE(liana),{...})`) the policy text/template carries the literal `UNSPENDABLE(liana)`, so `$info` (getdescriptorinfo of the substituted template) is empty: Core rejects it. The --as descriptor text, however, spells the internal key as an ordinary xpub (md builds it as an xpub with the NUMS point and a derived chain code, spec 5390). If sugared_desc succeeds on it (the internal key is swapped, or is a listed policy key), Core parses `sd`, `$sinfo` is non-empty and `$info` empty, so the run now dies. Before the change this was the valid "write the sugared text, nothing to compare" path; the stale comment at run.sh:300-303 ("when Core parses neither text") also assumes both fail for tr. If instead sugared_desc already dies on the origin-less NUMS key ("an origin-less key that is not one of the policy's"), the tr path was never reachable and the fix is harmless; either way the behaviour for tr is unverified and no selftest covers a tr template with the real descriptor text.
Failure scenario: M15 run with a Liana tr template -> `die ... cannot check it is the same script` at register, run FAILs where it previously produced a file.
Suggested: make M-2 conditional on the template not containing `UNSPENDABLE(` (or compare the receive address against the descriptor text mr printed, `receive:` line / Core's own address, instead of the policy text), and add a selftest with a tr stub. Verify against real Core on the regtest/signet box.

### Minor 1 — bare 0/1 tripwire regex over-matches (run.sh:371, :373)
`grep -qE '[(,][01][),]'` also matches `multi(1,`, `thresh(1,`, `sortedmulti(1,`, `multi_a(1,`, `older(1)`, `after(1)` (spec 8262, 6188, 10023 all use such forms). Result: a spurious "bare 0/1 terminal ... Coldcard refuses" WARNING on every 1-of-N template, which trains the operator to ignore the one warning that matters. Only a warning (no FAIL), and no negative test exists. Suggest anchoring on terminal position: `[,(]` preceded by a non-`older|after|multi|thresh` context, e.g. strip `(multi|sortedmulti|multi_a|thresh|older|after)\([01][,)]` first, then grep.

### Minor 2 — N-1 check has a gap (run.sh sugared_desc)
`re.search(r"/\d+/\*", out)` only catches keys written `.../<digits>/*`. A key left as `xpub.../*` (no chain index), `.../6h/*`, or a non-tpub key with a different path shape passes silently when at least one tpub was swapped. Also the partial-swap clause (one tpub swapped, one xpub left) has no selftest; t_cc_file_unswapped_keys_die only hits the `subs == 0` clause. No false-FAIL on tr/NUMS or multi-key repeats from this assertion: swapped records end in `/<m;n>/*`, origin paths end before the tpub, and NUMS hex internal keys are neither matched nor flagged. (Repeated same key at several positions swaps each occurrence; chain != m already dies, pre-existing.)

### Minor 3 — several new selftests are weak on the reason for failure
t_cc_file_address_mismatch_dies, t_cc_file_unswapped_keys_die, t_cc_file_failure_removes_stale_output assert only non-zero exit plus no file. The stale-output test's descriptor has a `change:` line and no `receive:`, so sugared_desc dies on an AttributeError (None.group) rather than a designed message: the test passes, and the stale-removal assertion is genuine, but the die path is accidental. Pin the message (`grep -q "receive 0"`, `grep -q "not swapped"`) so a regression to a different early die cannot keep them green. Also a missing `receive:` line should give a deliberate die, not a Python traceback (pre-existing).

### Nit 1 — warn() text says "$out has a bare 0/1 terminal" for the policy-spelling branch only when the spelling is present; fine, but the BIP 388 fallback warning claims the file "may hold" bare terminals without checking `$t`; use the same grep to say so definitely.
### Nit 2 — comment at run.sh:300-303 and the header comment should state the tr/UNSPENDABLE outcome explicitly once Important 1 is settled.

## Vacuity check
Not vacuous: M-2, empty-file, stale-output, bip388-warn, policy-spelling-warn and message tests each fail if their code is removed (checked by reading what each depends on). Weakest: M-1 and N-1 (Minor 3).

## Verdict
No Critical. One Important (unverified tr regression from M-2); fold Important 1 before relying on the Liana tr rehearsal case.
