# Fold plan B: journeys round 8 spec items, the 499' tail, the open scan

Read-only plan for the next fold of `design/SPEC_refugium_mr1.md`.

Sources:

- Spec snapshot: `origin/claude/spec-thread-4-vlz8ap` at `b3aa5810`
  (`scratchpad/spec_snapshot.md`, 22,102 lines). Every "L" below is a
  snapshot line.
- Build: `origin/claude/project-thread-o0042a` at `5a05b450`. The build
  was extracted to `scratchpad/build/` and `scratchpad/bsrc/`, and `mr`
  was built there (dev profile) for the R8-11 probe. Errata E56 and E57
  come from that branch.
- FIXLIST-r8 (journeys build `041d90d`) and FIXLIST-r7. The fix lists'
  "L" numbers point at older spec texts. Each is re-located here.
- External tools (item 5):
  - mk-cli 0.12.1, from crates.io (`scratchpad/dl-mk-cli-0.12.1/`).
  - md-codec 0.34.0, the version mk-cli 0.12.1's Cargo.lock pins
    (`dl-md-codec-0.34.0/`).
  - mk-codec 0.4.2, mk-cli's (`dl-mk-codec-0.4.2/`). mr pins mk-codec
    0.5.0, read from the cargo registry.
  - **md-cli 0.20.3 is not on crates.io.** The newest published md-cli
    is 0.13.0, and the 0.20.3 download returned AccessDenied. It was
    read instead from the local clone `/home/claude/descriptor-mnemonic`
    at its release commit `1bc2331` ("release: md-codec 0.48.3, md-cli
    0.20.3"), read-only, through `git show`.

Conventions in the proposed texts:

- Lines are 74 characters or fewer.
- Printed placeholders are in capitals. Spec-variable parts keep the
  spec's `<…>` form.
- *default* marks a choice this fold makes, pending the owner.

---

## 0. Summary

| Item | Where (snapshot) | Kind | Build | Owner? |
|---|---|---|---|---|
| R8-1 plate lead | §4 L9363-9405 | qualify lead | not yet | no |
| R8-2 seat checks in heir recipes | §5c L11240-11259, L11356-11390, L11430-11439, L12352-12357; §7 L20604-20621 | add | not yet | no |
| R8-4 wallet-half clauses | §5c L12640-12648; §7 L19160-19170 | add | not yet | no |
| **R8-5** full match ties a seed seat | §7 L15895-15898, L18362-18372, L19171-19176; §5c L12571-12580 | **choice: yes** | not yet | no (Q31 kept) |
| R8-6 extra plate's seat check | §5c L11586-11591 | add | not yet | **yes (E57 choice 1)** |
| R8-7 `--against` by the run's keys | §7 L18466-18505 | add | not yet | no |
| **R8-11** epochs past slot 0's E_0 | §6 L14696ff, L14808ff, L14842-14906; §5 L9615-9634 | **choice: virtual slot 0** | not yet (bug reproduced) | no |
| R8-12 `md descriptor` partial | §4 L9466-9483 | replace | not yet | no |
| R8-13 `--from-md1` on a keyed md1 | §5c L11296-11301, L11336-11341; §2 L7493-7495 | replace | not yet | no |
| R8-19 mk1 count | §3 L8389-8393 | add | not yet | no |
| R8-7's neighbour (E57 item 1) | §7 L18493-18495 | drop clause | as built | no |
| J4 §5 checklist line | §6 L15333-15337 | amend | not yet | no |
| J6 §4 (a) "has no heir path" | §7 L16961-16969 | amend | not yet | no |
| J6 §4 (b) parent by a cold seat | §5c L13374-13392 | add | not yet | no |
| J1 r7 N-4 one refusal | §5c L12571-12590 | add | not yet | no |
| J1 r7 N-5 re-mint letters | §7 L17384-17388 | add | not yet | no |
| J6 r7 N1 "(no passphrase)" | §7 L18824-18826 | amend | not yet | no |
| J6 r7 N2 parentage lead | §7 L18752-18758 | add | not yet | no |
| J6 r7 N3 other-network path | §5c L13936-13941 | add | not yet | no |
| 499' tail | §4 L9148-9152 | add | **as built** | no |
| Open scan uncapped | §6 L14857-14867; §7 L18834-18837 | record ruling | **as built** | ruled |

R8-6 is the one item that needs Brian. Every placement of its value
touches E57 owner choice 1 (section 3, R8-6).

---

## 1. Settled in the snapshot vs still open

FIXLIST-r8 lists these items under "still open with the spec thread".
Each was checked against the snapshot.

**Settled.** All of these come from the round-7 fold "Journeys round 7:
the other spec items", status L6759-6994:

- **J2 N3 / J7 N-3** (the bag sheet's `<…>` record form): fold item
  (3).
  - The sheet now prints `"@<j>=[<fp>/<path>]XPUB"` with <j>, <fp> and
    <path> filled in, and `00000000` where the line gives none
    (L17289-17293, L17327-17344).
  - R8-26 (code) is the build half. Its "J its line's typed number" and
    "00000000" points are already spec text there (<j> "as the run
    binds it (typed for `create`)", L17320-17322).
  - Build: not yet (`kits.rs` `REMINT_SHEET_KEYS` L781).
- **J7 §4, the bag step's "`mk encode` from each seed's xpub derived
  there"**: fold item (4)(a), L11286-11296.
  - Build: not yet. The R8-11 probe run on `o0042a` still prints the
    old text.
- **J7 §4, L15253-15256 "@j has no key … exported from that seat's
  signer"**: fold item (4)(b), now L16519ff.
- **J5 r7 N1** (`--min-lead` beyond the scan): fold item (6). §7
  `current` and §7a L20703.
- **J4 r7 N2** ("or leave the value out"): fold item (5). Kept, with
  its reason, at L12659-12666 and L15844.
- **J3, the three stderr network lines**: fold item (9)(a),
  L15992-16004.
- **J3, `GIVEN_SEED_1` vs `SEED_1`**: fold item (9)(b), L19871-19873
  and L20873.

**Not settled** (proposed in section 4):

- **J1 r7 N-4**: the two-round refusal on a `--no-fingerprints` card.
  E57's Nits table lists it as a spec-thread item.
- **J1 r7 N-5**: the no-fingerprints re-mint note omits how the letters
  were confirmed. Also an E57 spec-thread item.
- **J6 r7 N1** ("with its passphrase" for a parent given without one).
  - E57's Nits re-check r1 N2 asks the spec thread to take it first,
    since it is the one "no change" Nit whose text states something
    false.
  - R8-14 (code) is its sibling and is taken with it.
- **J6 r7 N2**: the parentage refusal names no passphrase cause.
- **J6 r7 N3**: the other network's `--hot-key` path.

---

## 2. The two choices left to the spec thread

### R8-5: does a full match tie a seed-filled seat with no value of its own?

**Recommendation: yes.** A value whose two halves both match confirms
every seat that a given seed (or that seed's hot child) fills and
nothing else confirms. Plate- and record-filled seats keep their own
value rule.

**Reasons, from the spec's own model:**

1. **The text the run prints is false today.**
   - §7 L19171 says "A single wallet half that matches proves every
     seat's key equal to those of the run that printed the value".
   - J4 shows the values do test seat @1's key. bob2 is refused at the
     wallet half (R8-4 repro 1).
   - Yet `address` says "nothing on this card checks its seed".
2. **r234 M-1 does not cover this case.**
   - M-1 is about a key half that matches because a forger ground it.
     The forger picks the key at the seat, plus a second seat's key, at
     2^64 per half (L19177-19190).
   - A seed's key at its own seat is not chosen by whoever printed the
     value. It is fixed by the user's seed and passphrase.
   - A wrong seed or passphrase gives a key unrelated to the value. It
     matches the wallet half at chance, 1 in 2^64. The 32-bit
     fingerprint, which already confirms seeds, is far weaker.
   - So the M-1 caution and the L19171 sentence agree once the scope is
     stated: adversarially chosen keys need their own value, and
     seed-derived keys do not.
3. **r200 M-3, the source of "does not confirm the seed" (L15897), did
   not rest on security.**
   - The review itself wrote: "A holder's matching value proves the
     seed's key, but the status says Q31 stays. Say so explicitly." It
     recorded the then-status quo, before R7-2 made values cover every
     seat.
   - So reversing it changes a *default*, not an owner ruling.
4. **Q31 is kept.**
   - The owner's Q31 (§9 L21685, "the default stays as written")
     rules that an unconfirmed seed is refused by default. It does not
     fix the list of confirmers.
   - That list already grew under the ruling: a device record (r19 I2),
     the Pubkeys TLV (r33 I-1). A run with no value, or with a value
     that does not match in full, is refused as today.
5. **No new exposure.**
   - The passphrase test that a value gives beside a seed exists since
     R7-2. §1a L7347-7360 and §5c L12446-12451 already accept it under
     the kit exception.
   - The new verdict uses that information. It reveals nothing more.
6. **It also settles J1 r7 N-4 for every run given its kit's values**
   (section 4). The values then tie the plates and confirm the seeds in
   one run.

**Owner needed?** No. Funds safety is unchanged or better: the change
adds a check at least as strong as a fingerprint. Q31 stands. The
reversed text is r200 M-3's *default*.

**Proposed text.**

(a) §7 `--seat-check`, L15895-15898. Replace "at a seat a given seed
fills with the same, it changes nothing and does not confirm the seed
(Q31's refusal and `--accept-unconfirmed-seeds` stand, *default*,
review r200 M-3)" with:

```
at a seat a given seed fills with the same, it confirms that seed's
seats as below; and a value that matches in both halves, whatever
seat it names, confirms each seat a given seed or its hot child
fills that nothing else confirms: its wallet half hashes that
seat's key, which a wrong seed or passphrase changes, and no one who
printed the value chose that key (*default*, journeys r8 R8-5,
reversing review r200 M-3, which recorded Q31's status before
journeys r7 R7-2 made every value cover every seat's key; Q31's
refusal and `--accept-unconfirmed-seeds` stand for a run with no
such value)
```

(b) §7 `member` comparison rules, L19171-19176. After "so the values of
one run are not independent checks;", insert:

```
a value matching in full therefore confirms each seat a given seed
or its hot child fills (§7 `--seat-check`), since a seed's key is
not one a forger chooses, while a key a plate or record brings is,
so each untied seat still takes its own value,
```

The sentence continues "which ties that seat and, by its key half, names
it when its key differs (…)", unchanged.

(c) §7 `verify`, L18362-18365. Add a confirmer, so that it reads "by
the card's fingerprint, by the card's Pubkeys TLV …, by a plate for
that seat or by a device record for it", then:

```
, or by a `--seat-check` value that matches in full (§7
`--seat-check`)
```

(d) §5c L12571-12580 and §7 `member`/`address` L18909-18912: the same
confirmer added to "every seed-supplied seat confirmed". The report line
for such a seat:

```
seat @<i>: confirmed by seed <n>, whose key `--seat-check` value
<p>'s wallet half covers
```

The unconfirmed-seed refusal (as built, `error.rs:1499`, not spec-pinned)
gains:

```
, or give the `--seat-check` values your kit notes give for set <id>
```

**Build: not yet built.**

- `crates/mr-codec/src/seating.rs` `value_check` (L1715-1760) returns
  the values matched in full. `apply_seat_checks` then marks the seed and
  child fillers it covers as confirmed.
- `crates/mr-cli/src/verify.rs:712-743` (`unconfirmed_seed_seats`) and
  `crates/mr-cli/src/seat.rs:906` follow from that.
- `crates/mr-codec/src/error.rs:1499` adds the tail.
- Tests:
  - J4's cNF run: bob's seed, the plates and bob's kit values. `verify`
    passes and `address` hands out.
  - The same run with bob2: still refused at the wallet half.
  - No value given: still refused (Q31).
  - A value matching only its key half confirms nothing.
  - The `m10a`-era row "a matching value at an unconfirmed seed's seat
    (Q31 still refusing)" (status L5148) is re-pinned. Its run gave the
    seat's own value, so it now confirms.

### R8-11: the slot-0 comparisons at epochs past slot 0's last valid epoch E_0

**What is built.** Every test that compares a member with slot 0 calls
`ev.member_paths(e, 0)?` at the member's epoch e:

- `reorder_at`, `guard.rs:1500`;
- `lockup_window`, `:1909`;
- `far_delays`, `:2090`;
- `open_test`, `:3560`;
- `early_lines`, `:3616`.

`swept_epochs` (`guard.rs:952`) sweeps to E_s, capped only by
`sweep_cap`. `open_somewhere` (`guard.rs:1425-1461`) sweeps 0 … E_s,
uncapped. So whenever a row outlives slot 0 (E_s > E_0), member (e, 0)
for e in E_0+1 … E_s is invalid (§5: no script) and the `?` turns that
into the verdict.

**Reproduced on `o0042a`** (`scratchpad/r811/`). Three records, seat map
C,C,J, rows `keep keep off`.

1. **Height card**, the J2 shape (`after(1000000)`/`after(1100000)`,
   Δ 65,536):
   - The default `create` mints. Its slot table prints `open: not
     decided (member (7613, 0) is invalid …)` for slot 1. The uncapped
     open scan already reaches the bug, with no flag.
   - `--check-all-epochs` exits 1, "member (7613, 0) is invalid".
2. **Time card** (`after(1900000000)`/`after(1950000000)`,
   `--delta-seconds 31536000`):
   - The default `create` exits 1: "mr: member (7, 0) is invalid: a
     lock is outside its kind's range, so it has no script (spec §5)".
   - On a time-only card the cap never binds (§6 L14900-14903), so a
     plain `create` is refused, with no remedy, for any row that drops
     or moves the latest time lock.
   - Those epochs are real: about 2033-2038 for a yearly Δ, not
     centuries out.
   - **Reach is wider than FIXLIST-r8 says.** It is not only
     `--check-all-epochs` and far hand-outs.

**Options:**

- (a) **Skip** the slot-0 comparisons past E_0. This was FIXLIST's first
  choice.
- (b) Compare with slot 0 **at E_0**. FIXLIST's second choice.
- (c) Compare with slot 0's **paths at e as the template's rule writes
  them**, each lock kept at its value, in range or not.

**Recommendation: (c), "slot 0's reference paths".**

1. §6 says "no epoch is handed out untested" (L14869-14873). (a) breaks
   that for every epoch past E_0:
   - those epochs could be handed out with no open, reorder or lock-up
     test;
   - on a time card they are near-term epochs, so this is a funds-facing
     gap. A row that opens early there would go out without
     `--open-slot`.
2. (b) compares locks one or more Δ apart, so a row's own shift reads as
   a delay or an inversion that is not there.
   - It refuses wrongly (far lock, reorder).
   - It can also hide an early opening: slot 0's deadline at E_0 is
     earlier than the member's at e, so a member path that opens too
     early looks late. That misses a refusal, which (c) cannot.
3. (c) asks exactly what each test means: "relative to what the template
   gives at this epoch".
   - Slot 0 has no member there only because some lock left its kind's
     range. The tests read lock values and opening times, never scripts,
     so they need no script.
   - An out-of-range lock is one that no deposit reaches before the
     kind's range ends. It can only make a slot-0 path later. Each
     test's direction then holds as at every earlier epoch: the open
     test errs toward finding the member early, and the reorder test
     still uses slot 0's fixed order.
   - The verdicts at e > E_0 continue those at e ≤ E_0. In the J2 shape
     every comparison is the same as at E_0.
4. Slot 0 stays the reference. That is the owner's Q22 ruling ("Slot 0
   is the creator's own wallet … stays the reference", L14572-14575).
   Q15's per-member validity is untouched: member (e, 0) stays invalid
   and is never handed out.

**Owner needed?** No.

- Funds safety rises. Today the tests either crash the run or, under
  (a), would be skipped.
- No ruling changes: Q15, Q22, and "Two horizons" with its cap. The
  owner's 12:57 UTC open-scan ruling (item 3) is honoured: the open scan
  still covers 0 … E_s and now decides each epoch instead of erroring.

**Proposed text.** §6 "Opening times", after the sentence ending "an
absolute lock at its value." (L14371-14372), a new sentence:

```
Slot 0's paths at epoch e are the template's at e, every lock set by
§5's rule, in its kind's range or not: past slot 0's last valid
epoch E_0 slot 0 has no member (§5), but a row may outlive it (a
removal or an earlier shift of slot 0's latest lock), and its
members there are compared with these paths, an out-of-range lock
opening at its value, which no deposit reaches; so the open,
reorder, far-lock and lock-up window tests, the open scan of §7
`decode` and §3's consent-bit warning run at every epoch to E_s,
and a slot-0 member's invalidity is never their verdict (*default*,
journeys r8 R8-11: the build stopped with "member (E, 0) is invalid"
on any row outliving slot 0, at `create` on a time-only card, whose
sweep the cap never stops; skipping those epochs would hand them
out untested, and comparing with slot 0 at E_0 would set locks a
whole Δ apart against each other)
```

Also add to §5 L9630-9634, after "hand-out verbs refuse it.":

```
A row may outlive slot 0 (E_s > E_0): its members past E_0 are
valid and handed out, and §6 compares them with slot 0's paths as
the template writes them there.
```

**Build: not yet built.**

- An `Evaluator` method giving slot 0's paths at e without the
  per-member range check, for example
  `ev.reference_paths(e)`. Lock values come from the same §5a
  evaluation, with no clamp: slot 0 never clamps.
- It is used at `guard.rs:1500`, `:1909`, `:2090`, `:3560` and
  `:3616`, in place of `ev.member_paths(e, 0)?`. `handout_range` takes
  it as `sp`.
- Tests:
  - J2's `repro8.sh N2`: `--check-all-epochs` mints. Its 16-unit
    `rbR.txt` shows row 31's real reorder refusal.
  - The time card above mints at default, and its slot table says
    `open: no`.
  - `address --epoch 7613 --slot 1 --beyond-horizon` hands out.
  - `address --epoch 7613 --slot 0` is still refused as invalid.
  - A row that shifts slot 0's latest lock earlier outlives slot 0 and
    gets the same open, reorder and lock-up verdict past E_0 as at E_0.

---

## 3. Journeys round 8 spec items (FIXLIST-r8 "Spec items")

### R8-1: `create`'s plate lead, qualified (Important)

**Where.** §4 L9363-9405: the bind hint, E56's numbering lead, and the
sentence deferring "the plates case" to FOLLOWUPS
`mr-r7-spec-thread-items` (L9397-9405).

**Proposed text.** Replace L9397-9405, from "when every such key is an
mk1 plate," to "(review r240 M-7)", with:

```
When every such key is an mk1 plate, the lead reads instead "these
keys are mk1 plates at the paths of their typed numbers, but the
path convention numbers seats in the stored numbering, by first
appearance in the template (<map>; `mr units` prints it): if each
holder minted their plate at their own typed number's path, re-mint
each at its stored seat's path, as below; if they are the kit plates
`mr` printed, each kit line reading "kit mk1 plate for seat @<i>
(typed @<j>)", bind each by the typed number its line names; a
rebind moves each plate's holder into the branch of the seat it is
bound to (`mr units` labels each key in both numberings, stored and
typed); ", and each key's line ends "; if it is `mr`'s kit plate,
bind it `@<j′>=`", one plate reading in the singular as the record
lead does (*default*, journeys r8 R8-1, replacing journeys r7
R7-18's unqualified lead: a kit plate bound by its stored number and
a plate a holder minted at their typed number's path are the same
input, a plate at the path of the number it is bound to, and the
stub, the template-and-path policy id, is the same for both; a
re-mint at the stored seat's path is right in either case, while a
rebind of holder-minted plates swaps the holders' branches, R6-2's
class; the re-mint leads, as the export leads for records)
```

The FOLLOWUPS entry `mr-r7-spec-thread-items` then drops "R7-18 (the
all-plates typed-numbering lead …)".

Optional addition (*default*, not required): "when a given seed derives
a plate's key, that plate's line names the seed's typed seat, and the
rebind is printed only where it puts the plate there". FIXLIST's "better
still" is out of the minimum fix.

**Build: not yet built.**

- `crates/mr-cli/src/create.rs:1273-1293` (the `typed_path_plates`
  branch) gets the qualified lead and per-key tail.
- `crates/mr-cli/tests/jf7_items.rs:121` is re-pinned.
- New row: J2's `repro8.sh N1`, holder-minted plates
  (`tp_0..tp_4`). The lead offers the re-mint first.
- Manual L2564 changes in lockstep.

### R8-2: seat checks in the heir's recovery lines

**Where:**

- §5c bag label: L11240-11259. Its passphrase clause, "or the mk1 plate
  of it in a helper's, a co-signer's or another kit …", is at
  L11252-11256.
- Executor-mode heir's note: L11356-11371. The executor's own lines:
  L11379-11390.
- Open kit's note: L11430-11439.
- The untied report line: L12352-12357.
- The kit-note value line: L12434-12437.
- §7 `export`'s scan-finds-nothing list: L20604-20621.

**Proposed text.**

(a) In the bag label, open note, executor-mode note and executor's
lines, the `mr export` command gains, before `--height`:

```
THEIR_KIT_SEAT_CHECKS
```

The label's gloss adds:

```
THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments on the sheet in
this bag, each with its flag, as the sheet prints it
```

The open kit has "this kit's notes give" in place of "on the sheet in
this bag".

For the executor-mode heir and the executor, the placeholder is
`EXECUTOR_KIT_SEAT_CHECKS`, glossed:

```
the `--seat-check` arguments executor <helper>'s kit notes give for
set <id>, each with its flag
```

The executor-mode heir's kit carries no values (L12432), and the
executor's kit carries one for every untied-possible seat.

The label's `verify --digest` step is unchanged (*default*): `export`
given the values refuses a foreign plate at once (J3's second run), so
one step suffices.

(b) The passphrase clause, L11254-11256: after "or the mk1 plate of it
in a helper's, a co-signer's or another kit that holds one", insert:

```
, with that kit's `--seat-check` value for the seat,
```

(c) The untied report line, L12354-12357. In place of "(nothing on this
card ties this key to this wallet: compare this seat check with the seat
holder's before any deposit)", use:

```
(nothing on this card ties this key to this wallet: give the
`--seat-check` value your kit notes or bag sheet give for set <id>,
seat @<i>, or compare this seat check with the seat holder's before
any deposit)
```

(d) §7 `export` list, L20612 ("among them: …"), add a cause:

```
a plate of another wallet among `--keys`, which a scan of its
descriptors finds nothing for: give the `--seat-check` values your
kit notes or bag sheet give, which refuse such a plate
```

*default* reasons: years after the owner's death there is no holder to
compare with and no deposit to come (J3 F1). The sheet and kit values
are the only check an heir holds, and the recipes never named them.

`THEIR_KIT_SEAT_CHECKS` and `EXECUTOR_KIT_SEAT_CHECKS` are new printed
placeholders. They join the R7-11 placeholder list (`guard` placeholder
test; see R8-27).

**Build: not yet built.**

- `crates/mr-codec/src/kits.rs:2651-2652` (bag label), `:2311-2312`
  (open note), `:2292-2295` (executor-heir line), `:2322` (executor's
  note).
- `crates/mr-codec/src/seating.rs:1391-1395` (untied line).
- `crates/mr-codec/src/export.rs:634-646` (no-funds list).
- Tests: J3's `wrong.plate0` run with the printed label's values (exit
  1 at the key half), and `grep -c -- --seat-check` on each recipe line.
  Manual in lockstep.

### R8-4: the `--seat-check` refusals use what the run knows

**Where.** §5c key-half text L12622-12637; wallet-half text
L12640-12648; §7 `member` "Comparing two values" L19160-19170.

**Proposed text.**

(a) The key half. Its "or the value is another seat's or another
card's" gains:

```
 (or this card's on another network)
```

Then, when value <p> equals another seat's seat check in this run, the
text is instead:

```
seat @<i>: `--seat-check` value <p> is seat @<j>'s seat check, not
seat @<i>'s: give it as `@<j>=`
```

This is *default*: a match in both halves is that seat's value, 1 in
2^128 by chance. Note on the network clause: testnet and mainnet cards
of one content share a set id (§3) and differ in every key.

(b) The wallet half. After "or the value was made for another wallet of
this template", insert:

```
, or it was copied wrong
```

When every given value's key half matched, the text adds, before
"; compare each seat's value":

```
; no value given here covers seat @<j> (<what>): a wrong seed or
passphrase there, or another key there than the one the value was
made with, would also do this
```

Here <what> is "seed <n>", "plate <k>", "record <k>" or "the card's
xpub". The plural is "seats @<j> and @<k> (…)", the list as §1a's.

The text still names nothing as wrong. It lists causes, as review r234
M-1 requires. *default* reasons (J4 M1): bob's own seat, the likeliest
cause, and dave's forged @3 were never named; and the J8 typo case got
no "copied wrong".

(c) §7 L19168-19170 ("the key half equal and the wallet half different:
…"): add ", or a value copied wrong" to the causes.

**Build: not yet built.**

- `crates/mr-codec/src/seating.rs:1715-1760` (`value_check`; key half
  :1753, wallet half :1758).
- Tests: J4 repro 1 (seat @1 named), repro 2 (seat @3 named), J8 N5's
  one-digit typo ("copied wrong"), and J1's value given under `@1`
  (names seat @0).

### R8-6: the extra plate's seat check (needs Brian)

**Where.** §5c extra-plate label, L11586-11591.

**The conflict.** FIXLIST-r8 says E57 owner choice 1 ("no seat-check
value beside the seed it tests") still holds if the value goes on the
label, since the label is stored away from seed <L>. **That holds for
seed <L> only.**

- The extra plate of @j sits with seed <M>'s ms1 plate.
- Every value's wallet half hashes every seat's key (§7 `member`).
- So the value on the label, with seed <M> and the plate's own xpub,
  tests seed <M>'s passphrase offline whenever the seats of <M> and @j
  are every seat of the card. That is the owner-heir shape with two
  seeds, the commonest family set.
- The other placement, values on the creator's "if an ms1 plate is
  lost" line, puts each seat's value in a kit holding that seat's seed.
  That breaks choice 1 literally.

**Options for Brian:**

- (A) **The label**, recommended. `extra plate, set <id>, seat @j, seed
  <L>, sc:<x>: keep away from seed <L>`. It adds §1a's kit-exception
  note to the placement line where seed <M>'s place holds every other
  seat's key:

  ```
  this plate's seat check, with seed <M>, tests seed <M>'s
  passphrase offline: use a strong passphrase
  ```

  The test is the same one the card's fingerprint already gives on a
  card with fingerprints. On a `--no-fingerprints` card it is new.
- (B) **The creator's kit line**: `give the extra plate of every seat
  its seed fills to --keys, with --seat-check <id>:@j=sc:<x>`. Under
  §1a's existing exception for the creator's kit, which holds every
  seed beside the card.
- (C) **No value.** The refusals stop sending the user to values that
  do not exist (`seat.rs:788`, `verify.rs:829-833`). They name only the
  checklist comparison, which a lost seed makes impossible. The seat
  then stays only filled, so this does not solve J7 F1.

Whichever is chosen, the refusals stop saying the notes "predate seat
checks" on a set made with no kit values.

**Build: not yet built.**

- `crates/mr-codec/src/kits.rs:1143-1149` (`ExtraPlate::label`),
  `:1152-1163` (`placement`), `:925` (`seat_checks`).
- `crates/mr-cli/src/seat.rs:788`, `crates/mr-cli/src/verify.rs:829-833`.
- Test: J7's creator-only `cardm` with seed C lost. `address
  --seat-check` with the label's value hands out.

### R8-7: `verify --against` compares the keys the run seated

**Where.** §7 `verify` L18466-18505: the refusal "cannot be compared …"
at L18466-18470, and the fingerprint-only line at L18493-18505.

**Proposed text.** Insert before "When no seat has a fingerprint or an
xpub on both sides" (L18482):

```
Where the md1 card carries an xpub at a seat and this card none, a
key the run seats there (a seed's, a plate's or a record's) is
compared with it, chain code and key alone, as a seat check reads
them (§7 `member`): a difference is refused, "member (0, 0) does not
match the md1 card at seat @<i>: the key this run seats there is
not the md1 card's xpub", and a match counts as compared by xpub;
only a seat the run holds no key for is compared by fingerprint
alone, or, with no fingerprint, refused as above (*default*,
journeys r8 R8-7: a forged upgrade's card is byte-identical to the
true one, and its forged plates passed "by fingerprint only" while
the run held every seat's key; on a `--no-fingerprints` card the
owner's own seed and keyed md1 were refused as not comparable)
```

**Also in this paragraph** (E57 whole-round r1 spec-thread item 1, as
built). L18493-18495 "When no seat was compared by xpub, and a seat
where one side carries an xpub was compared by fingerprint alone"
becomes:

```
When a seat where one side carries an xpub was compared by
fingerprint alone, whatever other seats were compared by xpub
```

**Build: not yet built.**

- `crates/mr-cli/src/verify.rs:381` (`check_against` takes the run's
  seating), `:214`, `:522`, `:612`, the texts at `:351-354`.
- Tests: J8 `repro_new.py N1` (N1a refused naming seats @0 … @3; N1b
  passes compared by xpub). The xpub serialization differs only in
  parent fingerprint and depth (J8's `!` cells), so the comparison
  reads chain code and key.
- This is consistent with the PR 50 ruling: `upgrade` still trusts
  given keys, and `verify` now checks them.

### R8-12: `member --as md1`'s `md descriptor` command

**Verified** against md-cli 0.20.3, source at `1bc2331`:

- `crates/md-cli/src/main.rs`, `Descriptor`: `--key` has
  `requires = "template"` and `conflicts_with_all = ["phrases",
  "from_mk1", "from_mk1_file", "seats"]`.
- `--seat` "never fills a missing-card gap".
- `crates/md-cli/src/seat/complete.rs:86-89`: "this card set does not
  seat. Completeness is total: every slot must be filled and every
  supplied card must be seated."
- So a command seating only the plate-filled seats is refused as
  printed, exactly as J1 M-1 saw.

**Where.** §4 L9466-9483, from "A seat filled by a seed or a record has
no plate to carry" to "prints no command."

**Proposed text.** In place of that sentence:

```
md seats only mk1 plates and every seat or none (md-cli 0.20.3:
"Completeness is total"; `--seat` never fills a gap, and `--key` is
refused beside md1 strings), so the command is printed only when a
plate given in the run fills every seat; when a seed, a hot child or
a record fills one, no command is printed, and a note on stderr says
"no `md descriptor` command: md seats only mk1 plates, and seat @<i>
is filled by <seed <n> | record <k>>: give seat @<i>'s mk1 plate to
get one (`mr member --as descriptor` prints this member's
descriptor)" ("seats @<i> and @<j> are filled by …", the list as
§1a's) (*default*, journeys r8 R8-12: the partial command was
refused by md as printed; md's `--template … --key` form would print
the keys `mr` derived, no independent seating check, and is not
shown to read a member's `<c;c+1>` past (0, 0))
```

**Build: not yet built.**

- `crates/mr-cli/src/member.rs:643-711` (`md_command` returns `None`
  unless every non-keyed seat is plate-filled; `partial_md_note` gets
  the new text).
- A keyed seat (`Filler::PubkeysTlv`) is left as built, pending a row:
  `member.rs:699` skips it today.
- Tests: J1 M-1's run gets no `md descriptor` line and the note.
  Manual L1206-1209 changes in lockstep.

### R8-13: the bag step's `--from-md1` clause on a keyed md1

**Verified** against mk-cli 0.12.1 (crates.io) and the md-codec 0.34.0
it pins:

- **One string per flag.** `src/cmd/encode.rs:34-36` declares
  `from_md1: Vec<String>` with no `num_args`. Each value goes to
  `derive_stub_from_md1` (`src/cmd/mod.rs:73-83`), then
  `md_codec::decode_md1_string`.
- **No chunk reassembly.** In md-codec 0.34.0, `src/decode.rs:79-82`
  unwraps one string (`codex32::unwrap_string`). That gives J5's "wire
  -format version mismatch" on a chunk.
- **Every keyed md1 is chunked.** `chunk.rs:219`
  `SINGLE_STRING_PAYLOAD_BIT_LIMIT = 64 * 5` (40 bytes), and an xpub is
  65 bytes.
- **The stub matches.** mk's stub for a keyed md1 is the
  `WalletPolicyId`, for a keyless one the template id (`mod.rs:55-70`).
  That is the stub `mr` prints (`plates.rs:917-923`), so
  `--policy-id-stub` with that stub is equivalent.
- **md decode prints no xpub.** md-cli 0.20.3's `md decode` prints the
  template and, on stderr, `[fp/path]` origins only
  (`cmd/decode.rs:148-180`).
- **md descriptor does, for a fully keyed md1.** `md descriptor` of a
  fully keyed md1 prints `[fp/path]xpub`. For a partly keyed one it
  fails with md-codec `MissingPubkey`, "missing xpub for @<i>"
  (`to_miniscript.rs:165`).
- **The privacy flag.** mk-cli 0.12.1 refuses `--privacy-preserving`
  only beside `--origin-fingerprint` (`encode.rs:67-71`). Leaving out
  both flags also mints no fingerprint (`encode.rs:85-90`).

**Where:**

- §5c bag step, L11296-11301. Its defaults are at L11336-11341, and
  FOLLOWUPS `mr-r7-spec-thread-items` carries the two R7-21 build notes.
- §2 L7493-7495: "print the (0, 0) md1 card itself, so the plates can
  be minted after the card with `--from-md1`".

**Proposed text.**

(a) L11296-11301. In place of "from the md1 with `mk encode --xpub XPUB
--origin-path "PATH" --origin-fingerprint FP --from-md1 MD1` (XPUB,
PATH and FP the seat's, as `md decode` of the md1 shows them)":

```
with `mk encode --xpub XPUB --origin-fingerprint FP --origin-path
"PATH" --policy-id-stub STUB`, STUB as above, and XPUB, FP and PATH
that seat's `[FP/PATH]XPUB` in what `md descriptor MD1 --network
<net>` prints for an md1 that keys every seat, else in what `mr
member MR1_CARD --network <net> --epoch 0 --slot 0 --as descriptor`
prints
```

`--privacy-preserving` replaces `--origin-fingerprint FP` where the
md1 declares no fingerprint for the seat, as already specified.

(b) The defaults, L11336-11341: replace the `--from-md1` reason with:

```
mk-cli 0.12.1 reads one md1 string per `--from-md1` value, with no
chunk set, and every keyed md1 is a chunk set, since an xpub alone
passes md1's 40-byte single-string payload; `md decode` prints no
xpub, `md descriptor` prints it for a fully keyed md1 and refuses a
partly keyed one, "missing xpub for @<i>" (journeys r8 R8-13)
```

The FOLLOWUPS entry's two build notes carry over to this form: PATH is
quoted, and `--privacy-preserving` is printed.

(c) §2 L7495. After "with `--from-md1`" insert:

```
 when that md1 is one string (mk-cli 0.12.1 reads no chunk set,
and every keyed md1, and many keyless ones with their explicit
origins, is chunked), else with `--policy-id-stub` and the printed
stub
```

**Build: not yet built.**

- `crates/mr-codec/src/kits.rs:2440-2448` (`bag_step` format string).
- Test: J5's `cardK` keyed upgrade. The printed `mk encode` line runs
  under mk 0.12.1 and its plate passes `mr verify`. Manual L2320
  changes in lockstep.

### R8-19: mk1 "cannot be corrected" gets a count

**Verified:**

- mk-cli 0.12.1's `mk repair` (`src/cmd/repair.rs:1-52`) wraps
  mk-codec's BCH correction, "up to t=4 per code variant". It does not
  correct a character left out or added, so the pinned "(which `mk
  repair` does not correct)" holds.
- mk-codec 0.4.2 and 0.5.0 split a chunked plate into 53-byte fragments
  (`consts.rs:39` `CHUNKED_FRAGMENT_LONG_BYTES = 53`; header 8 symbols,
  `header.rs:24`; long code with a 15-symbol checksum, `bch.rs:24-31`).
  So every string of a plate but its last has 8 + 85 + 15 = 108 symbols
  after `mk1`, 111 characters in all.
- The build's own test fixtures confirm it: 8 of the plate strings there
  are 111 characters long, and the others are last strings (80 and 108).

**Where.** §3 L8389-8393, "one beyond correction "key <k>, string <j> of
<n>: … `mk repair` corrects up to 4 substituted characters"".

**Proposed text.** After that quotation insert:

```
, to which the CLI adds, as for mr1 (§3 *Card length*), "; string
<j> has <N> characters, `mk1` included (separators not counted):
count the engraved characters and compare them" and, for <j> below
<n>, " with 111: each string of an mk1 plate but its last has 111",
else " with the plate" (*default*, journeys r8 R8-19: spec PR 58
gave mr1 and ms1 a count and left mk1 none; 111 is mk-codec's
53-byte chunk, 108 symbols after `mk1`, as `mk encode` prints every
string of a plate but its last)
```

**Build: not yet built.**

- `crates/mr-codec/src/error.rs:3390-3396` (`plate_checksum_tail`)
- `crates/mr-cli/src/common.rs:108-117` (`key_reason`, which adds the
  count, as `refused_length` at `:214` does for mr1)
- Tests: J7 F4's two runs (one left out, one cut short)

---

## 4. Other spec items and the still-open r7 Nits

### J4 §5: the closing checklist's co-signer line

**Where.** §6 L15333-15337. Build `guard.rs:2931`.

**Proposed text.** The command becomes:

```
`mr verify MR1_CARD --network <net> --seeds THEIR_OWN_SEED --keys
THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`
```

The line gains the gloss:

```
THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments their kit notes
give, each with its flag; "THEIR_DEVICE_RECORD" only where the card
declares no fingerprint other than `00000000` for a seat a
co-signer's or open heir's seed fills
```

*default* reasons:

- A declared fingerprint confirms a seed (journeys r7 R7-1), so a record
  adds no check there.
- Without the values, every plate is only filled (R7-1), and the run
  ends "passed, but …".

**Build: not yet built** (`guard.rs:2931`). Tests: the checklist on a
fingerprinted card and on a `--no-fingerprints` card.

### J6 §4 (a): "has no heir path" when an heir holds the hot child

**Where.** §7 `create` kit notes, L16961-16969. Build `kits.rs:3142`.

**Proposed text.** When some heir role lists `hot`, the note reads:

```
the cheap hot wallet <entry> is not restorable from this kit (heir
<name>'s kit holds child <len>/<i>'s ms1 plate and restores it):
keep in it only what you accept losing
```

Its "or list the hot child …" clause is dropped there, since an heir
holds it. This is *default*: the wallet has an heir path through that
heir's kit, which `--heir-holds-hot-path` puts there.

**Build: not yet built** (`kits.rs:3142`). Test: J6's
`--heir-holds-hot-path` run.

### J6 §4 (b): confirming the parent by a cold seat

**Where.** §5c *Parent confirmation for (i)*, L13374-13392.

**Proposed text.** After "each compared with the child it derives at
that index." insert:

```
For any card, a seat whose letter is the entry's parent letter and
whose xpub (from `--sibling-keys`) or declared master fingerprint
the given parent derives confirms it too, since a letter names one
seed on a card (§5c), unless that card's seats of that letter carry
two fingerprints (an `upgrade` card whose seeds share a letter)
```

This is *default*, journeys r8 J6 §4: `--hot-on` on a cheap-wallet-only
card asked the own-card question while seed G filled its seat @0 under
the declared fingerprint.

**Build: not yet built.** `crates/mr-codec/src/history.rs` (parent
confirmation; the own-card question in `crates/mr-cli/src/create/
sibling.rs`). Test: J6's `--hot-on 0c246bd9` run asks nothing.

### J1 r7 N-4: one refusal for an unconfirmed seed and an untied plate

**Where.** §5c L12571-12590 (`member` and `address` with `--seeds`).

**Proposed text.** After the untied refusal's quotation and its
defaults (L12587-12621), add:

```
When a run has both an unconfirmed seed-filled seat and an untied
seat, `member` and `address` refuse once, the untied lines first,
then the unconfirmed seed's text, both naming the `--seat-check`
values, which tie the plates and, matching in full, confirm the
seeds (§7 `--seat-check`); `--accept-unconfirmed-seeds` still lifts
only the seeds' half
```

This is *default*, journeys r7 J1 N-4: one cause, the kit values, fixes
both under R8-5. Two runs cost nothing, but they hide the one remedy.

**Build: not yet built.** `crates/mr-cli/src/seat.rs:745-775` (untied
refusal after the seed refusal) and the unconfirmed-seed raise in
`seating.rs`. Test: J1's no-fingerprints `address` with no values (one
refusal), then with the values (hands out).

### J1 r7 N-5: the no-fingerprints re-mint note's letters

**Where.** §7 kit notes, L17384-17388 (the consent flags, `--accept-
typed-letter` "each with its values").

**Proposed text.** After "each with its values" insert:

```
; on a card made with `--no-fingerprints`, also `--accept-typed-
letter @<j>` for each seat whose letter the run confirmed by a
given seed or `--word1`, glossed "(this run checked seat @<j>'s
letter against its seed; a re-mint without that seed takes it as
typed, and the digest the re-mint must give checks it again)"
```

*default* reasons:

- A re-mint from the note is refused today.
- `--word1` would put 11 bits of each seed in every kit.
- The seat map is in the card digest (§3, L8692-8697), so a wrong letter
  gives another digest.

**Build: not yet built.** `crates/mr-cli/src/create.rs:3466-3530`
(per FIXLIST-r7; re-locate at `o0042a`) and `kits.rs:685` (`remint
_note`). Test: J1's re-mint from the note on a `--no-fingerprints` card
gives the recorded digest.

### J6 r7 N1 with R8-14: the parentage pass line

**Where.** §7 `verify` parentage form, L18824-18826.

**Proposed text.** In place of "seed <L>, with its passphrase, has
master fingerprint <fp>: add this line to the creator's kit notes":

```
"seed <L>, with its passphrase, has master fingerprint <fp>: add
this line to the creator's kit notes", "seed <L> (no passphrase)"
for a parent given with none (`--hot-parent-passphrase no`), and,
when this run's warning says the fingerprint is not the one to keep
(§5c, journeys r7 R7-19), "seed <L>[ (no passphrase)] has master
fingerprint <fp>: not added to the kit notes until the warning
above is resolved"
```

This is *default*, journeys r7 J6 N1 and r8 R8-14: the line claimed a
passphrase that was not given, and told the user to keep a fingerprint
that the same run's warning says is not the one to keep.

**Build: not yet built.** `crates/mr-cli/src/verify/parentage.rs:651`
(pass line), `:368-384` (the warning sets a flag); kit-note twin
`kits.rs:2252`. Tests: J6's R8-14 repro, and a passphrase-less parent.

### J6 r7 N2 with R8-15(b): the parentage refusal's lead

**Where.** §7 `verify` parentage refusal, L18752-18758 ("hot child
<len>/<i> of seed <L> does not match this card and its record: …").

**Proposed text.** Insert before "first check seed <L> and its
passphrase as typed here":

```
when a given card's seat of letter <L> declares another master
fingerprint than seed <L> as given here, the refusal leads "seed
<L> as given here has master fingerprint <fp>, but set <id>'s seat
@<i> has letter <L> with fingerprint <fp′>: if that is seed <L>, the
passphrase typed here is wrong; type it again; "
```

This is *default*, journeys r7 J6 N2, r8 R8-15. It needs no second
derivation, which was E57's reason for no change: the seed's master
fingerprint as given is already derived, and the card's is read.

**Build: not yet built.** `crates/mr-cli/src/verify/parentage.rs:368`
(run the comparison when a passphrase was given too). Test: J6's R8-15
(b) repro.

### J6 r7 N3: a `--hot-key` record at the other network's path

**Where.** §5c (d), L13936-13941.

**Proposed text.** After "<k> is at <path>, a path the record does not
use: give the hot child's records at <paths> only", add:

```
, or, when <path> is one of <paths> with the other coin type, "…
only: <path> is this record's path on <network>: rerun with
`--network …`", as §7 `--network` names a plate's
```

This is *default*, journeys r7 J6 N3: E57 kept it at "wording gain
only". The text names the cause, as the plate's twin does
(L15988-15992).

**Build: not yet built.** `crates/mr-codec/src/hotrecord.rs:250-256`
(via `plates::other_coin_path`). Test: a testnet record on a mainnet
run.

---

## 5. The 499' pre-release tail (item 2)

**As built:**

- `crates/mr-codec/src/plates.rs:1437-1489` (`pre_release_tail`),
  appended to the set-aside line at `seating.rs:2897`, `:2913` and
  `:4436`.
- Errata E57 "Build 3 leftover Nits (B3N)" and "B3N review r1 fold"
  (M-1: only on a card every seat of which starts at 270028').
- Tests in `crates/mr-cli/tests/b3n_nits.rs`:
  - `b3n_n4_stray_pre_release_plate_with_every_seat_seeded` (:56)
  - `…_record_…` (:75)
  - `…_plate_at_no_seat_path` (:95)
  - `b3n_m1_pre_release_plate_on_a_card_at_another_purpose_has_no_tail`
    (:112)
  - `b3n_m2_…_drops_the_set_aside_line` (:128)

**Where.** §4 L9148-9152: "a key whose origin path equals no slot's is
**set aside** and printed ("plate at <path>: no seat of this card"), as
§2's stub set-aside is (r18 M3)". B3N's spec-thread item cited the
pre-snapshot L8907-8909, which is this sentence.

**Proposed text.** After "(r18 M3)" insert:

```
; on a card every seat of which is at this release's purpose
270028', a key whose path begins 499', a pre-release build's, has
that line end ": its path is a pre-release build's (purpose 499'),
and this release's path for seat @<i> is <path>: to keep a plate for
seat @<i>, re-mint it with the `mk encode` line `mr create` prints
for that seat" (for a record, "to keep a record for seat @<i>,
export the key again at that path"), seat @<i> the one seat whose
path equals the key's past its purpose, or, when not exactly one
does, ": its path is a pre-release build's (purpose 499'), and this
release's paths begin 270028'"; on a card with any seat at another
purpose (an `upgrade` card's explicit paths, 499' or BIP 84's among
them) the line is the prefix alone (*default*, as built, errata E57
"Build 3 leftover Nits (B3N)", JF5 review r1 N4: a stray 499' key
on a card every seat of which a seed fills got no word that it is a
pre-release one, since no missing seat's note names it; the
suppression, B3N review r1 M-1: on a card at another purpose no
seat's path is this release's, and the tail would suggest that its
seats belong at 270028')
```

The tail is reckoned over every seat, filled or not.

**Rule on dropped lines.** Wherever the set-aside line is dropped beside
a missing seat's own pre-release note (`member`, `address`: journeys r6
J7 N-1, E54), the tail goes with it. `verify` keeps both, by the owner's
"J7 N-1 kept in `verify`" (choice 4).

**§7 `--network`** (L15984-15992) already says a set-aside line may name
what the key is (the other network). Add a cross-reference, so a port
finds both forms:

```
(§4 gives the 499' form)
```

**Build impact:** none (as built). Note B3N review r1 N-1 is not done:
the tail is composed before seeds fill their seats, so it never says "to
fill seat @<i>".

---

## 6. The open scan stays uncapped (item 3)

**Ruling.** Brian, 2026-10-06 12:57 UTC, decision card: "Keep
uncapped".

- `guard::open_somewhere` runs the open test at every epoch 0 … E_s,
  over each epoch's whole window, with no tip, once per slot. It is
  memoised (`guard.rs:1414-1461`).
- It feeds:
  - the "open: yes/no" line of the slot table that `create` and
    `decode` print (`describe.rs:508`);
  - `export`'s slot label "(open: not for receiving)"
    (`export.rs:2790`);
  - §3's consent-bit warning (`guard.rs:1398`).

**Timings** (`perf/open-scan-cost-d38eff6.md`, 4-core box, opt-level 2,
medians of 3):

- One-slot presets: create 103-140 ms, of which the scan is 7-18%;
  decode 13-37 ms.
- 17-slot `classic`: create 237-269 ms (scan 42-50%); decode 94-117 ms
  (scan 95-96%).
- `verify`: 7-11 ms, with no scan, since only a marked row's consent
  warning runs it.
- The worst case measured: 31 rows at Δ 16,384, where create took 5.2 s
  and decode 4.9 s, almost all of it the open scan.

**Where:**

- §6 "How far `create` checks", the "Kept whole (*default*)" list,
  L14857-14867.
- §7 `decode`, L18834-18837 ("whether it is open or a lock-up (§6)").
- This fold's status entry.

**Proposed text.**

(a) §6 L14857. Change "Kept whole (*default*):" so that it reads "Kept
whole (*default*, and for the open scan the owner's ruling below):".
Then, after "…the consent-bit warning of `decode` and `verify` (§3),
wherever `create`, `upgrade` or another verb prints it, whose range is a
superset of every range `create` tests;", insert:

```
the open scan, the open test at every epoch 0 … E_s over each
epoch's whole window with no tip, as that warning runs it, behind
the "open: yes" or "open: no" of the slot table `create` and
`decode` print and `export`'s "(open: not for receiving)" (owner,
2026-10-06 12:57 UTC, "Keep uncapped": it costs at most a few
hundred milliseconds a card in the measured presets, 237 to 269 ms
of `create` with 17 slots on four cores, and about 5 s in the
heaviest table measured, 31 rows at Δ 16,384, while a capped scan
would print "open: no" for a row that opens only past the cap;
`perf/open-scan-cost-d38eff6.md`);
```

(b) §7 `decode` L18836-18837. After "whether it is open or a lock-up
(§6)" insert:

```
 ("open" by the uncapped open scan, §6 *How far `create` checks*)
```

(c) The fold's status entry gets one numbered item:

```
(N) the open scan stays uncapped (owner, 2026-10-06 12:57 UTC,
"Keep uncapped"; §6 L14857ff, §7 `decode`): no build change.
```

**Build impact:** none (as built, `guard.rs:1425-1461`, uncapped). With
R8-11 (c), the scan decides every epoch to E_s on a row that outlives
slot 0. Today it prints "open: not decided (member (E, 0) is invalid …)"
there, reproduced on the J2-shape card.

The brief's "the new §4 entry" was read as this fold's status entry
(item (c)). No §4 (*Admission*) text bears on the open scan.

---

## 7. Notes for the folder

- **The R8-11 probe's commands and output** are in
  `scratchpad/r811/` (`k.keys`, `rows.txt`, `out*.txt`, `err*.txt`). It
  used `bsrc/target/debug/mr`, built from `o0042a` `5a05b450`.
- **New printed placeholders** (`THEIR_KIT_SEAT_CHECKS`,
  `EXECUTOR_KIT_SEAT_CHECKS`) must join the R7-11 placeholder list
  (FOLLOWUPS `mr-r7-spec-thread-items`, R7-11). They also go into R8-27's
  placeholder test.
- **R8-18**, one value per `--seat-check`: the new placeholders stand
  for "each `--seat-check …` argument with its flag" to fit it.
- **The manual chapter `45-mr.md` changes in lockstep** for R8-1 (L2564),
  R8-2, R8-4, R8-5, R8-12 (L1206-1209), R8-13 (L2320) and R8-19.
