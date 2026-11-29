# Whole-diff review r5: M13b `mr upgrade`, the r4 fold (`6118439..b531296`, toolkit `e13b198`)

## Verdict: RED

**1 Important, 0 Critical.** The fold fixes every probe r4 listed (S1, S1b, S2 in both verbs and both flags, the genuine copy in every order, the `@i=` form), and each part of the fix has a test that fails without it. But r4 I-1's root cause is only partly closed. A given card whose seats share an origin path can still have an unbound `--sibling-keys` key placed on the wrong seat. When fewer keys are given than there are seats at that path, the misplaced key hides a real collision: the card is issued, and a `--bundle-card` is listed. This happens in `upgrade` and in `create`, as `--sibling` and as `--bundle-card`, whether or not the key carries its fingerprint. The same happens for a bound `@i=` key whose fingerprint contradicts seat i's declared one, which answers open question (a).

## Critical

None.

## Important

### I-1 (r5): a partial `--sibling-keys` on a shared path, or an `@i=` key with the wrong fingerprint, turns a refused collision into an issued card

**Where.** `crates/mr-cli/src/create/sibling.rs`:
- `seat_keys`, the unbound-key placement at L128-L145. It uses TLV match, then the next seat with no key, then the next free seat. `KeyInput::fingerprint` is never consulted, and the bound branch at L102-L121 checks only the path.
- `collision_check`'s fallback loop at L453-L476: `if g.xpubs[j].is_some() || *p != s.seat.path { continue; }`.

**How it happens.**
- An unbound key is placed on the first free seat at its path, whichever seat it belongs to.
- The seat it lands on is then treated as known, so the (fingerprint, path) and (letter, path) fallbacks skip it.
- The seat the key really belongs to is treated as unknown, and its declared fingerprint (the key's own) matches nothing.
- So when the displaced seat is the one that collides, neither loop sees it.

**Probes at `b531296`** (untracked probe file, since removed; copy at `/home/claude/scratch-m13b-r5/zz_probe_r5.rs.txt`, output in `probe1.txt` and `probe2.txt`). The setup is r4's S2: shared paths with a Fingerprints TLV; `other` shares seat @0's seed, and its @1 is another seed.

| Probe | `upgrade --sibling` | `upgrade --bundle-card` | `create --sibling` | `create --bundle-card` |
|---|---|---|---|---|
| no `--sibling-keys` | exit 1, collides (fingerprint, path) ✔ | exit 1 ✔ | exit 1 ✔ | exit 1 ✔ |
| `--sibling-keys <other @1>` (unbound, one key) | **exit 0**, card issued | **exit 0, "bundle list: 1 entry"** | **exit 0, card issued** | **exit 0, "bundle list: 1 entry"** |
| the same, key record with `00000000` fingerprint | **exit 0** | (not run) | (not run) | (not run) |
| `--sibling-keys @1=<other @1>` | exit 1 ✔ | exit 1 ✔ | exit 1 ✔ | exit 1 ✔ |
| `--sibling-keys @0=<other @1>` (key fingerprint ≠ seat @0's declared) | **exit 0** | **exit 0, listed** | **exit 0** | **exit 0, listed** |

**Why it matters.**
- Spec §7 `create`: "Two cards collide when any key matches … A collision is refused, with no override."
- Giving the one key you hold, the route §7 offers to decide more precisely, again turns a correct refusal into an issued card. This is r4 S2's failure class through a different input.
- The behaviour predates the fold (at `6118439` the key went to the first seat, with the same result). It is the part of r4 I-1 ("keys bound to the wrong seat") that remains open.

**The fold's docs claim it cannot happen:**
- E47: "…so no assignment order can hide a collision" (`design/SPEC_ERRATA_mr_v0_1.md`, the `--sibling-keys` bullet added at about L2673-L2677).
- The manual: "…so a shared key is refused whatever the order" (`45-mr.md`, the `create` paragraph added in `e13b198`).

**Fix (any of these, with rows).**
1. Place an unbound key by its fingerprint when it carries one and the card declares fingerprints at that path. Refuse a key, bound or unbound, whose fingerprint differs from its seat's declared fingerprint or matches none declared at its path. This mirrors E48 (14)'s declared-fingerprint check on `--keys @i=`.
2. Also, or instead: in `collision_check`, run the (fingerprint, path) test on every seat of a given card, key known or not. This is sound because an equal master fingerprint at an equal origin path means an equal xpub. Treat a seat as known for the letter and undecidable branches only when its key was identified: bound, TLV-matched, fingerprint-matched, or every seat at its path given a key. Option 1 alone does not cover a key without a fingerprint (the `00000000` row above).
3. Or refuse unbound keys that fill only part of a shared path whose seats the card cannot tell apart. E48 (6) already advises "give either every key of that path … or bind each with `@i=`".

**Rows to add.**
- The partial unbound key: `upgrade` and `create`, both flags, the key with and without its fingerprint.
- The wrong-fingerprint `@0=`.

**Docs.** Correct the E47 and manual sentences quoted above.

## Minor

### m-1: other per-seat readers of `Given::sibling_keys` inherit the placement

Reasoned from the code, not probed.

- The readers are:
  - `letter_reuse` (`sibling.rs` L505-L511);
  - `HotRun::sibling_letter_warnings` (`crates/mr-cli/src/create/hotrun.rs` L524-L528);
  - `HistoryCard::from_card` (`hotrun.rs` L75 → `crates/mr-codec/src/history.rs` L202-L204).
- All three read `sibling_keys[j]` beside seat j's letter and fingerprint.
- On an `mr1` sibling whose seats share a path, an unbound key placed on the wrong seat can suppress a letter-reuse warning. Example: the `Some(false)` branch when this seed derives the misplaced key.
- These are warnings and history inputs, not refusals.
- Placement by fingerprint (I-1 fix 1) closes most of it. Where no fingerprint decides, these readers should treat such a seat as undecided.

### m-2: misleading refusal texts (fail safe)

- **A key that contradicts a TLV key.** The md1 itself, TLV-keyed at @0, given with a `--sibling-keys` key that contradicts its TLV key, is refused as "this card's seat @0 collides with md1 …'s seat @0 (the same xpub): one key on two cards …" (probe `tlv-displaced`). The real error is a wrong given key.
- **The wrong seat number.** The loop-1 collision names the seat the key was placed on, not its real seat. Probe `two-bundle`: other's @0 key, given second, is reported as "md1 0aeaa2ea's seat @1".
- Both runs exit 1 and mint nothing.

## Nit

- **n-1 (r5):** E48 (6)'s new paragraph and the manual state the unbound rule as "fills the next seat at its origin path that has no key yet". E47 and the code have three steps: the seat whose TLV key it is, then the next with no key, then the next without a `--sibling-keys` key (the last displaces a TLV key). Align them, and fold in whatever fingerprint rule I-1 adopts.

## Per-finding status

| Finding | Status | Evidence |
|---|---|---|
| r4 I-1: S1 (shared, no fingerprints, keys @1 first) | Fixed | `m13b_fold_r4_shared_same_payload_keys_collide`; fails on full revert |
| r4 I-1: S1b (keys @0 first) | Fixed | `…_collide_in_order`; fails on full revert |
| r4 I-1: S2, `upgrade`, both flags, both orders | Fixed | `m13b_fold_r4_shared_fps_sibling_keys_collide`; fails on full revert |
| r4 I-1: S2, `create` | Fixed | `m13a_create_shared_path_sibling_keys_collide`; fails on full revert |
| r4 I-1: genuine copy, with and without fingerprints, any order | Fixed | `…_shared_genuine_copy_set_aside`; fails with positional `agrees` (mutation A) |
| r4 I-1: `@i=` honoured | Fixed | `…_binding_honoured`; fails with bindings ignored (mutation E, which also fails `…_too_many_at_path`) |
| r4 I-1: too many keys at a path, a key repeated | Fixed | `…_too_many_at_path`, `…_repeated`; the repeat check removed fails `…_repeated` (mutation F) |
| TLV keys in the collision test | Fixed | `…_tlv_key_still_compared`; fails with the TLV dropped (mutation B) |
| r4 I-1 root cause (key placed on the wrong seat) | **Open → I-1 (r5)** | partial unbound key, and wrong-fingerprint `@i=`: exit 0 in 8 probes |
| r4 n-1 (E48 (6) and manual restated) | Fixed as asked; the new text overclaims (I-1 r5), and one detail is imprecise (n-1 r5) | E48 (6), `e13b198` |

Full revert of `sibling.rs` to `6118439`: all 9 `m13b_fold_r4` rows fail. Each targeted revert fails only its own rows, as listed. The tree was restored after each (`git status` clean apart from the probe file, now removed).

## Probes that held (no finding)

- **Genuine copy with partial keys**, shared paths, with and without fingerprints, either key: set aside as "same payload" (correct: nothing tells it apart).
- **No fingerprints, partial key of another wallet:** exit 1, "cannot tell whether these share keys" (conservative; correct).
- **A TLV-keyed md1 itself, its keys given in either order:** set aside as "it is the md1 card being upgraded".
- **Keys given for the wrong card**: the genuine copy carries other's keys, then other's md1 is given with none. Refused (fails safe; see m-2 on the text).
- **Two `--bundle-card`s**, the genuine copy and other, both keyed: the copy is set aside, other is refused.
- **No key text echoed:** the TLV-displaced refusal does not contain the key's xpub. The repeat refusal lacks both keys (row-tested).

## For the spec thread (the implementer's open questions)

- **(a) A bound `@i=` key whose fingerprint differs from seat i's declared one.** It should be refused. That is no longer only a spec choice: accepting it hides a real collision (I-1 above). The same check should inform where an unbound key is placed.
- **(b) Counting a displaced TLV key as known in the collision test.** Right: the TLV key is recorded on the card, and §7 says "when any key matches". Whether a `--sibling-keys` key that contradicts a TLV key should be refused outright, rather than displacing it, is a spec choice. It would also give m-2 its right text.
- **(c) The unbound-key order** (TLV match, then a seat with no key, then a seat without a `--sibling-keys` key). Reasonable, but incomplete: fingerprint match should come right after TLV match. Where nothing distinguishes the seats, partial keys need the conservative rule in I-1 fix 2 or 3.

## Adversarial checks on the whole fold

- **Allowlist.** The new refusals quote:
  - key positions (`record k`/`plate k`);
  - `u8` seat numbers, typed at parse;
  - paths through `plates::show_path` (parsed; at most 255 components per E47);
  - the card by flag and value number.

  No key text is quoted. There are no new `print`/`write` calls in `crates/mr-cli/src`; everything goes through `Failure`, then the `out.rs` sink.
- **Exit codes.**
  - The new refusals are exit 1 (`Failure::fail`), as E47 says.
  - `@i=` given twice stays a usage error (exit 2) in `keys::one`, already on the list.
  - No new exit-2 path; the closed list is unchanged.
- **Windows line endings.** `m13a_common::lines` normalises `\r\n`, and `has`/`lacks` match single-line needles. Fine.
- **TRACE recount by independent parse** (8-column rows, **RETIRED** excluded): Total **1,528** (P 334, A 359, O 294, V 192, W 58, D 95, F 196). Every phase agrees with the Counts table (M13a 280 with P 105; M13b 125 with P 26 and A 19; M12 140; M11 229). No duplicate row names. By exact name against the captured run: M13b 125/125, M13a 280/280, M12 140/140, M11 229/229.
- **E47, E48, FOLLOWUPS and manual.** They agree with each other on the fold's rule, except as noted: the overclaims in I-1 and the two-step statement in n-1. The FOLLOWUPS `mr-spec-errata-e47`/`e48` status lines record the r4 fold.

## Gates (each captured once, under `/home/claude/scratch-m13b-r5/`; nextest is not installed here)

- `cargo test --locked --workspace --no-fail-fast`: 1,595 passed, 0 failed, 1 ignored (`workspace.txt`).
- `cargo fmt --check`: clean.
- `cargo clippy --locked --all-targets -- -D warnings`: clean.
- `bash ci/repro/vendor-freshness.sh`: OK.
- Revert and mutation runs: `revert-all.txt`, `revert-{A,B,E,F}.txt`.
- No tracked file modified; nothing committed or pushed.
