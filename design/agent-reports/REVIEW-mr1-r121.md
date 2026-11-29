# REVIEW-mr1-r121 — journeys round 4 spec items

Scope: `git diff 413a4d93..220caa09 -- design/SPEC_refugium_mr1.md` (commit 220caa09, "Spec: fold journeys round 4 spec items (draft)"). Sources checked: `/mnt/project-files/journeys/FIXLIST-r4.md` "Spec items"; reports-r4 J3 M1, J5 M1 and its L4863 row, J6 N3, J7 (the `00000000` note), J1 M-e. Build checked at `origin/claude/project-thread-o0042a` (`crates/mr-cli/src/create/policy.rs`, `create/uprun.rs`, `crates/mr-codec/src/handout.rs`, `kits.rs`). Line numbers are those of the spec at 220caa09.

Counts: 0 / 4 / 9 / 7

## Critical

None.

## Important

### I1. J5: §5's new clause and the status entry say different things, and neither matches J5's run

- **Where:** L5753-5763 (§5), against L3549-3550 and L3559-3560 (status).
- **Quoted text:** §5: "…and §6's deadline guardrail on those rows, a hand-out test; none runs at epoch 0 unless it is that epoch". Status: "J5: `upgrade` no longer runs the deadline guardrail at epoch 0 on rows of slot 1 and up (§5)". Build impact (5): "`upgrade` skips the deadline guardrail at epoch 0 for slot ≥ 1 rows".
- **Why it is wrong:**
  - §5 is conditional: the guardrail still runs when epoch 0 is the first receivable epoch. The status entry and Build impact (5) are unconditional. A builder following the status entry builds something §5 forbids.
  - J5's refusal came from the first-receivable-epoch check. The text was "slot 1, epoch 0: deadline: height 254,464 (reached)". The build prints that label from `policy.rs:161`, `format!("slot {s}, epoch {first}: …")`, so `first` was 0. That also follows from the numbers: the (0, 0) deadline is 330000 and the base tip is 267300, so with a 30-day lead epoch 0 is receivable. `create` runs the same test, at the same epoch, on every row (`policy.rs:161`). So the J5 run would still refuse under §5's wording, and the change fixes nothing for J5. Under the status entry's wording, `upgrade` would mint a card that `create` refuses. That breaks the rule that `upgrade`'s flags "work exactly as in `create`" (L11587-11597).
  - J5's refusal is correct on its merits. A `keep shift:-1` member at the first receivable epoch has an `after()` that has already passed. Handing it out lets the heir path spend at once. At epoch 0 the build did not run the guardrail on slot ≥ 1 rows anyway (`deadline_verdict` is called only at `first`, plus the (0, 0) print in `uprun.rs:538`). So the "epoch 0 that is not the first receivable epoch" case the clause targets never caused a refusal.
- **Fix:** Pick one reading and use it in §5, the status entry and Build impact (5). The recommended reading: when epoch 0 is the first receivable epoch, the deadline guardrail runs on every row, as in `create`, and J5's refusal stands (`--accept-deadline` overrides it, as in `create`). When epoch 0 is not the first receivable epoch, no slot-≥1 test runs there, which is already the build's behaviour. Reword the status entry to "J5 reviewed: the refusal is the first-receivable-epoch deadline test, as in `create`; §5 now names the deadline guardrail among the tests not run at a non-receivable epoch 0". Drop Build impact (5), or reduce it to "a test that pins the conditional".

### I2. §5's carve-out now implies that slot 0's deadline guardrail refuses at `upgrade`'s epoch 0, which contradicts §6

- **Where:** L5752-5760, against §6 L9574-9582 and §5c L6689-6694.
- **Quoted text:** "every check that §5a and §6 run at the first receivable epoch also runs at epoch 0, except … and §6's deadline guardrail on those rows [slot 1 and up]". §6: "when any (0, 0) deadline is before the tip or less than `--min-lead` after it … `upgrade` says plainly … It still issues the card."
- **Why it is wrong:** By naming the deadline guardrail as excepted only for rows of slot ≥ 1, the text now says outright that it runs at (0, 0) as at the first receivable epoch, which means a refusal without `--accept-deadline`. That refuses the main use case (operator, 2026-09-27: upgrading a wallet whose locks have passed). The build only prints the (0, 0) deadlines (`uprun.rs` `deadline_lines`, non-refusing). §5c's heir test, which "at epoch 0 only warns", is also missing from the exceptions. The underlying sentence predates this diff, but the new carve-out makes the wrong reading explicit, and §5 is the place that brief asked to be checked.
- **Fix:** Add: "and at (0, 0) the deadline guardrail and §5c's heir test only print and warn: (0, 0)'s deadlines and the sweep (§6), and the heir's warning (§5c); they never refuse".

### I3. Setting the hot child aside can give an owner the heir's shape and route them out of the card

- **Where:** L12210-12220 (§7 `member`), L13700-13707 (§7a destination), together with §5c L8866-8873.
- **Quoted text:** "the given seeds, the hot child set aside, are in a minimal signing set of no path that is open today … and in one of some later path". §7a: "on a run with the heir's shape, 'an address of a wallet of your own, never this card's: … sweep with no change out of the card'".
- **Why it is wrong:** §5c admits a card whose owner-cold paths are "**all locked**" (L8866-8873; only the softer warning is printed). Example: a hot path `pk(@hot)` open now, the owner's cold seed C only on `and_v(v:pk(@C),older(4320))`, and an heir on a later `after()`. The owner runs `member --for-spend` with seed C and the hot child to migrate.
  - Before this change, the hot seat counted, the run signed an open path, and DESTINATION read "the address `mr address` gave".
  - Now the hot child is set aside. C signs only a later path, so the run has the heir's shape. The owner is told "never this card's" and to sweep out of the card, and gets the "if you are an heir" line.
  - From seeds alone, this run cannot be told apart from R4-14's hot-path heir (an heir seed on a later path, plus the hot child). The rule turns one misroute into its mirror image. J3 M1 offered the safe fallback, "a run whose seeds include the hot seat should get `SweepTo::Unknown`, which names both destinations".
- **Fix:** When the hot child is among the given seeds and setting it aside changes the verdict, treat the run as one "that cannot be told". It then gets §7a's two-destination text ("the address `mr address` gave, or, if you are an heir spending after the owner, …") and the heir line. Apply the rule unchanged otherwise. Update Build impact (2), which currently says "`heir_shape` drops the hot seat", and add a test vector with a locked owner-cold path.

### I4. Status entry and Build impact (5) promise a behaviour that §5 does not specify

- **Where:** L3549-3550, L3559-3560.
- **Why it is wrong:** This is the build-facing side of I1, listed on its own because the status entry is what the build thread implements from. As written, Build impact (5) changes `policy.rs` for slot ≥ 1 rows at `first == 0`, the only case where the build runs the test at epoch 0. That is exactly the case §5 keeps. The result would be a silent divergence between `create` and `upgrade` on the same template, row and tip.
- **Fix:** As in I1. Also add a test: the J5 card (`keep shift:-1`, own-wallet, `--open-slot`) at tip 267300 still refuses with "slot 1, epoch 0: deadline … already past", identically under `create` and `upgrade`.

## Minor

### M1. The J7 print does not say how to mint the seat's plate; plates already minted from the record now fail

- **Where:** L4080-4088.
- **Quoted text:** "the card then declares that seed's master fingerprint … and `create` and `upgrade` print 'seat @i: the record's fingerprint 00000000 is replaced by seed <n>'s <fp>'".
- **Why it is wrong:** The template-id stub excludes the Fingerprints TLV (L4146-4150), so the stub check is unaffected. Seating is affected. An mk1 plate the holder already minted from the device record carries `00000000`. On a card that declares `<fp>`, that plate's fingerprint is one "no seat at its path declares", so it is refused in `verify`, `member` and `address` and disputed in the recovery verbs (L5452-5460, §4 step (1) L5348-5352). The sibling warning for a non-`00000000` replacement already carries the remedy: "mint the seat's mk1 plate with `--origin-fingerprint <fp>`, never from the record" (L5444-5451). The new print does not.
- **Fix:** End the print with "; mint the seat's mk1 plate from the `mk encode` line printed here (`--origin-fingerprint <fp>`), never from the record".

### M2. The J7 rule leaves out the plate case, the md1-declared case and the hot seat

- **Where:** L4080-4088, against L11735-11742 (`upgrade` *Keys*) and L12075 (the (0, 0) check).
- **Why it is wrong:**
  - The rule names "a record" only. A seat given by a plate that carries `00000000`, with its seed given, is not covered, and the print's text ("the record's fingerprint") would not fit it.
  - In `upgrade`, *Keys* says the slot declares "the md1's declared fingerprint, else … the seat's key's or seed's". So an md1 that declares `00000000` should keep it. Replacing it would change the payload and the policy id, against the (0, 0) check. The new text says "`create` and `upgrade` print" without this limit.
  - A hot-seat record carrying `00000000` is filled by the hot child, not by "a given seed".
- **Fix:** Say "a record or plate whose origin fingerprint is `00000000`". In `upgrade`, the replacement applies only where the card adds the Fingerprints TLV (the md1 declares nothing for the seat), and an md1-declared `00000000` is kept as declared. For the hot seat, the hot child's master fingerprint replaces it, or say explicitly that the rule does not apply there.

### M3. §9 Q38 now misdescribes `create`

- **Where:** L14500-14508.
- **Quoted text:** "`create` carries it on the card and warns".
- **Why it is wrong:** After J7 that holds only when no given seed fills the seat. The owner ruling ("only warn, never refuse") is not affected and must stay as it is.
- **Fix:** Add a parenthetical after the description, outside the ruling: "(unless a given seed fills the seat: then its fingerprint is declared, with a print, §2, journeys r4 J7)".

### M4. The mainnet hand-out refusal leaves the printed destinations that point at `mr address --network main` as dead ends

- **Where:** L10196-10208. Related: §7a's DESTINATION "the address `mr address` gave" (L13702-13703), the migrate-on-spend advice of `member --for-spend` (L12200), and the commands §7 says every printed `mr` command carries (`--network main`, L10213-10218).
- **Why it is wrong:**
  - The refusal keeps `member --for-spend` and `export` working "so coins already there stay recoverable". But the `--for-spend` run's step (3) and its migrate-on-spend advice still send the owner to `mr address … --network main` for the destination, and that command now refuses. The coins can leave only to a wallet outside the card, and nothing says so.
  - The reason in the refusal ("a later release with the registered number derives other addresses") is false for a card without the path convention (explicit paths, from `upgrade`), whose addresses do not depend on Pr. That case arises only when a test-network card is read as mainnet, but the text is still wrong there.
- **Fix:**
  - On a mainnet `--for-spend` run while Pr is provisional, DESTINATION and the migrate-on-spend line read "an address of a wallet of your own outside this card: this release hands out no mainnet address of it (§7, §9 Q35)".
  - Word the refusal's reason as "a mainnet hand-out of a path-convention card …", or keep the refusal for every card and give a reason that holds for both kinds.

### M5. The re-mint note picks its variant by the verb that ran, but `create` can rebuild some `upgrade` cards

- **Where:** L11279-11288.
- **Quoted text:** "on an `upgrade` run, '… `mr create` cannot rebuild it, since it takes keys only at the path convention'".
- **Why it is wrong:** By L4635-4637, "`upgrade` of such an md1 [paths in the convention's form] writes the flag and the rounds instead". That card is a path-convention card, and `create` can rebuild it. The rationale cited ("`upgrade` keeps the md1's own paths, §3, so only `upgrade` gives this set id") holds only for cards with the flag clear. Elsewhere the kit notes already choose by the flag: "on a card `upgrade` issues with explicit paths, no path-convention flag" (L11316-11318).
- **Fix:** Choose the `upgrade` variant when the card has no path-convention flag. Or keep it on every `upgrade` run and drop "`mr create` cannot rebuild it, since …", which is not always true.

### M6. The re-mint list still leaves out mint-time consents, against its own rationale

- **Where:** L11289-11302.
- **Quoted text:** "the roles, seat map, preset name and sibling flag, journeys r4 R4-2: without them a re-mint from the note is refused".
- **Why it is wrong:** The same is true of the consents `create`/`upgrade` require on the same inputs: `--heir-holds-hot-path`, `--hot-cold-seed`, `--same-seed`, `--far-slot`, `--small-delta`, `--accept-set-end`, `--accept-anchor`, `--accept-12-word`, `--accept-typed-letter`, and `--open-slot` at mint. `--open-slot` also sets the card's open-consent bit, so omitting it changes the card digest. None of these is in the list, and only the per-row hand-out consents appear elsewhere (L11240-11247).
- **Fix:** Add "the consent flags the run was given (`--far-slot`, …)", listed by the kit, as the other inputs are.

### M7. J7 together with R4-2: a re-mint from the note can give another card

- **Where:** L11276-11278 and L4080-4088.
- **Why it is wrong:** The note says "keep … the key of every seat (`--keys`; a seed never supplies a cold seat's key)". After J7, a seat's declared fingerprint can come from a given seed rather than from the key. A re-mint that follows the note, with the `00000000` record and no seed, declares `00000000`. The set id is the same (L5004-5012 excludes keys and fingerprints), but the Fingerprints TLV and the card digest differ, and `verify --seeds` again cannot match that seat. The note's "the same inputs give the same card" then fails.
- **Fix:** When a seat's fingerprint came from a seed, the note says "for seat @i keep its kit mk1 plate (it carries <fp>), or give seed <L> as well". More simply, the note can say "the key of every seat as its kit mk1 plate".

### M8. The passphrase texts are inconsistent where `create` knows the answer

- **Where:** L6617-6620 (hot child label) against L11027-11031; also §7a L13790.
- **Why it is wrong:** The hot child's label is printed by `create`, which knows whether `--passphrase` was given for the parent. Yet it says "with its passphrase, if any". The cheap-wallet note in the same run says "(given here with no passphrase)". With a forgotten passphrase (J6 N3) the label points the restorer at the passphrased parent, which derives another child. §7a's compromised recipe still says "re-derived from seed <parent> with its passphrase". The bundle checklist (L4449) is printed from the card, which does not know, so "if any" is right there.
- **Fix:** Apply the kit note's conditional to the label: "with its passphrase" when one was given, "with no passphrase (as given to `create`)" otherwise. Make §7a say "with the passphrase it was given at `create`, if any".

### M9. The exit-code item is settled in the status entry although the fix list marks it an owner call

- **Where:** L3552-3553.
- **Quoted text:** "The manual's exit table is the manual's to fix: §7 *Input and output* already makes a refused value exit 1".
- **Why it is wrong:** FIXLIST-r4 L238 reads "Code or manual? Owner call." §7 *Input and output* (L10358-10377) puts "an error the argument parser finds" in exit 2, and whether `--preset nne` or a role typo is a parser error depends on the build. The reading is reasonable, but it is an agent's decision, recorded as settled.
- **Fix:** Mark it "*default*, offered to the owner", as R4-21 is, or leave it open.

## Nits

### N1. `member` does not know about `--heir-holds-hot-path`
L12215-12216: "An heir holding the hot path under `--heir-holds-hot-path` so keeps the shape". That flag is a `create`/`upgrade` flag, and `member` neither takes nor reads it. Say "An heir whose kit holds the hot child (a role listing `hot`, admitted by `create`'s `--heir-holds-hot-path`) so keeps the shape".

### N2. Overgeneral claim about who spends the current epoch
L12217-12219: "which the owner's cold seed and the hot device spend at once". That holds for J3's card. In general only the hot path is sure to be open, and on the owner-heir hot preset there is no owner cold key. Say "which the hot path, that is any holder of the hot child, spends at once".

### N3. Unclear substitution parentheticals in the re-mint list
L11292 and L11299: "(`upgrade` on an `upgrade` run)" reads as a stray fragment. Say "('`create`' reading '`upgrade`' on an `upgrade` run)". The one-slot clause also sits after the sibling item, though it belongs with the slot table. Move it there.

### N4. The sibling item omits `--sibling-keys`
L11297-11298: "`--sibling` with the cards on these paths". A keyless sibling md1 needs `--sibling-keys` as well (J5 step 5). Say "`--sibling` (with `--sibling-keys` for a keyless md1)".

### N5. Awkward checklist wording
L4449-4450: "of seed A with its passphrase, if any, with no passphrase of its own" puts two passphrase clauses side by side. Say "of seed A (with seed A's passphrase, if any; the child has none of its own)".

### N6. Seat numbering and gating of the J7 print
L4085: the J7 print names "seat @i" without the "(typed @j)" form other prints use (§4), and does not repeat the warning's gate "On a card with the Fingerprints TLV". Add both. A `--no-fingerprints` card declares nothing, so it gets no print.

### N7. "given here" reads oddly in a kit note
L11028-11029: "(given here with no passphrase)". A kit note is read long after the run. Say "(with no passphrase, as it was given to `create`)".
