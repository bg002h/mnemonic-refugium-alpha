C=0 I=0 M=0 N=2

# Whole-diff review r2: JF7 R7-2 review r1 fold

Range `b84460bb..80ccac37` (RED `dd9f738b`, GREEN `05edde15`, docs `8286bb95`, report `80ccac37`) and toolkit `d235da70`. Worktree `mnemonic-refugium-recheck-r72` at `80ccac37`, read-only. Probes and scratch copies were deleted; `git status` is clean.

**Verdict.** M-1 is closed, and the other findings of r1 are folded. The single-candidate arm is reachable, and it refuses correctly by half. The two Nits are documentation.

## Critical

None. Q3's arm is reachable and exports no contradicted seating (Verified, Q3).

## Important

None.

## Minor

None.

## Nit

**N-1. The FOLLOWUPS and E57 say the single-candidate arm's "reachability is unestablished". It is reachable.**
- Where: `design/FOLLOWUPS.md` (the added "R7-2 review r1 follow-ups" line); `design/SPEC_ERRATA_mr_v0_1.md` E57 "R7-2 review r1 fold", M-2 finding; arm at `crates/mr-cli/src/export.rs:2417`.
- Scenario: `wsh(sortedmulti(2,@0,@1,@2))` with `--no-fingerprints` and one shared origin path. Give all three plates with `--try-seatings`. The sorted group dedupes to one seating, so `n_all == 1` with an undecided group (`several` true), which the rule path skips.
- A test of that shape closes the follow-up. The refusal also holds without the arm, because the general all-dropped text refuses, so no funds effect.

**N-2. The manual says "the same `checks nothing` warning" for a case with two spec forms.**
- Where: toolkit `d235da70`, `docs/manual/src/40-cli-reference/45-mr.md`.
- The sentence reads "When every candidate leaves a seat without a key, no value can be checked, and each is ignored with the same `checks nothing` warning, once."
- The binary gives a value whose own seat no kept candidate fills the other spec form: "seat @<i>: nothing fills it, so `--seat-check` value <p> checks nothing".
  - I saw this in the two-plates probe: value 1 gave "…checks nothing: seat @2 has no key in this run", and value 2 gave "seat @2: nothing fills it, so … checks nothing".
- Both forms are the spec's and both say `checks nothing`, so this is only the word "same".

## Verified

**Q1, M-1.**
- Wording matches spec §7 `--seat-check` (L15460-15464, L15528-15531) byte for byte. `candidate_warnings` (`seating.rs`) reuses `no_key_warning` for the first form. The "nothing fills it" form is the same string as in `apply_seat_checks`.
- Once per value: the row asserts `matches(..).count() == 1` for values 1 and 2. At GREEN the `jf7_spec59` file gives 20 of 20 passed.
- The call site is only in the candidate path (`export.rs:2432-2434`), after the all-dropped refusal. The non-candidate path warns through `apply_seat_checks`, so there is no double warning. `candidate_warnings` returns nothing when any kept candidate holds every key.
- RED at `dd9f738b`:
  - Built from `git archive` into a separate source dir with its own target dir.
  - The row fails at `jf7_spec59.rs:358`, the count assertion (`left: 0`, `right: 1`), after `code(&o, 1)` at 356 passed.
  - That is its own reason, not the 32-hex parser. The other 19 rows passed there.
- False warnings, probed with a sortedmulti shared-path card, three plates and two plates (a correct value and a wrong-family value at each seat):
  - With all three plates: no warning with correct values.
  - With two plates: the warnings above, each true (no candidate is complete).
  - I did not construct a run mixing complete and keyless candidates (needs fingerprint-failing seed candidates). By reading, a dropped complete candidate would leave only keyless ones and the value would warn "checks nothing" although it had dropped candidates. That run exports nothing for the keyless seatings, so it would be a wording imprecision at most. Not reproduced, so not filed.

**Q2, M-2 and N-1.**
- The E57 table and its note are accurate to what I reproduced.
- One own-reason demonstration reproduced: in a scratch copy of GREEN I disabled `self.tied.insert(i)` in `apply_seat_checks`. `jf7_r71_disputed_seat_tied_by_value` then fails at `jf7_spec59.rs:888` with the missing text "seat @1: filled by plate 2, tied by `--seat-check` (fingerprint-disputed)", not an exit-2 usage error. Restored.
- The claim that a `panic!` in the `n_all == 1` arm fails no test was reproduced: with the panic in the scratch copy, the `mr-cli` suite gave 2037 run (2036 plus my probe, which asserts nothing), all passed.
- N-1's re-pin list entry matches the removed assertion's text.

**Q3, the single-candidate arm (funds).**
- Reachable, by the construction in N-1 above. A probe on the scratch copy with the `panic!` in the arm printed `ARM_REACHED`.
- Behaviour on that input (`export --keys P1 P2 P3 --try-seatings --seat-check …`, all exit codes read from the binary):
  - correct values at all seats: exit 0, one seating, descriptors emitted.
  - another family's values at all three seats: exit 1, nothing emitted, key-half text at each seat plus "or leave the value out: this verb runs without it".
  - another family's value at @1 only: exit 1, key-half text at @1.
  - a foreign plate at seat 2 and the card's own values at @0 and @1: exit 1, wallet-half text at @0 and @1, no leave-out tail.
  - a foreign plate at seat 2 and the card's value at @2: exit 1, key-half text at @2 with the tail.
  - a foreign plate at seat 2 and the other family's values at every seat: exit 1, key-half texts only (see below).
- With both halves failing at once, the arm prints only the key-half lines (`if v.key.is_empty() { v.wallet } else { v.key }`). This is the same precedence as `apply_seat_checks` (`seating.rs:1535-1540`), so the two paths agree. It is not a finding.
- No probe exported a seating that a given value contradicts.

**Q4.**
- N-2 of r1: all four synopsis lines read `sc:<32 hex>`. `grep "20 hex"` over `synopses.txt` finds nothing.
- N-3 of r1: recorded as "spec-thread item 4" in E57 "R7-2 review r1 fold", and referenced from FOLLOWUPS. The E57 "Spec-thread items" list above it still ends at 3. This is cosmetic: item 4 is numbered in its own section.

**Q5.**
- TRACE counts re-summed by script. The columns sum to 2432 = 99 + 831 + 125 + 521 + 226 + 215 + 415. Each row's columns sum to its Rows, and the Total row matches.
- The new test name appears once as a `fn` and once as a TRACE row. Every `jf7_r7[12]_` `fn` in `jf7_spec59.rs` has exactly one TRACE row.
- The toolkit diff is one sentence in `45-mr.md`. It matches the binary's behaviour, subject to N-2. I did not rerun the toolkit lint; the fold reports `make lint` 0 and the brief marks it settled.

**Not re-audited.** The R7-2 build itself, as the brief says.
