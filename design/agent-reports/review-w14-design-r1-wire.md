r1 wire: 0C/4I/5M/2N

# W-14 design r4, review r1, lens: wire (derivation, encoding, records)

Reviewed: `design/DESIGN_w14_refugium_roles_seeds.md` at 89b52fd7 (whole note), against the
master spec, `crates/` at 6b210222 (= this branch's), the GUI spec at refugium-wallet f081c7b,
and BIP-32/BIP-39/BIP-85 (bitcoin/bips master, `bip-0085.mediawiki`: path
`m/83696968'/39'/{language}'/{words}'/{index}'`, English `0'`, HMAC-SHA512 key
"bip-entropy-from-k" over the derived key k, entropy truncated to the word length's bits; an
invalid derived key: "software should hard fail (forcing users to iterate to the next
index)", citing BIP-32's "proceed with the next value for i").

Checked and correct (no finding):
- §4.1 walk 2b: path, HMAC key and message, `ent[0..32]`, letter `ent[0] >> 4`, the two miss
  rules, BASE(coin) and both windows (270,028 … 274,123; 274,124 … 278,219), grown(P,c,L) =
  chain(P,c,1<<(15−L))[0] (`bip85.rs:180-263`), T3g's (15/16)^4096 ≈ 2^−381.4.
- §4.3: all 60 vector values recomputed by an independent implementation (stdlib PBKDF2/HMAC,
  the `ecdsa` package for secp256k1, not `grown2b.py`'s EC): all equal; masters `5436d724`,
  `627ef3a6` equal. Third implementation: `mnemonic derive-child --from xprv=- --application
  bip39 --length 24 --index 270028` on the BIP-85 test xprv gives letter M, fp `1c09d0e7`, as
  the design's "M 270028 1c09d0e7".
- §3.1/§3.2: word 1 = 128·ℓ + b; word 24's 8 candidates in list order have top-3 bits 0 … 7
  (art 102 … trouble 1864, recomputed), so the flips are entropy bits 253-255; budgets 252,
  245, 242, 237. §3.3 mask-0 words and 2^−15; §3.4 reading aid (anxiety = 80; FX1/FX2/FX3/
  FX4/FX8 words 1-2 read back to their fixture masks, FX8's `leopard` = 1024 → I).
- §6.4 MD26 (b): bit order, write/read code, `HorizonTooSmall` moved after the high bit
  (32 … 42 have low bits 0 … 10), set-id form omits the field (`header.rs:1066-1076`), no
  overflow at 63 (`guard.rs:2270-2330` is i128). §6.3 and §6.8 Δ/band arithmetic and H₀
  formulas; §6.7 1,312,560.

## Known items in this lens, graded

| Row | Grade | Why |
|---|---|---|
| builder 2.11 | N | The design's claim holds: `m4_hdr_vec_floor_flag_refused` is a complete 35-bit header (3 + 8 + 5 + 1 + shape flags 6 + U 5 + S−1 5 + preset id 2, `corpus_m4.rs:271-276`), so the new reader decodes horizon 52, ok; the 35-bit truncated header the builder cites is the test's second assertion (`m4_header.rs:765-771`), not the vector. Unlisted doc-comment/generator sites are mechanical. |
| builder 2.12 | I | Same defect as 6.10: a fresh letter grown on a later card exists only in a no-card print, whose heading and "Restoring from the root plate" send the holder to a with-card print that exits 1 ("letter <L> is on no seat of this card"); the CLI route has no runnable checking text. Fix with 6.10 (the own-root form's T20c/T20r, or AT28, is the check). |
| builder 6.5 | finding W4 | Worse than "fails to a note": see W4. |
| builder 6.7 | M | Fails closed (exit 2), needs a reserve root plus a literal step 3, and there is nothing to load; but §4.4's "it runs for any plate, a `--letters none` root's included" is false: give step 3 step 7's skip sentence. |
| builder 6.8 | I | A printed command that fails as printed, on the common addendum: root-made seats an addendum's shapes do not use have no fingerprint on it, so the yearly line (MR1_CARD = the addendum) exits 1 every year and tells the creator to "keep every signer … deposit nothing more". |
| builder 6.9 | I | The kit's regrow line for a root-made seed an addendum re-lists but its shapes do not use exits 1 (unchecked, `child.rs:247-256`), and `--card` is refused without `--check` (`child.rs:53`): a recovery command that fails as printed. |
| builder 6.10 | I | `making-a-lettered-seed`'s grown route prints `… MR1_CARD` for a letter on no seat: exit 1, no words (`child.rs:231-233`). |
| builder 6.11 | I | On the root-theft path (new-root successor, O22) the next card's copy rule meets two "root 1" lines; which number the new root takes and whether the old roots' lines print at all is undecided. |
| MD38 | I (open) | Undecided until ruled. Recs (a) are wire-sound; item 3 (ii) takes an unmatched plate as the `none` root and relies on AT28 being run with the right plate. |
| MD39 | I | Rec (a) as written inherits 6.8 (fails as printed on addenda); (b) is safe; (a) is safe only if each command carries AT28's `<chain cards>` (`child.rs:98-109` takes unused parent seats' fingerprints from `--card`) or <root n's letters> drops letters with no fingerprint on the new card. |
| builder 2.6, 2.10, 5.2 | — | Outside this lens. |

## Findings, C and I

### W1 (I) — later cards cannot print the BIP-85 indexes C5 and the regrow line require

- Location: §4.6 root index line (L1041-1063, "re-printed in full in every sitting's kit
  notes", fold r2 f5f4fdd6), seat parent's index line (L1066-1069), regrow line (L1079-1082,
  "child at BIP-85 index <i>", r0 bae22626, i.e. r1 8ad7d480 or earlier); §8.6 row "Recovery
  without mr" (L2317, r3 e488eafa).
- Claim: C5 (RF L175) rules the *full* index line, each letter with its index, on every
  sitting's notes, but a later-card run not given the parent (every GUI mint, which never
  sets `root` or `seeds`: GUI spec L1397, L4299; and every CLI addendum without `--root -`)
  cannot compute any walk 2b index, and no flag supplies one (`--root-added` carries dates
  only). The regrow line's "at BIP-85 index <i>" and the seat parent's index line have the
  same hole. §8.6 moves "Recovery without mr" step 3 to read index I from **the newest card's
  notes**, which then lack it.
- Scenario: one-root set, first card j1 (root FX1, B at 274147, D at 274131 under walk 2b).
  Addendum RA, CLI, `--root-letters B,D`, no `--root -`. Its creator kit must print "root 1:
  it has grown letters B (index ?, named on the plate), D (index ?, …)". An implementer must
  invent an output; whichever it picks, "Recovery without mr" step 3 as rewritten finds no I
  in the newest notes. Deriving I by walking forward from BASE until word 1 is in block L does
  not replace the record: it makes step 4's letter check pass for any passphrase (it always
  finds some child of letter L), so a mistyped passphrase goes undetected.
- Fix (exact text for §4.6, after the "One line per root" sentence): "An index this run did
  not compute (its parent not given) comes from `--grown-index <L>=<i>` **(proposed)**,
  repeatable, copied from the line of the newest card's notes that lists it; the GUI passes
  one per grown letter from `out/grown-<P>-<L>.info`. A letter whose index is neither
  computed nor given is refused, usage, exit 2: \"letter <L> is grown and its BIP-85 index
  is not given: copy `--grown-index <L>=<i>` from the kit notes of this set's newest card\".
  With the parent given, a `--grown-index` that differs from the computed index is refused,
  exit 1: \"`--grown-index <L>=<i>`: <root <n>'s | seed <P>'s> child <L> is at index <j>:
  copy the index again\"." Add `--grown-index` to §8.3 `create`, §8.9 and §2.4 step 3's
  inputs; the grown-from line prints "<L> grown from <P> (seat @<i>, index <idx>)".

### W2 (I) — T20c's expected set is undefined with two roots and contradicts level-2 detection

- Location: §4.5 first bullet (L1013-1018; r0 bae22626, i.e. r1 8ad7d480 or earlier; the
  `--grown root` clause r2 f5f4fdd6).
- Claim: "T20c/T20r check every expected child seat of root n. Expected = a seat whose letter
  the plate names, or a letter a `creator` role lists that no `--seeds` seed has". Read per
  root n, as written, the creator clause makes every creator letter expected of *every* root,
  and of the root even when detection finds the seat grown from a seat seed (level 2, §2.4
  step 1) or `--grown @i=<P>` declares it so. MD11 (a) (RF L184) does not say how the clause
  splits across roots.
- Scenario 1 (master's own journey J3b, `root_fixtures/mod.rs:597-603`): roots FX3 {B,C,D,G,H}
  and FX4 {E,F}, `alice=creator:B,C,D,E,F,G,H`, no `--seeds`. Root 1's expected set is B … H,
  so seat @2 (E, FX4's child, fp `83f839cc`) is checked against FX3's child E: T20c refuses
  "seat @2 (letter E) is root 1's child E, but the key given is not its key …". Master accepts
  this run (E is in root 2's mask only).
- Scenario 2: one root; `alice=creator:B,K`, K grown from alice's root-made B (§2.3 Advanced,
  "a seat seed as the parent of others"); detection finds K at level 2, yet K is expected of
  the root and T20c refuses it.
- Fix (replace the "Expected = …" sentence): "Expected of root n = a seat whose letter root
  n's plate names; a seat `--grown` declares grown from `root` and a letter a `creator` role
  lists that no `--seeds` seed has, no root's plate names, and that is neither found (§2.4
  step 2, either level) nor declared grown from another parent are expected of the run's
  roots together: T20c/T20r refuse such a seat only when no root's child matches it, the text
  naming root 1. A seat whose letter two roots' plates name is expected of whichever root's
  child its key is (the two-roots warning, below)."

### W3 (I) — no derivation check, and no per-root record, for seats grown from a root that `create` is not given

- Location: §7.2 row 7 (L2077, current text r4 d3d893d1; the flow since r1 8ad7d480 or
  earlier), §7.3 S4 (L2088, r2 f5f4fdd6), §2.4 step 3 (`--grown @i=root`, L400-407), §4.8
  AT28's <root n's letters> (L1444-1448, r4).
- Claim: the online GUI never gives `create` the root (GUI spec L1397: no request sets `root`;
  L4299), so every Guided root-grown seat reaches `create` as `--grown @i=root`, which is G2
  "not checked". T8, the root rehearsal line and the root index line print only for
  `card.roots` (`kits.rs:3165-3181`), i.e. only in a `--root -` run, so a GUI first card
  (row 7 passes `--root-letters` "on a later card" only) gets none of them. On a later card,
  a letter newly grown from a root and declared `--grown @i=root` is in no root's value, so
  AT28 and the rehearsal line (letters "in root <n>'s `--root-letters` value or that this
  run's root <n> grows", plus letters grown from a seat of those) never name it, and the
  index line never lists it. Nothing in the design compares a Sitting-grown child with the
  root typed a second time: S4 takes the passphrase once (§3.6 `in/<seed>.passphrase`, "one
  line").
- Scenario: Guided first card; at S4 the creator types root passphrase "Corn-1966" where
  the remembered one is "Corn-1967". S4 grows B (alice, MD7 (a): "one plate backs all") and
  D (bob, own plate H2) from the typed one; signers load them; the online mint takes the keys
  with `--grown @0=root --grown @1=root`, prints G2 twice, and no T8 or rehearsal line. The
  kit says "plate A and its passphrase regrow it". Alice's seats have no plate of their own.
  When her signer fails, the root with "Corn-1967" regrows other seeds, and any shape where
  alice alone spends (a ZenHODL-by-date refuge, §8.4) is lost. Master's CLI root mode catches
  this at day 0 (T20c with the passphrase typed again at `create`).
- Fix: "(1) §7.3 S4 asks each parent's passphrase twice and refuses a mismatch. (2) §7.2 row
  7: on every card, the first included, the GUI passes one `--root-letters <n>:<letters>` per
  root, listing every letter grown from that root so far (this sitting's included), and
  `--root-added <L>=<date>` for each letter its plate does not name. (3) §4.8: a run given
  `--root-letters` without `--root -` prints, per root, T8 and the root rehearsal line in
  AT28's form, 'with root <n>'s plate, `mr child --check --network <net> --letters <root n's
  letters> <card strings> <chain cards>`', and the root index line without its mask clause.
  (4) §2.4: on a later card, `--grown @<i>=root` whose letter is in no `--root-letters` value
  is refused, usage, exit 2: \"`--grown @<i>=root`: letter <L> is in no `--root-letters`
  value: add it to the value of the root that grew it, with `--root-added <L>=<date>`\"."
  (Point 3 needs master's first-card use of `--root-letters` opened; if not, the GUI's kit
  sheet must print these checks, and the GUI spec PR says so.)

### W4 (I) — builder 6.5 is worse than a note: an omitted root value is erased from every later record

- Location: §4.8 *The per-root `--root-letters`* (L1385-1413, r4 d3d893d1), §4.6 "One line
  per root" (L1057-1060, r4), AT26b (§8.11, L22295-22306 row, r4).
- Claim: C5's re-print plus MD37 (a)'s "per line … in the kit notes of this set's newest
  card" make the newest card's notes the only source. A later card given values for some
  roots but not all prints index lines only for the given ones, so the omitted root vanishes
  from the newest notes, from every later card that copies them, and from the journal's setup
  page (§4.6: "copied from … the kit notes of this set's newest card"). `mr lost-or-stolen`
  reads `--root-letters` from the same lines (AT34, §4.9), so naming `root` stolen later
  leaves the omitted root's seats out of `T_c` and the successor keeps them. Master copied
  from "every line … in the kit notes of this set's cards", so one slip did not propagate.
- Scenario: j3b set; addendum A1 run with `--root-letters 2:E,F` only (root 1's value left
  out). A1's notes carry only "root 2: … E, F"; AT26b's text ("names a letter not in root
  <n>'s value") does not literally name a missing root. A2 copies A1's notes; years later
  root 1's plate is stolen; `mr lost-or-stolen root --root-letters 2:E,F` (from A2's notes)
  marks only E, F; AT47's successor keeps B, C, D, G, H, which the thief regrows.
- Fix (§4.8 usage refusals, add): "values that skip a root number (an `<m>:` value and no
  `<n>:` value for some n < m): \"`--root-letters`: root <n> has no value: give one value per
  root, `<n>:none` for a root that has grown no letter yet\""; the later-card line and the
  index-line block print "this set has <R> roots: give <R> `--root-letters` values on every
  later card"; AT26b's condition reads "names a letter not in root <n>'s value, or names a
  root <n> that has no value". (Leaving out the highest-numbered root stays detectable only by
  that printed count.)

## Findings, M and N

- W5 (M): §8.1 "Grown window" row and §4.3 treat walk 2b as vectors that move, but say nothing
  about cards: a card a pre-W-14 build made from a root with two or more letters (FX1's D:
  274161 by chain, 274131 by walk 2b; FX3's D, G, H move too, recomputed) fails `mr child
  --check` under W-14 (exit 1), and a no-card run prints other words for those letters. No
  users (RF L97), so add one sentence to the row: "a root-mode card made before W-14 whose root
  has two or more letters: re-make it".
- W6 (M): §8.8's "root-window indexes" row counts `.rs` files only; `crates/mr-cli/tests/
  fj1_base/runs.json` (6 lines) and `fj2_base/runs.json` (18) hold chain indexes and
  chain-derived card strings, and `fj1_guard.rs`/`fj2_guard.rs` compare live runs against them
  (their capture tests say "never again"). Name their fate (re-captured at the W-14 RED step).
- W7 (M): §6.7 says "mr presets j = 1", but the `gift` templates hard-code 1,312,560 =
  1,260,000 + 52,560, and a preset takes `--delta-blocks` (spec L27154-27156: "unless `--delta-blocks` is given"), so with any
  other Δ the executor's lag is 52,560 blocks, not one epoch. Either refuse `--delta-blocks`
  other than 52,560 with the `gift`/`gift-tr` presets or say "52,560 blocks (one epoch at the
  preset's Δ)".
- W8 (M): §4.4's two-level walk does not say what level 1 prints for a seat that level 2
  then matches: today's level-1 line ("seat @5 letter K: not a child of this root", and the
  letter line with `failed = true`, `child.rs:212-215`, `:234-238`) would print before
  level 2's "matches". State that level-1 lines and letter verdicts wait for level 2.
- W9 (M): `CHILDREN_UNDETECTABLE` (`hot.rs:589-590`; spec L10783, L17599-17601) prints on every
  run without `--seeds` (every GUI mint): "never put a BIP-85 child of a set's seed on a cold
  seat", beside G1/G2 lines for grown cold seats. Neither §2.5 nor §8.6's L17566-17603 row
  changes it; read "a conventional BIP-85 child (index 0 … 15)".
- W10 (N): §4.4's MD36 example gives dana's regrow line as `mr child --network <net> --letters
  K MR1_CARD` with root 1's plate, while §4.6's template prints `--parent -` for a seat parent
  (P = D) and has the root clause reuse "the same command". Both derive the same keys; make
  the texts agree.
- W11 (N): §3.6 `in/parent-<P>.words` holds "a parent's 24 words", while §4.1 allows a parent
  of any length.

Outside this lens (ungraded): a grandchild K kept on a successor that replaced its parent D's
seat (no theft) has D's letter on no seat of that card, so the one-card two-level walk and
K's regrow line cannot reach K.
