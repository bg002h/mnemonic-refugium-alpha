# Whole-round review, journeys round 8 (JF8), r1, reviewer A

- Repo: `/home/claude/mnemonic-refugium`, branch `claude/project-thread-o0042a`.
- Diff: `git diff 85dcdf8b..8dfd13b4 -- crates`. HEAD has since moved to `fd6194f7`, but that commit is docs only, with no `crates/` change; the line numbers below are the same at both.
- Manual: `mnemonic-toolkit` `git diff 75bfdba3..a866e65c -- docs/manual/src/40-cli-reference/45-mr.md`.
- Lenses:
  - **A:** wrong-key, wrong-seat and wrong-branch soundness.
  - **Advice:** every new or changed advice text, followed literally.
- Build: debug only, with `CARGO_TARGET_DIR=/home/claude/target-review`. No `--release`, and no full suite run.
- Tooling gap: `mk`, `md` and `ms` are not installed on this box, and the mnemonic-key repo is absent.
  - mk1 plates and records were minted with a scratch helper (`/home/claude/target-review/derive`). It uses the vendored bitcoin 0.32, bip39 2.2.2 and mk-codec 0.5. Its fingerprints and xpubs match the J2 fixtures.
  - The `mk encode` upgrade line (R8-13) and `md descriptor` runnability (R8-12) were reasoned from source, not run.
- Fixtures: `design/agent-reports/journeys-r8/work-r8/J2-r8` (public test seeds only).

## Counts

| Critical | Important | Minor | Nit |
|---|---|---|---|
| 0 | 1 | 2 | 4 |

## Critical

None found.

No run reached a silently wrong card or binding, or a wrong key for funds, with exit 0 that the spec has not accepted. The J2 N1 rebind still mints with exit 0. That is spec-accepted exposure (a): the R8-1 lead now names both readings, and the check is the role table or `mr verify --digest` (see the advice list).

## Important

### I-1. The parentage pass tells you to record a typo-passphrase fingerprint that a given card disproves, with no warning

**Where**
- `crates/mr-cli/src/verify/parentage.rs:368-385`: the given-card fingerprint comparison runs only under `if !parent.has_passphrase() && !fills(&parent)`.
- `crates/mr-cli/src/verify/parentage.rs:676-691`: the pass line.
- Same class: `crates/mr-codec/src/kits.rs:2330-2336`, the creator kit note.

**Reproduction**
- Run `mr verify --parentage` for the J2 hot child. Give seed A with a wrong (typo) passphrase, plus the cold `--sibling` card whose seat of letter A carries fingerprint `532cbad8`.
- The typo passphrase gives master fingerprint `7afbed46`.
- I reproduced this with a temporary test, `zz_review_typo_passphrase_pass_line`, appended to `crates/mr-cli/tests/jf8_pr64.rs`. It has since been reverted from a backup; the tree is clean. Log: `/home/claude/target-review/zz.log`.
- Output: no warning, then

  ```
  seed A, with its passphrase, has master fingerprint 7afbed46: add this line to the creator's kit notes
  verify: passed for hot child …'s parentage
  ```

  Exit 0.

**Literal trace**
- The user does exactly what the line says and adds "seed A, with its passphrase, has master fingerprint 7afbed46" to the creator's kit notes.
- The cold card in hand already shows that seed A's fingerprint is `532cbad8`. The run had both values and compared neither.
- R8-14 and R8-15 exist so that this run never says "add this line" while a given card contradicts the parent's fingerprint. The fix covers only the no-passphrase branch.
- A later heir or creator who trusts the kit note gets a wrong fingerprint for seed A. Recovering with the typo passphrase then reaches a different wallet branch (wrong key) while the note "confirms" it.
- Why not Critical: no card or binding is wrong, and parentage itself legitimately passes, because the hot child does descend from seed A plus the typo. But the advice leads to a wrong recorded fingerprint, guarded by nothing (not even a warning).

**Seed-mode `create` (R8-15a) does warn**, via `sibling.rs` `hot_parent_lead`. But the minted creator kit note (`kits.rs:2333`) still records `h.parent_fingerprint`, which is the typo fingerprint, in the same "with its passphrase" wording. That is a second place the wrong value reaches paper.

**Suggested fix**
- Run the given-card comparison whenever `!fills(&parent)`, whether or not a passphrase is given.
- For a parent given with a passphrase, word the warning: "…with the passphrase as given, has fingerprint {pfp}, but {card}'s seat @j has letter L with fingerprint {b}: if that is seed L, the passphrase is mistyped".
- Gate `keep` on it ("do not add it…").
- In `create`, when `hot_parent_lead` warns, either leave out the kit note's fingerprint line or mark it unconfirmed.
- File a spec-thread item: §7 `verify` parentage covers only the "passphrase missing" case.

## Minor

### M-1. The R8-12 md note names member-md1 seat numbers as if they were card seats

**Where**
- `crates/mr-cli/src/member.rs:660-735` (`md_lines`): `mi` is the member md1's renumbered index (from `render::member_md1` → `renumber_member`).
- Used at L726 ("seat @{mi} is filled by {by}: give seat @{mi}'s mk1 plate") and at L715 ("this card keys seat(s) …", via `seats_list(&keyed)` over the same `mi`).

**Reproduction**
- Card `6acf48552f68b4cd`, slot 1. Member seat @1 is card seat @4.
- Heidi's `mr member` run says: "seat @1 is filled by seed 1: give seat @1's mk1 plate to get one".
- Card seat @1 is carol's seat, whose plate was already given. Following the text literally hands back the same plate, and the note repeats (a loop).
- Giving card @4's plate instead yields the `md descriptor` command.

**Fix**
- Name the card seat (`ci`), with the md1's number in parentheses: "seat @4 (this member md1's @1)".
- Do the same in the keyed-card note.

### M-2. The checked-letters consent gloss names the wrong seat on an NF re-mint note

**Where:** `crates/mr-codec/src/kits.rs:3191`.

**Reproduction**
- `--no-fingerprints` card, created with only alice's seed (typed @0 = stored @2). Output: `/home/claude/target-review/nf1.out`.
- The re-mint note reads: "`--accept-typed-letter @0` (this run checked seat @0 (typed @1)'s letter against its seed; …)".
- The flag value `@0` is right, because `create` takes typed numbers. The literal re-mint (`nf2.out`) gives the same digest, `54b1310d96963640`.
- But the numbering rewriter treats the gloss's `@{j}` as stored and appends "(typed @1)". The gloss therefore says the run checked bob's seat (stored @0), not alice's.

**Harm:** a reader auditing which letter was really checked is told the wrong seat. The digest check still guards the outcome.

**Fix**
- Write the gloss in stored numbering ("seat @{stored} (typed @{j})").
- Or exempt the flag's own echo from the rewriter.

## Nit

### N-1. The bag step does not say which values `mr verify` should be checked against

The bag step says "run `mr verify` on them" but names no kit values, and the sheet's X is whatever verify prints. This text predates the round. R8-2 now makes the sheet's seat-check values gate heir recovery, so the step should say "against the seat-check values in your kit".

### N-2. Pasting back a run's own sc values now confirms seed-filled seats

After R8-5, a seed-filled seat is confirmed by a full-value match. Pasting back the sc values a run printed for its own seeds now passes without consent. The class is pre-existing (R8-6), and genuine kit values still guard the other seats, so the exposure is comparable to `--accept-unconfirmed-seeds`. Still, `seat.rs` `untied_refusal` prints those values right next to the refusal (`seed_fill_lines`). Consider labeling them "for your kit, not for this run".

### N-3. The closing checklist's migrate-on-spend line is generic past E_0

The line "migrate on spend … (slot 0 when `mr address` refuses that slot as open, §7a)" prints unchanged past E_0. There, `migrating_lines` returns none, and slot 0 is refused as invalid, not as open. It is harmless but misleading. Gate it on E_0 or reword it.

### N-4. Seed words are echoed back

"seed 1 read as English: …" echoes the words. This is pre-existing and by design. Noted only because the advice lens reaches it.

## Checked and sound (or ruled by the spec)

- **R8-1.** The plate lead names both readings, plus `seating::CHECK`.
  - A rebind mints with exit 0, which is accepted exposure (a).
  - A typed-order `--seat-map C,I,E,A,J`, using the readings marked "as the tie reads", gives the swap. It is checked by the role table.
  - A re-mint from heidi's sheet, with plates bound by typed number plus the `@3=` record, gives the same digest.
- **R8-4.** The "is seat @j's seat check: give it as `@j=`" remedy fires only on a full-value equality. Safe.
- **R8-5.** `confirm_seeds_by_values` needs a full match, and any mismatching value still refuses. Plates and records still need their own value (r234 M-1 holds).
- **R8-7.** `--against` compares the seated keys. N1a is refused. The all-forged case is the PR 50 ruling.
- **R8-8 / RecordSeedFills**, and the `DuplicatePlateKey` check moved into `a()`: sound.
- **R8-9.** `SeatLineWrongLetter` uses stored numbering, consistent with `--seat-map`.
- **R8-11 (J2 N2).** `reference_paths` past E_0 is fixed, and slot 0 past E_0 is still refused as invalid. `migrating_lines` returns early past E_0 (spec option (c)).
- **R8-2.** The THEIR_KIT_SEAT_CHECKS / EXECUTOR_KIT_SEAT_CHECKS placeholders resolve, and `placeholder_text` handles `*_SEAT_CHECKS`. The conditional THEIR_DEVICE_RECORD is correct.
- **R8-3.** The recipe's step (1), run literally, passes with every seat tied.
- **R8-6.** The extra-plate label carries `sc:`. A creator-only recovery (seed C lost) with the label's value hands out the address.
- **R8-10, R8-20 to R8-24:** no finding.
- **`history::parent_seat_confirms`** (spec default (12)(b)) and the `--hot-on` note: sound.
- **J1 N-5** checked letters, and the bag step's route text: sound.
- **Passphrase-holder line:** its own record is untied by spec, and the other values guard it.
- **Manual chapter `45-mr.md`:** the diff mirrors the new texts and flags. No discrepancy found against the reviewed `--help` and advice strings.

## Advice texts followed

| # | Text (source) | Followed literally | Result |
|---|---|---|---|
| 1 | R8-1 plate lead, both readings + "check by the role table / `mr verify --digest`" (`create/platelead.rs`, `seating::CHECK`) | Took each reading; minted; checked with the role table and with `verify --digest` on re-mint | Swap reading mints (accepted exposure a); role table shows it; re-mint gives same digest. OK |
| 2 | Bag label: `mr verify --digest`, then `export` with the sheet's values | Run as printed | Exit 0, every seat tied. OK (N-1 wording) |
| 3 | Executor and open-heir notes with the kit seat-check placeholders (R8-2, `kits.rs`) | dave (helper) heir recovery with kit values | Exit 0, correct descriptors. Wrong seed W (letter A): the plate fills, a warning names it, exit 0, descriptors still correct. OK |
| 4 | Extra-plate label with `sc:` (R8-6) | Creator-only, seed C lost; `mr address` with the label's value | Address handed out. OK |
| 5 | NF wallet-half bracket naming unnamed seats (`seating.rs` `value_check`) | NF card, wrong seed: kit values, then kit + the run's pasted-back @4 value, then right seed + values | Refused, refused, address handed out. OK |
| 6 | "is seat @j's seat check: give it as `@j=`" (R8-4) | Gave it as told | Accepted only on full-value equality. OK |
| 7 | `untied_refusal` order: untied lines → SeatsUnconfirmed → `seed_fill_lines` → KEEP_APART (`seat.rs`) | Followed | Refusal is sound; paste-back exposure is N-2 |
| 8 | R8-3 recipe tail with `--seat-check {set}:@i=…` (`member.rs:249`) | Ran step (1) | Passes, every seat tied. OK |
| 9 | R8-12 md note "seat @{mi} is filled by …: give seat @{mi}'s mk1 plate" (`member.rs:726`) | Gave seat @1's plate | Loops: names member numbering, not card seats. **M-1** |
| 10 | R8-13 bag-step upgrade clause `--policy-id-stub STUB` (`kits.rs` `bag_step`) | mk absent; reasoned from source, plate minted by helper with stub | Stub value substituted correctly; command shape consistent with mk-codec 0.5. Not run |
| 11 | NF re-mint consent gloss `--accept-typed-letter @{j}` (`kits.rs:3191`) | Re-minted literally | Same digest; gloss names wrong seat. **M-2** |
| 12 | Parentage pass "…has master fingerprint {pfp}: add this line to the creator's kit notes" (`parentage.rs:691`) | Typo passphrase + contradicting cold card | No warning; tells you to record the typo fingerprint. **I-1** |
| 13 | R8-15(b) parentage refusal lead | Refusal path | Correct on refusal; does not reach the pass path (I-1) |
| 14 | R8-15(a) `hot_parent_lead` in create | Typo passphrase | Warns; kit note still records the typo fp (I-1) |
| 15 | `OPEN_SPEND_NOTE`; `--for-spend` "this run with `--as policy`" | Followed | OK |
| 16 | Guard checklist `reference_paths` / migrate-on-spend line past E_0 | Slot 1 past E_0 | Paths right; migrate line generic. **N-3** |
| 17 | `off_seat_note` 499' text; `without_rerun` (`plates.rs`) | Read and followed | OK |
| 18 | R8-17 `keys` file grouping / `split_plates` | Followed | Binding stays with the first key. OK |
| 19 | `--against` (R8-7) | Mixed and forged inputs | N1a refused; all-forged case per PR 50. OK |
| 20 | Hazard: "a fingerprint confirms a seed, never a plate's or record's xpub" | Checked RecordNotAKey mint (fp only on fingerprinted cards) and `confirm_by_values` | Holds everywhere except the kit-note value in I-1, which records a seed's fp from an unconfirmed passphrase |
| 21 | Hazard: "no numbered input decides a seat"; stored vs typed | `--seat-map`, `SeatLineWrongLetter`, md note, consent gloss | Holds for binding; display numbering wrong in M-1 and M-2 |
| 22 | Hazard: seat-check key half vs wallet half | NF runs, R8-4/R8-5 | Holds |
