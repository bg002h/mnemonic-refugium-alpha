# Whole-diff review r6: M13b `mr upgrade`, the r5 fold (`580c7e0..3cbbc19`, toolkit `2222b94`)

## Verdict: RED

**2 Important, 0 Critical.**

The fold closes r5 I-1 as reported. Every probe r5 listed now refuses:
- the partial unbound key, with and without its fingerprint;
- the md1 without fingerprints;
- the wrong-fingerprint `@0=`;

each in `upgrade` and `create`, as `--sibling` and as `--bundle-card`. For every rule but one there is a test that fails when the rule's code is reverted. Rule C's matching is correct and bounded.

Two Important findings remain:
- **I-1 (new).** The m-1 fix ("per-seat readers use identified keys only") turns §5c's no-override hot/cold refusal into an issued card. The case is a hot child that is a cold seat of a given `mr1` card, when that card's keys were given unbound on a shared path. At `580c7e0` the same run was refused.
- **I-2 (older than the fold).** A given card that declares `00000000` for a seat whose key is unknown lets a real collision through. It happens in both verbs and with both flags, for md1 and `mr1` siblings. For an `mr1` sibling it happens even with the same seed letter at the same path. It contradicts the fold's own reading A, E48 (14), and the E47 and manual sentences on the collision test.

## Critical

None.

## Important

### I-1 (r6): a hot child on a cold seat of a given `mr1` card is issued when that card's keys fill a shared path unbound

**Where.**
- `crates/mr-cli/src/create/sibling.rs` L473-L475: `sibling_keys` keeps only identified keys. It feeds `HistoryCard::from_card` at `crates/mr-cli/src/create/hotrun.rs` L75.
- `crates/mr-codec/src/history.rs`:
  - `seat_holds` (L846-L857) returns `None` for every undistinguished seat;
  - `cross_card_guard_given` (L906-L947) then falls to the letter-only print instead of `HotChildOnSiblingSeat`.
- E47 and E48 (6) describe this as intended: "the hot-child history read[s] a `--sibling-keys` key only where it is identified with its seat, and treat[s] a seat filled among undistinguished ones as undecided".

**Probe.** The file was untracked and has been removed; a copy is at `/home/claude/scratch-m13b-r6/zz_probe_r6.rs`, output in `probe3.txt` and `probe3-prefold.txt`.
- The sibling: an `mr1` card, a 2-of-3 on `m/48'/1'/0'/2'`, minted with `--no-fingerprints` by `upgrade`. Its seat @2 is child 24/0 of A/m13a.
- The run: `create` with the owner-heir preset, `--hot @0 --hot-child A:24 --first-hot-child A`, rounds 1, `--sibling <card>`.

| `--sibling-keys` | at `580c7e0` | at `3cbbc19` |
|---|---|---|
| none | exit 0, letter-only warning (the spec's print) | same |
| all three, unbound (either order) | **exit 1**: "hot child 24/0 of seed A fills set … seat @2 (or @0): a BIP-85 child may fill only the hot seat" | **exit 0, card issued**, letter-only warning only |
| all three, `@i=` bound | exit 1 | exit 1 |

**Why it matters.**
- §5c's guardrail refuses the hot child on another set's cold seat, with no override. If the hot device is lost, that set is compromised.
- Here the user gives exactly what the spec says decides it: every key of that card. The child's key is one of them.
- Which undistinguished seat holds it does not matter when none of those seats is the card's hot seat. The refusal is certain, yet the build issues the card.
- Related effects of the same cause:
  - `history::confirm` (L253-L266) reports the hot parent "unconfirmed … pass its `--sibling-keys` to confirm" when those keys were passed but fill the hot seat's path undistinguished.
  - `crosscard_impossible` (`create.rs` L2065, now `!g.has_sibling_keys`) stays silent for such a card, though no per-seat decision was made.

**Fix, with rows.**
- Give `HistoryCard` each undecided seat's candidate keys: the keys that filled its path's undistinguished seats.
- In `cross_card_guard_given`: if the child derives one of those keys at that path, refuse with `HotChildOnSiblingSeat` when none of those seats is the card's hot seat. Refuse as undecidable ("bind each with `@i=`") when one of them is the hot seat, unless `--hot-on` names the card.
- Apply the same rule to the reverse check (`child_xpub`, L957-L959) and to `confirm`.

Rows to add:
- the probe's two unbound orders refused;
- a card whose hot seat shares the path, refused as undecidable;
- `--hot-on` honoured.

Then correct the E47/E48 (6) sentence.

### I-2 (r6): a declared `00000000` on a seat whose key is unknown decides "no collision"

**Where.** `crates/mr-cli/src/create/sibling.rs` L733-L741:

```rust
let fp = match (s.fingerprint, g.fps[j]) {
    (Some(a), Some(b)) if known => real(Some(a)).is_some() && a == b,
    (Some(a), Some(b)) => a == b,
    _ => false,
};
...
} else if known || (s.fingerprint.is_some() && g.fps[j].is_some()) {
    continue;
```

When the seat's key is unknown, a declared `00000000` on either side counts as a fingerprint that differs, so the seat is skipped. The letter test and the undecidable refusal never run. The condition predates the fold (at `580c7e0`: `if a != b { continue; }`), but the fold adopted reading A ("`00000000` decides nothing") and applied it only to seats whose key is known.

**Probes** (`probe1.txt`, `probe4.txt`). Each sibling shares the new card's seat @0 seed and origin path, which is a real collision.

| Sibling | `upgrade --sibling` | `upgrade --bundle-card` | `create --sibling` | `create --bundle-card` |
|---|---|---|---|---|
| md1 declaring `00000000` for @0 (per-seat paths), no keys | **exit 0** | **exit 0, listed** | **exit 0** | **exit 0, listed** |
| the same on shared paths | **exit 0** | **exit 0, listed** | | |
| the same, with its @1 key given (identified by fingerprint) | **exit 0** | | | |
| `mr1` sibling minted from a `[00000000/…]` @0 record (same letter A at the same path) | **exit 0** | **exit 0, listed** | | |
| control: the md1 with real fingerprints | | | exit 1, collides | |

**Why it matters.**
- §7: "Two cards collide when any key matches … A collision is refused, with no override."
- For an `mr1` sibling, §7 says the (letter, path) fallback "always applies", and here it would catch the collision (same letter, same path), but it is skipped.
- The build's own readings treat a declared `00000000` as unknown: E48 (14), "A declared `00000000` is not compared (it is §9 Q38's unknown fingerprint)"; the fold's `real()`; the M13a warning that such a card cannot be matched by fingerprint.
- E47 and the manual (`45-mr.md`, the `create` paragraph in `2222b94`) both say that a seat whose key is unknown gets the letter test, else the undecidable refusal. The code does not do that here.
- An md1 from another tool that writes `00000000` for an unknown origin is a realistic input, and `mr` itself mints `mr1` cards that declare it (with a warning).

**Fix.**
- Where the key is unknown, treat `00000000` on either side as undeclared: `real(s.fingerprint)` and `real(g.fps[j])` in both the `fp` match and the `continue` guard. Such a seat then falls through to the letter test, else the undecidable refusal.
- An equal `00000000` pair should also stop counting as "the same master fingerprint". Today it is a false collision: fail-safe, but the text is wrong.
- Rows to add: the four probe columns, and the `mr1` same-letter case.
- If the spec thread instead rules E29 literal here ("that fingerprint, not none"), this becomes a spec question. But then E48 (14) and the fold's reading A would need to change with it.

## Minor

### m-1 (r6): a partial Fingerprints TLV makes the fill rule refuse a complete key set, with advice that does not help

**Where.** `sibling.rs` L339-L364.
- `open` counts every open seat at the path, including a seat that declares a real fingerprint none of the pending keys carries.
- When `matching` fails, the refusal reuses the "may be the key of seat … give every key of that path" text.

**Probes** (`probe1.txt`). The md1's Fingerprints TLV declares only seat @2.
- The keys of @0 and @1 given unbound: refused as undecidable. Nothing but @0 and @1 can take them, and @2 is decided by its fingerprint.
- Three keys, where @2's declared fingerprint matches none of them: refused as "may be the key of seat @0 or @1 … give every key of that path". The real fault is a key too many for those seats.

Both fail safe.

**Fix.**
- Take `open` as the union of `may(k)` over the pending keys at the path; seats outside it stay unknown for the (fingerprint, path) pass.
- Give the no-matching case its own text.

### m-2 (r6): E47 and the manual overstate the unknown-seat letter test

E47's collision paragraph and the manual say that a seat whose key is unknown gets "the (letter, path) test, else it refuses as undecidable". The code skips both whenever both cards declare fingerprints. That is right for real fingerprints, but I-2 shows where it is not. Restate the rule with I-2's fix.

## Nit

- **n-1.** Rule D's fingerprint branch has no test: the pass-1 refusal of a key carrying the fingerprint of a seat that the Pubkeys TLV keys with another key (`sibling.rs` L253-L258). Mutation D2 (`if false`) fails no test. It fails safe (the TLV key is still compared, giving the misleading collision text of r5 m-2), but the rule deserves a row.
- **n-2.** E47, E48 (6) and the manual say "a key may be an open seat's when that seat declares its fingerprint or none". The code (`may`, L274-L277) also treats a seat that declares `00000000` as declaring none. Say so.

## For the spec thread (the implementer's questions)

- **C refuses a partial key even for the md1 given back.** Acceptable and fail-safe. The same md1 given with no keys, with all its keys, or with a key carrying its real fingerprint is still set aside (probes "self: all zero" and "self: partial real"). The refusal names the remedy.
- **D refuses rather than displaces.** Right. The key is either wrong or the card is not the one the user means; neither should become a collision text. Rows exist for the bound branch and for pass 2; see n-1 for pass 1.
- **`00000000`.** Deciding nothing in placement is right. The collision test must read it the same way (I-2), and so should the history readers:
  - `seat_holds` (`history.rs` L846);
  - `sibling_letter_warnings` (`hotrun.rs` L524-L525);
  - `letter_reuse` (`sibling.rs` L914).

  They all read a declared `00000000` as a real fingerprint, which produces "another seed" warnings and skips guard refusals. These predate the fold; worth one sweep with I-2.
- **Keyed-but-not-identified.** Right for the collision test: keys are compared as a set, and every open seat at the path is filled. Right for the letter-reuse warnings. Wrong for the hot/cold guardrail, which needs "holds one of these seats", not "unknown" (I-1).
- **Residual risk: a foreign key on a card without fingerprints.** A wrong key, bound or filling a path, marks a seat known and suppresses the letter and undecidable fallbacks. Nothing in the input can detect it. §7 takes `--sibling-keys` as "the sibling's xpubs". Documenting this as the user's assertion, as E47 now does implicitly, is a fair spec reading. Where fingerprints are declared, rule E keeps the (fingerprint, path) test independent of where the key went, so the risk is confined to cards without real fingerprints.

## Rule C's matching: correct and bounded

- `matching` (L377-L415) is Kuhn's augmenting-path algorithm. The reassignment is correct: `retain` drops the seat's previous owner after that key is re-routed. It returns a perfect matching of keys, or `None`.
- Any perfect matching serves, because only the set of keys at the path is used:
  - loop 1 compares all keys against all seats;
  - `keys_agree` compares multisets per path;
  - the texts name the undistinguished seats.
- Every undistinguished open seat at the path is filled, so the "known" seats in loop 2 hold exactly that path's key set.
- **Bounds:**
  - keys per path are capped at the open seats first (L342-L345);
  - pass 2 places at least one key per round or stops (at most K rounds, each O(K·n));
  - `matching` is O(K·E·n) on seat counts.
- Only the texts are off in the edge cases of m-1.

## r5 findings: status

| Finding | Status | Evidence (revert or mutation of `sibling.rs`; tree restored after each) |
|---|---|---|
| r5 I-1: partial unbound key with its fingerprint (`upgrade`/`create`, both flags) | Fixed | `…_partial_unbound_key_refused`, `m13a_create_shared_path_partial_key_refused`; fail with fingerprint placement and `may`'s fingerprint filter removed (B2) |
| r5 I-1: the same with `00000000`, or on an md1 without fingerprints | Fixed | the same rows; fail with the `keys < open` refusal removed (C) |
| r5 I-1: `@0=` with the wrong fingerprint | Fixed | `…_wrong_fingerprint_binding_refused`, `m13a_create_shared_path_wrong_fingerprint_refused`; fail with the bound fingerprint check disabled (I) |
| Reading A (`00000000` decides nothing) | Fixed in placement; **open in the collision test → I-2** | `real()` replaced by the identity (A) fails 5 rows |
| Rule E (fingerprint pass on known seats) | Fixed | E mutation fails `…_wrong_fingerprint_binding_refused` |
| Unbound fingerprint that no open seat declares | Fixed | H fails `…_unbound_key_fingerprint_refused`, `…_key_contradicts_tlv_refused` |
| r5 m-1 (per-seat readers) | Fixed as asked; **the fix demotes a guard refusal → I-1 (r6)** | F fails `m13a_create_letter_reuse_reads_identified_keys` |
| r5 m-2 (TLV-contradicting key; the collision names the real seat) | Fixed | D fails `…_key_contradicts_tlv_refused`, `m13b_fold_r4_tlv_key_still_compared`; G fails `…_collision_names_real_seat`; D2 survives (n-1) |
| r5 n-1 (the three-step rule stated) | Fixed | E47, E48 (6) and the manual now state the same four-step rule |
| E47/manual overclaims ("whatever the order") | Fixed (dropped) | `3cbbc19`, `2222b94` |

B1 (only pass 1's fingerprint placement disabled) fails only `…_unbound_key_fingerprint_refused`, because pass 2's `may` filter places the same keys; the defence is layered. Mutation outputs are in `/home/claude/scratch-m13b-r6/mut/*.txt`.

## Probes that held (no finding)

- **Three seats at one path**, with and without fingerprints (`probe1.txt`; 30 runs over both flags):
  - partial keys, mixed `00000000` and real fingerprints, `@1=` plus an unbound key: each refused as undecidable or as a collision;
  - all three keys: a collision naming "seat @0, @1 or @2";
  - `@2`'s key alone, with fingerprints: seat @0 still collides by (fingerprint, path).
- **A partial TLV key** at @2 alone: the key is identified, and @0 is refused as "cannot tell".
- **The md1 given back:** all keys written `00000000` → set aside as the md1; a partial real-fingerprint key → set aside on its payload.

## Adversarial checks on the whole fold

- **Allowlist.**
  - The new texts quote key positions (`KeyInput::label`: kind plus position), `usize`/`u8` seat numbers, parsed paths through `plates::show_path`, and the card as `nth(flag, k)`.
  - No fingerprint and no key text is quoted.
  - The fold adds no `print`/`write`/`exit` in `crates/mr-cli/src`; everything goes through `Failure`, then the `out.rs` sink.
  - The row tests check that the keys' xpub text is absent.
- **Exit codes.**
  - Every new refusal is `Failure::fail` (exit 1).
  - `@i=` given twice stays exit 2 in `keys::one`, already listed.
  - The closed exit-2 list is unchanged.
- **Windows line endings.** The new rows use `has`/`lacks` with single-line needles, and `m13a_common::lines` normalises `\r\n`. Fine.
- **TRACE recount by independent parse** (8-cell rows, escaped pipes honoured, the 13 **RETIRED** rows excluded): Total **1,537** (D 95, P 340, W 59, O 295, F 196, V 192, A 360). M13a 283 (P 107), M13b 131 (P 30, A 20, O 20, F 53, V 6, W 2). Both agree with the Counts table, and no row name is duplicated. By exact name against the captured run: M13b 131/131, M13a 283/283, M12 140/140, M11 229/229. The fold's 9 rows are 8 new (M13b 6, M13a 3, less one moved into M13a's count as the table shows) plus the changed `m13b_fold_r4_tlv_key_still_compared`. That r4 row keeps its intent: the TLV comparison moved to an `@1=` case.
- **E47, E48 (6), FOLLOWUPS and the manual** agree with each other and with the code, except:
  - I-1: the history reader, stated as intended;
  - I-2 and m-2: the unknown-seat letter test;
  - n-2: the declared `00000000` in "declares none".

  The FOLLOWUPS `mr-spec-errata-e47`/`e48` status lines record the r5 fold.

## Gates

Each gate was captured once under `/home/claude/scratch-m13b-r6/`. nextest is not installed here.
- `cargo test --locked --workspace --no-fail-fast`: **1,604 passed, 0 failed, 1 ignored** (`workspace.txt`, doc tests included).
- `cargo fmt --check`: clean.
- `cargo clippy --locked --all-targets -- -D warnings`: clean (run after the probe file was removed).
- `bash ci/repro/vendor-freshness.sh`: OK.
- Probes are in `probe1.txt` … `probe4.txt` and `probe3-prefold.txt`; the mutation runs are in `mut/`.
- No tracked file was left modified (`git status` clean). The untracked probe file was removed, and nothing was committed or pushed.
