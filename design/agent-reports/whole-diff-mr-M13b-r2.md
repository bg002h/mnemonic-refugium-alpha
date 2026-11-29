# Whole-diff review r2 (confirmation): M13b (`mr upgrade`) fold

- **Scope:** `git diff c7d8ca6..ac195bd` (commits `ec233fc` RED, `46d68ef` GREEN, `ac195bd` docs), plus mnemonic-toolkit `a225de3` (`docs/manual/src/40-cli-reference/45-mr.md`). I checked it against spec §4, §6, §7 and §7a, errata E48 and the r1 report `whole-diff-mr-M13b.md`.
- **Method:**
  - I read every line of the diff.
  - I reverted fixes locally, one at a time, to check that each test fails without its fix.
  - I ran throwaway probes (`crates/mr-cli/tests/zz_probe_r2.rs`, now deleted) against the fold head. Where noted, I also ran them against the pre-fold sources (`git checkout c7d8ca6 -- crates/*/src`, restored afterwards).
  - The tree is clean.

## Verdict: RED

There are two Important findings.

- **I-1:** the fold's hot-seat rule check uses the md1's fingerprints instead of the minted card's. In the default mode, which adds a Fingerprints TLV, it now refuses valid upgrades that were issued correctly before the fold.
- **I-2:** the new m-2 set-aside is too permissive. It sets aside another wallet's md1 that shares a key, which drops the "one key on two cards" refusal, and it prints a false note saying that card is the md1 being upgraded.

Nothing Critical was found.

## Critical

None.

## Important

### I-1: `rule_with_hot` (and the existing `seat_keys`) run §4's rule with the md1's declared fingerprints, not the fingerprints the minted card carries, so they refuse upgrades whose card the heir's rule seats correctly

**Where**
- `crates/mr-cli/src/create/uprun.rs`, `rule_with_hot`: `Slot { …, fingerprint: md1.fingerprint(i) }`.
- The same construction is in `seat_keys` (`uprun.rs`, the `slots` built just before `plates::check_bindings`).
- The call site is `crates/mr-cli/src/create.rs:1330-1332`.

**Why it is wrong.** Spec §4 (L4076) says: "`create` and `upgrade` apply the heir's rule to the explicit bindings and refuse when the rule would seat any key differently." The rule that matters is the one the heir runs on the minted card.
- By default, `upgrade` adds a Fingerprints TLV the md1 lacked, using each seat's key fingerprint. The exception is two seeds sharing a letter (FOLLOWUPS `mr-m13-card-capacity`; `CreateSeat.fingerprint` at `create.rs` ~L1339).
- With that TLV, step (1) seats each plate by fingerprint, and the canonical-order ambiguity of step (3) never arises.
- The check passes `fingerprint: None` for every seat of an md1 without fingerprints. It then evaluates a card that is not the one being minted.

**Probe.** I used r1's I-1 setup: `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))`, both seats at `m/48'/1'/0'/2'`, md1 without a Fingerprints TLV, keyless, with a descriptor witness. `@0` is the hot child of `zzp<t>` and `@1` is `zzq0`. I did not pass `--no-fingerprints`.

| Run | Exit (t = 0, 2, 3, 5, 7, 8, 9) | Output |
|---|---|---|
| Fold head, hot run | 1 | "the heir's seating rule seats record 1 at @0, not the hot child's key: an heir would seat it wrong and scan scripts that never held funds" |
| Fold head, control (the child's key as plain `--keys @0=`) | 1 | "…seats record 2 at @0, not record 1…" |
| Fold head with `rule_with_hot` disabled (equivalent to pre-fold), t = 0 | 0 | Card issued. `mr verify <card> --keys <fingerprinted plates>` prints `plate 1 → seat @0`, `plate 2 → seat @1`, `verify: passed`. |

So the seating the refusal calls wrong is the seating the card gives.

**What this means**
- **Regression.** The fold turns 7 of 10 valid shared-path hot upgrades (md1 without fingerprints, default flags) into hard refusals. The refusal text is false, and no flag gets past it: `--no-fingerprints` is refused too, and correctly so there.
- **Pre-existing part.** The same over-strict check in `seat_keys` refuses the plain-`--keys` form. That dates from the M13b build, and r1 missed it.
- **Test gap.** `m13b_fold_hot_seat_in_rule` passes `--no-fingerprints` in every run, so it never sees the default mode.

**Fix**
- In both `seat_keys` and `rule_with_hot`, give each slot the fingerprint the card will declare. That is the md1's declared fingerprint, otherwise the key's own fingerprint, or `None` when the card carries no Fingerprints TLV (`--no-fingerprints`, or a shared letter).
- Add a row: the I-1 probe without `--no-fingerprints` issues the card for every `zzp0`…`zzp9`, and `verify --keys` with fingerprinted plates seats @0/@1 in order.
- Restate E48 (14): "on a card without fingerprints", not "on an md1 without".
- Optionally, point the refusal at the lever: without `--no-fingerprints` the card's fingerprints would seat the child's key.

### I-2: m-2's `is_upgraded_md1` treats "every key it knows agrees" as "it is the md1 being upgraded", so it sets aside another wallet that shares a key and skips the collision refusal

**Where**
- `crates/mr-cli/src/create/sibling.rs`, `is_upgraded_md1`. The match arms `(Some(a), Some(b)) => a == b, _ => true` and `g.xpubs[i].is_none_or(…)` accept any unknown fingerprint or key.
- Called from `create.rs:1398-1411`.

**Probes.** Each ran on the fold head and on the pre-fold sources, with `--sibling <given md1>`.

| Case | Pre-fold | Fold head |
|---|---|---|
| **B2.** md1 without fingerprints, keyless. The given md1 is another wallet on the same template and paths, keyed at @0 only with the same @0 key (the owner reused the account for a second heir); its @1 is unknown. | exit 1: "this card's seat @0 collides with md1 531a72df's seat @0 (the same xpub): one key on two cards; …" | exit 0: "`--sibling` md1 531a72df: it is the md1 card being upgraded, not its own sibling (§7): set aside" |
| **A.** md1 with fingerprints, keyless. The given md1 is another wallet's keyless md1 without fingerprints, on the same template and paths. | exit 1: "…are both at m/48'/1'/0'/2': cannot tell whether these share keys; pass the sibling's keys with `--sibling-keys`" | exit 0, set aside |
| **B3.** B2 with `--sibling-keys @1=<its @1 record>` | collision refusal | collision refusal (correct) |

**What this means**
- The spec's collision test ("one key on two cards", §4/§7) and its "cannot tell" refusal are both bypassed. The set-aside note states something the run cannot know.
- A partial copy of the upgraded md1 (case B, the same wallet) cannot be told from B2 without `--sibling-keys`. The build must not guess "same wallet" when it cannot tell.
- The manual (`a225de3`: "no fingerprint or key that differs from a seat's") and E48 (6) document the permissive rule, so all three need the change.
- `m13b_fold_same_template_other_keys_sibling_kept` tests only the "a known key differs" direction. It has no case where a known key agrees and another key is unknown.

**Fix**
- Set aside only when:
  - every seat's xpub is known (Pubkeys TLV or `--sibling-keys`) and equal to the seat's, or
  - the decoded payload equals the upgraded md1's, which keeps the pre-fold rule for a byte-identical keyless copy.
- When the known keys agree but some are unknown, refuse with a "cannot tell" text pointing at `--sibling-keys`, or fall through to the existing collision test.
- Add B2 and A as rows.

## Minor

- **m-1 (set-aside timing).** The md1 given as `--bundle-card` now reaches `kitrun::merge` (`create.rs:1110`, which counts and notes) and the hot plan's `bundle` (`hotrun.rs:304`) before it is set aside at L1398.
  - Its entry is removed from the final list, and an md1 entry is not an `Account` letter entry, so the plan's `taken` is unaffected. I saw no wrong output (probe: the bundle-card run prints only the set-aside note).
  - A near-cap bundle could still be counted or refused with the md1 included.
  - Consider deciding "is this the payload-identical md1" before the merge, or recheck the count after the set-aside.
- **m-2 (refusal gives no remedy).** When I-1's refusal is correct (the card carries no fingerprints), the text gives no way out. The remedy is to drop `--no-fingerprints` so the card carries the TLV, or otherwise `create` on a new account. The refusal should name it.

## Nit

- **n-1.** The manual hunk in `45-mr.md` leaves one overlong line ("witness must show member (0, 0) under that seating; otherwise `upgrade` refuses, since the wallet was funded under"), unlike the wrapped lines around it. Cosmetic; lint passes per the fold log.
- **n-2.** The TRACE fold note says the four rows passed at RED "as the review asked for assertions". That is accurate. The I-1 row's description should say it runs with `--no-fingerprints` only; see I-1.

## Each r1 finding

| r1 | Status | Evidence |
|---|---|---|
| I-1 hot seat in §4 rule | **Fixed for `--no-fingerprints`, and brings a new wrong refusal** (I-1 above) | Reverting the `rule_with_hot` call makes `m13b_fold_hot_seat_in_rule` fail ("parent zzp0: the hot run and the plain run agree"). The label mapping to "the hot child's key" is sound: only the derived hot input has position 0 among the ruled seats. |
| `create` analogue of I-1 | **Confirmed absent** | `card::convention_path` requires seat < 32 and gives last component 32·r+i, so two seats never share a path. `create` refuses a `--keys` record off its seat's convention path (`create.rs:857`), and the hot key is derived at its own seat's convention path (`create.rs:1299`). The rule seats every key by path (step 2). |
| I-2 kit origin path | **Fixed** | Reverting `kc.explicit_paths` fails `m13b_fold_kit_origin_path_bip48` and `m13b_fold_paths_agree_everywhere`. The convention card keeps the convention form. The paths are indexed by stored seat, which is the identity numbering in `upgrade`. |
| m-1 witness parsed first | **Fixed** | `read_descriptor_witness` runs in `uprun::read`. Probes: whitespace-only and a multipath-invalid descriptor are refused with empty stdout, by flag, never echoed. The r1 probe showed stdout lines before the fold. |
| m-2 md1 given back | **Fixed for the true copies, over-broad** (I-2 above) | Keyed copy, `--bundle-card` md1 and a differing-key sibling behave as tested. |
| m-3 E48 (8) | **Fixed** | Restated as (a) no `card::mint_check` (it exists at `card.rs:778`; `create` calls it at `create.rs:1573`) and (b) no minimum-deposit print. |
| m-4 sweep at tip | **Recorded** as E48 (10) and FOLLOWUPS `mr-spec-upgrade-sweep-at-tip` | The consensus fact matches Core's `IsFinalTx` (height `nLockTime` strictly less than block height is final) and BIP 65. `sweep_00` exists at `upgrade.rs:534`. |
| m-5 plan m2/m6 | **Fixed** | `m13b_fold_keyed_fixtures_byte_identical` covers 5 `Fx` fixtures. `m13b_fold_shared_closing_prints` asserts each shared print. |
| m-6 exact sweep | **Fixed** | It prints the card strings, `--network` off mainnet, the given height and time, and `--as policy|descriptor`; E, I and `<mk1…>` stay placeholders. Step (1), and step (3) with the plates filled in, are run by the test. Everything it prints is public. |
| n-1 FOLLOWUPS status | **Fixed** | `resolved d1f82bd` on all three; each part is cited. |
| n-2 r32 legs | **Fixed** | `m13b_fold_vec_partial_keyed_other_legs`, including the signet twin and the `--no-fingerprints` twin. |
| n-3 | No change needed. | |

## Adversarial checks that held

- **Secrets:**
  - New texts quote only card strings, flags, tip values, paths, labels ("record N", "the hot child's key") and md1 ids.
  - The `--witness-descriptor` refusal is unechoed.
  - The set-aside notes name only the md1 id.
  - All output still flows through the run's report (`r.lines`/`r.line`) into the Sink.
- **Exit codes:** every new refusal is exit 1 through `Failure`, and the parser-level exit 2 cases are unchanged.
- **Formatting:**
  - `git diff --check c7d8ca6..ac195bd` is clean, and no CR appears in `m13b_fold_review.rs`.
  - The tests compare `lines()` output. The one `"\n"`-suffixed `has` relies on `mr` writing LF, which holds on every platform.
- **TRACE:** 104 M13b names. Every TRACE name except 8 file names or prefixes matches a test function, and every `m13b_*` test function appears in TRACE. The phase-table counts moved from 92 to 104.
- **Manual:** it matches the code's current behaviour, including the permissive set-aside of I-2, so it must change with that fix.

## Gates (captured once, under `/home/claude/scratch-m13b-r2/`)

| Gate | Result |
|---|---|
| `cargo test --locked --workspace --no-fail-fast` | 1,569 passed, 0 failed, 1 ignored (EXIT 0) |
| `m13b_fold_review` | 12 of 12 passed |
| Revert I-1 call | `m13b_fold_hot_seat_in_rule` FAILS (as it should) |
| Revert I-2 assignment | `kit_origin_path_bip48` and `paths_agree_everywhere` FAIL (as they should) |

I did not re-run fmt, clippy, doc or vendor-freshness. The fold log reports them clean, and the diff touches no dependency.
