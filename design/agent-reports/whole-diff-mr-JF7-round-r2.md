C=0 I=0 M=1 N=1

# Whole-diff review, JF7 whole-round review r1 fold (round r2)

Scope: `8bed1b65..31262c19` in mnemonic-refugium (RED `f2ed8999`, GREEN
`65ea7852`, docs `b88cd617`, follow-up `c776f071`, report `31262c19`) and
toolkit `212d614d` (manual `45-mr.md`). Worktree
`mnemonic-refugium-review-round-r2`, detached at `31262c19`, left unchanged.
Builds and probes ran under
`/scratch/code/shibboleth/review-target-round-r2`: `git archive` copies of
`f2ed8999` and `31262c19`, separate target dirs, and one throwaway probe
test file (`zz_probe.rs`) in the head copy. All of it has been deleted.

## Critical

None.

## Important

None.

## Minor

### M-1. The wrong-seed refusal's ready `mk encode` line (FOLLOWUP `mr-mint-line-after-fingerprint-mismatch-from-unverified-key`) is reproduced and still open. It is phase-owned by JF7.

- **Where:**
  - `crates/mr-codec/src/seating.rs:3871-3886`: `no_fingerprint_seed` builds `mint` from `keys_of_seat(i).first()`, or else from any given key at the seat's path, through `mint_for_xpub` with the card's declared fingerprint.
  - `crates/mr-codec/src/error.rs:3764`: `", or mint it: {mint}"`.
- **Repro.**
  - Card: `Fx::new(MULTI)` (fingerprinted, unkeyed).
  - Run: `member`/`address` with `--seeds <owner 0>,<another seed of letter B>`, then `--keys "[59ead534/270028'/1'/1']<attacker xpub>" <plate 2> --seat-check @2=…`.
  - Result: exit 1. The text is "seat @1, letter B: no given seed has its fingerprint; seed 2 has this letter but fp 5ace6a40, not the card's 59ead534 … or mint it: `mk encode --xpub <attacker xpub> --origin-fingerprint 59ead534 --origin-path "m/270028'/1'/1'" --policy-id-stub 9229657a`".
  - The command offered is the card's fingerprint stamped on an xpub that nothing checked. This is exactly A M-1's shape.
  - A M-1's own refusal now puts the comparison first. Its twin does not, so the two texts now disagree on the same rule (R7-1(c)).
- **Funds risk (rated on A M-1's scale): Minor, not Important.** I minted the plate as the line says and ran it:
  - `member` with the honest kit values: refused. The `@1` value fails by key half ("its key half differs"). The honest `@2` value alone already refuses it by wallet half.
  - `verify`: "verify: passed, but seats @1, @2 are only filled: … compare their seat checks with their holders'".
  - So the plate never passes as this seat's unless the user adopts the run's own value for it instead of the holder's, which is the documented §9 Q48 limit.
- **Why it still matters:** the item is owned by JF7 and is open, so it must burn down before JF7 closes. The fix in the FOLLOWUP (A M-1's clause, plus the manual's ``, or mint it: …`` sentence) is the right size.

## Nit

### N-1. Bare `<helper>` in E57 prose

- **Where:** `design/SPEC_ERRATA_mr_v0_1.md:12470`, in the B I1 reading: "checked without the card and the mk1 plates, which are with executor <helper>, by this kit's seat-key lines below". It is inside a plain quotation, not a code span, so Markdown renders it as an empty HTML tag: "which are with executor , by this kit's …".
- **Same pattern:** `design/agent-reports/jf7-round-r1-fold.md:91` ("which are with executor <x>").
- **Fix:** write `<helper>` in a code span, or "executor HELPER".
- **Checked clean:** a script over the full before and after texts of E57, FOLLOWUPS and TRACE, and the toolkit manual, found no other new bare `<x>` and no new double-backtick span that ends in a backtick.

## Verified

**Q1. A I-1: can a forged md1 still end in a bare "verify: passed"? No, on any card shape probed.**

Probes, each with a forged md1 that carries the card's fingerprints and another wallet's xpubs, run against the honest md1 too:

| Card | Forged md1 | Honest md1 |
|---|---|---|
| `keyed(&[0])` | qualified "@1 and @2", exit 0 | the same qualification (accurate: those xpubs are unchecked) |
| `keyed(&[0,1])` | refused "seat @1: their xpubs differ" | qualified "@2" |
| fingerprinted keyless | qualified "@0, @1 and @2" (unchanged from before) | the same |
| fully keyed | refused by policy id | bare pass |
| `--no-fingerprints`, keyless and `keyed(&[0])` | refused "cannot be compared …" | refused "cannot be compared …" |
| `00000000` at @1 on `keyed(&[0])`, with zero-fp, real-fp and honest md1s | refused "cannot be compared at seat @1" | refused "cannot be compared at seat @1" |
| out of order `wsh(multi(2,@1,@0,@2))` and `wsh(or_d(pk(@2),and_v(v:multi(2,@0,@1),after(…))))`, keyed @0 and keyless | qualified at the right seats | (not listed separately) |

- **Why no path can end bare.** In `against_mixed` every seat where the md1 carries an xpub and this card none either joins `fp_only` or is refused. The only other route that ends without a qualification is two keyed cards of identical presence, and there the policy id hashes every keyed xpub.
- **Parentage form:** `run_parentage` warns whatever `check_against` returns (A N-3).
- **No over-qualification of a fully keyed card:**
  - a keyed md1 matches by xpub or policy id;
  - a keyless md1 adds nothing to `fp_only`.
- **Observed, not raised:** on a partly keyed card the qualification says "compare those seats' seat checks", while stderr says "no seat check printed: seats @1 and @2 have no key in this run". This is B M3's class, already with the spec thread, and the text is the spec's verbatim.

**Q2. B I1: every heir mode, plus co-signer and helper kits, on `--no-fingerprints` and fingerprinted cards.**

- **`--no-fingerprints` card:**
  - **Sealed heir:** the notes outside the bag name no `MR1_CARD`, `THEIR_KIT_MK1_PLATES`, `THEIR_DEVICE_RECORD` or "this kit's mk1 plates". They give the `--seat-lines` run "without opening the bag". The kit does print its "seat key:" line below that note, as the note says, and the ms1 plate is outside the bag.
  - **I ran the named check:** the kit's seat-key line in a file, with `mr verify --network testnet --seeds <B> --seat-lines FILE`. It exits 0 ("seed 1 → seat @1 (agrees with its seat-key line)").
  - **Executor heir:** "checked without the card and the mk1 plates, which are with executor carol". No plate or card reference, and the same run passes.
  - **Open heir and co-signer:** keep the R7-16 device-record notes, and they hold the card and plates loose.
  - **Heir in a MULTI set with a co-signer:** sealed note, correct.
- **Seat checks for all:**
  - The sealed heir's @0 value is on the bag sheet, on both kinds of card.
  - The executor (helper carol) kit carries @0 and @1.
  - The executor-mode heir's kit carries none, as §5c says.
  - The creator's and co-signer's kits carry the values for the seats they hold no seed for.
- **Fingerprinted cards:** the B I1 block does not apply. No kit there sends a closed heir to the card.
- **Not probed:** a passphrase-seed variant could not be minted with the fixture's `seeds_of` (exit 1, a fixture limit). The passphrase clause is a constant string, read in code.

**Q3. Each Minor and Nit is folded as ruled.**

- **B M1:** the swapped branch has no "not that set" or "not that engraving"; other values keep them.
- **B M2:**
  - parentage gated on `fills(&parent)`, and `hotrun` on a seat of this card of letter L that carries `--hot-parent-fp`;
  - the RED rows reproduce both.
- **B M4:** the three texts are in the manual verbatim, matched against `plates.rs:546`, `:555` and `common.rs:1843`.
- **B M5:** `FAULT_CUT` and the manual match the binary byte for byte.
- **A M-1:** the clause is in place, and the vector was regenerated. The mint is built by `mint_for` with `seat_fp` (`seating.rs:4438`), as the fold says.
- **A N-1, A N-2/B N3, B N2, B N4, B N5:** as described.
- **B N1:** "(`mr` takes none here)" is true in member, address, verify's card form and export, the verbs that reach it.
- **A N-4, no false refusals:**
  - `--no-fingerprints` card, records for @0 and @1 with `00000000`, with the seeds' own fingerprints, and mixed: `member` and `address` exit 0.
  - Fingerprinted card, honest record: exit 0.
  - Two honest records: exit 0.
  - A card declaring `00000000` at @1: refused by the pre-existing §4 zero-fp rule, not by N-4.
  - A stranger's xpub with the seed's fingerprint is refused on both card kinds with verify's text.

**Q4. The two filed residuals.**

- **`mr-mint-line-…`:** see M-1.
- **`mr-record-at-hot-seat-same-fp-other-key`:** reproduced.
  - The run: a hot owner-heir card, `--seeds A,B`, and the record `[<child fp>/<hot path>]<stranger xpub>`.
  - `member` and `address` exit 0 in silence. `address` gives the same address as the run without the record, so the child's key is used.
  - `verify` refuses it (exit 1).
  - Nit class, the same as A N-4. Filing it with no owner is acceptable.

**Q5. RED-ness.** `f2ed8999` built from `git archive` in its own target dir:

- `nextest -p mr-cli --test jf7_rr`: 13 run, 0 passed, 13 failed.
- Each row failed at its own assertion: rows 101 and 113 (bare pass); 212 (no warning); 275 (`MR1_CARD`); 293 (`THEIR_KIT_MK1_PLATES`); 310 (new swapped text); 350 and 400 ("passphrase is missing"); 429 (the `--no-fingerprints` clause); 480 (bare mint); 515 (exit 0); 567 (`mr` text); 589 (separator text).
- `jf7_rr.rs` is identical at RED and head.

**Q6. Re-pins.**

- The four re-pins swap old text for new and drop no assertion: `jf4_13a`, `jf7_r7_10`, `jf7_r7_20` and `jf7_n_j1n3`.
- `jf7_r7_r2_7` is re-pointed at an open heir, and the defect it used to pin is held by the two `jf7_rr_b_i1_` rows.
- `fx.seat_check` values come from `sc_at`, which recomputes them from the spec bytes apart from mr-codec. The new rows hard-code no `sc:`.

**Q7. TRACE, E57, FOLLOWUPS and the manual.**

- The counts table, re-summed by script: every row's columns sum to its Rows, and the columns sum to the Total (2454 / 99 / 853 / 125 / 521 / 226 / 215 / 415).
- `jf7_` test fns and `jf7_` TRACE rows: 115 each, identical sets, no duplicates.
- `jf7_rr_`: 13 fns and 13 rows.
- The JF7 count of 113 is consistent: 115 minus the three JF-phase `jf7_current_*` rows, plus `m10a_kit_vec_card_length`.
- The TRACE spec-line citations L18088, L17881 and L6440 quote their lines correctly.
- The E57 table's texts match the binary.
- The FOLLOWUPS twin's locations are correct (error.rs L3764; seating.rs about L3872).

**Q8. Full suite and lints.**

- `cargo nextest run --locked` at `31262c19`: 3130 run, 3130 passed, 31 skipped.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo fmt --check`: exit 0.
