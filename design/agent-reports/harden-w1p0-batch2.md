# W1p0 survivor hardening, batch 2 (Claude Sonnet 5.5, claude-sonnet-5-5)

Tree: mr `481d1a712` + the test commit. Tests only. Line numbers below are the current ones (handback.rs +1/+5 and
rootrun.rs 0/+13 against 29183b0f4). Mutants applied by `/scratch/cache/w1p0-harden2-logs/mut.sh` (one-line scratch
edit, nextest, `git checkout` of the file; the body replacements by `sed` the same way). Legs added inside existing
TRACE fns of `crates/mr-codec/tests/sitting.rs`: `value_rule_legs` (called from `ms_rr_handback_strict`) and
`record_run_legs` (from `ms_rr_handback_reader`); `Run` gained an `io_err` field (what `Io` printed at once: the
warnings are there, not in the report). Clean runs: `ms_rr_handback_strict` 1 passed; `ms_rr_handback_reader` 1 passed.

## handback.rs (4 + the timeout)

| survivor | result | test / reason |
|---|---|---|
| 341 `match guard lower_hex(fp, 8)` -> true (now 342) | KILLED: `1 test run: 0 passed, 1 failed` (strict) | `value_rule_legs`: child fingerprints `B38DB19B`, `b38db19`, `b38db19bb`, `b38db19g` refused at line 10 (ST-FILE-09 RULE_CHILD "a letter B to P, an index ..., and the fingerprint" / 8 lowercase hex) |
| 442 delete arm "12" (now 447) | KILLED: `0 passed, 1 failed` (strict) | `value_rule_legs`: a 12-word hot block parses and round-trips (RULE_HOT "12 or 24") |
| 499 `>` -> `>=` (now 504, `n > 1` of the newer-version check) | EQUIVALENT | the filter runs only when `first != "refugium-handback 1"`; `decimal(v)` is `Some(1)` only for v == "1" (no leading zero, text.rs `decimal`), i.e. first == "refugium-handback 1": n == 1 is unreachable |
| 531 `==` -> `!=` (`want == 2` -> `want != 2`, now 536) | EQUIVALENT | `want < stage \|\| (want == 2 && stage == 3)`: when stage == 3 (the only case the second clause tests), want <= 2 < 3 so the first clause is already true; the second clause never decides (mutant run: `1 passed`). `value_rule_legs` also pins a second `hot` block as ST-FILE-08 "blocks are out of order" |
| timeout 235:36 `&&` -> `\|\|` in `person_ok` | KILLED fast: `FAIL [0.008s] ms_rr_handback_strict`, `0 passed, 1 failed` | batch 1's person legs (65 bytes and forbidden characters accepted by the mutant) fail at once; the gate's timeout was the pre-batch-1 tree |

## rootrun.rs (8)

| survivor | result | test / reason |
|---|---|---|
| 521 `==` -> `!=` (record child's seed fp vs the `child` line, mask_checks) | KILLED: `0 passed, 1 failed` (reader) | `record_run_legs`: `--seeds` the child D's own words give no `seed_stale_warning`; a stranger seed at letter B/D (bip85 child of B, other fingerprint) gives it (spec §14.4, §7 mask checks) |
| 674 `&&` -> `\|\|` (signer_check fact) | KILLED: `0 passed, 1 failed` | `record_run_legs`: seat @0's key is D's with D's fp -> T20c carries the fact line "seat @0's key is root 1's child D's"; with fp deadbeef (derives, fp disagrees) or D's fp and an xpub D does not derive (fp agrees, derives no) it does not (spec §7 `create` *Root mode: keys*, T20c "when seat's key is another child of the root") |
| 1230 `child_root` -> Some(1) | KILLED: `0 passed, 1 failed` | `record_run_legs`: two-root hand-back, `--hot-child D:24` without `--hot-record` -> ST-RR-19 names root 2 (spec §14.4) |
| 1233 `==` -> `!=` (child_root) | KILLED: `0 passed, 1 failed` | same leg |
| 1244 `has_record` -> true | KILLED: `0 passed, 1 failed` | `record_run_legs`: key D's `record @1` line removed, `--keys @1` dropped -> ST-RR-11 tail "has no record for seat @1" (`rr_has_no_key_tail(.., false)`) |
| 1368 `\|` -> `^` (record_roots mask fold) | EQUIVALENT | the letters of a hand-back root are strictly ascending (`letters_value`: `*p >= c` -> None), so each bit is OR-ed once and `m \| b == m ^ b` |
| 1418 `\|\|` -> `&&` (record_check, first `\|\|`) | EQUIVALENT (see caveat) | mutant is `(hot && !range) \|\| excluded`. The hot seat's map letter is HOT_LETTER 16 (create.rs seat_map), outside 1..=15, so the hot seat is still skipped; a non-hot seat outside 1..=15 has no `child` in any root (hand-back child letters are B to P), so `roots.iter().find(child(l))` -> `continue`. Caveat: a hot seat with a real letter AND a cold key (carry-over `Kept` hot in a chain) is not reachable from a `--root-record` run that I could build; not tested |
| 1451 `&&` -> `\|\|` (record_check same_xpub, now 1464) | KILLED: `0 passed, 1 failed` | `record_run_legs`: D's xpub with B's chain code, and B's public key with D's chain code, both refused with ST-RR-06 "the fingerprints match, but the path or the xpub differs" (§14.5 "fingerprint, path, xpub") |

Gate (current tree): fmt clean; clippy `--workspace --all-targets -D warnings` exit 0; nextest `4752 tests run: 4752 passed, 34 skipped`
(logs in /scratch/cache/w1p0-harden2-logs/); `scripts/plan-w1-phase0-gate.sh --built` exit 0 (PASS, 0 misses).

Counts: 13 survivors (12 + timeout): 9 killed, 4 equivalent (499, 531, 1368, 1418), 0 STOP.
