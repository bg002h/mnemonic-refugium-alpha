# Whole-diff review r3 (confirmation): M13b (`mr upgrade`) review r2 fold

- **Scope:** `git diff a7f7224..bfd0721` (`5ac7c1b` RED, `c357f4e` GREEN, `bfd0721` docs), plus mnemonic-toolkit `5105d71` (`docs/manual/src/40-cli-reference/45-mr.md`).
- **Checked against:**
  - spec §4, §6, §7 and §7a;
  - errata E45 and E48;
  - the r2 report;
  - the spec thread's answers (a)-(d);
  - for (a), Bitcoin Core master: `src/consensus/tx_verify.cpp` `IsFinalTx` and `src/validation.cpp` (`CheckFinalTxAtTip`, `ContextualCheckBlock`), fetched 2026-09-30.
- **Method:**
  - I read every line of the diff.
  - I reverted each fix locally to check that its test fails without it.
  - I ran throwaway probes (`crates/mr-cli/tests/zz_probe_r3.rs`, since deleted) at the fold head. Where noted, I also ran them against the sources at `a7f7224`, restored afterwards.
  - The tree is clean: `git status` shows nothing.

## Verdict: RED

There is **one Important** finding, a new hole in the I-2 fix: the "payload equals the md1's" branch sets aside a given md1 even when `--sibling-keys` shows it is another wallet. There are no Critical findings.

## Critical

None.

## Important

### I-1 (r3): the payload-identical branch of `is_upgraded_md1` ignores `--sibling-keys`

`is_upgraded_md1` sets aside a keyless md1 whose payload equals the md1 being upgraded, even when `--sibling-keys` shows it is another wallet. That drops the collision refusal ("one key on two cards") and prints a false set-aside note.

**Where**
- `crates/mr-cli/src/create/sibling.rs`, `is_upgraded_md1`: `if g.md1.as_ref() == Some(md1) { return true; }`. It runs before any key is compared.
- It is called through `set_aside_upgraded` from `create.rs` (the set-aside after the letters).

**Why it is wrong.** Two wallets on the same template and origin paths, each keyless and without a Fingerprints TLV, have byte-identical md1 payloads. This is r2's B2 scenario, "the owner reused the account for a second heir", with the second md1 keyless too.
- Without `--sibling-keys` nothing can tell the two apart. r2 accepted setting it aside in that case.
- Once the user passes `--sibling-keys` for the given md1, the run *can* tell. A known key that differs from a seat's proves it is another wallet. The branch returns `true` before any key is looked at.

**Probes** (`u0` is the keyless owner-heir md1 without fingerprints; `other` is the same template and paths with a different @1 seed, also keyless, so `other.md1() == u0.md1()`):

| Case | `a7f7224` | Fold head |
|---|---|---|
| **P1.** `--sibling <other md1> --sibling-keys <other @0> <other @1>`: @0 is shared, @1 differs | exit 1: "this card's seat @0 collides with md1 0aeaa2ea's seat @0 (the same xpub): one key on two cards; …" | exit 0: "`--sibling` md1 0aeaa2ea: it is the md1 card being upgraded, not its own sibling (§7): set aside" |
| P1 as `--bundle-card` | exit 1: the same collision | exit 0, set aside, and dropped from the bundle list |
| **P2.** Every key differs, `--bundle-card` | exit 0, "bundle list: 1 entry" (another wallet's md1, correctly listed) | exit 0, set aside: the other wallet's md1 is silently left out of the bundle list, and the note calls it the md1 being upgraded |

**What this means.** This is the r2 I-2 class again: a wrong md1 is set aside and the spec's collision test is bypassed. It is a regression against `a7f7224`. Every test in `m13b_fold_r2.rs` uses a given md1 whose payload differs, or the payload-identical md1 without `--sibling-keys`, so none covers it.

**Fix**
- Take the payload branch only when every key the run knows for the given md1 agrees with its seat. For example: `g.md1.as_ref() == Some(md1) && seats.iter().enumerate().all(|(i, s)| g.xpubs.get(i).copied().flatten().is_none_or(|x| same_key(&x, &s.xpub)))`.
- Otherwise fall through to the collision test.
- Add P1 and P2 as rows.
- Restate E48 (6) ("its decoded payload equals the md1's …, and no key given for it by `--sibling-keys` differs") and the manual paragraph ("the md1 itself …").

## Minor

### m-1: a wrong-path binding now gets the wrong diagnosis when a card fingerprint is still unknown

**Where:** `uprun.rs`, `seat_keys`, the `if card_fps.iter().all(Option::is_some)` guard.

**What happens.** The fold skips the whole early `check_bindings` whenever any ruled seat's card fingerprint is still unknown, which is the case for a record declaring `00000000` or none. That skips the "does not satisfy seat" (origin path) check along with the rule. The run then reaches `create_letters`, which refuses for an unrelated reason.

**Probe:** a keyless md1 without fingerprints, `@0=` bound to seat @1's record (wrong path), records carrying `00000000`.
- `a7f7224`: "`@0=record 1`: its key does not satisfy seat @0 (its path is m/48'/1'/1'/2', the seat's m/48'/1'/0'/2')"
- Fold head: "seats @0 and @1: equal master fingerprints need one letter, not A and B"

With real fingerprints both give the path refusal. It is still exit 1 and nothing wrong is issued, but the diagnosis misleads.

**Fix:** keep the per-binding satisfaction check (path, and fingerprint where the slot declares one) unconditional in `seat_keys`, and defer only the seating-rule comparison when a card fingerprint is unknown.

### m-2: the TRACE phase table's M12 row and Total are stale by 30

**Where:** `design/TRACE_mr_v0_1.md`, "Counts per phase". The `bfd0721` commit message repeats "M12 110".

**What is wrong.**
- A column parse of TRACE finds **140** M12 rows, and every one names an existing test function. The fold log's "M12 140 of 140" is right.
- The table says **110**, with kinds P 14 / W 5 / O 32 / V 16 / A 26. The actual kinds are P 22 / W 7 / O 40 / V 21 / A 33 / F 17.
- The drift is pre-existing: the table said 109 while the r1 fold log said "M12 139 of 139". The M12 review-fold rows were apparently never added to the table, and this fold carried the error forward (109 → 110).
- The other phases check out:
  - M13b: 113, with kinds P 20 / W 2 / O 18 / F 53 / V 6 / A 14. Correct.
  - M11: 228 of 229 names, one retired. Correct.
  - M13a: 279 of 287, eight retired. Correct.
  - M3: 97 of 98, one retired. Correct.

**Fix:** M12 **140** with the kinds above, and Total **1514** (P 327, W 58, O 292, V 192, A 354, F unchanged), with a note that the table lagged since the M12 fold.

## Nit

- **n-1 (`address` trailer).** `address` now reads the card before the keys check. Given no keys and a card that does not decode, it exits 1 with the card error but without the "check this address on a signer's screen" trailer. The same bad card *with* keys prints the trailer (`address.rs:60-78`). Before the fold this run was a usage error with no trailer either, so this is cosmetic, but "every run, refused or not" is not quite true of it. You could push the trailer before the no-keys card read.
- **n-2 (set-aside note).** For a payload-identical keyless md1 with no keys given, the note says "it is the md1 card being upgraded". The run cannot tell that from another wallet with the same template (r2 accepted this). With the I-1 fix in place, the note could say "the same payload as the md1 being upgraded".

## Each r2 finding

| r2 | Status | Evidence |
|---|---|---|
| **I-1** (rule on the md1's fingerprints) | **Fixed** | Both halves are needed and both are covered:<br>• With `create.rs`'s `card_fps` forced back to the md1's, `m13b_fold_r2_rule_card_fingerprints` FAILS ("seats record 1 at @0, not the hot child's key").<br>• With `card_slot_fingerprint` forced back, it FAILS ("seats record 2 at @0, not record 1").<br>`card_fps` matches what the card really carries: `fps_added` is exactly "md1 lacks the TLV and no `--no-fingerprints`" (`create.rs` ~L1540), and the TLV is `letters.fingerprints`, where a seed overrides and the hot child's fingerprint is included. A shared letter without fingerprints is refused in `create_letters`.<br>Default mode: every `zzp0`…`zzp9` is issued, hot and plain, and `verify` seats plate 1 → @0 and plate 2 → @1.<br>`--no-fingerprints`: refused with the remedy (the row). |
| **I-2** (set-aside too permissive) | **Fixed for B2, A and B3; a new hole (I-1 r3)** | Restoring `is_none_or` makes the B2 and A rows FAIL. B3 passes, as r2 expected.<br>The payload branch opens P1 and P2 (above). |
| **m-1** (count before the set-aside) | **Fixed** | `may_be_upgraded_md1` leaves out an md1 bundle card that may be the upgraded one; `check_count` recounts after the set-aside. `bundle.len() - hot` is right because the hot entry is pushed at `create.rs:1298`. The row covers 16 issued and 17 refused. |
| **m-2** (remedy) | **Fixed** | `with_remedy` names dropping `--no-fingerprints` or `create` on a new account. It applies only to `RuleSeatsDifferently`, and the texts are constant. |
| **n-1** (manual line) | **Fixed** | The paragraph is rewrapped in `5105d71`. |
| **n-2** (TRACE I-1 row) | **Fixed** | The row now says it runs with `--no-fingerprints` only. |

## The spec thread's answers (a)-(d)

**(a) The sweep trigger at the tip: correct.**
- `IsFinalTx` is final when `nLockTime < nBlockHeight` for a height. `CheckFinalTxAtTip` passes `tip.nHeight + 1`, and `ContextualCheckBlock` passes the next block's height with `nLockTimeCutoff = pindexPrev->GetMedianTimePast()`.
- So a height lock at most the tip's height spends in the next block, and a time lock must be below the tip's median time past, which spec L7749 says `--time` is.
- `sweep_00`'s `Height => v <= now`, `_ => v < now` matches, and `sweep_00` has no other caller, so E36's guardrail is untouched.
- Probe: a height deadline equal to the tip prints "deadline: height 1,000,000 (≈ 2030-03-17)" and "…spendable by the heir path now". No contradictory "passes" text appears.
- Both rows exist, and the changed `m13b_upgrade_sweep_trigger_text` asserts at-tip → now and tip+1 → none.

**(b) A fully keyed card needs no keys: correct, no leaks and no wrong exits found.**
- The usage sites stay the closed list's two, with the same texts; `m12_fold_usage_error_closed_list` passes.
- For a card with an unkeyed seat: `member` and `address` exit 2, and `export` exits 1, including as a later `--card`.
- Probes on a fully keyed card with no keys:

| Run | Result |
|---|---|
| `member --for-spend --compromised` | 0 |
| `member --compromised` | 1 (the compromised refusal) |
| `address --compromised` | 1, trailer printed |
| `member --as md1` | 0 |
| `member --seed-language 1=…` | 2 (listed site) |
| `export --heir-file` | 0 |
| `member --as policy` | 1, "this policy cannot be registered on a signer" |

- An unkeyed card with `--for-spend --as md1` and no keys now gets the exit-1 md1 refusal first; that ordering is fine.
- `seat::fully_keyed` goes through `keyed_xpub`, so an unparseable TLV key counts as unkeyed and gets the usage error: fail-safe.
- Output adds only the card's own xpubs, which are public.

**(c) Step (3) prints `--as descriptor`: correct.** The printed step (3) runs on a fully keyed card, and with the plates on a keyless one.

**(d) Witness whenever any seat is unkeyed: unchanged** (`uprun::read`), confirmed in E48 (3).

## Adversarial checks that held

- **Allowlist and secrets:**
  - The new output strings are constants: the remedy texts, and the sweep with the card strings, network, tip, placeholders and `--as descriptor`.
  - Refusals quote only labels, seat numbers, paths and md1 ids.
  - No user text is quoted, and no secret is printed.
  - All output goes through `Report` into the Sink.
- **Exit codes:** every new refusal is `Failure::fail` (exit 1), or reaches exit 1 through `Error::into`.
- **Changed existing rows:** the edits to `m13b_upgrade_bindings_differ_refused` (both seatings issued by default, the swap refused under `--no-fingerprints`), `m13b_upgrade_print_00_deadlines_sweep`, `m13b_upgrade_sweep_trigger_text` and `m13b_fold_sweep_exact_commands` match the answers and I-1.
- **Docs:**
  - E48 (3), (10), (14), (18) and (19) match the code, apart from (6) (I-1 r3).
  - FOLLOWUPS `mr-spec-upgrade-sweep-at-tip` is "resolved in build" and cites Core.
  - The manual matches the code, again apart from the payload-branch wording (I-1 r3).
- **TRACE:** 113 M13b rows, each naming a test function. The 12 new rows match the 12 functions in `m13b_fold_r2.rs`. The M11 and M13b table rows are correct; M12 is not (m-2).

## Gates (captured once, under `/home/claude/scratch-m13b-r3/`)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --no-fail-fast` (nextest is not installed here) | 1,581 passed, 0 failed, 1 ignored (EXIT 0), `test.log` |
| `cargo fmt --check` | clean |
| `git diff --check a7f7224..bfd0721` | clean |
| Revert I-1, both halves / each half alone | `m13b_fold_r2_rule_card_fingerprints` FAILS (as it should) |
| Revert I-2 (`is_some_and` → `is_none_or`) | the B2 and A rows FAIL; B3 passes (as it should) |
| P1 and P2, at `a7f7224` and at the head | regression confirmed (I-1 r3) |
| P6 (wrong path, `00000000`), at `a7f7224` and at the head | diagnosis changed (m-1) |

I did not re-run clippy, rustdoc or vendor-freshness, because disk is tight (3.3 GB free). The fold log reports them clean, and the diff touches no dependency.
