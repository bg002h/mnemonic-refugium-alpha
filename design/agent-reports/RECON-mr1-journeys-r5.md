# RECON: journeys round 5 spec items (FIXLIST-r5 "Spec items")

Read-only recon for the spec thread. No spec edits, no commits.

- Spec: `design/SPEC_refugium_mr1.md` at origin/master `3727e4bf6` (15,838 lines). Every line number below is from this copy. The fix list's line numbers are from an older copy.
- Build: the fix list names build `fde4412`. That commit is in this clone as an object, but **no remote ref reaches it**.
  - `origin/claude/project-thread-o0042a` is at `4b3ab6819`, which is 109 commits behind `fde4412`.
  - Build cites below are `fde4412:<path>:<line>`, the build the journeys ran.
  - Where I checked it, the branch tip has the same texts at nearby lines, for example `verify.rs` and the `guard.rs` closing lines.
- Sources: `/mnt/project-files/journeys/FIXLIST-r5.md` (Spec items, R5-2, R5-4, R5-8, R5-12, ms1 nit) and `/mnt/project-files/journeys/reports-r5/J6.md` §4.

---

## A. R5-2: `verify --against` with two keyless cards compares only the template id

### (1) Spec text now

- **L13022-13042** (§7 `mr verify`):

  > `--against` checks only that member (0, 0) matches the md1 card, which is equal for any deltas. The ids compared are form-aware (§2, §4): when neither carries an xpub, or each seat's (fingerprint, xpub) presence is the same on both, the ids are compared; otherwise the template ids, then each seat the two do not key identically: its xpubs where both carry one, else the fingerprints both declare (`00000000` declares none, E47), and its origin paths as each card resolves them, so the same seed at another path fails; a mismatch reads "member (0, 0) does not match the md1 card at seat @<i>: its fingerprint is <fp>, the md1 card's <fp>" (or "their xpubs differ", or "its origin path is <path>, the md1 card's <path> (the same seed at another path is another wallet)"). A seat one side keys that the other neither keys nor declares a fingerprint for is refused, … never passed on the template alone. A pass across forms prints "(0, 0) matches the md1 card: the same template, and each seat's xpub where both carry one, else its fingerprint (the two carry xpubs or fingerprints at different seats)" (*default*, E52 R2-14, …).

- On a keyless card, "the id" is md's template id:
  - L4389-4411 (§2): "md's template id is computed from the template alone (not the origin paths, Fingerprints TLV or Pubkeys TLV, md-codec `identity.rs`)".
  - L4540: "The keyless stub is md's template id, which excludes origin paths and the Fingerprints TLV".
- **The "identical" text** the fix list cites (old L5935) is now **L6009-6013**: "`member --as md1` emits exactly the member's md1 payload … so at (0, 0) it is byte-identical to the (0, 0) md1 card of P⁺ (under the path convention; without it, to the embedded P …), and every policy-id check (mk1 stubs, `verify --against`, `upgrade`) still holds."
- Synopsis L12901: `[--against <md1>]`.

### (2) Build

`fde4412:crates/mr-cli/src/verify.rs:354-373`:

```rust
let keyed = d.is_wallet_policy() || md1.is_wallet_policy();
if !keyed || presence(d) == presence(&md1) {
    let (mine, theirs) = (md1_id(d)?, md1_id(&md1)?);   // :96 md1_id
    … "member (0, 0) does not match the md1 card: its id is {}, the md1 card's {}"
    r.line("(0, 0) matches the md1 card");
} else { against_mixed(d, &md1)?; … }
```

- `md1_id` (:96-110) is `WalletPolicyId` when the md1 is keyed (`is_wallet_policy()` means a non-empty Pubkeys TLV, md-codec `encode.rs:88`). Otherwise it is `compute_wallet_descriptor_template_id`.
- md-codec `identity.rs` documents that id as excluding "the header, origin-path-decl, `Fingerprints` TLV" (vendor `identity.rs:52-58`).
- So any keyless pair passes on the template alone, fingerprint-only cards included. Two examples:
  - a 499-era md1 at `[7e987d63/499'/1'/1']` against a 270028 card;
  - fingerprint 7e987d64 against 7e987d63.
- The build follows the spec. The gap is in the spec.
- `against_mixed` (:122-218) already does what is needed: it compares the template id, then per seat the xpub or the fingerprints both declare (`00000000` excluded), then the resolved origin paths.

### (3) Proposed spec change

Use the per-seat comparison, not byte equality. Replace the sentence at L13023-13030, from "The ids compared are form-aware" to "so the same seed at another path fails;", with:

> The ids compared are form-aware (§2, §4): when both carry xpubs and each seat's (fingerprint, xpub) presence is the same on both, their `WalletPolicyId`s are compared, which cover every seat's origin path, fingerprint and xpub; otherwise, and always when neither carries an xpub (the keyless id is the template id, which leaves out origin paths and fingerprints, §2), the template ids, then each seat the two do not key identically: its xpubs where both carry one, else the fingerprints both declare (`00000000` declares none, E47), and its origin paths as each card resolves them, so the same seed at another path, or a seat declared with another fingerprint, fails (*default*, journeys r5 R5-2: before it, two keyless cards were compared by template id alone);

Keep the mismatch texts and the "cannot be compared" refusal as they are. That refusal needs one side to key a seat, so it never fires between two keyless cards.

Pass line: keep "(0, 0) matches the md1 card" for a keyless pair. Optionally, at the end of the paragraph:

> Between two keyless cards a pass prints "(0, 0) matches the md1 card: the same template, and each seat's origin path, and its fingerprint where both declare one".

Then the user is told that a fingerprint only one side declares was not compared.

### (4) Why not byte equality, and risks

- **Byte equality of the (0, 0) md1 payload would fail correct cards.**
  - `upgrade` may add fingerprints to a keyless md1. L12611-12613 and L12643: "same template id, and the same policy id unless `upgrade` added fingerprints". L12646-12651: P and the `WalletPolicyId` change, the template id does not.
  - The card's (0, 0) payload then differs from the md1 the user upgraded and kept.
  - Byte identity also fails on an md1 whose P differs from the input bits, such as a non-minimal varint (L12617-12618).
  - L6009-6013 promises byte identity only with the md1 that `mr` itself prints, not with whatever md1 the user holds.
  - Per-seat comparison catches every case R5-2 lists and passes these correct cards.
- L6012's claim that "every policy-id check (… `verify --against` …) still holds" stays true.
- The per-seat compare passes a seat whose fingerprint only one side declares. That is right for the upgrade-added-fingerprints case. A wrong seed at the correct path on such a seat is still not caught, and no keyless check can catch it.
- Build impact: in `verify.rs`, when neither side is keyed, call `against_mixed`'s template, fingerprint and path compare instead of `md1_id`. The keyed equal-presence branch keeps `WalletPolicyId`.
- Tests:
  - the 499-path md1 must fail with the origin-path text;
  - the fingerprint 7e987d64 md1 must fail with the fingerprint text;
  - an upgraded card with added fingerprints, checked against its fingerprint-less source md1, must pass.
- Manual `45-mr.md` describes `--against`. Check it in lockstep.

---

## B. R5-4(a): quote the printed `--seat-lines THEIR_KIT_SEAT_LINES`

### (1) Spec text now

The placeholder is bare in four places:
- **L7298-7300** (§5c, `create`'s unconfirmed-letter print): "the command is the seat-line check, `mr verify --network <net> --seeds THEIR_OWN_SEED --seat-lines THEIR_KIT_SEAT_LINES`, which reads no card …"
- **L7663-7665** (§5c *Heir card modes*): "The heir runs `mr verify --network <net> --seeds THEIR_OWN_SEED --seat-lines THEIR_KIT_SEAT_LINES` (§7), which reads no card."
- **L10549-10551** (§6 "Unengraved sets", closing checklist): "each heir whose card is sealed or with an executor runs `mr verify --network <net> --seeds THEIR_OWN_SEED --seat-lines THEIR_KIT_SEAT_LINES` at their kit, …"
- Prose only, no placeholder: L7706 "`mr verify --seat-lines`".

The definition, **L13043 and L13051-13060** (§7): "`mr verify --network <net> --seat-lines <lines> --seeds …` … `<lines>` is a file, or the text itself when no file of that name exists (a file is read up to 1 MiB …); `verify` reads only the lines that begin "seat key:", ignores every other line, so the whole kit notes may be given".
- So **either a file name or the line text** is expected.
- Line form, L7656-7659: "seat key: seat @<i> (letter <L>): origin path m/…, xpub <xpub>". The hot form is "seat key: seat @<h> (hot child <len>/<i> of seed <P>, letter <C>): …".
- The text holds spaces, `(`, `)` and `'` (in `m/270028'/1'/0'`). Pasted bare, `(` is a bash syntax error and `'` opens a quote.

The placeholder rule, **L11248-11273** (§7 "Input and output"):
- "**A printed command's placeholders are words in capitals** … A printed `--seeds` placeholder is also double-quoted … since a seed's words replace it and a shell splits them unquoted; this spec's command texts that show a bare `--seeds` placeholder for seed words are printed so …"
- "a device-record placeholder is double-quoted too (`"THEIR_DEVICE_RECORD"`), since a record's path can carry a `'` …"
- "The kit-plate placeholders `THEIR_KIT_PLATES` and `THEIR_KIT_MK1_PLATES` stay bare".

### (2) Build

- `fde4412:crates/mr-codec/src/guard.rs:2589`: `` --seeds \"THEIR_OWN_SEED\" --seat-lines THEIR_KIT_SEAT_LINES` at their kit{} ``
- `fde4412:crates/mr-codec/src/seating.rs:3974`: `` "`mr verify --network {} --seeds \"THEIR_OWN_SEED\" --seat-lines THEIR_KIT_SEAT_LINES`" ``
- Tests pin the bare form: `tests/m13a_create_close.rs:60`, `tests/pr31_heir_cards.rs:820,833,898`.

### (3) Proposed spec change

(a) In the three command texts (L7300, L7665, L10551), write `--seat-lines "THEIR_KIT_SEAT_LINES"`. That follows the existing style of writing `THEIR_DEVICE_RECORD` quoted in the spec text. Alternatively, leave them and rely on the rule sentence below, as is done for `--seeds`.

(b) In §7's placeholder rule, after the device-record sentence ("… (*default*, PR 40 build question).") and before "The kit-plate placeholders …", insert:

> A printed `--seat-lines` placeholder is double-quoted too (`--seat-lines "THEIR_KIT_SEAT_LINES"`), since the seat-key lines that replace it hold spaces, `(` and a `'` in each origin path, which unquoted end the command or open a shell quote; a file name in its place reads the same quoted, and pasted lines keep their line breaks inside the quotes (*default*, journeys r5 R5-4(a)).

### (4) Risks

- `verify` reads only lines that **begin** "seat key:" (L13058-13060). A user who pastes several seat-key lines joined onto one line inside the quotes gets the first line refused, as "not a seat-key line" (L13061-13063), or loses lines.
- A file is the safer route. Optionally make the printed note say so: "THEIR_KIT_SEAT_LINES being a file of the kit's notes, or their seat-key lines, one per line".
- Lockstep updates:
  - the build: `guard.rs:2589`, `seating.rs:3974` and the four test pins;
  - the manual `45-mr.md`;
  - the doc comment at `seatkey.rs:10`.

---

## C. R5-8(c): keep vs retire the (0, 0) md1 after `upgrade`

### (1) Spec text now

- **Re-mint note, upgrade form, L12170-12182** (§7 kit notes): "on an `upgrade` run, "to re-mint this card if it is lost (`mr upgrade` is deterministic: …): the card does not record its inputs, so keep with this kit the (0, 0) md1 card printed with it, the horizon in years (`--horizon`), the key of every cold seat that md1 does not key … a witness of the wallet when the md1 leaves any seat unkeyed … and these: …" (*default*, journeys r4 R4-2: a card `upgrade` issues with the md1's explicit paths, §3, cannot be rebuilt by `create` …)".
- **Where the re-mint lines go, L12156-12158**: "(the re-mint lines only: printed, in this order, on a sheet inside the bag of a sealed heir kit, and left out of an executor-mode heir's kit, whose executor's kit carries them, §5c *Heir card modes*)". See also L7602-7608, the bag holds "a sheet with the kit's re-mint lines", and L12372-12376.
- **§6 "Upgrade and old md1 copies", L10505-10528**:
  > `upgrade` output lists what to replace: every copy of the md1 card, with heirs, executors and other locations, and says to replace them with the `mr1` card **before** the first deposit to any member other than (0, 0) … Retire the md1 only after `mr verify` passes. For an heir whose card is sealed or with an executor, the md1 copy and any mk1 plate loose in that heir's kit leave the heir's hands at once, into the creator's keeping until the md1 is retired (and the mk1 plates into the bag or the executor's kit), since they show member (0, 0) … "heir <name>'s card is sealed: take the md1 copy and any mk1 plate loose in that heir's kit into your keeping at once, the md1 until it is retired and the mk1 plates into the bag, since they show member (0, 0), where every pre-upgrade deposit sits", or for an executor-mode heir "… the md1 until it is retired and the mk1 plates into executor <helper>'s kit, …"
- Changelog summary L3448: "an heir's md1 copy leaves a sealed or executor-mode heir at `upgrade`".

### (2) Build

- `fde4412:crates/mr-codec/kits.rs:681` (`REMINT_UPGRADE_KEYS`): "… so keep with this kit the (0, 0) md1 card printed with it, …"
  - In a sealed heir's kit this lands on the bag sheet, so the sheet tells the creator to keep the md1 in the bag.
- `fde4412:crates/mr-codec/src/guard.rs:2505-2517` (`upgrade_md1_lines`): "replace every copy of the md1 card, with heirs, executors and other locations, with this mr1 card …", "retire the md1 only after `mr verify` passes".
- `fde4412:crates/mr-cli/src/create.rs:2566` and `:2570`: the per-heir "take the md1 copy … into your keeping at once, the md1 until it is retired …".

### Which is right

Both, read as different jobs. The spec does not say which job each md1 has.

- The re-mint note is right that an `upgrade` card can be re-minted **only** from that md1.
  - `create` cannot rebuild it, because the explicit paths stay off the path convention (L12182-12184, R4-2).
  - The card itself is the thing lost, so `member --as md1` cannot supply it.
  - Retiring every copy destroys the only re-mint input.
- §6 is right that an md1 held **as a backup**, where no mr1 card is beside it, must go. An heir holding only it finds member (0, 0) and nothing else (L10505-10507).
  - At a sealed or executor-mode heir it must not be loose, because it shows member (0, 0) (L10513-10517).
- Keeping the md1 inside a sealed bag, or in the executor's kit, beside the card adds no exposure. The card in the same place shows more.
- In open, creator, co-signer and helper kits the card is loose anyway.

### (3) Proposed reconciliation

The md1 kept is a **re-mint input**. It sits where that kit's re-mint lines sit, marked as such. Every other copy is retired.

(a) §6 "Upgrade and old md1 copies", replace "Retire the md1 only after `mr verify` passes." (L10512) with:

> Retire the md1 only after `mr verify` passes: from then on no copy is kept as a backup of the wallet, and each kit keeps only the (0, 0) md1 card `upgrade` printed, as the re-mint input its re-mint lines name (§7 kit notes), where those lines are (beside the card in a kit with a loose card, in the bag of a sealed heir's kit, in the executor's kit for an executor-mode heir), marked "(0, 0) md1 of set <id>: a re-mint input for the mr1 card, not a backup of this set on its own"; every other copy is destroyed or so marked (*default*, journeys r5 R5-8(c)).

(b) In the two per-heir print texts (L10519-10527), replace "the md1 until it is retired" with:
- sealed: "the md1 into the bag beside the re-mint sheet, as its re-mint input";
- executor: "the md1 into executor <helper>'s kit beside its re-mint lines, as its re-mint input".

The rest is unchanged: "take … into your keeping at once", the mk1 plates, "since they show member (0, 0) …".

(c) Re-mint note L12172-12173: optionally make "keep with this kit the (0, 0) md1 card printed with it" read "… printed with it (the re-mint input; not a backup of this set on its own)".

(d) The `upgrade_md1_lines` print, "replace every copy of the md1 card …": add "; keep the (0, 0) md1 only beside each kit's re-mint lines, marked as a re-mint input".

### (4) Risks

- **The printed (0, 0) md1 is not always the old md1.** When `upgrade` added fingerprints, the printed md1 carries a Fingerprints TLV (L12646-12651). It is then a different engraving from the user's old md1.
  - The re-mint note names "the (0, 0) md1 card printed with it". A user who keeps only the old engraving may not re-mint the same card.
  - The marking text should name the printed one. Optionally `upgrade` can say when the printed md1 differs from the given one, in the same way it reports that P differs from the input bits (L12617-12618).
- **Simpler alternative:** keep the md1 only in the **creator's** kit, since §5c makes re-mints the creator's (L7692-7702), and drop it from the other kits' re-mint keep clause.
  - That breaks the R4-2 design that every kit can re-mint from its own note. I do not recommend it without an owner ruling.
- Changelog L3448 stays true, since the loose copy still leaves the heir's hands.

---

## D. R5-8(a): put the preset name and `--heir-card` in the re-mint note

### (1) Spec text now

- **L12159-12169** (create form): "to re-mint this card if it is lost (`mr create` is deterministic …): the card does not record its inputs, so keep with this kit the template or its preset name (`--template-preset`), the horizon in years (`--horizon`), the key of every cold seat … and these: …"
- **L12185-12206**, "the rest being the inputs the kit knows":
  - the epoch axis flags; the slot table (`--preset classic` by name, else the `--slots` rows up to 300 characters, …);
  - "the roles (`--role`, every role of the run); the seat map (`--seat-map`); the `--own-wallet` slots; on a `create` run the seats' rounds (`--round`); `--no-fingerprints`; the bundle; the hot child; the consent flags … and `--heir-holds-hot-path` …; `--check-all-epochs` …; and "`--sibling` …"" (*default*, E53 M-t, …; "the roles, seat map, preset name, consent flags and sibling flag, journeys r4 R4-2 and its review r121 M6: without them a re-mint from the note is refused or differs").
- The "preset name" in that rationale is the **slot** preset (`--preset classic`). The **template** preset is only "keep … the template or its preset name". The run knows it, but the note does not print it.
- **L7602-7608** (§5c sealed bag): "a sheet with the kit's re-mint lines (§7: they name the template and every seat's key), … the mk1 plates and re-mint lines go in too, since with every xpub a preset and its default delta are easy to guess". The note does **not** name the template today. It says to keep it.
- `--heir-card` (synopsis L11480, L12530) is not in the "these" list.

### (2) Build

- `fde4412:crates/mr-codec/src/kits.rs:621-650` (`RemintInputs`): `slot_preset`, `roles`, `seat_map`, `rounds`, `consents`, `check_all_epochs`. There is no template preset and no heir-card modes.
- `fde4412:crates/mr-codec/src/kits.rs:676` (`REMINT_CREATE_KEYS`): "keep with this kit the template or its preset name (`--template-preset`)".
- `fde4412:crates/mr-codec/src/kits.rs:2169-2283` (`remint_note`) lists the slot preset, rows, roles, seat map, own-wallet, rounds, `--no-fingerprints`, bundle, hot child, consents, `--check-all-epochs` and sibling. It has no `--template-preset NAME` and no `--heir-card`.

### (3) Proposed spec change

(a) Keys clause, L12161-12163. Replace "keep with this kit the template or its preset name (`--template-preset`), the horizon …" with:

> keep with this kit the template (`<template>`, when the run took no preset), the horizon …

(b) In "the rest being the inputs the kit knows" (L12185ff), before "the epoch axis flags", add:

> the template preset by name (`--template-preset NAME`) when the run took one, else the template as given when it is at most 300 characters, else "the template as it was given to `create`";

Optionally drop the template from the keep clause when it is printed.

(c) After "the roles (`--role`, every role of the run)", add:

> the heir card modes (`--heir-card`, each value the run was given; an heir role not named is sealed), which change no card byte but change every heir's kit;

Add ", heir card modes and template preset" to the rationale parenthesis (L12204).

(d) §5c L7604 now reads "(§7: they name the template and every seat's key)". Make it "(§7: they name the template or its preset and say which key fills every seat)", which is what the note does.

### (4) Risks

- Printing the template, or its preset, in every kit's notes is no new exposure. In open, creator, co-signer and helper kits the card is loose.
  - In a sealed kit the note goes onto the in-bag sheet (L12156-12157).
  - An executor-mode heir's kit carries no re-mint lines.
  - L7606-7608's reason for bagging the sheet ("a preset and its default delta are easy to guess") therefore becomes literally true.
- `--heir-card` values carry role names only, which are already public in the note's `--role` list.
- R5-8(b), the positional seed-tied consents, is outside this item. It interacts with the note: a keys-only re-mint with `--accept-12-word 2` is refused.

---

## E. R5-12: executor mode gaps

### (1) Spec text now

- **§6 "Unengraved sets", L10530-10604**, and §7 **"The closing checklist", L12445-12460**, whose first part is "§6 "Unengraved sets"' lines but the set id …".
  - Lines exist for the creator, for "each co-signer, and each heir whose card is open", and for "each heir whose card is sealed or with an executor" (`--seat-lines`, L10549-10558).
  - There are also the extra-plate read-backs and the digest line: "check each kit's card with `mr verify MR1_CARD --network <net> --digest DIGEST` (a sealed heir's card by the creator before sealing its bag …)" (L10589-10598).
  - **No line runs `mr verify … --keys` on an executor's (helper's) mk1 plates.**
  - The sealed bag's plates are covered: "seal each heir's bag only after your own run above passes with that bag's mk1 plates in `--keys`" (L10552-10553).
- **§5c executor mode, L7631-7642**:
  - the heir's note: "the card and the plates that find this set's funds are with executor <helper>: your seeds find and spend this set's funds only with that kit, or with the card of another kit and, unless the card carries every seat's xpub, its plates";
  - the executor's kit notes: "executor for heir <name>, whose kit holds seeds and no card: their recovery starts with this kit".
- **Bag label, L7610-7616**: "… once open, run `mr verify MR1_CARD --network <net> --digest DIGEST` first".
- None of these names `mr export`.
- The precedent for a keys-only kit check is §4's move step (2) (L12425-12427): "`mr verify MR1_CARD --network <net> --keys THEIR_KIT_PLATES` at each kit". `THEIR_KIT_PLATES` stays bare (L11271-11276).

### (2) Build

- `fde4412:crates/mr-codec/src/guard.rs:2570-2597`: the closing lines. There is no executor-plates line.
- `fde4412:crates/mr-codec/src/kits.rs:1996`: the heir note. `:2006`: "executor for heir {}, whose kit holds seeds and no card: their recovery starts with this kit".
- `fde4412:crates/mr-codec/src/kits.rs:2117`: the bag label, ending "… run `mr verify {} --network {} --digest {}` first".

### (3) Proposed spec change

(a) In §6 "Unengraved sets", after the seat-lines quote and its parenthesis (after "`mr-spec-pr31-build-defaults` (4)),", L10558), insert:

> when the run has an executor-mode heir, "each executor runs `mr verify MR1_CARD --network <net> --keys THEIR_KIT_PLATES` at their kit before taking it: its mk1 plates are the only ones its executor-mode heirs will have" (*default*, journeys r5 R5-12(a): a sealed bag's plates are read back before sealing, above, and an executor's are its heirs' only route),

The closing checklist takes §6's lines in order, so §7 L12445ff needs no change.

(b) In §5c *Heir card modes*:
- Executor bullet (L7640-7642): the executor's line becomes "executor for heir <name>, whose kit holds seeds and no card: their recovery starts with this kit: `mr verify MR1_CARD --network <net> --digest DIGEST`, then `mr export MR1_CARD --network <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_PLATES --height HEIGHT --time TIME` with the heir's seeds and this kit's plates".
- The heir's note (L7632-7636) gains "; with that kit, recovery is `mr export` (§7) on its card, with your seeds and its plates".
- Bag label (L7615-7616): "… once open, run `mr verify MR1_CARD --network <net> --digest DIGEST` first, then `mr export MR1_CARD --network <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES --height HEIGHT --time TIME` to find this set's funds".
- Mark these (*default*, journeys r5 R5-12(b)).
- A single §5c sentence would also do: "Each sealed or executor-mode heir's bag label or note names `mr export` (§7) as the step after `verify --digest`."

### (4) Risks

- `verify --keys` with no seeds warns "seeds not confirmed against any key", so it passes with a warning. The move step already relies on that behaviour.
- The printed `export` line depends on R5-1's build fix: the executor-mode spend line must carry the heir's `--seeds`.
- Plain `helper` kits, those not acting as executor, also hold every seat's plate and are never read back. Consider "each helper" in place of "each executor", which is a wider change.
- `export`'s tip flags: `HEIGHT`/`TIME` follow `cheap_hot_wallet_scan_command`'s form (`handout.rs:727-733`). R5-6(b) objects to placeholders for values the run knows, but at recovery the tip is the heir's to supply, so capitals are right here.

---

## F. ms1 restore note: `ms decode --language <language>`

### (1) Spec text now

- **L12349-12351** (§7 kit notes, the ms1 restore note, verbatim in every kit with an ms1 plate): "read in the BIP-39 English list unless this kit's notes give a language for this plate's letter (then decode with `ms decode --language <language>`)."
- The rule at **L11248-11251** says "A printed command's placeholders are words in capitals … never `<…>`".
- The exception at **L11303-11306** covers "a value `mr` fills in itself, such as <net>".
- This note is a fixed text. `mr` fills nothing in it, so `<language>` is a real placeholder and breaks the rule.

### Other `<language>` in printed commands

- These are **compliant**, because `mr` fills the value, so the exception applies:
  - L4138-4142, the kit note "give the plate of letter <L> as `--seeds PLATE --seed-language N=<language> --accept-seed-language N`", where "<language> the seed's language" is filled;
  - L4150, L4170, L4174, the recovery hints `--seed-language <n>=<language>`, with n and language filled.
  - Build check: `fde4412:crates/mr-codec/src/seeds.rs:1477`, `:1504`, and `member.rs:603,610` all fill the token.
- The capitals precedent already exists: L7043-7044 "`--seed-language <n>=LANGUAGE` … LANGUAGE in capitals", and L11290 "`--seed-language N=LANGUAGE`". In the build these are `error.rs:134,147,162`.
- Synopses (`--seed-language <n>=<lang>`, L11482 and others) are exempt (L11303).
- **Only the ms1 note is non-compliant.**

### (2) Build

`fde4412:crates/mr-codec/src/kits.rs:40` (`MS1_RESTORE_NOTE`): "… (then decode with `ms decode --language <language>`). …"

### (3) Proposed spec change

At L12351, replace with:

> (then decode with `ms decode --language LANGUAGE`, LANGUAGE the language those notes give)

### (4) Risks

- I could not confirm `ms decode`'s flag spelling, or that it takes the same language tokens `mr` prints (`japanese`, `chinese-simplified`, …).
  - `bg002h/mnemonic-secret` is not reachable from this session.
  - The text is spec-verbatim and was reviewed at r143 against mnemonic-secret `8fef227` (L12333-12335), so the flag is presumably right.
- The token set is worth a check during the fold.

---

## G. An `open`-mode heir holding the hot child gets no warning

### (1) Spec text now

- **L7620-7631** (§5c *Heir card modes*, sealed bullet): "The bag hides the set's members only: an heir whose role lists `hot` … holds the child's own ms1 plate outside the bag, and with it can watch and spend the cheap hot wallet …, so for such an heir in sealed or executor mode `create` and `upgrade` warn "heir <name>'s kit holds hot child <len>/<i>: it can watch and spend the cheap hot wallet without opening the bag" (*default*, r109 I-3), and for an executor-mode heir, who has no bag, the same words without " without opening the bag" (*default*, the PR 31 build's review N-2)". The fix list's "L7522".
- **L3449-3450** (changelog summary): "an heir listing `hot` is warned that the kit can watch and spend the cheap hot wallet". This has no mode qualifier. The fix list's "L3449".
- Every heir whose role keeps `hot`, in **every** mode, already gets a **kit note**: "this kit's hot child spends … and the cheap hot wallet today", or on a `--hot-child`-only card "this kit's hot child spends the cheap hot wallet today" (L7465-7518).
- With `--heir-holds-hot-path` it also gets "hands the hot path to heir <name>" (L7561-7564).

### (2) Build

`fde4412:crates/mr-codec/src/kits.rs:1449-1465` warns only when `card.card_mode(r).filter(CardMode::closed)`. J6 observed it absent for an open heir (`H_open__heir_holds_hot_path_.err`).

### (3) Proposed spec change

Recommended: warn in every mode. The fact is about funds, not just privacy: the heir can spend the cheap hot wallet today. In open mode it reaches stderr only through the `--heir-holds-hot-path` print, and only when that flag admits the role. Replace "so for such an heir in sealed or executor mode `create` and `upgrade` warn" with:

> so for such an heir `create` and `upgrade` warn "heir <name>'s kit holds hot child <len>/<i>: it can watch and spend the cheap hot wallet" in every card mode, a sealed heir's warning adding " without opening the bag" (*default*, r109 I-3; executor form, the PR 31 build's review N-2; open mode, journeys r5 J6)

Alternative: keep sealed and executor only, and add a sentence after it:

> An open heir gets no such warning: its card is loose, so the bag's privacy question does not arise, and its kit note (above) says what the hot child spends.

In that case L3449 should be read as summary shorthand, since it is a changelog entry and should not be rewritten.

### (4) Risk

The recommended option adds one stderr line to open-heir runs. Tests pinning open-mode stderr will need updating.

---

## H. `--compromised` on a card with no hot child prints "deadline: its hot path's opening"

### (1) Spec text now

- **L9127-9128** (§5c, history inputs): "or, for a card given with `--compromised`, "set <id> is compromised: move every funded member by §7a (deadline: its hot path's opening)"".
- **L11806-11809** (§7 `create` siblings): the same text, "(r29 N-1, r30 M-5)".
- **L9091-9093**: "A `--compromised` card whose child entry names another parent, or that has none (the lost child fills only a cold seat there, §7a), changes nothing in the search." The flag is accepted on such cards.
- **§7a "Hot device lost or stolen", L14763-14820** gives three cases:
  - a cheap-wallet-only card, whose child entry names X but where X fills no seat, "keeps its members, which X cannot spend; only steps (2) and (3) apply to it" (L14772-14774);
  - on a card where X fills a cold seat, "X alone opens no path, so there is no race: move its funds soon, by a path that does not need X, to a destination below, and by its deadlines at the latest" (L14814-14817);
  - the hot-seat case, which races.
- The build's added clause ", or now when that path is open already" and its cheap-wallet tail are **not in the spec**. L3958-3961: "journeys r4 R4-18's compromised line is not yet in the spec, left for a later fold".

### (2) Build

`fde4412:crates/mr-cli/src/create/sibling.rs:1155-1181`: `"{set}{id} is compromised: move every funded member by §7a (deadline: its hot path's opening, or now when that path is open already){cheap}"`. The tail is "; the thief can drain the cheap hot wallet {w} at once: see what it holds with `…`, and sweep it first (§7a step (2))", added only when the card has a child entry. The head is unconditional.

### (3) Proposed spec change

Fold R4-18's line and split it by what the card holds. Replace the quoted text at L9127-9128, and refer to it from L11806-11809 ("… the compromised line, §5c"):

> "set <id> is compromised: move every funded member by §7a (deadline: its hot path's opening, or now when that path is open already)" on a card whose hot seat the child fills; on a card whose child entry fills no seat (a cheap-wallet-only card), "set <id>'s hot child is compromised: its members stay yours, which the child cannot spend; sweep its cheap hot wallet (§7a steps (2) and (3))"; and on a card with no child entry (the lost child can fill only a cold seat there, §7a), "set <id> is compromised: move every funded member by §7a soon, by a path that does not need the lost child, by its deadlines at the latest (it has no hot path, so no race)"; the first two followed, when the card has a child entry, by "; the thief can drain the cheap hot wallet <entry> at once: see what it holds with `mr export MR1_CARD --network NETWORK --seeds "SEED_<L>" --height HEIGHT --time TIME --next 0:<entry>`, and sweep it first (§7a step (2))" (*default*, journeys r4 R4-18 and r5 J6)

### (4) Risks

- The command in the tail is R5-6(a)'s. It fails for a passphrase-protected parent and should become the `--child` route (`--seeds CHILD --child 1=C/24/0`) once R5-6 is ruled. Fold both together.
- R5-6(b) also asks for known values and a "MR1_CARD is the compromised card" gloss.
- `mr` can tell the three cases from the card: a hot seat in the child entry, a child entry without a seat, and no child entry.
- A card whose child entry names **another** parent (L9091) is a fourth case. Its seats hold no child of this device's line, unless a cold seat does by letter only. It should read like the no-child-entry form.
- This has not been checked against `address --compromised`'s own texts (L2322 changelog). Make sure no wording there conflicts.
