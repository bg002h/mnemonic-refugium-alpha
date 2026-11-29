plan-r2-s2: 0C/0I/1M/1N

# W-14 stage 1 build plan, review r2, slice S2: Steps 2-3 (GREEN W walk 2b, GREEN H horizon)

Reviewer: Opus, brief `coordinator/briefs/w14-stage1-plan-r2-slices.md` (Common + S2). Plan
`design/PLAN_build_w14-stage1.md` at `8af937ce` (plan `1e4eb8b4`, plan-owned edits `497d8f43`,
fold r1 `d72f6799`); spec at `96fcc847`. Not replayed. Probed: the r1 replay's `mr`
(`/scratch/cache/w14s1-plan-target/debug/mr`, `mr 0.1.0-dev (db819150)`), a base-code `mr`
(`/scratch/cache/w14s1-r4-s2-target-head/debug/mr`, `9aa1940c`, whose `crates/` tree is `96fcc847`'s,
`82cf669f`), and my own detached worktree at `db819150` (target
`/scratch/cache/w14s1-plan-r2-s2-target`). Both are removed.

**Verdict.** Steps 2 and 3 are correct against spec §5c *Walk 2b*, §3 *Horizon* and *Reserved flags*,
§7 `create` *Horizon* and `mr child`, E59 items 1-2, T3g and G18. A Sonnet implementer can run them
literally. No Critical, no Important. One Minor (the W and H commit blocks read a message file that
the text describes only after the block). One Nit (a stale module doc that H leaves).

Fold r1 changed no text in Steps 2-3. Its §5 intro text (L856-870) runs each `sh` block in a fresh
shell. Steps 2-3 meet that: their four blocks set no variable and use only paths relative to the
build worktree.

## 1. Every vector the spec prints comes out (item 1)

- **An independent re-derivation, different from r1's.** r1 used pure-stdlib Python. I wrote a
  scratch `examples/w2b_indep.rs` that uses only rust-bitcoin's own BIP-32 (`Xpriv::derive_priv`,
  path `m/83696968'/39'/0'/24'/i'`) and the `bip39` crate (`Mnemonic::from_entropy`, `to_seed`), with
  no `mr_codec` item. It rebuilds each root from its definition, not from its published words:
  - the zero-tail masks;
  - coins (flip i = i mod 2);
  - dice (SHA-256 of `123456`×16 `123` = `5588d363…45dc8c20`, as §5c prints);
  - pills, both masks;
  - `TREZOR`;
  - `abandon ×23 art` and the BIP-85 test xprv.

  A comparator parsed every `L index \`fp\`` triple out of each vector's paragraph of the
  whitespace-normalised spec, split by index into mainnet and signet. **Result: all 10 roots' master
  fingerprints equal; 138 children, 0 differ.** The rebuilt words equal the spec's full or
  abbreviated forms (`anxiety abandon ×22 actual`, `anxiety able primary fetch ×10 primary evoke`,
  `avocado abandon abandon absurd … beef arm`, the dice and pills words verbatim). Other spec values
  agree with this run too: the passphrase paragraph's "B 270036, D 270028 with `TREZOR`" and the {B, D}
  "D … at 270045 by walk 2b".
- **The built `mr`, on a root nobody published or fixed.** I made a fresh root with the replay's
  `mr root --letters B,…,P --from dice` (99 fresh rolls; fp `4f9303be`). I ran `mr child` (no card)
  on main, signet, testnet and regtest, with an empty passphrase and with `correct horse` (fp
  `ccbf8f1c`), and with `--letters` D, K, P, `B,M` and `C,O,F` on signet. Every printed 24-word block
  equals the independent derivation's child for that letter, in letter order. The fingerprint line
  is right, and so is "base index 270028" or "274124". That is 18 runs and 18 `SAME`. I checked that
  the comparator can fail: main output against the signet derivation gives `DIFF`.
- **The codec.** The 49 rows homed at W (33) and H (16), run by exact name on my build of
  `db819150`: `49 tests run: 49 passed`. The "Rows homed here" lists equal §4.3's Home column W/H
  (parsed: 33 W, 16 H, the same names).
- **Edit blocks against the spec.**
  - W16 is §5c's loop step by step: G18 first, then the prefix, then the window
    `BASE(coin) … BASE(coin)+4095`. An invalid `k` continues, then the HMAC, then the letter. An
    invalid master continues, then the return. If no index has the letter, T3g.
  - The texts of T3g and G18 at the build equal §5c's.
  - `Failure::from` takes the default arm, `quiet_chars(e.to_string())`, which changes only text
    after "character ". So T3g prints verbatim, exit 1.
  - H15 and H17 are Build impact (3) exactly. The decoder's `low + 32·high` cannot overflow a `u8`.
  - H3, H1, H2, H4 and H19 give §7's text and help.

## 2. Every caller changed or proven unaffected (item 2)

- **`chain`/`chain_probe`.** `git grep` at W (`756833a0`) and at the build head (`db819150`), outside
  `design/` and `vendor/`: no `bip85::chain`, `chain_probe`, `ChainMiss`, `ROOT_CHAIN_BASE`,
  `ROOT_WINDOW` or `RootChainExhausted` remains. Every `chain(` left is an iterator `.chain(&…)` or
  `fi4_shapes`' local fn. `m9_guard`'s every-variant list holds `GrownWindowExhausted` and
  `GrownCoin(2)` (added at RED). Neither `scripts/api-stub/lib_stub.rs` nor
  `design/SPEC_mr_codec_api.md` names a `bip85` item.
- **T10** reads `r.children`, which W12 fills one letter at a time (spec §5e T10: "each mask
  letter's child, as walk 2b gives it").
- **The horizon.** `HORIZON_BITS` has one writer and one reader (header.rs L756, L1264), plus
  `corpus_m4`'s four vector builders. Every other `.horizon` use widens to `u32` (`guard`, `export`,
  `current`, `member`, `address`, `chain.rs`), prints the value (`decode`, `verify`, `kits`' re-mint
  `--horizon {y}`), or is set-id-excluded (`identity`: `h.horizon.filter(|_| card)`). `upgrade` goes
  through H3's refusal. The Python identity models are r1 N4, deferred.
- **Mutations beyond §4.5**, each applied alone in my worktree, with the 49 W/H rows run by exact
  name:
  - MUT-1, `rootrun.rs` `grown(&master, c, letter)` → `grown(&master, 1 - c, letter)` (create's
    children on the other coin): `2 failed` (`fj1_first_card_bytes_unchanged`,
    `w14s1_child_walk2b_indexes`).
  - MUT-2, `header.rs` refusing `low < 11` before reading the high bit (the spec's "once both parts
    are read" broken): `9 failed` (`w14s1_hdr_horizon_too_small_after_high_bit`,
    `w14s1_hdr_horizon_six_bits`, `w14s1_hdr_horizon_vectors`, `w14s1_create_horizon_range`,
    `m13a_create_horizon_lt11_refused`, `corpus_drift_gate`, `m4_hdr_corpus_family`,
    `m4_hdr_corpus_refusal_kinds`, `m4_hdr_horizon_field`).

## 3. Cards made before stage 1 (item 3)

- **Horizon, end to end through `create`.** A scratch test dumped `Cr::new(OH)` with
  `--delta-blocks 52560 --horizon y`, run by the build's `mr`, for y in 11, 25, 31, 32, 42, 52 and 63.
  I ran the same argv with the base-code `mr` (`9aa1940c`):
  - **y = 11, 25, 31:** the base build's stdout equals the build's **byte for byte, 0 lines differ**
    (the card string, digest and kit text). `mr decode` of each card gives the same output on both
    builds (0 lines differ).
  - **y = 32 … 63:** the base build refuses at create ("holds 11 … 31", exit 1). The build decodes
    each with `horizon: <y> years`, and `mr verify` gives the one set id `ebc472716a8bd4ff` at every
    horizon.
- **Walk 2b.** I ran the new `mr child --check --network testnet` on the base's own `j4` card
  (`fj1_base/cards.json` at `96fcc847`, root FX1). r1 used `j3` and FX2. The results:
  - B matches at 274147, the first letter, as §5c says.
  - D prints "seat @1 letter D: not a child of this root" and "letter D (seat @1): not a child of
    this root as read: no words printed", exit 1.
  - The base build matches D at 274161 (fold I's chain); walk 2b's D is 274131.
  - Without `--check`, the new build prints B's words only.

  It fails closed and prints no wrong words. This is §5c's "re-make it".

## Re-grades (RULES: deferred minors in touched text)

- **S2 M2 (= S1 M4 = S3 M2 = S4 M-2), §5's template names `design/plan-w14s1-check.py`** (now L883,
  L887). The fold's new §5 text (L856-870) sits beside it. It is still **Minor**. The template is a
  `text` block. The fold's rule says to run each step's `sh` block, and Steps 2 and 3's blocks (L1195,
  L1730) name the real `design/w14-tools/stage1steps.py`, which RED writes (replay `2d328db4`). A
  reader who runs the template's name gets "No such file", which fails closed.
- S2 M1, N1-N4: the fold did not touch their text; not re-graded.

## Findings

### M1 [plan] — Steps 2 and 3 commit with a message file that the text describes only after the block

- **Location.** Step 2 L1198-1209: "Then:", the block `git add … ; git commit -F
  target/gate/W-msg.txt`, then "`target/gate/W-msg.txt` (written with your file-editing tool, …)".
  Step 3 L1733-1744 has the same layout with `H-msg.txt`.
- **Failure scenario.** An implementer runs each block when it reaches it. Then `git commit -F`
  fails with "could not read log file", and nothing is committed. That output is not in the step's
  Expected, so §6 says stop and ask.
- **Why the replay cannot see it.** `replay_plan.py` writes every `*-msg.txt` before it runs any
  block (its docstring says so).
- **Same class as** r1 S4 M-3 (`z-msg.txt`), which this plan's r1 graded Minor.
- **How shown.** By reading the plan, and from `replay_plan.py` L72-80.
- **Likelihood (RULES).** It fails closed: nothing is committed, and a re-run after writing the file
  is clean. The command is the plan's, not one the spec or a kit prints. Only one unusual condition:
  the implementer runs the block before reading the paragraph under it. So I graded it on its merits:
  a procedure-order defect that cannot produce a wrong build. Minor, as r1 graded S4 M-3.
- **Fix text.**
  - L1198: "… `step-ok`. Any other output: stop and ask (§6). Then write
    `target/gate/W-msg.txt` (below) with your file-editing tool, and run:"
  - L1207: "`target/gate/W-msg.txt` (written before that block, with your file-editing tool, …)".
  - L1733 and L1742: the same two changes with `H-msg.txt`.

### N1 [plan] — header.rs' module doc still says decode refuses "reserved flags set"

`crates/mr-codec/src/header.rs:49` (the build head): "Decode refuses the non-canonical encodings …
(…, a written identity seat map, reserved flags set)". After step H no decode returns `ReservedFlag`.
H8's own new doc says "so no decode returns it". Build impact (3) only requires the doc comments that
name the floor flag, so this one is extra.

Fix: a new edit H20 on `crates/mr-codec/src/header.rs` (replace). Old: `//! identity seat map,
reserved flags set), and [`Header::encode`] refuses`. New: `//! identity seat map), and
[`Header::encode`] refuses`. Then use `applied 20 edit(s) of step H to 9 file(s)` and "edits H1-H20".

## Housekeeping

- Removed: the worktree (`git worktree remove`), `/scratch/cache/w14s1-plan-r2-s2/` and its target
  (`rm -r`).
- The scratch items (`examples/w2b_indep.rs`, the dumper test `zz_r2s2.rs`, the comparators) went
  with them.
- Nothing tracked was edited or committed.

## Outside slice (ungraded)

- The M1 layout is also at RED (`red-msg.txt`, L1156), C (L2065), P (L2320) and L (L3680).
  `replay_plan.py`'s pre-written messages hide all of them, and §7's blind-spot list does not name
  this one.
- Spec §3 *Reserved flags* (L11434-11436, settled) says a pre-stage-1 build refuses a horizon of 32
  or more as "malformed: reserved flag set on a v1 card". The base build says that only for 43 … 63.
  For 32 … 42 (5 low bits 0 … 10) it says "a horizon of <y−32> years is refused: absent means 10, so
  a written horizon is 11 to 31". Shown with the build's 32 and 42 cards. It fails closed, and no
  plan text repeats the claim.
