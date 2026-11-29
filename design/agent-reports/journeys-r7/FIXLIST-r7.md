# Journeys round 7 fix list (FIXLIST-r7)

Build ca8a7c4 (`master`; FIXLIST-r6 fixes, errata E56, spec PRs 50 and 55). Manual: toolkit 7c9976f (`45-mr.md`). Run on 2026-10-06, journeys J1-J8. J8, the wrong-key attacker, is new this round and runs an exhaustive matrix instead of a re-check table. Sibling tools md 0.20.3, mk 0.12.1, ms 0.14.0.

**Tally of new findings: C0 / I2 / M20 / N17.**

Round 7 confirms round 6's fixes. Every round-6 item the journeys re-ran is FIXED, CHANGED by an owner ruling, or left with a small residual that is listed below. Nothing is STILL BROKEN in `mr`.
- **Both round-6 Importants are fixed.**
  - **R6-1:** a foreign plate on a `--no-fingerprints` card is never "confirmed". `verify` ends "passed, but … only filled", and `member`/`address` refuse until the kit-note `--seat-check` value is given (J4, J8).
  - **R6-2:** the typed-numbering lead is right, and following it mints the card as written (J2).
- **J8 confirms the older wrong-key fixes across 2,274 cells:** the round-1 Critical, R5-2 and R6-1.
- **Determinism and agreement.**
  - `create` is byte-identical on rerun in every journey, and every set id equals round 6's.
  - All re-derived addresses agree across `mr`, md and independent BIP-32/85/86/341 code.
- **Repair.** `mr repair` ran 1,068 trials (J7) plus 50,150 (J8), and `mk repair` ran 64,200 (J8): none landed on another key or card. 3,600 damaged mk1 values neither passed nor were silently corrected (J7).

**Brian's ruling (2026-10-06 01:08):** if round 7 had found 0 Importants, full rounds would stop and give way to spot checks. It found 2, both in the wrong-key class, both from J8:
- **R7-1:** on a card with fingerprints but no xpubs, a plate or record carrying the card's fingerprint is "confirmed" whatever xpub it holds. `mr`'s own remedy builds such a plate, and a forged record given to `create` loses an open heir's path while every checklist run passes.
- **R7-2:** a `--seat-check` value's set-id prefix does not tell families apart. Another kit's plate plus that kit's value ties the seat. This is the residual of R6-1.

Most Minors are refusals or notes that send the user the wrong way:
- `--keys` parsing: R7-6 to R7-11;
- seating refusals: R7-12 to R7-16;
- the typed numbering: R7-17, R7-18 (R7-17 sits close to R6-2's class);
- hot records: R7-19, R7-20.

Two are regressions from round-6 fixes: R7-6 (the R5-9/R6-7 grouping) and R7-15 (R6-4).

- Reports: `/mnt/project-files/journeys/reports-r7/J1.md` … `J8.md`. Each report has a copy-paste repro for every item.
- Scratch and fixtures: `/home/claude/journeys/work/J#-r7/` in the journeys thread's container. Repro scripts:
  - J8 `repro_F1.sh`, `repro_F1b.sh`, `repro_F2F3.sh`, `repro_F4F5.sh`; matrix `matrix_final.tsv`, per-cell `logs/<cell>.{out,err,cmd}`
  - J1 `repro_r7.sh`
  - J3 `repro_new.sh` (sections N1, N2)
  - J7 `repro.sh` (output in `repro.log`)
  - J2, J4, J5, J6 `env.sh` (J4 also `loadset`)

## Re-check of round 6

| Journey | Fixed | Still broken | Changed | STILL BROKEN / CHANGED items |
|---|---|---|---|---|
| J1 | 8 | 0 | 1 | **CHANGED:** a refused `address` no longer prints the signer-screen trailer (E56). The md/mk chunk-set id warning is still there, but it is not `mr`'s (see Not mr). The report's own tally says "10 fixed or changed"; its table has 8 + 1 for `mr`. |
| J2 | 4 | 0 | 0 | none. R6-2 is fixed, with two residuals: R7-17 and R7-18. The spec L13015-13020 Jade item is the spec thread's. |
| J3 | 4 | 0 | 0 | none. R6-4 is fixed in every verb, but `export`'s stdout missing-seat line lost the note: see R7-15 (regression). The 7 older items spot-checked still hold. |
| J4 | 6 | 0 | 1 | **CHANGED (ruling):** round-5 J4 N2 now reads "to use it". R6-13 is fixed in `member`/`address`; its `--for-spend`/`export` residue is R7-12. |
| J5 | 12 | 0 | 1 | **CHANGED (ruling):** r5 N3, `--lead 9999y` now answers epoch 13 (PR 49 (7) / PR 52). The round-4 Nits group is known open and seen unchanged. |
| J6 | 11 | 0 | 1 | **CHANGED (ruling):** R6-9. E56 choice 39 and spec PR 55 item 1 keep exit 1; the manual now lists the six values under exit 1 (L45-46). R6-10 is fixed in `export --child` and the sweep gloss; its `member`/`address` residue is R7-20. |
| J7 | 9 | 0 | 1 | **CHANGED:** J7 N-3, the trailer is gone (E56 item 9). The header lines still print before the refusal; the owner ruled only on the trailer, so it is not re-flagged. R6-6 is fixed, with residuals R7-7 and R7-8. |
| J8 | 3 | 0 | 0 | History, not a re-check table. FIXED: the **round-1 Critical** (a wrong seed passed `verify` when a plate filled its seat), **R5-2** (`--against` ignored paths and fingerprints), and **R6-1** (a foreign plate "confirmed" on a `--no-fingerprints` card). The cells are listed in J8 §2a. |

- **R6-1 and R6-2, the round-6 Importants, are FIXED** (J4 and J8 for R6-1; J2 for R6-2).
- **R6-1 detail (J4):**
  - `verify` prints the foreign plate's own seat check (`sc:b62a-…` against the own `sc:ed5e-…`), says "filled by", and never "confirmed".
  - `member`, `address` and `--as policy` exit 1. `--accept-unconfirmed-seeds`, `--accept-stub-mismatch` and an `@1=` binding do not lift the refusal.
  - With the kit's values, the foreign plate is refused.
  - J4 §5 notes the tension that `verify` still says "passed, but …" (exit 0). That is spec PR 50's ruling, so it is not re-flagged.
- **The residual of R6-1** is R7-2: the seat check is keyed by a set id that families share.
- **R6-5** (re-mint note gaps) is fixed in all parts:
  - (a) horizon (J1);
  - (b) hot child (J6);
  - (c) tip (J1, J5);
  - (d) nits (J6).

  A new gap of the same class on `--no-fingerprints` cards is J1 N-5.

## J8 matrix summary

- **The matrix:** 2,274 cells, each run twice as two full matrix runs, with identical results (exit code and outcome). Every failing cell was re-run a third time from its saved `.cmd`, 182 of 182 the same. It takes 94 s on 4 CPUs.
- **Its axes:**
  - 29 card kinds: fingerprinted, `--no-fingerprints`, `00000000`, seat-mapped, same-seed, hot, keyed and partly keyed upgrades, the heir modes, mainnet, a passphrase seat, a swapped map and seat-key lines;
  - wrong inputs W1-W14, `--seat-check` SC1-SC6, `--seat-lines` SL1-SL11, hot H2-H8/J/CH*, passphrase B0-B3, and the UG/CR/AG groups;
  - every verb.

| Outcome | Cells |
|---|---|
| wrong input refused | 1,463 |
| recovery verb (`export`, `--for-spend`) went on and warned naming the seat or seed | 276 (74 carry F2 = R7-3) |
| right input passed | 231 |
| keyed card: wrong key set aside or ignored, card's xpub used, output right | 78 (8 silent: F3 = R7-4) |
| refused by spec (needs `--seat-check`, NF seeds unconfirmed, shared path needs `@i=`) | 42 |
| `verify: passed, but seat @i is only filled` | 25 |
| by spec or design (`--seat-lines` skip, PR 31 M-3; create/upgrade trust given keys) | 6 |
| **wrong key passes with no warning: F1 = R7-1** | **116** |
| **wrong key passes: F4 = R7-2** | **25** |
| **`--against` passes with nothing identifying compared: F5 = R7-5** | **4** |
| **unbound wrong record silently ignored: F3 = R7-4** | **9** (the 8 above plus `UK.UR.m`) |

- **F1's 116 cells:**
  - W6/W6p/W10 on every fingerprinted keyless card kind (FP, FPt, SM, SS, HOT, UFP, FPex, FPop, FPm);
  - `PP.B3`;
  - the CHX/CHXO create-to-deposit chains;
  - `AG.UFP.forge`.
- **F4's 25 cells:** SC5 on NF, NFt, SMnf, NFex and NFop.
- **Keyed cards (UK, UPK)** are robust: the output always carries the card's xpub.
- **Seat-key lines:** sealed and executor heirs' `--seat-lines` runs catch a forged seat key, the one F1 path that is covered.

## New findings: C0 / I2 / M20 / N17

✔ marks an item the thread re-ran itself. "(checked)" marks a file:line citation verified against ca8a7c4.

### Important

#### Seating: what ties a key to a seat

**R7-1 ✔ On a card with fingerprints but no xpubs, a plate or record that carries the card's fingerprint is "confirmed" whatever xpub it holds. `verify` passes, and `member`/`address`/`--as policy`/`--as md1` hand out another wallet. `mr`'s own remedy builds such a plate (J8 F1; J1 §4 "for J8" note, merged).**
- **Severity:** Important ✔ (re-run and confirmed by the thread). **The owner may rate it Critical:** in repro 2 the heir path is lost while every check the closing checklist prescribes passes. **Class:** Bug, from a spec gap: §5c and §7 count a declared fingerprint as tying the key. This is the round-1 Critical's class: a wrong key passes `verify`.
- **Where:**
  - every `create` card without `--no-fingerprints`: wsh and `-tr`, every heir mode, mainnet, seat-map, same-seed and hot cards;
  - `upgrade` of a keyless md1 with fingerprints (UFP).
- **Repro 1, the remedy launders a refused key:** `bash /home/claude/journeys/work/J8-r7/repro_F1.sh`.
  - Bob's seat has a passphrase. His plate, re-exported without it, is first refused correctly: "plate 1 … carries fingerprint 7e987d63, but the card declares 78f89ae1 for seat @1: … re-mint it with `mk encode --origin-fingerprint 78f89ae1` if it is this seat's".
  - Following the remedy gives "seat @1: confirmed by plate 1", "verify: passed".
  - `address` then gives `tb1ql3p68qvz…9gwhl0`, not the wallet's `tb1qxcgusdld…2djn7`.
  - The same holds for another family's plate: W5 is refused with the same remedy, and following it gives W6, which passes.
  - A fingerprint-less plate (W5n) is told "re-mint it with its origin fingerprint", and the only fingerprint the user can see is the card's.
  - W10: a record with the right fingerprint and the wrong xpub gives "confirmed by record 1 … verify: passed".
  - J1's independent case: carol's xpub with bob's fingerprint a18436a0 gives "seat @1: confirmed by plate 2" and `address` `tb1qw3n69d40…hd748` (`cd /home/claude/journeys/work/J1-r7 && . ./env.sh`, then `$MR $N address $(cat card_wsh.txt) --epoch 0 --slot 0 --index 0 $T --keys "$(cat mkA0.new)" "$(cat mkC1fake.new)"`).
- **Repro 2, a forged record at `create` for an open heir:** `bash /home/claude/journeys/work/J8-r7/repro_F1b.sh`. It gives `create` one record with dave's fingerprint and another seed's xpub.
  - `create` exits 0, with set id b829d9a717f6ab22, the correct set's id.
  - dave's, bob's and alice's checklist runs all end "verify: passed".
  - alice's `member` shows the heir key as `pkh([246d43a4/270028h/1h/3h]tpubDC2Q…RcyEMG…)`. dave's own `export` derives `…Qz8Nhw…`. His scan never finds the coins, and he cannot spend them.
  - The same happens at a co-signer's seat (CHX).
  - Only a sealed or executor-mode heir is protected: their `--seat-lines` run refuses ("seat @3: seed 1 derives another xpub").
- **Why:**
  - The fingerprint is a free 4-byte label in the plate. Nothing compares the plate's xpub with the seat holder's key unless that holder's seed is in the run.
  - The seat-check scheme (spec PR 50) covers only seats with no fingerprint. On these cards the kit notes give no `--seat-check` value, and the checklist asks for no comparison: `grep -c 'seat check' chain/XO.out` gives 0, against 20 in `cards/NFf.out`.
- **Expected:**
  - A plate or record whose xpub nothing ties to the seat holder's key is never "confirmed" by a fingerprint label alone.
  - No remedy suggests stamping the card's fingerprint onto an unverified xpub.
- **Code:**
  - `crates/mr-codec/src/plates.rs:1256-1263` (checked): the `--origin-fingerprint {cf}` remedy.
  - `crates/mr-cli/src/seat.rs:449` (checked): "re-mint it with its origin fingerprint".
  - `crates/mr-codec/src/seating.rs:1402` (checked): `Seating::retie` skips a fingerprinted seat (`card.fingerprint(seat).is_some_and(|x| x != zero) → continue`).
  - `crates/mr-codec/src/seating.rs:716` (checked): `untied_possible_seats` filters `!keyed(i) && !fingerprinted(i)`.
- **Fix now:**
  - In the remedy, name the likely causes first: "another wallet's plate, or the seat's seed exported without its passphrase". Send the user to compare the plate's seat check (`verify` prints "plate k → seat @i, sc:…") with the seat holder's before any re-mint. Drop the bare `--origin-fingerprint <card fp>` suggestion, or give it only after that comparison.
  - A declared fingerprint confirms a seed, not a plate's xpub. Treat an unkeyed seat filled only by a plate or record, with no agreeing seed, as untied whether or not it is fingerprinted:
    - `verify` then ends "passed, but seat @i is only filled";
    - `member`/`address` refuse without `--seat-check`.
  - `create`/`upgrade` print kit-note seat-check values, and the checklist comparison, for every unkeyed seat, fingerprinted ones included.
- **Spec:** §5c L9250-9265, §7 `verify`, and spec PR 50's scope (see Spec items).

**R7-2 ✔ A `--seat-check` value's set-id prefix does not tell families apart. Another kit's plate plus that kit's own value ties the seat; `verify` passes and `address` hands out a mixed wallet (J8 F4; raised from Minor).**
- **Severity:** Important ✔ (raised from Minor by the thread). **Class:** Spec gap, and code (the code follows the spec). It is the residual of R6-1: the check R6-1's fix relies on can be satisfied by another family's kit.
- **Repro:** `bash /home/claude/journeys/work/J8-r7/repro_F4F5.sh`.
  - Cards NFf, NFo, NFm and SMnf all have `set id: 17df92c526428c7b`. Every family's `--no-fingerprints` card of one template shares it (spec §3: "the set id names a template … not a user").
  - The run gives family f's card and plates @0, @2 and @3, with family o's @1 plate and family o's kit-note value `17df92c526428c7b:@1=sc:00ee-…`.
- **Observed:**
  - "seat @1: filled by plate 2, tied by `--seat-check`", then "verify: passed".
  - `address` gives a mixed wallet, `tb1q0j2a9…`, the same as CHX's.
  - With this card's own value the foreign plate is refused (SC1), so the risk is a plate and its notes line taken together from another heir's kit.
- **Expected:** a value copied from another wallet's kit cannot tie a seat. At the least, the text does not imply by its `SET_ID:` prefix that the value is bound to this wallet.
- **Code:**
  - `crates/mr-codec/src/seatcheck.rs`: the value is the hash of the key alone, keyed by the set id.
  - Its kit-note lines are written by `create`/`upgrade`.
- **Fix:**
  - Spec option: make the value wallet-specific, for example a "wallet check" over all seats' keys, or the seat's key hashed with the other seats' keys.
  - Code, at least: when a `--seat-check` set id belongs to a card with no Fingerprints and no Pubkeys TLV, say that the set id is shared by every such card of the template, and that the value ties the seat only to a plate from this wallet's own kit.
- **Related:** E56's "R6-1 root" spec item (a keyless stub equals the template id).

### Minors

#### Seating: confirmation texts and `--against`

**R7-3 `export` and `member --for-spend` say "confirmed by plate k" for a plate whose fingerprint the card contradicts or that carries none (J8 F2).**
- **Severity:** Minor. **Class:** Bug (text). R7-1's class: 74 matrix cells.
- **Repro:** `bash /home/claude/journeys/work/J8-r7/repro_F2F3.sh`.
- **Observed:**
  - "seat @1: confirmed by plate 2", then "warning: seat 1: plate 2 carries fingerprint 1c904c46, but the card declares 7e987d63: the card's fingerprint is used" and "seat 1 is fingerprint-disputed: the policy is offered for display only".
  - A fingerprint-less plate is "seated by origin path only" and still "confirmed by plate 1".
  - The descriptor carries the card's fingerprint next to another wallet's xpub.
- **Expected:** "seat @1: filled by plate 2, sc:… (fingerprint-disputed: compare this seat check with the seat holder's)".
- **Code:** `crates/mr-codec/src/seating.rs:1356-1363` (checked; the `Some(f) => "seat @{i}: confirmed by …"` arm). For seats in `fingerprint_disputed`, or filled by a fingerprint-less plate on a card that declares one, print the "filled by …, sc:…" form.

**R7-4 On a keyed card, `member`/`address` silently ignore an unbound record that contradicts the card's xpub; bound `@1=`, it is refused (J8 F3).**
- **Severity:** Minor. **Class:** Bug (silent). No wrong key reaches the output: the card's xpub is used.
- **Repro:** `bash /home/claude/journeys/work/J8-r7/repro_F2F3.sh`.
- **Observed:**
  - `member … --keys "[7e987d63/48'/1'/0'/2']<obob xpub>"`: exit 0, with no mention of the record.
  - The same record bound `@1=`: exit 1, "seat 1: the card carries its xpub and record 1 derives another …".
  - `verify`, unbound: the same refusal.
  - Cells: `UK.UR.m`, and the UK/UPK W10/W11 `.m`/`.a` cells.
- **Expected:** the bound form's refusal in every verb.
- **Code:** `crates/mr-codec/src/plates.rs:1988-1991` (checked). In `keys_for_card`, `member`/`address` records go to `confirm` and meet only seeds. Check each confirming record against the keyed xpub at its path.
- **Manual:** J8 cites L64 ("any other key is refused in `verify`, `member` and `address`"). Checked: L64 is in the `--keys "@i=<key>"` row, so it speaks of bound keys. The mismatch is a gap rather than a contradiction.

**R7-5 `verify --against` ends with the bare "verify: passed" when no fingerprint or xpub was compared at any seat (J8 F5).**
- **Severity:** Minor. **Class:** Friction / Bug (text).
- **Repro:** `bash /home/claude/journeys/work/J8-r7/repro_F4F5.sh`. The run compares a `--no-fingerprints` card against another family's fingerprinted (0, 0) md1. Cells: `AG.NF.fpo`, `AG.NF.ofam`, `AG.FP.nf` and `AG.UFP.nf`.
- **Observed:** "(0, 0) matches the md1 card: the same template, and each seat's origin path, and its fingerprint where both declare one", then "verify: passed".
- **Expected:** "verify: passed, but the md1 card was compared by template and origin paths only: no seat has a fingerprint or xpub on both sides, so any wallet of this template matches".
- **Code:** `crates/mr-cli/src/verify.rs:347-357` (checked; the `neither_keyed` and mixed branches of `check_against`). Count the seats compared by xpub or fingerprint in `against_mixed`, and qualify the final line when the count is 0.
- **Note:** `AG.UFP.forge` (fingerprints compared, xpub not) is R7-1's class.

#### `--keys` parsing: plates, seat-key lines, records, placeholders

**R7-6 An all-alphabet word typed after a complete plate is merged into its last string, so an intact plate is refused as "cannot be corrected" (J7 M-1; regression edge of R5-9/R6-7).**
- **Severity:** Minor. **Class:** Bug.
- **Repro:**
  ```
  cd /home/claude/journeys/work/J7-r7
  ./mr --network testnet verify $(cat card23.txt) --keys "$(cat p23_0.txt)" "$(cat p23_1.txt)" "$(cat p23_2.txt)" dave
  ./mr --network testnet verify $(cat card23.txt) --keys "$(cat p23_0.txt)" "$(cat p23_1.txt)" "$(cat p23_2.txt)" $(cat kit_dave.txt)
  ```
- **Observed:** both runs give "`--keys` value 3: key 3, string 2 of 2: the mk1 checksum does not verify and cannot be corrected …", exit 1. An unquoted seat-key line starts with `seat`, so this is the likeliest way in. The user is sent to re-check a good plate.
- **Expected:** plate 3 reads. Value 4 is refused on its own: `dave` as "looks like seed words", the unquoted seat-key line as a seat-key line ("quote it").
- **Code:** `crates/mr-cli/src/keys.rs:486-499` (checked; `merged`). The guard does not check whether `last`'s final string already decodes.
- **Fix:**
  - Never append a group to a string that already decodes (`mk_codec::string_layer::decode_string(last_piece).is_ok()`). A chance mid-plate verify is about 2⁻⁶⁰.
  - Add rows for a complete plate followed by `seat`, `dave`, and an unquoted seat-key line.

**R7-7 A seat-key line copied without its `seat key:` label is called "seed words (11 words)" (J7 M-2; R6-6 residual).**
- **Severity:** Minor. **Class:** Friction.
- **Repro:** `cd /home/claude/journeys/work/J7-r7; ./mr --network testnet verify $(cat card23.txt) --keys "$(cat p23_0.txt)" "$(cat p23_1.txt)" "$(cat p23_2.txt)" "$(sed 's/^seat key: //' kit_dave.txt)"`.
- **Expected:** the R6-6 refusal with the ready record.
- **Code:** `crates/mr-cli/src/keys.rs:82-97` tests only the `seatkey::PREFIX`.
- **Fix:** also recognise a value holding `origin path m/` and `, xpub ` (or starting `seat @`), and let `seatkey::as_record` (`crates/mr-codec/src/seatkey.rs:88`) accept the line without its prefix.

**R7-8 A seat-key line cut before its fingerprint becomes a record with fingerprint 00000000; pasted into a seedless re-mint it gives a different card (J7 M-3; R6-6 residual).**
- **Severity:** Minor. **Class:** Bug.
- **Repro:** J7 report M-3: the `verify` line with `"$(sed 's/, fingerprint.*//' kit_dave.txt)"`, then the `create` line with `"@3=[00000000/270028'/1'/3']tpubDCKD…"`.
- **Observed:**
  - The refusal offers "give it as the record "@3=[00000000/270028'/1'/3']tpub…"".
  - `verify` then refuses that record.
  - `create` mints with exit 0 a **different card**: set id e3d2d75c63c9d829, not the bag's 8b5d99e8. It warns only "seat @3's key record gives master fingerprint 00000000".
  - With dave's seed given the re-mint is identical, so the risk is a seedless re-mint.
- **Expected:** never print an invented fingerprint as the record to give.
  - With a card in the run, use the card's declared fingerprint.
  - Otherwise say "this line has no fingerprint: copy the whole line, which ends `, fingerprint XXXXXXXX`".
  - A `--no-fingerprints` card's lines legitimately lack it; see R7-9.
- **Code:** `crates/mr-codec/src/seatkey.rs:103-105` (checked; `map_or_else(|| "00000000".to_owned(), …)`), called from `crates/mr-cli/src/keys.rs:88-92`.

**R7-9 The untied-seat fallback "give the record form of the xpub on the heir's seat-key line" has no form that reads on a `--no-fingerprints` card (J4 M4).**
- **Severity:** Minor. **Class:** Friction.
- **Repro:** `cd /home/claude/journeys/work/J4-r7; . ./env.sh; loadset cNF.out gNF 3`, then the three `verify` lines in J4 M4 (`[m/270028'/1'/3']`, `[270028'/1'/3']`, `[00000000/270028'/1'/3']`).
- **Observed:**
  - Both natural spellings are refused with "the fingerprint is not 8 hex digits". For `[m/…]` that is misleading: `m` is taken as the fingerprint.
  - Only `[00000000/…]` works, and no text names it.
- **Expected:**
  - On a no-fingerprints card the fallback names "`[00000000/270028'/1'/3']XPUB`, 00000000 standing for the missing fingerprint".
  - The parser recognises a path in the fingerprint place.
- **Code:**
  - the fallback texts: `crates/mr-cli/src/seat.rs:638`, `crates/mr-cli/src/verify.rs:674` (`HEIR_FALLBACK`);
  - the parser: `crates/mr-codec/src/plates.rs:675-681`.
- **Note:** fix with R7-8, so that 00000000 is offered only where the card has no fingerprints.

**R7-10 An mk1 plate with a character outside the alphabet is refused "at position N", counted from 0 after the `mk1` of a string it does not name (J7 M-5).**
- **Severity:** Minor. **Class:** Friction.
- **Repro:** `cd /home/claude/journeys/work/J7-r7; P=$(cat p23_1.txt); ./mr --network testnet verify $(cat card23.txt) --seeds "$(cat alice.ms)" --keys "${P:0:120}b${P:121}" "$(cat p23_2.txt)" "$(cat p23_3.txt)"`.
- **Observed:** "position 5" for the 9th character of string 2, counting `mk1`.
- **Expected:** "key 1, string 2 of 2: character 9 (counting `mk1`) is not in the codex32 alphabet (…; `b`, `i`, `o` …): check it against the plate".
- **Code:**
  - `crates/mr-cli/src/common.rs:108-117` (`key_reason` passes mk-codec's head through);
  - `crates/mr-codec/src/plates.rs:492`.
- **Fix:** read each string on its own, and map `InvalidChar { pos }` to the string number and `pos + 4`.

**R7-11 A placeholder from `mr`'s own text, pasted unchanged, gets an unrelated refusal (J3 N2).**
- **Severity:** Minor. **Class:** Friction.
- **Repro:** `sh /home/claude/journeys/work/J3-r7/repro_new.sh`, section N2.
- **Observed:**
  - `MR1_CARD` gives "a character is not in the codex32 alphabet".
  - `THEIR_OWN_SEED` and `GIVEN_SEED_1` give "not a valid BIP-39 phrase … 1 word". `--for-spend` first prints a deadline warning, so the run looks as if it got far.
  - `THEIR_KIT_MK1_PLATES` gives "neither an mk1 plate nor a … record".
  - `HEIGHT` and `EPOCH` give clap's "invalid digit".
- **Expected:** name the placeholder and say what goes there, e.g. "`--seeds` value 1 is `THEIR_OWN_SEED`, a placeholder from `mr`'s printed text: put your seed's words or its ms1 plate there, in quotes". No placeholder is a valid input, so nothing valid is refused.
- **Code:**
  - `crates/mr-cli/src/common.rs:84-86` (card);
  - `crates/mr-codec/src/seeds.rs:990` (`SeedWordsInvalid`);
  - `crates/mr-codec/src/plates.rs:540-542` (keys);
  - the `--height`/`--time`/`--epoch`/`--slot` value parsers.

  Keep one `PRINTED_PLACEHOLDERS` list beside `guard::CARD_PLACEHOLDER`.

#### Seating refusals and remedies

**R7-12 In `--for-spend` and `export`, the refusal of a pre-release (499') or later-set record prints an `mk encode` line that mints a plate at the wrong path (J4 M1; R6-13 residue).**
- **Severity:** Minor. **Class:** Bug (a loop).
- **Repro:** `cd /home/claude/journeys/work/J4-r7; . ./env.sh; loadset c5.out g5 1`, then the four lines of J4 M1 (`r499.rec`, `r97.rec`, then the minted `p499m.one`).
- **Observed:**
  - The refusal's `mk encode … --origin-path "m/499'/1'/1'"` line mints a plate.
  - Given back, that plate is refused as "a plate of a pre-release build (purpose 499') … re-mint it".
- **Expected:** print the ready `mk encode` line only when the record's path is a seat path of this card. Otherwise give the pre-release, earlier-set or no-seat note that `member`/`address` now give.
- **Code:** `crates/mr-codec/src/plates.rs:1993-2000` (checked: `mint` is built from any record, whatever its path). Pass the card's seat paths in. Add a CLI row for `--for-spend` and `export` with `r499.rec`.

**R7-13 A key bound `@i=` at another seat's path is reported in `verify`/`member`/`address` as "no seed and no plate given" when seat i has no other key; `--for-spend`/`export` say "bind it `@1=`" (J4 M2).**
- **Severity:** Minor. **Class:** Bug (verbs disagree).
- **Repro:** `cd /home/claude/journeys/work/J4-r7; . ./env.sh; loadset c5.out g5 1`, then J4 M2's `K=(…"@3=$(P 1)")` lines.
- **Expected:** in every verb, name an off-path `@i=` binding before any seat is reported missing, as the `@9=` check already is (`seat.rs:454`).
- **Code:** `crates/mr-cli/src/seat.rs:603` → `check_bindings` (`:660-686`) runs after seating has failed at `:540-575`. Move the off-path part (`:671-686`) up to just after the "card has N seats" check (`:454-466`).

**R7-14 A plate of a seat a seed already fills is not mentioned; the refusal for the missing seat says "no seed and no plate given" (J7 M-4).**
- **Severity:** Minor. **Class:** Bug.
- **Repro:** `cd /home/claude/journeys/work/J7-r7; ./mr --network testnet verify $(cat cardm.txt) --seeds "$(cat bob.ms),$(cat carol.ms)" --keys "$(cat xm_1.txt)"`. The extra plate given is seat @1's, where seat @0's was needed.
- **Expected:** "seat @0, letter C: no seed and no plate of seat @0 given (plate 1 is seat @1's, which seed 1 fills too: seat @0's extra plate is labelled "seat @0, seed C") …". In `verify`, print the "plate k → seat @j" lines before a refusal too.
- **Code:**
  - `crates/mr-codec/src/seating.rs:4010-4040` (`SeatMissing` gets `record` and `notes` only);
  - `crates/mr-codec/src/error.rs:3525-3528` (`seat_missing_text`).

**R7-15 `export`'s stdout missing-seat line lost the other-network note, so it tells an heir who holds the plate to "ask for a copy" (J3 N1; regression from R6-4).**
- **Severity:** Minor. **Class:** Bug (regression).
- **Repro:** `cd /home/claude/journeys/work/J3-r7; . ./env.sh; $MR export $OHCARD --seeds "$BMS" --keys "$(cat oh.plate0)" --height 1300000 --time 1989700000 2>/dev/null | grep '^card 1: seat @0'`. The run has no `--network`.
- **Observed:**
  - The stdout and heir-file line names no cause, only "give its mk1 plate … ask for a copy".
  - The network sentence survives only on stderr, which an heir who saves stdout with `> FILE` loses.
- **Expected:** the line ends with "plate 1 at m/270028'/1'/0' is this seat's path on a test network: rerun with `--network signet`, …", as manual L32 promises.
- **Code:**
  - `crates/mr-cli/src/export.rs:1854-1858` (checked) filters `earlier_notes` by the text "seat @{i}'s".
  - R6-4's coin note, `crates/mr-codec/src/seating.rs:3781-3788` (checked), reads "{label} at {path} is this seat's path {remedy}", so the filter drops it.
- **Fix:** select by `Seating::earlier_note_seats` (`seating.rs:663`, in step with `earlier_notes`), or make `notes_of` (`:1236`) public. Add a row.

**R7-16 On a `--no-fingerprints` card, a co-signer's own kit check always fails, and his kit never says it needs his device record (J4 M3).**
- **Severity:** Minor. **Class:** Friction.
- **Repro:** `cd /home/claude/journeys/work/J4-r7; . ./env.sh; loadset cNF.out gNF 1`, then the `SCB=…` and `verify` lines of J4 M3. The `awk … | grep -ci 'device record'` on bob's kit gives 0.
- **Observed:**
  - With the right seed, every plate his kit holds and its three `--seat-check` values: "seat @1 is not confirmed: give its device record or mk1 plate with `--keys`", exit 1.
  - Only the creator's output mentions `"THEIR_DEVICE_RECORD"`.
- **Expected:** on such a card the co-signer's and heir's kit notes carry the check line with `"THEIR_DEVICE_RECORD"` and say where it comes from (the signer's export at m/270028'/1'/1'). The refusal adds the seat's path.
- **Code:**
  - `crates/mr-codec/src/kits.rs:2144-2146` (checked; `NOFP_LETTER_NOTE` is pushed there; push the device-record note beside it);
  - `crates/mr-cli/src/verify.rs:618-626`.

#### `create`: the typed numbering (R6-2's residuals)

**R7-17 `mr units`, which `create`'s typed-numbering lead sends the user to, labels every unit in the stored numbering only; read as typed numbers it leads back into the R6-2 swap (J2 N1).**
- **Severity:** Minor (J2). **Class:** Friction, code-fixable. **Flag: close to the R6-2 class.** At the very decision the lead asks for, `units` shows typed @3's branch under `@4` and `@3` in the other heir's branch. A user who reads `@3` as typed concludes that heidi's binding is wrong. The lead's "otherwise bind" branch then puts her in victor's branch, which is R6-2's silent heir swap, reached through the tool's own cross-reference. The thread may want to weigh raising it.
- **Repro:** J2 report N1:
  ```
  cd /home/claude/journeys/work/J2-r7
  MR=/home/claude/mnemonic-refugium/target/debug/mr
  $MR create --network testnet "$(cat tmpl.txt)" … --keys $(cat kc_typedpaths.txt) … 2>&1 | tail -1
  $MR units "$(cat tmpl.txt)" --network testnet | grep -v '^  '
  ```
- **Observed:**
  - The lead says "`mr units` shows each typed @j's place in the template".
  - `units` prints the map once ("stored numbering: typed @1 = stored @0, …"). Every unit line then uses bare stored numbers, e.g. "unit 1 (branch): `and_v(v:pkh(@3),older(52560))`; keys @3".
- **Expected:**
  - When the numberings differ, `units` labels each key in both: "`and_v(v:pkh(@3),older(52560))` (typed `and_v(v:pkh(@4),older(52560))`); keys @3 (typed @4)".
  - Or the lead names each typed @j's unit itself.
- **Code:**
  - `crates/mr-cli/src/units.rs:72-86` (checked: `t.typed_to_stored` builds only the header; `describe::unit_lines` gets `&t.descriptor` alone);
  - `crates/mr-codec/src/describe.rs:301-323` (`unit_lines`, `keys_text`);
  - `crates/mr-cli/src/create.rs:1298` and `:1187`.
- **Manual:** L1422-1426 ("`mr units` prints both") holds only once this is fixed.

**R7-18 Re-minting an out-of-order card from its own kit's mk1 plates, bound by the seat number their kit line leads with, gets the typed-numbering lead ("export each key at its stored seat's path"); for `mr`'s own plates the rebind is the fix (J2 N2).**
- **Severity:** Minor. **Class:** Bug (wrong primary remedy) / Friction.
- **Repro:** `cd /home/claude/journeys/work/J2-r7`, then J2 N2's `R=(…)` with `--keys "@0=$(cat qc_0.txt)" …` and the rebind run.
- **Observed:**
  - The lead's primary remedy, "export the key at …", cannot apply to a plate. Followed with devices, it puts each holder in another seat: a different card.
  - The rebind (second) gives the identical card b8b685738971b706.
  - The re-mint note never says that plates bind by the typed number. This is the only case where the note's own inputs are refused.
- **Expected:**
  - When every typed-path key is an mk1 plate, lead with the rebind: "these are mk1 plates, minted at their stored seats' paths: bind each by its seat's typed number". Better still, confirm it by the rebound seating's (0, 0) stub, which equals the plates' stub (4e50fe02).
  - On an out-of-order template, the re-mint note adds the typed-binding clause.
- **Code:**
  - `crates/mr-cli/src/create.rs:1205-1217` (record `k.is_plate()`) and `:1270-1310` (the lead);
  - `crates/mr-codec/src/kits.rs:779` (`remint_create_keys`).

#### Hot family

**R7-19 The hot-record route (`verify`'s parentage form, `create --hot-record`) skips seed-mode `create`'s forgotten-passphrase check. A given card proves seed C's passphrase, yet the sitting passes and asks for the passphrase-less fingerprint to be written down "with its passphrase" (J6 M1).**
- **Severity:** Minor. **Class:** Bug (verbs disagree).
- **Repro:** `cd /home/claude/journeys/work/J6-r7; . ./env.sh; mapfile -t HN < hk0np.txt`, then runs (a), (b) and (c) of J6 M1.
- **Observed:**
  - (a) the record form exits 0 with no seed-C warning.
  - (b) the seed form warns "if that is seed 1, its passphrase is missing".
  - (c) the parentage check passes and prints "seed C, with its passphrase, has master fingerprint 587b44d1: add this line to the creator's kit notes", while the given card shows f54648b1. The sweep gloss's "re-derive … with its passphrase" then gives another child.
- **Expected:** in `verify`'s parentage form, and in `create --hot-record` with `--hot-parent-fp`, warn as in (b) when a given card's seat of letter L has a real fingerprint that differs from seed L's.
- **Code:**
  - `crates/mr-cli/src/verify/parentage.rs:346-359` (`seats_l` takes this card's seats only), with the pass line at `:616-628`;
  - `crates/mr-codec/src/hotrecord.rs:393-399`, called from `crates/mr-cli/src/create/hotrun.rs:734`;
  - reuse `crates/mr-cli/src/create/sibling.rs:1468-1484`.

**R7-20 The missing-hot-seat refusal in `member` (incl. `--for-spend --compromised`) and `address` has no R6-10 re-derive hint, and offers "or its parent seed", which `member` cannot use for a parent with a passphrase (J6 M2; R6-10 residue).**
- **Severity:** Minor. **Class:** Friction.
- **Repro:** `cd /home/claude/journeys/work/J6-r7; . ./env.sh`, then J6 M2's two `member … --for-spend --compromised` runs (`child0np.txt`, then `alice.txt`).
- **Expected:**
  - Append R6-10's sentence ("a child derived without the parent's passphrase … re-derive child 24/0 from seed C with its passphrase, if it has one, at m/83696968'/39'/0'/24'/0'").
  - Qualify the parent route: "if it has no passphrase (`member` takes none)".
- **Code:** `crates/mr-codec/src/error.rs:3548-3550` (checked; the hot arm, "give the hot child's own words, or its parent seed"). The parent-mismatch warning at `crates/mr-codec/src/seating.rs:2162-2168` could carry the same pointer.

#### Kits (`upgrade`)

**R7-21 On an `upgrade` set, the creator's bag step offers "`mk encode --from-md1`" on the (0, 0) md1 as a way to mint a seat's plate again. It cannot work: `mk encode` needs `--xpub`, and a keyless md1 holds none (J5 M1).**
- **Severity:** Minor. **Class:** Bug (dead-end recovery advice). It is spec-verbatim, so it is also a spec item.
- **Repro:** `. /home/claude/journeys/work/J5-r7/env.sh; cd $W`, then J5 M1's `upgrade … | grep -o …`, `md decode`, and `mk encode --from-md1` lines. The last gives "required arguments were not provided: --xpub … --origin-path".
- **Expected:**
  - Print the clause only when the (0, 0) md1 keys a seat, and only for those seats.
  - Spell the whole command: "`mk encode --xpub XPUB --origin-path PATH --origin-fingerprint FP --from-md1 MD1`".
- **Code:** `crates/mr-codec/src/kits.rs:2348-2352` (checked: `from_md1` tests only `card.ctx.verb == Verb::Upgrade`). Also test that the seat carries an xpub.
- **Spec:** L10328-10330.

#### Hand-out (`address`)

**R7-22 `address --index` from 2^31 to 2^32−1 passes the parser, then fails with a rust-miniscript internal text (exit 1); the parser's range says 0 … 4,294,967,295 (J1 M-1).**
- **Severity:** Minor. **Class:** Bug.
- **Repro:** `cd /home/claude/journeys/work/J1-r7 && . ./env.sh`, then `$MR $N address $(cat card_wsh.txt) --epoch 0 --slot 0 --index 2147483648 $T --keys "$(cat mkA0.new)" "$(cat mkB1.new)"`.
- **Observed:**
  - The run prints the header, the deadline and the minimum deposit.
  - Then: "mr: rendering the member: key with hardened derivation steps cannot be a DerivedDescriptorKey", exit 1.
- **Expected:** a usage error, exit 2: "not in 0 … 2,147,483,647 (an address index is an unhardened BIP 32 index)".
- **Code:**
  - `crates/mr-cli/src/address.rs:27-29` (checked: `pub index: u32`, no range). Add `value_parser!(u32).range(0..=0x7fff_ffff)`.
  - Map the text in `crates/mr-codec/src/render.rs:117-123`.
  - The same `u32` is at `crates/mr-cli/src/upgrade.rs:94-95` (`--funded-address … --index`); not confirmed by J1.

### Nits

- **J1:**
  - N-1: `export`'s spend line drops the `--seat-check` the run was given, so the spend run sees the plate only "filled" (spec L4988). Fix at `crates/mr-cli/src/export.rs:2666` (and `:2552`).
  - N-2: `export --horizon 9` below the card's 15-year field narrows the scan to epochs 0 … 4 silently. Warn (`export.rs:1063-1067`; spec L19067 allows the override).
  - N-3: `--set-id` given the card digest, or `--digest` given the set id, gets "not that set" with no hint of the swap (`crates/mr-cli/src/verify.rs:509-523`).
  - N-4: on a no-fingerprints card, `address` refuses in two rounds: the unconfirmed seed first, then the untied plate after `--accept-unconfirmed-seeds`. Give one refusal (`seating.rs:4087`, `seat.rs:616-618`).
  - N-5: the no-fingerprints re-mint note omits how the letters were confirmed (`--seeds`/`--word1`), so a re-mint from the note is refused. This is R6-5's class (`create.rs:3466-3530`, `kits.rs:685`).
  - N-6: on a -tr card, "key @0 alone spends now (… see the map of policy keys)" in `member`, `address` and `--for-spend`, none of which prints the map (`crates/mr-codec/src/handout.rs:367-374`).
- **J2 N3:** letterless seats are refused one at a time, so 4 seats take 4 runs. Collect them, then refuse once (`seating.rs:4602` (checked: `return Err(Error::SeatNoLetter(i as u8))` inside the loop), `error.rs:368-371`, `hot.rs:348`).
- **J4:**
  - N1: a repeated `--seat-check` value prints `mr: invalid value …`, while other bad values print clap's `error: invalid value …` and tail (`crates/mr-cli/src/common.rs:404-412`).
  - N2: `export`/`--for-spend` advise "or leave the value out: this verb runs without it" right after the value caught a different key. Suggest "to scan anyway, leave the value out (a foreign plate's descriptors find nothing)" (`seating.rs:1517`; spec text).
- **J5 N1:** `--min-lead` above the heir's scan is reported as "this slot ends within the heir's scan: move to a new set", and since R6-11 `address`/`member` repeat it. Name `--min-lead`, the best lead within the scan, and `--beyond-horizon` (`crates/mr-codec/src/current.rs:281-284` (checked) and `:302-305`; behaviour per spec L18036-18046).
- **J6:**
  - N1: the parentage pass says "seed C, with its passphrase, has master fingerprint …" after `--hot-parent-passphrase no` (`crates/mr-cli/src/verify/parentage.rs:627` (checked); also `kits.rs:2170`).
  - N2: the parentage refusal says only "its letter differs" when `mr` holds seed C and could tell that the record is seed C's child without its passphrase (`parentage.rs:460-470`).
  - N3: a `--hot-key` record at the other network's path is "a path the record does not use", with no network named. Use `plates::other_coin_path` (`crates/mr-codec/src/hotrecord.rs:250-256` (checked)).
- **J7:**
  - N-1: `verify … --passphrase 2=…` exits 2 with clap's hot-flag list instead of the note that `verify`'s card form takes no passphrase (`crates/mr-cli/src/common.rs:1595-1603`, `:1647-1660`).
  - N-2: a mixed-case mk1 plate's refusal has no next step, the mk1 twin of round-6 N-5 (`common.rs:108-117`).
  - N-3: the bag sheet prints `` `"@<j>=[<fp>/<path>]<xpub>"` ``, the only `<…>` placeholder in any printed backticked form (`crates/mr-codec/src/kits.rs:773` (checked, `REMINT_SHEET_KEYS`); spec L5980/L16018-16019). The kit knows its seat-key lines, so print each record ready to paste, or use `"@J=[FP/PATH]XPUB"`. Raised by every journey: J1 §4, J3 §5, J4 §5 (where `<fp>` has no value on a no-fingerprints card), J5 §4 and J6 §4.
  - N-4: "`--seat-check` value 1 names no card given here" does not show the run's set id, so a one-character prefix typo is hard to see (`crates/mr-codec/src/seatcheck.rs:189-191`).

## Spec items (for the spec thread)

- **R7-1 (J8 F1, J1 §4):** §5c L9250-9265 and §7 `verify` count a declared fingerprint as tying a plate's key. Spec PR 50's seat-check scheme covers only seats with no fingerprint. Needed:
  - a fingerprint confirms a seed, never a plate's xpub;
  - kit-note seat-check values and the checklist comparison for every unkeyed seat;
  - no "re-mint with `--origin-fingerprint <card fp>`" remedy without a prior comparison.
- **R7-2 (J8 F4):** spec §3's set id is shared by every keyless no-fingerprint card of a template, so the `SET_ID:` prefix of a `--seat-check` value binds it to no wallet. The value should be wallet-specific, or its text should say what it does not bind. This relates to E56's "R6-1 root" (a keyless stub is the template id).
- **J8 §4:** seat-key lines carry no set id, so another set's line for the right seed passes `--seat-lines` "for the seeds these lines name" (SL8). By spec PR 31 M-3; noted only because a stale bag's line is a plausible mix-up.
- **R7-21 (J5 M1):** L10328-10330 states the `mk encode --from-md1` bag clause unconditionally. It needs the xpub and a keyed-md1 condition.
- **J7 N-3 (all journeys):** L5980/L16018-16019, the `<…>` record form on the bag sheet.
- **J7 §4:**
  - §5c's bag step (`kits.rs:2367`, L10325) says to re-make a lost bag's plates by "`mk encode` from each seat's xpub derived there". No constellation tool derives that xpub: `ms derive --template` covers bip44/49/84/86 only, and `mr verify --seeds` prints no xpub. Name the route (a signer's export, or another kit's plate), or have `mr verify --seeds` print the `mk encode` line.
  - L15253-15256 (`create`, "@j has no key"): the remedy says "the xpub at <path> exported from that seat's signer", and a bare xpub is then refused. Say "its `[fingerprint/path]xpub` record (or mk1 plate)".
- **J4 N2:** the `--seat-check` "leave the value out" tail (`seating.rs:1517`) is spec text.
- **J5 N1:** L18036-18046 reuses "ends within the heir's scan" for a `--min-lead` that exceeds the scan.
- **J2 §4:** L6587-6588 (`create`'s bind hint) still awaits E56's lead and qualification (already on E56's list).
- **J4 §5:**
  - `verify: passed, but …` (exit 0) for a foreign plate stands by spec PR 50's ruling. Listed so the owner sees the tension with "never say passed".
  - cNF and cW share a set id though their seat maps differ (the set id leaves out letters). By design, but a user comparing set ids alone cannot tell the engravings apart.
- **J3 §5:** on a wrong-network run, three stderr lines give the same rerun advice. Manual L32 describes all three; a spec thread could fold the set-aside line into the per-seat note. J3 also notes `GIVEN_SEED_1` (spend line) vs `SEED_1` (recipe, `member.rs:495`) as two names for one blank.
- **J6 §4:**
  - a cold card that has no child still gets "never pass `--hot-on 67421ef9…`" (L12035, `history.rs:1878`);
  - `--hot-on` asks for a new device name and prints the child words again for a child already on a named device (L12480-12495);
  - `--hot-record C/24/0=apple` mints a card whose hot letter came from the typed word alone, with no sign of that, and the set id is unchanged (L7841). By design; only the parentage check catches it.

## Manual items (toolkit `45-mr.md`)

- The `mr` heir walkthrough page is still missing (known open; J3).
- **L64:** the keyed-seat refusal is promised for `verify`, `member` and `address`. An unbound record is ignored silently in `member`/`address` (R7-4). Checked: L64 sits in the `--keys "@i=<key>"` row, so it speaks of bound keys. Add a sentence for unbound records once R7-4 is fixed.
- **L1422-1426:** "`mr units` prints both" numberings. `units` prints the map once, then stored numbers only (R7-17). Change it with the fix.
- **L32:** promises the other-network sentence in `export` for a seat left empty by such a plate. It holds on stderr, but not on the stdout/heir-file line (R7-15).
- **L77-78:** the R6-7 sentence holds in all 3,600 trials (J7). R7-6 is the reverse case: a trailing word swallowed by an intact plate.
- **L288-289:** "`--passphrase` is a usage error there" is accurate for `verify`; its text is J7 N-1.
- **L2361-2365:** the timings are consistent with this round (J2: 12.9-20.4 s all-epochs, capped 4.0-4.6 s). No change needed.
- **L2534-2545:** the keep-line forms match the tool (J5).
- **Bag step:** the manual mirrors the spec's `mk encode --from-md1` clause (R7-21).
- **Any `--index` range change** (R7-22) and any new `--keys` refusal texts (R7-6 to R7-11) update the chapter in lockstep.

## Not mr

- **md 0.20.3 vs mk 0.12.1 chunk-set id (J1 §2, J4 §5).** Still open. md warns on every plate minted by mk 0.12.1's default `mk encode`: "this key card's stamped chunk-set id (97acf) was not derived from its content, which computes 22646 … re-mint: run mk encode again without --chunk-set-id". The plates were minted without that flag. A user following `mr`'s steps is told to re-mint good plates. This is for the md/mk threads.
- **md's Core 24.2–28.4 note (J1 §4).** md lists Bitcoin Core 24.2–28.4 as refusing the `<0;1>` spelling, which `mr` never prints. For the md thread.

## Needs Core regtest (Brian's box)

Run every command with `--network regtest` and a regtest tip. The full commands are in each report's Core section.

1. **R7-1 consequence** (J8 §5):
   - create the CHXO set on regtest, with the forged `@3` record (dave's fingerprint, odave's xpub);
   - fund alice's `address` (0, 0)/0;
   - dave's `export` scan must find nothing;
   - after `after(1260000)` (a short-delta template), dave's `--for-spend` heir-path spend must fail to sign;
   - **PP.B3:** a signer holding bob's seed *without* the passphrase must not recognise the laundered key (fingerprint 78f89ae1 on bob's no-passphrase key).
2. **R6-1 consequence** (J4): fund cNF's own address 0 `tb1qxcgusdld…2djn7`; the foreign-plate `--for-spend` descriptors (cPP's @1 plate, printed "filled by") must find nothing.
3. **Executor-mode heir spends:**
   - J1: bob with carol's plates, `spend_exec.sh`;
   - J3: grace's @6 `sendall` at `locktime` 1260000 signed by O alone must finalize, and the quorum path signed by O must not;
   - J4: dave on cNF at slot 15, and frank's slot-16 `"sequence":1`;
   - J7: erin from `eh.out:1106` and `ehfs.err`, the @0-path `sendall` must not finalize; also erin with the plate re-minted from owen's executor-only line (`newpoh0.txt`).
4. **Sealed and owner-heir spends:**
   - J1: wsh and -tr (`spend_tr.sh`, Core v26+ for the leaf), the owner @0 path, and the open slot 15 `after(1)` member;
   - J3: owner-heir @1 at `locktime` 1325536, non-final below it.
5. **Scan and map on real output:**
   - J1, J3: Core's `unspents[].desc` carries `[587b44d1/270028h/1h/0h/…/chain/i]`;
   - J7: the lost-device `createwallet`/import/`rescanblockchain`/`listunspent` flow, then the filled spend line.
6. **Quorum and multi-heir sets:**
   - J2: 2of3-heir 35238b98fc952935, the 2-of-3 `sendall` and the @3 heir path at 1260000;
   - J2: 3of5-2heirs (heidi @5 `"sequence":65535` with tx v2, victor @6 at 1260000), and its -tr twin with real vsize vs 152.25 vB;
   - J2: the custom b8b685738971b706, slot 4 `"sequence":4320` and slot 3 after 1,300,000;
   - J2: the no-fingerprints out-of-order card 9988e9b884755254, heidi at slot 3 with four `--seat-check` values;
   - J3: 3of5 heir 1 `"sequence":65535`;
   - J4: c5t's quorum `sendall`, with bob's PSBT signed by two others.
7. **Extra-plate recovery and re-mints:**
   - J7: creator-only `cardm` with `xm_0.txt` and seeds I and E;
   - J7: the re-minted cards give the same addresses on chain;
   - J7: R7-8's divergent card e3d2d75c gives the same addresses as `card23` (same xpubs), so only the ids and fingerprints differ.
8. **Upgrade (J5):**
   - fund and import cardA (0, 0) receive 7;
   - the (0, 0) sweep at `locktime` 330000, final only from block 330001;
   - the export spend line for (2, 0), with `deriveaddresses`;
   - nested cardN, spent by @0+@1 and by @2 after 330000, with vsize vs 141.75 / 124.0 vB;
   - the time card (11, 0) at `locktime` 2146896000 under `setmocktime` (BIP 113);
   - cardAW slot 1, `older(40000)` vs the @2 path.
9. **Hot wallet (J6):**
   - fund hot1 (0,0)/0 and the cheap wallet C/24/0:86:0;
   - sweep the member after compromise with child 24/0;
   - the cheap wallet's `export --child` scan;
   - the record-minted card 89b11d29 (hot path with child 24/4; cold multi with C and G);
   - the taproot heir card 05471724's `pk(@0)` leaf with child 24/3, and the `after(1260000)` leaf with P.
10. **Carried (J4):** the mistyped-fingerprint card's `[7e987d63` descriptors signing; R5-2's `importdescriptors` positive case.

## Owner rulings respected (not re-flagged)

- **Spec PR 50 / E56:**
  - `verify: passed, but seats … are only filled` (exit 0) on a no-fingerprints card (J4, J8; it struck E56 owner choice 1);
  - the `--seat-lines` skip "for the seeds these lines name" (spec PR 31 M-3; J8 SL8, SL11);
  - `create`/`upgrade` trusting the given keys or witness (J8, 6 cells);
  - "a new re-mint sheet" standing alone when there is no seat-check value (choice 28; J3).
- **E56 choice 39 / spec PR 55 item 1:** malformed hot-family values exit 1, and the manual says so (R6-9; J6).
- **E56 choice 47:** a keyless md1's sibling name still collides with the upgraded md1's own stub (J5).
- **E56 choice 48:** `--hot 0` without the `@` is documented, not refused (J6).
- **E56 item 9:** the refused-`address` signer trailer is gone. The header lines that still print were not part of the ruling (J1, J7).
- **E56 (J7):** a damaged header that reads as "string 1 of 1" keeps that text (6 of 30 header trials per case).
- **E52 residual:** bare "seat 1" / "seat 0" (J3, J5).
- **E55 and earlier:**
  - J1 N-6 (an executor kit's "this card is read by `mr`");
  - the "checked to epoch N … `--reorder-slot`" tail on repeat rows;
  - `--check-all-epochs` in the re-mint inputs (spec L13598);
  - one plate on the other network alone reading "these plates are …" (spec L14059);
  - J7 r5 N-3 (the 00000000 candidate clause) and N-7's second half;
  - the round-4 J5 Nits N1-N4 and N6-N8, seen unchanged;
  - R4-14 (J3).
- **Rulings on texts:**
  - J4 N2 "to use it" (round 5);
  - J5 r5 N3, `--lead 9999y` now answering epoch 13 (PR 49 (7) / PR 52);
  - `member --for-spend --compromised` keeping `MR1_CARD`/`HOT_CHILD_WORDS` (spec PR 43, J6).
- **Spec-pinned text, noted only:** J7's "@j has no key … exported from that seat's signer" (L15253-15256; listed under Spec items).
