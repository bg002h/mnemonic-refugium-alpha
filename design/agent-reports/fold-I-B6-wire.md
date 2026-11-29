# Review B6: wire, codec and build lens

**Under review:** `fold-I-binary-B6.md`, the spec-PR scope. I read P6 only where B6's texts point into it: all of §9, plus §3 steps 6–7, §5 (all of §5.1 including the new branch (d), and §5.2), §6's label paragraphs, §7 and §13 step 3.

**Base:** spec and code at master `aed8ff0e`. I touched no git repo. All scratch work is under `scratchpad/b6wire/`. It includes:
- a fresh stdlib implementation (`py/vec.py`, `py/run.py`, `py/rec.py`);
- the BIP sources in `dl/`;
- a probe directory (`probe/`).

The probe binary is the `aed8ff0e` dev build from the B5 wire review, copied in. Its crate sources diff clean against `/home/claude/mnemonic-refugium/crates`.

**Lens:** derivation, mask, vectors, letter-block ranges, ms1 strings, the CLI surface (including `--root-label-set-id`, the default "neutral" label and the moved kit-note text), output streams, error texts, §6 spec and errata changes, TRACE rows (including the new T20 sentence pin and the T20-failure re-make row), build items and the gate.

## Facts checked against authoritative source text

I fetched `raw.githubusercontent.com/bitcoin/bips/master` on 2026-10-07. Every sha256 equals the hash B6 cites:

| File | sha256 |
|---|---|
| bip-0085.mediawiki | `dcbeb977…` |
| bip-0032.mediawiki | `e5e00a82…` |
| bip-0039.mediawiki | `afcbcbed…` |
| english.txt | `2f5eed53…` |

What each source confirms:
- **BIP-85**
  - L56 entropy = `HMAC-SHA512(key="bip-entropy-from-k", msg=k)`.
  - L117 path `m/83696968'/39'/{language}'/{words}'/{index}'`.
  - The 24-word test vector (L218–224) is `puppy ocean match … volcano`; my implementation reproduces it.
- **BIP-39**
  - The all-zero 256-bit phrase `abandon ×23 art` with passphrase `TREZOR` gives seed `bda85446c684…`; reproduced.
  - L131: `TREZOR` is the vectors' passphrase.
  - L113: the plausible-deniability sentence.
- **BIP-32**
  - Vector 1's master fingerprint `3442193e`; reproduced.
  - L81 and L152 (invalid keys) are unchanged.

**ms1 form.** Vendored ms-codec at `aed8ff0e` confirms what B6 relies on:
- `encode(Tag::ENTR, Payload::Entr)`;
- `RESERVED_PREFIX = 0x00`;
- strings start with `ms10entrs`.

The by-hand constants of P6 §9 step 2 hold. A 33-byte payload is 53 characters of 5 bits, which leaves 1 bit over (within "0 to 4"). B6 changes nothing here.

## Vector recomputation (independent, stdlib Python)

My implementation contains its own secp256k1, BIP-32 hardened CKD, BIP-39 PBKDF2 and checksum, the BIP-85 HMAC and `chain()`. It runs in 2.7 s. **Every value equals B6's:**

| Vector | Recomputed result |
|---|---|
| Mask {B, D} zero tail | `anxiety abandon ×22 actual`, fp `e99e4776`; mainnet B 270081 `c8ebb7a4`, D 270094 `25cc4bda`; signet B 274150 `f7df795e`, D 274154 `5cb89c21` |
| Dice, 99 rolls | SHA-256 `5588d363…45dc8c20`; entropy `0a000ab11a6c…011c88bb`; words as printed; fp `432124d8`; mainnet B 270035 `61a31759`, D 270052 `16d7c917`; signet B 274127 `d5576a9e`, D 274162 `07583433` |
| Dice + `TREZOR` (§2.3) | root fp `a80f1dc9`; mainnet B 270036 `73577dbe`, D 270041 `5862ffdd`; signet B 274145 `c65831a8`, D 274185 `e8ee5bce` |
| Coins (flip i = i mod 2) | entropy `0a000aaa…aa`; `anxiety able primary fetch ×10 primary evoke`; fp `67db4865`; mainnet B 270060 `40e06d27`, D 270076 `e87d9f4a`; signet B 274186 `0cb706c7`, D 274195 `78c255cb` |
| Pills, first 22 words, mask {B, D} | entropy `0a0000000080…260500`; words as printed; fp `7a39df0e`; mainnet B 270037 `5c91eaeb`, D 270041 `e9e5c2ef`; signet B 274132 `bb0aa54e`, D 274142 `72ced497` |
| Pills, `--letters B…H` | `avocado abandon abandon absurd … beef arm`; fp `128017c0`; mainnet B 270043 `8c6cf00c` … H 270152 `050250c4`; signet B 274152 `d572f94b` … H 274295 `09756c13` |

**Letter blocks** (P6 §9 step 4 and the JB2-1 row) all match the list at places 128·L … 128·L+127:

| Letter | Block | Letter | Block |
|---|---|---|---|
| B | avoid–cable | J | mosquito–paper |
| C | cactus–copper | K | parade–quiz |
| D | copy–divide | L | quote–say |
| E | divorce–exit | M | scale–soup |
| F | exotic–garment | N | source–that |
| G | gas–husband | O | theme–useful |
| H | hybrid–lend | P | useless–zoo |
| I | length–morning | | |

B6's statement that no B6 change touches a vector, trigger, exit code, stream or flag is true.

## Probe: B6's re-make row on today's code

At `aed8ff0e` the `--root` path does not exist. I probed the part of the row the current build can run, which is the T20 half.

**Setup.**
- Card: `wsh(multi(2,@0,@1,@2))`, signet, `--seat-map B,D,C`, `--role alice=creator:B,C,D`, `--preset none`, `--no-other-cards-on-these-paths`.
- Keys: every seat's key given by `--keys` only.
- Seeds and records: my own fresh draws.

**Results.**

1. **The slipped card.** Seat @2's record was exported from C with a passphrase, so the card declares `ebe1c3bb`.
   - T20 with B, D and C in `--seeds` gives **exit 1**: `seat 2: seed 3 and record 3 give different keys … (seed 3 has fingerprint 36b710fa, not the card's ebe1c3bb for seat @2 …) (… if seed 3 has one, leave it out, and record 3 fills the seat)`.
   - The same line without C gives **exit 0**, "verify: passed, but seat @2 is only filled".
   - This reconfirms the hazard B6's new sentence guards against.
2. **The re-made card.** Same command line, with @2's record re-exported from C with no passphrase. The set id moves (`bd6be9a7…` → `ea265a41…`).
   - T20 with B, D and C in `--seeds` gives **exit 0**: `record 3 → seat @2, sc:…` and "verify: passed".
3. **The root half of the row** (the same "root 1's plate" and "kit bob" ms1 strings, T8 exit 0) follows by construction:
   - the root string depends only on the root's entropy;
   - the heir string depends only on root, passphrase and network;
   - T8 checks the B and D fingerprints, which the re-make does not move.
4. **Sibling attestation.** Today's `create` refuses without a sibling answer. The re-run passes the same `--no-other-cards-on-these-paths`, which B6 §3.3's "such a destroyed card is no existing card for the sibling question" licenses.

**So both new B6 rows pass on a correct build:** the T20 sentence row (case-insensitive) and the re-make row. The exception is the case issue in WB6-M1, which belongs to a different B6 row.

## Fold check (§24)

| Id | Folded? | Notes |
|---|---|---|
| WB5-I1 = JB5-I1 = RB5-I3 = JP5-2 | **Yes** | Every part of my B5 fix is in:<br>• T20 prints "Never leave a seed out of `--seeds` to make this line pass." right after "Deposit nothing until it passes."<br>• §3.3's first-card definition admits a re-run after a T20 failure, with the card, heir plates and extras destroyed before any deposit and the printed words kept.<br>• P6 §5.1 (d) exists, matches both of `verify`'s real texts (`error.rs:3559` "leave it out"; `:1233`/`:3988`), and gives the no-passphrase re-make and the keep-the-passphrase variant.<br>• TRACE has the sentence row and the re-make row (both pass; probe above).<br>• Build and FOLLOWUPS each carry an `owed-to-build` line.<br>Residuals: WB6-M2 (build anchor), WB6-M7, WB6-M8. |
| JP5-1 | Yes | P6 §7's exit-1 branch:<br>• no longer hops to §12;<br>• says own seats cannot sign;<br>• moves coins through co-signers or the heirs' path;<br>• on a card with no other path, keeps everything until the passphrase is recalled.<br>All true for J1 (the heir path needs only Bob's plate D) and J2. |
| RB5-I2 | Yes, for the docs; one spec residual | §2.2 and §7 item 16(a) say to try each plate. P6 §3 step 7 runs T8 per plate as engraved. P6 §7 and §9 say to try each root plate. The residual is that the printed J11 line is still one line across both roots' letters (WB6-M5, JP5-3's third bullet, carried as a Minor). The "plates read the same" wording overstates (WB6-M6). |
| RB5-I1 / R 21:43 | **Yes, every place a root label is printed or quoted** | The default label is exactly "may hold funds at nonstandard derivation paths; keep it; never load it on a signer or online device". It appears in all of these: §0, §2.2, §3.5, T24's closing quote, the §6 spec bullet, recipe step (4) (whole, beside "root <n>, letter A …"), §7 item 16, §8's residual line, §19 row 2, P6 §6 and P6 §13 step 3.<br>No current-text place still quotes B5's "read it only with `mr child`" (only the history logs do).<br>The label contains no `root`, `seed set`, `letter A`, `set id`, hex id, `mr` or `create`, so the B5 and B6 rows on it pass. T24 still contains "says plainly" (the B5 row).<br>The moved clauses sit in the root-plate note on stdout. They carry no passphrase-dependent value, so they are byte-identical with and without a passphrase and with and without `--root-label-set-id`.<br>Stale label references remain in §4.3 and §7 item 2 (WB6-M4). The note no longer ends with its pointer (WB6-M3). The new row's case issue is WB6-M1. |

**§8 / §8b ("B4 Minors", "B5 Minors", "Documentation-track Minors").** My B5 Minors WB5-M1 … M6 are all listed, and the ones marked covered are covered. In this lens, none of the listed Minors hides an in-scope Important:
- WB4-M2 (the `--set-id` failure) still fails safe.
- WB4-M3 = SB2-M4, B1's "deposit nothing" row against T20's capital "Deposit nothing", is still a red row on a correct build. It is carried, and not re-raised beyond WB6-M1.

## Findings

No Critical. No Important.

I traced the realistic paths behind each candidate before deciding: the J3b restore, a passphrase seed wrongly put in `--seeds`, a stale mk1 plate in Bob's bag, and the re-mint on old notes. Each fails safe at a day-0 check, or exits 2 with a P6 route.

### Minor

**WB6-M1. The new RB5-I1 row pins lower-case "never give it to `create` after this first card's sitting", but the note prints "Never give it …"** (§6 "B6's rows"; §2.2 root-plate note).
- **Failure.** A case-sensitive test fails on a correct build. This is the same class as the carried WB4-M3 / SB2-M4. B6 marks its own T20 row "case-insensitive" but not this one.
- **Fix.** Pin "Never give it to `create` after this first card's sitting", or mark the row case-insensitive.

**WB6-M2. B6's build item puts T20's new sentence in `bundle_checklist` (`kits.rs:3862`).**
- **Why it is wrong.** At `aed8ff0e` that function is the "also scan" bundle list, used by `decode.rs:182` and `export.rs:892`. T20's `--root` form is built in `guard.rs:2956` `unengraved_lines`, called from `create.rs:3471`, as B4's and B5's own build lines for T20 say.
- **History.** This repeats the carried WF11-M1 for a new item.
- **Fix.** Anchor the sentence at `guard.rs` `unengraved_lines`, in its `--root` form.

**WB6-M3. The root-plate note no longer ends with its procedure pointer** (§2.2; §3.5's "texts that end with <the procedure pointer>"; §6 B1 (1)'s rule).
- **What changed.** B6 appended "A wallet that reads … worthless from that. Never give it to `create` …" after the "Recovery without mr" pointer.
- **Failure.** A test asserting that every listed text ends with its pointer would fail. The rule as written is broken for this note.
- **Fix.** Put the two sentences before "On the offline computer, `mr child` …", or list the note as an exception.

**WB6-M4. Two places still say the label carries the "no `create` again" rule.**
- **§4.3 L2020:** "`--root` is never given to a re-mint (the label says so)". The default label no longer says so; the root-plate note and P6 §8 step 3 do.
- **§7 item 2:** "'First card only' is a label, not a check".
- **Fix.** Write "(the root-plate note says so)" and "a note, not a check". §8's line already has this.

**WB6-M5. The J11 line is still one line for all of the creator's letters** (§4.2).
- **Failure.** On J3b (masks {B,C,D,G,H} and {E,F}, her letters B,C,E,F,H), the line as printed exits 2 with either plate ("this root's mask does not list E"). P6 §7 now works around this ("the line names letters of two roots … give each plate only the letters it makes"), so the build would print a command that cannot succeed as printed. This is JP5-3's third bullet, carried as a Minor.
- **Fix.** In §4.2, print one restore line per root, `--letters` = her letters ∩ that root's mask. Add a J3b TRACE row.

**WB6-M6. "The plates read the same" and "nothing on a plate … says which plate is which root's" overstate it** (B6 §2.2 label bullet, §7 item 16(a); P6 §3 step 7 "nothing else tells them apart", P6 §7, P6 §9 step 4).
- **What is true.** Only the labels are identical. Each plate's string decodes to words that carry its own mask:
  - word 1's place (0–127), as 7 bits, is letters B…H;
  - word 2's top 8 bits are I…P (§2.1a).
- **Consequence.** A plate states its letters deterministically, through `mr child` and also by hand on the no-`mr` sheet. The sheet instead offers only the try-each-plate word-1 filter, which passes a wrong plate 1 time in 16.
- **Fix.** Say "the labels read the same". In P6 §9 step 2, add the by-hand mask read and compare it with the notes' "root N made letters …" before step 3.

**WB6-M7. T20's new sentence is absolute; the same line's gloss is not** (§3.3).
- **Failure scenario.** A creator wrongly lists one of her own passphrase seeds in `--seeds`. `verify` says "if seed N has one, leave it out". T20 says "Never leave a seed out". P6 §5.1 (d) reconciles the two, but it sends her through a needless re-make (its keep-the-passphrase variant). This fails safe.
- **Fix.** "Never leave out a seed that has no passphrase of its own to make this line pass."

**WB6-M8. The destroyed list for the widened re-make is incomplete in the spec, and over-broad in P6** (§3.3 "The first card"; P6 §5.1 (d)).
- **Gaps in the spec.** The definition names the card, heir plates and extra plates. It omits:
  - the mk1 plates engraved for the old card (seat @2's carries the slipped xpub, and every one carries the old policy stub);
  - the old run's printed kit notes, bag sheets and report (old set id, digest and re-mint sheet).
- **Over-breadth in P6.** P6's "every plate engraved for it but the root plate" can be read to take in C's own ms1 plate. That plate is unchanged by the re-make, and may be the very plate just typed into `--seeds`.
- **Why it fails safe.** Bob's heir plate check fails on an old mk1 plate at day 0, and an old digest only stalls a re-mint.
- **Fix.** Name the mk1 plates and the old printed notes, bag sheets and report. Exclude the plates of seeds no root made.

## Paths traced with no Critical or Important

- **The default label.**
  - It is byte-identical across roots, networks, passphrases and with or without the flag.
  - It prints in the creator's kit lines (stdout, no secret).
  - T24 is on stderr before the checks.
  - Neither moves a card byte, so digests, set ids and re-mint sheets are unchanged.
- **The re-make route.** Two copies of the route agree on destroy and keep: the "first card" definition (§3.3) and P6 §5.1 (d). Kept: the root plate, the paper root and `mr child`'s words. Destroyed: the card, heir plates and extras.
  - The re-run reprints identical root and heir strings, and T8 and T20 then pass.
  - No `mr` check depends on "first card", so the build needs nothing new for it.
- **CLI surface.**
  - `--root-label-set-id` is unchanged: usage without `--root -`, every root of the run.
  - The prompts and the stdin grammar are unchanged.
  - B6 adds no error text.
  - The two P6-quoted `verify` texts exist verbatim in mr-codec.
- **Spec anchors spot-checked:** L9256–9264, L20435 ff., L20472–20476, `handout.rs:1195`, `error.rs:1233/3559/3988`.
- **Build gate unchanged.** B6 adds two `owed-to-build` lines: T20's sentence; and the label with the note's moved sentences, T24's quote and recipe step (4).

Critical 0 / Important 0 / Minor 8
