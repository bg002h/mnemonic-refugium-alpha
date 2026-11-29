plan-r1-s2: 0C/0I/2M/4N

# W-14 stage 1 build plan, review r1, slice S2: Steps 2-3 (GREEN W walk 2b, GREEN H horizon)

Reviewer: Opus, brief `coordinator/briefs/w14-stage1-plan-r1-slices.md` (Common + S2). Plan
`design/PLAN_build_w14-stage1.md` at `81f866a3` (plan `1e4eb8b4`, plan-owned edits `497d8f43`);
spec at `96fcc847`. The replay was probed, not replayed: `/scratch/code/shibboleth/mr-w14s1-ctl-replay`
(RED `2d328db4`, W `756833a0`, H `a433eeec`, head `db819150`), its `mr` at
`/scratch/cache/w14s1-plan-target/debug/mr` (`mr 0.1.0-dev (db819150)`).

**Verdict.** Steps 2 and 3 are correct against spec §5c *Walk 2b*, §3 *Horizon*, *Reserved flags*,
§7 `create` *Horizon*, E59 items 1-2, T3g and G18. Sonnet can run them literally: the replay's W and
H outputs equal the plan's expected lines (`applied 22 edit(s) of step W to 11 file(s)`, `4301 tests
run: 4158 passed, 143 failed`, `step-ok`; `applied 19 … to 9 file(s)`, `4173 passed, 128 failed`,
`step-ok`; log lines 388-441). No Critical, no Important. Two Minors: a disposition that claims a pin
nothing gives (M1), and a checker name in §5's preamble that does not exist (M2).

## 1. Every vector the spec prints comes out (item 1)

- **Independent re-derivation** (not `stage1vectors.py`, not `grown2b.py`). I wrote a pure-stdlib
  walk 2b from BIP-32 hardened CKD, BIP-85's HMAC, BIP-39 encode/PBKDF2 and secp256k1/hash160
  (`/scratch/cache/w14s1-plan-r1-s2-w2b_indep.py`; it reads the expected values from the spec text
  and rebuilds each source root from its draws). Result: `TOTAL 138 child values checked, 0 differ`,
  and all 10 roots' fingerprints are equal: the BIP-85 xprv `627ef3a6`, `abandon ×23 art` `5436d724`,
  the masks {B,D} `e99e4776`, {B…H} `35086045` and {B…P} `919d98ca`, coins `67db4865`, dice
  `432124d8`, pills {B,D} `7a39df0e`, pills {B…H} `128017c0`, and dice with `TREZOR` `a80f1dc9`. That
  is every letter, mainnet and signet. The coins, dice and pills entropies and words assert equal to
  §5c's. The spec's example "D … at 270045 by walk 2b" gives `(270045, 'aad17b2f')`.
- **The codec.** I extracted every `L index fp` triple from `w14s1_codec.rs` (at W) and compared it
  mechanically with §5c's: 138 = 138, none missing, none extra. The 33 rows homed at W, run by exact
  name on the replay build: `33 tests run: 33 passed`
  (`/scratch/cache/w14s1-plan-r1-s2-Wrows.log`).
- **The built `mr`.** `mr child` refuses every published vector root (the zero-tail {B,D} and the
  coins root each exit 1, the published-tail refusal). So the spec's vectors reach only the codec,
  and the codec rows above cover them. To check `mr` itself, I ran `mr child --network
  main|testnet|signet` (no card) on all eight fixture roots FX1-FX8 and compared its printed words
  with my independent walk 2b (`/scratch/cache/w14s1-plan-r1-s2-mrchild_check.py`): `78 children
  compared, 0 runs differ`. Every run printed "base index 270028"/"274124" as §7 says. FX3 testnet
  (D 274127 before B 274144) is a case fold I's chain would get wrong.
- **Edit blocks against the spec.** W16's `grown_probe` follows the spec's loop step by step: G18
  first, then the prefix `83696968'/39'/0'/24'`, the indexes `BASE(coin)…+window-1`, `k` invalid →
  continue, HMAC, letter, master invalid → continue, then return. T3g's text and its `for_root`
  renumbering are right, and the error maps to exit 1 (`Failure::fail(public_text)`, default arm).
  H15 and H17 follow Build impact (3): write `y&31` then `y>>5`, refuse `y>63` with "horizon {y} does
  not fit 6 bits", read both parts under "horizon", then refuse below 11. H3 gives §7's text, and
  H1/H2/H4/H19 give §7's help (the built `--help` prints it for `create` and `upgrade`). The four
  corpus files decode to `10100 1` = 52, `01010 1` = 42, `11111 1` = 63 and `01010 0` = 10 (refused,
  "… 11 to 63").

## 2. Every caller changed or proven unaffected (item 2)

- **`chain`/`chain_probe`.** At RED the real callers of `chain`, `chain_probe`, `ROOT_CHAIN_BASE`,
  `ROOT_WINDOW`, `ChainMiss` and `RootChainExhausted` are `child.rs:150`, `rootrun.rs:434`,
  `root.rs:269`, `error.rs` (variant and `for_root`), `m9_guard.rs:5718`, and the test helpers in
  `fi10_pointer`, `fi3_root_child`, `fi7_kits`, `fj2_common` (two) and `root_fixtures`; `fi2_root` was
  rewritten at RED. W1-W22 cover each one. A `git grep` for all of them at W and at head finds
  nothing left. T10 reads `r.children`, which W12's loop fills, so it needs no change of its own.
  `mr root` derives no children. `design/SPEC_mr_codec_api.md` and the API stubs name none of them.
- **The header horizon.** Every reader goes through `Header::horizon: Option<u8>`, and 63 fits. The
  guard's horizon arithmetic is i128 (`horizon_blocks`, `horizon_seconds`, `e_hi`). The set id omits
  the field (`encode_set_id_form_with_lengths`: `h.horizon.filter(|_| card)`). `upgrade` builds the
  same `CreateRequest`, so H3's refusal and the encoder cover it. No `src` text still names the floor
  flag except H8's and H13's new history notes. One old encoder survives outside `crates/`: N4.

## 3. Cards made before stage 1 (item 3)

- **Horizon.** A base corpus card with horizon 25 (`m7_id_vec_setid_excludes_fields`) decodes with
  the built `mr decode` to `horizon: 25 years`, the same set id `97d087c29febe651` and the same digest
  `1d1b1ede67593a6c`. Across the build, `git diff 96fcc847 db819150 -- crates/mr-codec/tests/vectors/`
  touches only the four horizon files, the removed floor-flag file and the manifest.
- **Walk 2b.** I ran the new `mr child --check` on the base's own (fold I chain) `j3` card, from
  `fj1_base/cards.json` at `96fcc847`, with FX2. On testnet: B and E match (the first letter, and a
  letter no earlier index carries), and C, D, F, G and H read "not a child of this root as read: no
  words printed", exit 1. On mainnet: T23, exit 1. It fails closed, prints no wrong words, and shows
  §5c's "re-make it".

## Findings

### M1 [plan] (and [plan-owned edit] in its FOLLOWUPS disposition) — r1 N3 recorded "built", but no test pins it

- **Location.** Plan §3.3 L377 ("r1 | N3 | built: `child.rs` grows every mask letter;
  `w14s1_child_walk2b_indexes`"). The same claim is in the four review entries' **Dispositions** that
  `497d8f43` wrote to `design/FOLLOWUPS.md` ("N3 built (`mr child` grows every mask letter; row
  `w14s1_child_walk2b_indexes`)").
- **Failure scenario.** Build impact (1) requires the fact "its fingerprint is this root's child <M>"
  to range over the mask's letters. W2 builds that correctly. But both legs of the named row pass
  `--letters` equal to the whole mask (FX3 B,C,D,G,H; FX1 B,D), and
  `fi_mr_child_per_seat_lines` runs without `--letters`. So no test can tell "grow every mask
  letter" from "grow only the asked letters". A later edit that narrows the derivation would silently
  drop the fact, while the disposition still says it is built and pinned.
- **How shown.** In a scratch worktree at `db819150`, I changed W2's filter to
  `.filter(|l| selected.contains(l))` and ran the whole suite once: `4301 tests run: 4301 passed`
  (`/scratch/cache/w14s1-plan-r1-s2-mut1.log`). With the leg below added, the mutated build prints
  "seat @0 letter B: not a child of this root" with no fact and fails `1 failed`
  (`…-probe-mut.log`); the plan's code passes `1 passed` (`…-probe-ok.log`).
- **Likelihood (RULES).** It fails closed: exit 1 and "no words printed" either way; only the
  diagnostic fact is lost. No printed command fails. It needs three conditions: (1) a later change
  narrows `child.rs`'s derivation (the plan's W2 is right); (2) a card whose seat with letter X
  carries the root's child M ≠ X (a swapped or mis-engraved card, which `create` never mints); (3)
  `--letters` naming a subset without M.
- **Fix text.** Add **Edit W23: `crates/mr-cli/tests/fi3_root_child.rs` (replace)**. The anchor is
  unique at W, and the result is rustfmt-clean (edition 2024). Old:
  ````
      // Another root's card: no fact.
      let other = j1_card_of(&FX2);
  ````
  New:
  ````
      // The fact reads the whole mask, whatever `--letters` asks for (spec
      // §11.1 Build impact (1); review r1 N3).
      let o = child_on(&swapped, &["--letters", "B"], "");
      code(&o, 1);
      let so = out(&o);
      assert!(
          so.contains(
              "seat @0 letter B: not a child of this root: its fingerprint is this root's child D"
          ),
          "{so}"
      );
      // Another root's card: no fact.
      let other = j1_card_of(&FX2);
  ````
  Then make these changes. In Step 2's expected output and commit message: `applied 23 edit(s) of
  step W to 11 file(s)` and "edits W1-W23". In §3.3 L377 and the FOLLOWUPS dispositions: "N3 built
  (`mr child` grows every mask letter; `fi_mr_child_per_seat_lines`'s `--letters B` leg)". The
  test counts do not change.

### M2 [plan] — §5's run template names a checker that does not exist

- **Location.** §5 L865 and L869: `python3 design/plan-w14s1-check.py $S target/gate/$S.log`, and
  "The checker `design/plan-w14s1-check.py` (written by step 1, edit R1)".
- **Failure scenario.** No such file exists at RED (`ls`: "No such file"). Edit R1 (L5287) edits
  `crates/mr-cli/tests/all.rs`. Steps 2 and 3 (L1177, L1712), and §1 L86, run
  `design/w14-tools/stage1steps.py`, which the replay used. A Sonnet that takes the "Every GREEN
  step's run" template at its word either runs a command that fails, or meets two checker names and
  has to stop and ask. It fails closed, and no wrong build can follow. One condition only, so this is
  graded on its merits: wrong wording, harmless.
- **Fix text.** At L865: `python3 design/w14-tools/stage1steps.py $S target/gate/$S.log`. At L869:
  "The checker `design/w14-tools/stage1steps.py` (written by step 1)". This overlaps S4's procedure
  lens; it is graded here because it is how steps 2 and 3 are run.

### N1 [plan] — stale prose the W and H edits leave

`rootrun.rs` L344 still says "the chain (T3)" (T3 is now T3g), and L34 and L67 say "once the chain is
computed". The test helpers `m4_common/mod.rs` L157 "(value, floor flag)" and L252, and
`m7_common/mod.rs` L137, L144 and L157 ("the reserved floor flag"), describe the 6 bits as fold I's.
Build impact (3) requires only `src` doc comments in `header.rs`, `identity.rs` and `error.rs`, which
H8-H18 cover.

### N2 [plan] — a third `Error::Bip85` text changes, unlisted

W16 changes "the root's chain prefix key is invalid (BIP-32)" to "the root's grown prefix key is
invalid (BIP-32)". Through `public_text`'s default arm, `create --root` and `mr child` would print it
(probability about 2⁻¹²⁷ per root). §3.4 says "D8's two `Error::Bip85` texts are codec-only" and the
build "adds no new user-visible wording". Name this third text there. Also, D8's "a window of <w>
indexes passes 2^31" has no test (it is reachable only through `#[doc(hidden)] grown_probe`).

### N3 [plan] — D10's exclusion of the identity files gives a wrong reason

`w14s1_hdr_cards_unchanged_at_31_or_less` (homed H) leaves `fold_i_identity.json` and
`fold_j1_identity.json` out of the base hash "(walk 2b's)". Neither file changes in the build (the
diff above), so the reason is wrong and the row covers less than it could. Step 7's identity scripts
still cover both files. Fix: drop them from `EXCEPT`, re-measure `BASE` and the count, and correct
D10's text. Or keep them out and give the true reason.

### N4 [plan] — two Python identity models still write the horizon as fold I's 5 bits plus floor flag

`scripts/fold-i-identity.py:349` and `scripts/fold-j1-identity.py:273` write
`w.put(h["horizon"], 5).put(0, 1)`. For a horizon of 32 or more, `put` raises `ValueError("… does
not fit 5 bits")`: it fails closed. Their vectors hold no such horizon, so step 7's "matches (7 cards)"
and "(6 cards)" stand, but no plan text records them as checked and unaffected. Fix, if they are kept
current: `w.put(h["horizon"] & 31, 5).put(h["horizon"] >> 5, 1)  # the horizon: its 5 low bits, then
its high bit (W-14 stage 1)`. Otherwise, add one sentence to §7 saying the two scripts model fold I
and J1 only.

## Housekeeping

The scratch worktree `/scratch/cache/w14s1-plan-r1-s2` is removed (`git worktree remove`). Its target
`/scratch/cache/w14s1-plan-r1-s2-target` (4.8G) is **left**: the `block-rm-rf` hook refused `rm -rf`,
and I did not work around it. Logs and scripts:
`/scratch/cache/w14s1-plan-r1-s2-{Wrows,mut1,probe-mut,probe-ok}.log` and
`…-{w2b_indep,mrchild_check}.py`. Run the scripts from a directory that holds `spec.md` (`git show
96fcc847:design/SPEC_refugium_mr1.md`) and `w2b_indep.py`.

Outside slice (ungraded): none.
