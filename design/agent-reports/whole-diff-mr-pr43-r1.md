# Whole-diff review: spec PR 43 build (journeys r5 spec items) + journeys R5-1, r1

Reviewer: independent adversarial whole-diff reviewer (Claude Opus 5.5), 2026-10-05.
Scope: `git diff 64900b511 HEAD` on `pr39-build` (RED `6a2060f21`, GREEN
`e4ec85d2a`), against the spec change `git diff faf495957 64900b511 --
design/SPEC_refugium_mr1.md` (spec unchanged since `64900b511`), the status
entry "Journeys round 5 spec items" (spec L3975-4155), `FIXLIST-r5.md` R5-1,
and toolkit manual commit `2e2903e` (`45-mr.md`).

## Verdict

**NOT GREEN: 0 Critical / 1 Important / 3 Minor / 3 Nit.**

The nine spec items are built word for word where the spec gives the text,
and the R5-1 fix is correct for what it covers (a seed is kept only when it
derives the very xpub the plate put at that seat, so it can never add a wrong
or passphrase-less seed). But the R5-1 class of failure survives on a card
whose Pubkeys TLV keys the heir's seat, and the new no-seed header then tells
that heir, wrongly, that she gave no seed (I-1).

## What was checked

- Every spec item (1)-(9) against the spec text, below, with the printed
  strings compared character by character against the code.
- R5-1 empirically, in a scratch copy under `/home/claude/refugium-build/`
  (since deleted): plate-filled heir seat (fixed), Pubkeys-TLV-keyed heir seat
  (not fixed, I-1), and the printed member line run both ways.
- `mr verify MR1_CARD --network <net> --keys <plates>` with no seeds (item
  (5)'s executor line) runs and passes as printed.
- The `--child 1=<L>/<len>/<i>` scan: `parse_child` (`export.rs:115`) takes
  `n=LETTER/len/i`, n being the position in `--seeds`, so `1=A/24/0` with
  `--seeds "HOT_CHILD_WORDS"` declares the only given seed as the child. The
  row `pr43_compromised_scan_runs_with_child_words` runs the printed command,
  with the child's words substituted, for both verbs, and finds the entry.
- TRACE: 27 rows (25 + 2), all 27 test names real (27 `#[test]` in
  `pr43_journeys_r5.rs`, 27 ran in the gate log). Every cited line and quote
  is one hit at the cited line (script check of all 27). Per-phase deltas M11
  +6, M12 +3, M13a +12 (W +1), M13b +6. Columns D..A sum to Rows for every
  changed row (289, 160, 376, 204) and to the Total 1,908.
- Post-gate amend: `git diff 4125ac548 HEAD` is 3 lines, all doc comments
  (`guard.rs` marking doc and `kits.rs` `<id>` in backticks), which fixed the
  gate's rustdoc `invalid-html-tags` failure (`pr43-doc.txt` exit 101;
  `pr43-doc2.txt` clean). No code moved after the test gate.
- Snapshots: the 22 `.txt` lines are 11 re-mint notes (the keys clause without
  the template, plus the template, the preset or the keep-it text: item (4)) and
  11 ms1 notes (`LANGUAGE`: item (7)). The 4 insta snapshots are the member
  cheap-hot line (item 9) and 3 export plates-only spend headers (R5-1's
  no-seed clause). No vector or address changed.
- Secrets: no seed words or passphrases in any new text. The spend headers name
  seeds by position, letter and fingerprint. The listed template holds only `@j`
  and NUMS. `RemintInputs`' new fields are public.
- Manual `2e2903e`: every new printed text was found verbatim in `45-mr.md`
  (32 phrases checked). There is no bare `--seat-lines THEIR…`, no
  `--language <language>` and no old `SEED_A`/`--network NETWORK` scan left.

## Item-by-item (spec lines at `64900b511`)

1. `verify --against` (L13432-13471). `verify.rs:363-391`: `WalletPolicyId`s
   are compared only when both cards are keyed with the same presence. Two
   keyless cards take `against_mixed`, which compares the template id, then per
   seat the xpubs, else the fingerprints both declare, then the paths. The seat
   named is the first in that order, and no xpub is echoed. The keyless pass
   line matches L13460-13464 and the across-forms line matches L13455-13458.
   Conforms.
2. Quoted `--seat-lines "THEIR_KIT_SEAT_LINES"` (L10901, L7485, L7914):
   `guard.rs:2660`, `seating.rs:3974`, `seatkey.rs` doc. There are no other
   printed sites. Conforms.
3. The upgrade md1 (L10803-10860, L12546-12552, L12766-12789, L7828):
   - `upgrade_md1_lines` keep line in its three forms, the bits-only head
     (r165 N-1), the marking with `<id>` filled in, and `remint_upgrade_keys`
     all match the text.
   - Both per-heir lines match L10856-10875.
   - `kitrun.rs` prints "  md1: …" after the mk1 line for every non-closed kit,
     and those are exactly the kits that carry re-mint lines (`kits.rs:1941`).
     The executor-mode heir's kit gets none.
   - The bag line carries the md1 tail. The bag label reads "and the (0, 0) md1
     card" on upgrade.
   - "(engrave it from this print)" appears only when `fps_added`.

   Conforms (but see Minor M-3 on §4 step (4)).
4. Re-mint note (L12532-12596):
   - `REMINT_CREATE_KEYS` no longer names the template.
   - `create` lists `--template-preset NAME`, else the template up to 300
     characters, else the keep-it text.
   - The heir card modes are listed after the roles, for both verbs.
   - A run with heirs and no `--heir-card` says so, which is a reasonable
     reading of "each value the run was given".

   Conforms.
5. The executor line (L10910-10913): text and position conform.
6. Bag label, heir note and executor line (L7801-7815, L7838-7871): all three
   texts match exactly, including the conditional tail (its own seats the card
   does not key) and `EXECUTOR_KIT_PLATES` bare, with DIGEST filled in.
   Conforms.
7. `MS1_RESTORE_NOTE` (L12743): conforms. Whether `ms decode --language`
   accepts `mr`'s tokens is recorded as unchecked by the spec itself.
8. The hot-child warning (L7849-7856): conforms in the CLI (see M-2 for the
   library).
9. The compromised line (L9386-9417, L13873-13886):
   - The three forms, the scan with `--child`, the run's network and tip, the
     glosses, and "and sweep it first" on the hot-seat form only all match.
   - `member` prints the line for every child entry, with its own tip.
   - L is always known, since `--compromised` without `--hot-child` is refused
     (`error.rs:481`).

   Conforms.

R5-1:
- The fix keeps a seed beside a plate (`export.rs:1992-2007`), and the
  recipe's order is then right: the test runs the line and gets "your seeds
  sign it".
- A wrong seed cannot be added. `SeedSeat.agrees_with` is set only when the
  seed derives the same xpub at that seat's path (`seating.rs:1627-1631`,
  `same_key`). A seed that is another seat's, or one with an omitted
  passphrase, never agrees and is never added.

## Critical

None.

## Important

### I-1. The R5-1 failure remains when the card's Pubkeys TLV keys the heir's seat, and the new header then misstates the line

- **Where:** `crates/mr-cli/src/export.rs:1991-2007` (`stem_inputs`: the
  agreeing-seed loop runs only for `Filler::Key`; `Filler::PubkeysTlv` falls to
  `_ => {}`), and `crates/mr-codec/src/export.rs:393-396, 417`
  (`NO_SEED_ON_LINE`).
- **Spec and fix list:**
  - `FIXLIST-r5.md` R5-1: the harm is that the recipe calls every path "the
    devices of your plates sign it", puts the owner's `sendall` first and names
    both destinations, which undoes R4-15 and R3-3.
  - Spec L7801-7815 (item 6) sends the sealed heir to `mr export … --seeds
    "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES`.
  - Spec L7838 contemplates cards that "carry every seat's xpub".
  - Spec L7808-7812 and the status entry (6) say a seat the Pubkeys TLV keys
    "needs no plate in `export`".

  So a keyed heir seat is part of the flow this PR documents.
- **Mechanism:** seating step (a0) (`seating.rs:1812-1830`) fills every
  TLV-keyed seat with `Filler::PubkeysTlv` even when a matching seed is given.
  The seed is then only recorded as agreeing with "the card's xpub", and
  `stem_inputs` drops it, exactly as it dropped seeds beside plates before
  R5-1.
- **Reproduced:** `Fx::new(OH).keyed(&[1])`, `export --seeds <seed of seat 1>
  --keys <plate of seat 0> --no-child-discovery`.
  - The printed spend line has no `--seeds`, and its header reads "this line
    gives no seed: an heir who spends adds their own with `--seeds
    "THEIR_OWN_SEED"`, or the recipe counts every plate as a signer", though
    the heir did give her seed.
  - Run as printed, `member --for-spend` says "path @0: the devices of your
    plates sign it; open now". It lists the owner's @0 `sendall` first, and its
    DESTINATION reads "the address `mr address` gave, or, if you are an
    heir …". No heir-after-owner line is printed.
  - The same line with `--seeds <her seed>` added gives "path @1: your seeds
    sign it", the @1 path first, and the heir sweep rule.

  With `Fx::new(OH).fully_keyed()` and only her seed, the header also claims
  plates are counted as signers when the line has no plate at all.
- **Failure scenario:** a sealed heir whose card carries her seat's xpub (or
  every xpub) opens the bag and runs the label's `export` command exactly as
  the label says. The spend line she copies leaves out her seed. The recipe it
  produces leads with the owner's path and the sweep-to-card destination,
  which is the R4-15/R3-3 regression that R5-1 was filed to remove. The header
  then tells her to add a seed she already gave.
- **Fix:**
  - In `stem_inputs`, run the agreeing-seed loop for `Filler::PubkeysTlv` seats
    too. More generally, run it for any seat not filled by that seed: every
    `SeedSeat` with `agrees_with` set whose seat is filled.
  - Add a TRACE row (M12) for the keyed-seat case. It should check that the
    line carries `--seeds "GIVEN_SEED_n"` and that the recipe run as printed
    says "your seeds sign it".

## Minor

### M-1. `NO_SEED_ON_LINE` contradicts the passphrase clause this PR prints

- **Where:** `crates/mr-codec/src/export.rs:417`, against `kits.rs` bag label
  and heir note (spec L7805-7812, L7844-7849, status entry (6)).
- **The conflict:**
  - The spec tells a heir whose seed has a passphrase to leave it out of
    `--seeds`. At an executor's kit, "its spend lines keyed by the plates alone
    and signed with the heir's signer" (r165 M-3).
  - The header on those very lines says "an heir who spends adds their own
    with `--seeds "THEIR_OWN_SEED"`, or the recipe counts every plate as a
    signer".
  - Added without its passphrase, as `mr` requires, that seed fills no seat in
    `member`, so the advice cannot be followed.
- **Failure scenario:** an executor-mode heir with a passphrased seed follows
  her note, gets plate-only spend lines, and is told by the header to add the
  seed her note told her to leave out.
- **Fix:** add the exception to the build-default wording, for example "…
  adds their own with `--seeds …` (a seed with a passphrase cannot be given
  yet: its plate is the signer's), or …". Keep the manual in lockstep.

### M-2. The library hot-child warning still skips heirs when `KitCard::heir_modes` is `None`

- **Where:** `crates/mr-codec/src/kits.rs:1478-1497`, via `card_mode`
  (`kits.rs:753-759`), which returns `None` for every heir when `heir_modes`
  is `None` (the `KitCard` default, `kits.rs:744`).
- **Spec:** L7849-7856, "in every card mode, open included".
- **Effect:** the CLI always sets `heir_modes = Some` (`create.rs:2324`), so
  `mr` prints the warning correctly. A library caller that sets no modes,
  whose heirs then behave as open, gets no warning for an heir holding the hot
  child.
- **Fix:** iterate the roles with `lists_hot()` and use
  `card_mode(r).unwrap_or(Open)` semantics for an heir. Alternatively, record
  the `None` case as "not an heir-mode run" in the doc comment.

### M-3. The printed order of a move's step (4) lacks the md1 clause spec §4 step (4) gained

- **Where:** `crates/mr-cli/src/create/sibling.rs:1129-1131` (the "(4) keep
  the old card and its plates in every kit (a replaced seed's ms1 plate
  included, …" print).
- **Spec:** L6254-6257. Step (4) now reads "(an `upgrade` card with its (0, 0)
  md1, the re-mint input, retired with it, …; a replaced seed's ms1 plate
  included …". The status entry (3) says §4's order of a move step (4) "say[s]
  … a move keeps it with the old card, retired with it". `create` "prints
  these steps whenever it is given a `--sibling`" (L6280-6281).
- **Failure scenario:** an owner moving off an `upgrade` card follows the
  printed step (4) and is never told to keep that card's (0, 0) md1 with it.
  The md1 is the only re-mint input of an `upgrade` card, so if the old card
  is later lost while its funds remain, it cannot be re-minted. The kit notes
  carry the clause only on the new card's run.
- **Fix:** add the clause, conditionally ("an `upgrade` card with its (0, 0)
  md1, …", which reads fine unconditionally). Or record a build reading that
  the build impact list's omission of `sibling.rs` for (3) was deliberate.
  Manual in lockstep.

## Nit

- **N-1.** `crates/mr-codec/src/handout.rs:165-167`
  (`cheap_hot_wallet_entry`) hardcodes `:86:0`. The old `create` path printed
  the entry's real text (`kits::entry_text`). Spec L9414-9415 says "<entry> the
  child entry as the bundle checklist prints it (`<L>/<len>/<i>:86:0`)". `mr`
  writes child entries only at 86:0 (`--hot-child`), so this is harmless today.
  A decoded card whose child entry has another purpose or account would get a
  `--next` target that is not its entry. Consider keeping purpose and account
  in `HotEntry`, or formatting from the bundle entry.
- **N-2.** `crates/mr-cli/src/create/sibling.rs:1175-1182`:
  - `fills` is "some seat carries the child's letter". A cold seat sharing that
    letter selects the hot-seat ("deadline … now") form. This errs towards
    urgency, so it is safe, but it is not the spec's "whose hot seat that child
    fills".
  - `find` takes the first child entry of parent L, so a card with two child
    entries of L prints one scan only.
- **N-3.** Process: the gate ran `cargo test`, not `cargo nextest run`
  (nextest is not installed in this container), which CLAUDE.md allows as the
  fallback. The phase-close commit should say so, if it does not already.

## Implementer's open questions, judged

| Question | Judgement |
|---|---|
| Heir-modes wording with no `--heir-card` | Acceptable reading of L12576-12579. |
| Template listed when ≤ 300 characters | "the template (`…`)" matches L12567-12570. Characters, not bytes, are counted, which matches the spec. |
| Hot-child warning only via a card mode | The CLI is fine. The library has the gap in M-2. |
| Bag label's tail listing the hot seat when the heir holds the child | Accurate: the bag holds no plate of it, and the tail's own condition ("a seed with a passphrase fills") keeps it harmless. |
| md1 kit lines only on upgrade | Spec: "On an `upgrade` run". |
| R5-1 keeps a seed only when it agrees with a plate-filled seat | Too narrow (I-1). |
| `ms decode --language` naming | Unchecked by the spec's own record. No build defect. |
| `NO_SEED_ON_LINE` wording | M-1, and I-1's false header. |
