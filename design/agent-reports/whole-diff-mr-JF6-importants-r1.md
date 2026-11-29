C=0 I=1 M=4 N=3

# Whole-diff review: JF6 Importants (R6-1, R6-2), round 1

Scope: `git diff df51398 528d361` (RED ce2b323, GREEN c7d7a39, docs 528d361). Also toolkit `f85efa1..e9b1236 -- docs/manual/src/40-cli-reference/45-mr.md`, read only.

Verdict: one Important.
- **R6-2 holds.**
- **R6-1 holds on a card with no Fingerprints TLV and no Pubkeys TLV**, in every verb and route I tried.
- **R6-1 does not hold on a partly keyed card without fingerprints.** `upgrade --no-fingerprints` mints such cards, and the original bug reproduces there unchanged. The errata parks this case as owner choice 2. I judge it to be the same Important, not a separate spec item.

## Important

### I1. R6-1 does not hold on a partly keyed card without fingerprints, which `upgrade --no-fingerprints` mints: another family's plate is still "confirmed", `verify: passed`, and `address` gives its address with no caveat

**Where:** `crates/mr-codec/src/seating.rs`, `Seater::untied`:

```rust
if self.fps || !self.card.keyed().is_empty() {
    return;
}
```

This returns early for the whole card as soon as any seat is keyed. The manual's new sentence "A plate never confirms the seat it fills by itself" (45-mr.md, new paragraph after L340) is false for this card.

**Mechanism:**
- Q40 lets a keyed card accept the template-id stub.
- md-codec's template id hashes only the BIP 388 template (no keys, no paths), so every card of that template shares it.
- A plate from another wallet of the same template, at a seat's path, therefore fills an unkeyed seat. Standard BIP 48 paths (`m/48'/1'/i'/2'`) make that easy to hit.
- This is exactly J4 M3's mechanism.

**Repro** (fixtures `m13b_common::Up`):
1. Run `Up::new(MULTI)` with `keyed = [0]`, `md1_fps = false`, `--no-fingerprints` and `--accept-typed-letter @0 @1 @2`. It mints card `5a0886e30a4816e7`; `decode` shows "seat fingerprints: none", and `verify` shows "seat @0 (keyed by the card)".
2. Take a plate of `other(1, "jf6-other-family")` at `m/48'/1'/1'/2'` carrying the card's template-id stub, plus seat @2's own plate.
3. `mr verify <card> --network testnet --keys <foreign @1 plate> <own @2 plate>` prints "seat @1: confirmed by plate 1" and "verify: passed", exit 0.
4. `mr address … --epoch 0 --slot 0 --index 0` with the same keys prints `tb1q88c8wh…ynjevt`, with no warning.

**Why Important:**
- It is the R6-1 / round-1-Critical class: a wrong key passes `verify`, and `address` hands out an address that is not the wallet's.
- The card comes from a shipped verb (`upgrade --no-fingerprints` on a partly keyed md1).
- The unkeyed seats are as untied as on a fully keyless card. The errata itself says "Both are equally untied" (E56 choice 2). Deferring them leaves the fix partial.

**Suggested fix:**
- Make the predicate per seat, not per card. Skip only a seat that `keyed_xpub(i)` keys.
- On a card with any keyed seat, treat a plate-filled unkeyed seat as untied when the plate's stub is the template-id stub, or when the filler is a record (a record has no stub). A plate carrying the keyed policy-id stub is tied to this card and can stay "confirmed".
- Add a RED row on `Fx::new(MULTI).no_fingerprints().keyed(&[0])` with a template-stub foreign plate at seat @1. Cover `verify`, `address` and `member`.
- Fix the manual sentence to match.

## Minor

### M1. A seat whose fingerprint is `00000000`, on a fingerprinted card, is still "confirmed" by a foreign key whose record (or plate) also carries `00000000`

**Where:** the same predicate (`self.fps` returns early); E56 choice 2.

**Repro:**
1. `Cr::new(MULTI)` with `@1=[00000000/…]xpub` mints with the Q38 warning.
2. `verify` with own records for @0 and @2, plus a foreign record `[00000000/48…]` at seat @1's path, prints "seat @1: confirmed by record 2" and "verify: passed".
3. Other foreign keys at that seat are refused:
   - a plate with no fingerprint: "carries no origin fingerprint, and this card declares fingerprints";
   - a plate or record with the stranger's real fingerprint: "only a plate carrying 00000000 satisfies".

**Why Minor:** it needs the foreign key also to carry `00000000`, so it is narrow.

**Fix:** treat a declared `00000000` seat as fingerprint-less in the untied predicate.

### M2. The numbering lead is unqualified: in the swap reading that choice 7 names, following it mints a swapped card silently

**Where:** `crates/mr-cli/src/create.rs`, the `typed_path.len() == off_path.len()` branch.

**Case:** OH_SWAPPED with the two records bound to each other's typed numbers (re-pinned row `jf3_r1_mg_create_swapped_keys_non_identity_labels`).
- The lead says "export each key at its stored seat's path".
- If the bindings were the mistake, re-exporting makes them fit, and the card mints with exit 0 and the holders swapped.
- This mirrors R6-2. The lead is defensible, because it keeps the user's own binding (their declaration) where the old hint changed it.

**Fix:** add one qualifier to the lead, for example "…: export each key at its stored seat's path, as below, if each `@j=` names its key's holder (`mr units` shows each typed @j's place in the template); otherwise bind each key to the typed number whose path it is at".

### M3. A `--no-fingerprints` card with heir seats can never print "passes" for `create`'s own closing check

**Where:** `crates/mr-codec/src/guard.rs`, `unengraved_lines`. That text says:
- "this set is unrecoverable until … `mr verify … --seeds "SEEDS_YOU_HOLD" --keys "KEY_1" "KEY_2"` passes";
- "seal each heir's bag only after your own run above passes with that bag's mk1 plates".

**Problem:**
- On a card without fingerprints, every seat the creator fills only from a record or plate is now untied.
- That run now always ends "verify: read, but seats … are not confirmed" (exit 0).
- The printed gate can no longer be met in its own words.

**Fix:** on a card without fingerprints, say "passes, or reads with each such seat's seat check compared with its holder's". Mirror the change in the manual.

### M4. `export` and the heir file say "compare the plate's seat check" but never print one; `export` gives no warning

**Where:** `crates/mr-cli/src/export.rs:2149` (only `confirmation_report` is printed).

**Repro:** `mr export <nofp OH card> --keys <own @0 plate> <foreign @1 plate>`.
- Stdout and the heir file say "seat @1: filled by plate 2 (… compare the plate's seat check with the seat holder's)".
- No `sc:` value appears anywhere in the output.
- Stderr has no warning, although `export`'s descriptors are importable as a watch-only wallet that hands out addresses. E56 choice 5 accepts this.

**Fix:** print each untied seat's seat check on its "filled by" line (or "(`mr verify` prints it)", as `member` and `address` do). Consider the same stderr warning `member` and `address` give.

## Nits

- **N1.** On a no-fingerprints card where a record (not a plate) fills a seat, `verify`'s last line still says "nothing on it ties a plate to this wallet". It should be "a plate or record" (`verify.rs`, the `untied` line).
- **N2.** The numbering lead strips a "same key as typed @j's: one key fills one seat" hint. Repro: `Cr::new("wsh(multi(2,@1,@0,@2))")` with keys at their typed paths and typed @0's record replaced by typed @1's. The output gives the lead plus "export the key at m/…/0'" only, so the duplicate-key diagnosis is lost (`create.rs`, typed_path push). Fix: don't push to `typed_path` when the hint is the same-key hint, or don't strip it.
- **N3.** "each of these keys is …" reads oddly when only one key is off path (T8 above).

## Checked and fine

**R6-1 on a fully keyless card without fingerprints:**
- `verify` never prints "confirmed" or "verify: passed" for a plate-filled seat, in any of these: unbound plates, plates bound `@i=`, a plate carrying an origin fingerprint, a foreign device record ("filled by record 2"), and `--against` a keyless md1.
- `member` (default, `--as descriptor`, `--as policy`) and `address` (receive and `--change`) warn per untied seat.
- `export`, the heir file and `member --for-spend` print the "filled by" line.
- `--try-seatings` on a shared-path card shows "undecided", never "confirmed".
- A seed that disagrees with its plate is still refused (no address printed). A seed that agrees keeps "confirmed by plate k".

**No wrong demotions:** a fingerprinted card is unchanged and still refuses the foreign plate (exit 1). Pubkeys TLV seats and seed-filled seats are not demoted.

**`verify` exit 0:** defensible. Spec §7 `verify` (L14400-14450) lists its failures and this is not one of them.

**`upgrade`:** it requires a witness for unkeyed seats (`uprun.rs:136`). It has no bind hint at all: a swapped binding gets "its path is …, the seat's …", so nothing is left unfixed there.

**R6-2 lead, by template:**

| Template / case | Result |
|---|---|
| J2 N1, every key at its typed path | Lead fires. Mapping matches `mr units` exactly ("typed @1 = stored @0, typed @2 = stored @1, typed @0 = stored @2, typed @4 = stored @3, typed @3 = stored @4"). |
| `multi(2,@1,@0,@2)` | Lead fires (2 entries). |
| J2 N1, only @1 and @2 at typed paths, the rest correct | Lead fires (2 entries). |
| J2 N1 with `--round @4=1` | Lead fires (36' vs 35'). |
| Hot seat at typed @0 of `or_d(multi(2,@1,@2,@3),and_v(v:pkh(@0),after(…)))` | Lead fires and the hot seat is excluded. |
| Mixed case (one key at a random path) | No lead; each typed-path key gets the qualified hint, naming the right typed number. |
| In-order templates | Never get the lead (requires i ≠ j). |

`verify` and `member` keep the bind hint at `plates.rs:1939`.

**RED-ness:** I ran `jf6_items.rs` on `git archive c7d7a39^` with sources touched. 7 rows fail and the guard row passes, each at its own assertion:
- verify: line 45, "confirmed by";
- address and member: lines 139 and 166, missing warning;
- create clause: line 184;
- seed-agrees: line 101, "filled by" missing (the "confirmed by plate 2" assertion above it passed);
- numbering: line 206, "bind it" present;
- qualified: line 229.

The test file is identical between RED and GREEN.

**Re-pins:** only the four named, each for the intended text.

**Vectors:** `mr vectors --out` gives `diff -r` against `crates/mr-codec/tests/vectors` empty.

**Hygiene:**
- No new printed commands, no heredocs, `$(…)` or `<placeholder>`.
- E47: new texts quote only labels ("plate 2", "record 1") and seat checks.
- Manual: in step with every new text, and no new double-backtick span ends in "```". The one pre-existing span at L228 (`<fp>```)`) is untouched context.

**Ignored rows:** the `#[ignore]`d Core rows in `m14_regtest.rs` and `m15_offline.rs` compile. Their only `verify: passed` pin (m14 L2206) is on a fingerprinted card.

**Errata and docs:** spec line citations at `b4800d0` check out (L5025, L6587-6588, L9263, L9287, L14443). TRACE (8 rows, names exact) and the FOLLOWUPS entry are accurate.

## What I ran

All work was in worktree `/home/claude/review-jf6` at `528d361`, target `/home/claude/review-target-jf6` (dev profile, debug info off).
- `cargo build --locked -p mr-cli` and `cargo test --locked -p mr-cli --test jf6_items`: 8/8 pass.
- `cargo test --locked --workspace --no-run`, then all 133 test binaries in parallel (xargs -P 20, output captured once): 2620 passed, 0 failed, 31 ignored. The run includes my scratch probe file, which was then removed.
- `cargo test --locked --doc`: ok.
- `cargo fmt --check`: clean.
- `cargo clippy --locked --all-targets -- -D warnings`: clean.
- `mr vectors --out` plus `diff -r`: empty.
- RED check: `git archive c7d7a39^` into `/home/claude/rv-jf6`, same target dir, `cargo test --test jf6_items`.
- Scratch probe tests (removed) built the fixtures: keyless card without fingerprints, partly keyed card, upgrade-minted partly keyed card, a create with a `00000000` seat, a shared-path card, and the R6-2 template matrix. The probes then drove the `mr` binary through `verify`, `address`, `member`, `member --for-spend`, `export` (including `--heir-file` and `--try-seatings`), `verify --against`, `units` and `decode`.
- `bash ci/repro/vendor-freshness.sh` was not run: no dependency changed in the diff.

Cleanup: removed `/home/claude/rv-jf6`, `/home/claude/review-target-jf6`, the probe directory `/home/claude/probe-jf6`, and the worktree (`git worktree remove --force /home/claude/review-jf6`). Nothing was edited or committed in `/home/claude/mnemonic-refugium`, and its status is clean.
