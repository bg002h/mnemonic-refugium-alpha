# Journeys round 8 fix list (FIXLIST-r8)

Build 041d90d (`master`, PR 61: the FIXLIST-r7 fixes, errata E57, and the PR 60 `create` speed-up). Manual: toolkit 75bfdba (`45-mr.md`). Run on 2026-10-06, journeys J1-J8. Sibling tools md 0.20.3, mk 0.12.1, ms 0.14.0.

**Tally of new findings, after de-duplication: C0 / I1 / M18 / N11.**

Round 8 confirms round 7's fixes. Every round-7 item the journeys re-ran is FIXED or CHANGED. Nothing is STILL BROKEN in `mr`.
- **Both round-7 Importants are fixed** (J1, J4 and J8).
  - **R7-1:** a plate or record that carries the card's fingerprint is now never "confirmed" on that label alone. `verify` ends "passed, but … only filled", and `member`/`address` refuse it until the kit-note `--seat-check` value is given. Fingerprinted cards now carry kit-note values too. The remedy no longer offers a bare `--origin-fingerprint <card fp>`.
  - **R7-2:** the `sc:` value now has a key half and a wallet half. The wallet half catches another family's plate plus its value, the forged `create` record at an open heir's seat (J4, J8 CHXO), and a wrong seed on a `--no-fingerprints` card even under `--accept-unconfirmed-seeds` (J4).
- **J8 found no wrong key passing.** 8,477 cells, run twice with identical results. None of the 6,916 wrong-input cells gave an unqualified pass, address, descriptor or spend line.
- **Determinism and agreement.**
  - `create` is byte-identical on rerun in every journey, and every set id equals round 7's.
  - `--check-all-epochs` (the PR 60 speed-up) gives the same card in every journey. Only the range texts and the re-mint note differ.
  - All re-derived addresses agree across `mr`, md and independent BIP-32/85/86/341 code. J5 alone checked 46,920 epoch addresses.
- **Repair.** 0 miscorrections. `mr repair` ran 941 trials (J7) plus 5,000 (J8); `mk repair` ran 7,000 and `ms repair` 2,000 (J8). 1,710 damaged mk1 values neither passed nor were silently corrected (J7).

**Brian's ruling (2026-10-06 01:08)** said full rounds would stop once a round found 0 Importants. Round 8 found 1:
- **R8-1 ✔:** `create`'s new plate-binding lead (the R7-18 fix) is unqualified. For plates the holders minted at their typed numbers' paths, following it mints with exit 0 and swaps the heirs' branches. That is R6-2's class, reached through the plate branch. It is not in the wrong-key class.

Three Minors sit close to Important. They are kept at Minor by the journeys thread's ruling:
- **R8-2:** no heir recovery line uses the bag sheet's or kit notes' `--seat-check` values. This one needs spec text.
- **R8-7:** `verify --against` does not compare the xpubs the run holds. The pass is qualified and names the seats.
- **R8-15:** a mistyped parent passphrase. `create` does warn "its passphrase is missing or wrong".

Two Minors are residuals of round-7 fixes: R8-13 (the R7-21 clause) and R8-15 (R7-19). One Nit is a residual of R7-11: R8-27.

- Reports: `/mnt/project-files/journeys/reports-r8/J1.md` … `J8.md`. Each report has a copy-paste repro for every item.
- Scratch and fixtures: `/home/claude/journeys/work/J#-r8/` in the journeys thread's container. Each was rebuilt from scratch in a fresh container. Repro scripts:
  - J1 `repro_r8.sh` (fixtures `setup.sh`, `env.sh`)
  - J2 `repro8.sh N1`, `repro8.sh N2`
  - J3 `repro_new.sh` (sections F1-F5)
  - J4 `env.sh`, `loadset`, `build.sh`, `mint.sh`
  - J5 `env.sh`
  - J6 `env.sh`, `card.sh`
  - J7 `repro8.sh` (output `repro8.log`), `fixtures.sh`
  - J8 `repro/repro_new.py N1 … N5`; matrix `matrix_final.tsv`, `grid_final.txt`, `logs/run1`, `logs/run2`

## Re-check of round 7

| Journey | Fixed | Still broken | Changed | STILL BROKEN / CHANGED items and rulings |
|---|---|---|---|---|
| J1 | 8 | 0 | 0 | Fixed: R7-1 (J1's forged plate), R7-22, R7-17, J1 N-1 (the spend line keeps `--seat-check`), J1 N-3 (swapped set id and digest), J1 N-6 (residual: R8-23), and spot checks R7-15 and R7-6. **Ruling, no change (E57):** J1 N-2 (`--horizon` below the field), N-4 (two-round refusal on a no-fingerprints card) and N-5 (the re-mint note omits how the letters were confirmed). The md/mk chunk-set id warning is still there; it is not `mr`'s (see Not mr). |
| J2 | 3 | 0 | 1 | Fixed: R7-17, manual L1587 ("`mr units` prints both"), and R7-18 for `mr`'s own plates. **CHANGED:** R7-18's new plate lead is unqualified. For holder-minted plates it is R6-2's swap again: **R8-1**. **Ruling (E57):** J2 N3, letterless seats refused one at a time. Spot checks R7-6 and R7-22: OK. |
| J3 | 4 | 0 | 0 | Fixed: R7-15 (J3 N1) and R7-11 (J3 N2; residual: R8-27). Watch items R7-6 and R7-22 also fixed. The 12 older items spot-checked still hold. The r7 §5 notes (the `<…>` sheet record, the three stderr network lines, `GIVEN_SEED_1` vs `SEED_1`) are unchanged, spec-thread. |
| J4 | 10 | 0 | 2 | Fixed: R7-9, R7-12 (residual Nit: R8-25), R7-13 and R7-16 (see R8-5), R7-1 and R7-2 (J4 probes), R7-6, R7-15, R7-22, and the round-1 Critical matrix, which now also holds on a `--no-fingerprints` card. **CHANGED (ruling, E57):** J4 N1 (`mr:` vs `error:` on a repeated value) and J4 N2 ("or leave the value out"). |
| J5 | 13 | 0 | 1 | Fixed: R7-15, R7-22, and R7-21 for keyless md1s. **CHANGED:** R7-21's new clause for keyed md1s cannot run: **R8-13**. **Ruling, no change:** J5 r7 N1 (`--min-lead` text), the bag sheet's `<…>` form, and r5 N3 (`--lead 9999y`). The round-4 Nits group is known open and seen unchanged. |
| J6 | 7 | 0 | 3 | Fixed: R7-19 for a missing passphrase (residual: **R8-15**, a mistyped one), R7-20, R7-22, and the r6 rows. **CHANGED (ruling, E57):** r7 N1 ("with its passphrase" after `--hot-parent-passphrase no`), which now contradicts R7-19's new warning in the same run (**R8-14**); r7 N2; r7 N3. Three r7 spec-thread items are unchanged. |
| J7 | 10 | 0 | 0 | Fixed: R7-6, R7-7, R7-8, R7-10, R7-14, J7 N-1 (clap's list stays by E57; the note now follows), J7 N-2, and watch items R7-15, R7-17 and R7-22. **Ruling (E57):** J7 N-3 (the bag sheet's `<…>` form) and J7 N-4. The J7 §4 spec items are unchanged. |
| J8 | 13 | 0 | 0 | All FIXED: R7-1 (PP launder, and CHXO repro 2), R7-2, R7-3, R7-4, R7-5, R7-6, R7-15, R7-17 and R7-22. Still FIXED: the round-1 Critical, R5-2 and R6-1. |

- **R7-1 and R7-2, the round-7 Importants, are FIXED** (J1 and J4 for R7-1, J4 for R7-2, J8 for both).
- **R7-1 detail (J4, J8):**
  - A forged record (carol's xpub at bob's path with bob's fingerprint) is "filled by record 7, sc:…", never confirmed. With the kit values the key half refuses it. With bob's seed it is refused as "the same master fingerprint … but give different keys".
  - A fingerprint mismatch leads with "most likely another wallet's record, or the seat's seed exported without its passphrase; compare its seat check …".
  - CHXO: with dave's seed, `create` refuses the forged @3 record. Without it, it mints (the PR 50 ruling), and dave's own kit run fails at the wallet half. The wording of that refusal is R8-4.
- **The round-7 Minor residuals that remain:**
  - R7-12 → R8-25 (Nit);
  - R7-11 → R8-27 (Nit);
  - R7-16 → R8-5 (Minor, needs a spec choice);
  - R7-18 → R8-1;
  - R7-19 → R8-14 and R8-15;
  - R7-21 → R8-13;
  - J1 r7 N-1 (`export`'s spend line) is fixed, but its `member --for-spend` twin is R8-3;
  - J1 r7 N-6 → R8-23.

## J8 matrix summary

- **The matrix:** 22 card kinds, 8,477 cells per run. It was run twice: `matrix_run1.tsv` and `matrix_run2.tsv` are byte-identical. The group runs (AG, SL, misc, CH) and the repro outputs are identical across runs too. A run takes 65-69 s on 4 CPUs.
- **Its axes:**
  - **card kinds:** fingerprinted (FP, FPo, FPt, FP1), `--no-fingerprints` (NF, NFo, NFt), declared 00000000 (Z), seat maps (SM, SMnf, SW, SWnf), same-seed, hot (HOT, HOTR, HOTR_wrong), the heir modes (FPex/NFex, FPop/NFop, FPm/NFm), passphrase (PP), the upgrades (UK, UPK, UPKnf, UFP) and the forged record (CHXO), with `_o` other-family twins;
  - **inputs:** W1-W15, `--seat-check` SC1-SC9 and variants (SCF, SCFall, SCme …), and the accept flags A0x-A9;
  - **verbs:** `v`, `m`, `p`, `d`, `a`, `s` and `x`;
  - **groups:** AG (`--against`), SL (seat lines), UG, CR, CH, HF and damage.

| Outcome (wrong inputs) | Cells |
|---|---|
| refused (r) | 6,295 |
| right wallet; the wrong key was ignored or set aside (=) | 474 |
| warns, naming the seat (w) | 64 |
| "passed, but …" (B) | 23 |
| plain pass (P) | 32 |
| output differs from the truth (!) | 28 |

Right inputs: = 793, P 120, B 19, r 618 (spec refusals: no values given, or records in `s`/`x`), w 6, ! 5.

- **Every wrong-input P and ! cell was examined, and none is a wrong key passing:**
  - **SCFall and SCFallS on NF-family cards.** Another family's complete kit (plates plus values) on a `--no-fingerprints` card that is byte-identical across families (set id 84baa2c442bb0fb5). That is another wallet of the same card. It is inherent (E56's R6-1 root) and by ruling. With the user's own seed it is refused.
  - **UK, UPK and UPKnf (keyed cards).** Wrong plates are set aside. The `--as policy` `!` cells differ only in xpub serialization (parent fingerprint and depth); the key and chain code are equal.
  - **UFP.W12:** the shared-path xpub is the witness key, a genuine match.
  - **HOT.R0p.x:** no seed, so no hot-child bundle entries. Expected, and the export says so.
- **The group runs:**
  - **AG:** 51 of 374 cells pass. Each is a genuine match or carries a qualifier ("by fingerprint only", "by template and origin paths only"). The fingerprint-only qualifier is R8-7.
  - **SL:** SL7, SL8, SL11 and SL12 pass by spec PR 31 M-3.
  - **UG:** only UG6n passes, and **CR:** only CR5 and CR15 pass. Both are the PR 50 ruling: forged keys with no seat seed.
  - **CH:** every wrong child is refused.
  - **HF:** the heir file is written for right inputs, and for HF4 (laundered plate, no values), whose file carries "nothing on this card ties seat @1".
- **The `sc:` construction:** J8's independent `sc.py` matches every kit-note value, with 0 mismatches. J1 and J6 reproduced the manual's and spec's three vectors independently.

## New findings: C0 / I1 / M18 / N11

✔ marks an item the thread re-ran itself. "(checked)" marks a file:line citation verified against 041d90d. Where a report's line had drifted, the corrected line is given.

### Important

#### `create`: the typed numbering

**R8-1 ✔ `create`'s new plate lead ("these keys are mk1 plates … bind each by its seat's typed number") is unqualified. For plates the holders minted at their typed numbers' paths, following it mints with exit 0 and puts heidi in victor's `older(52560)` branch (J2 N1; R7-18's fix).**
- **Severity:** Important ✔ (confirmed by the thread, re-running J2's `repro8.sh N1`). **Class:** Bug: `mr`'s own advice gives a silently wrong card. This is R6-2's class, reached through the plate branch.
- **Repro:** `cd /home/claude/journeys/work/J2-r8 && bash repro8.sh N1`. The script:
  ```
  MR=/home/claude/mnemonic-refugium/target/debug/mr
  # each holder exports at m/270028'/1'/j', j = their typed number (kc_typedpaths.keys),
  # and mints their own mk1 plate with the set's stub 4e50fe02 (tp_0..tp_4.txt)
  B=(create --network testnet "$(cat tmpl.txt)" --height 916000 --time 1759300000 --slots slots_c.txt --delta-blocks 65536 --no-other-cards-on-these-paths --seeds "$(cat seedsc.txt)" --role alice=creator:C --role bob=cosigner:I --role carol=cosigner:E --role heidi=heir:A --role victor=heir:J --reorder-slot --far-slot --lockup-slot)
  $MR "${B[@]}" --keys "@0=$(cat tp_0.txt)" "@1=$(cat tp_1.txt)" "@2=$(cat tp_2.txt)" "@3=$(cat tp_3.txt)" "@4=$(cat tp_4.txt)" 2>&1 | tail -1
  $MR "${B[@]}" --keys "@1=$(cat tp_0.txt)" "@2=$(cat tp_1.txt)" "@0=$(cat tp_2.txt)" "@4=$(cat tp_3.txt)" "@3=$(cat tp_4.txt)" | sed -n '/^role table/,/^from now/p'
  ```
  The template is `wsh(or_d(multi(2,@1,@2,@0),or_i(and_v(v:pkh(@4),older(52560)),and_v(v:pkh(@3),after(1300000)))))`. heidi is `@3` and victor is `@4`.
- **Observed:**
  - The first run is refused with the lead, unqualified: "these keys are mk1 plates, which `mr` mints at their stored seats' paths: bind each by its seat's typed number, as its line names (typed @1 = stored @0, …); … typed @4 (stored @3): plate 5 is at m/270028'/1'/4' …; bind it `@3=`; typed @3 (stored @4): plate 4 is at m/270028'/1'/3' …; bind it `@4=`".
  - These plates have no kit line: the holders minted them.
  - The rebind mints with exit 0 and no warning: "@3 (typed @4): letter A, fingerprint 00c725a4, …: alone after `older(52560)`" and "@4 (typed @3): letter J, fingerprint 16f26112, …: alone after `after(1300000)`". The co-signers are permuted too. The seeds and roles were given, and nothing notices.
- **Why:**
  - `mr`'s own plates bound by their stored number (R7-18's case) and holder-minted plates at their typed paths are the same input to `create`: in both, the plate given `@j=` sits at m/…/j'.
  - The stub cannot tell them apart. It is the template-and-path policy id, so both sets carry 4e50fe02.
  - So `is_plate()` is no evidence that the R7-18 case holds.
  - For records, the same input gets the qualified lead ("export each key at its stored seat's path … if each `@j=` names its key's holder; otherwise bind …"). Plates lost that qualification.
- **Expected:** a lead that covers both causes, as the record lead does. For example: "these are at their typed numbers' paths, but the path convention numbers seats in the stored numbering (…): if they are the kit plates `mr` printed (each kit line `kit mk1 plate for seat @i (typed @j)`), bind each by its typed number (`@2=` …); if each holder minted theirs at their own typed number's path, re-mint each at its stored seat's path (`mk encode … --origin-path m/270028'/1'/<stored>'`); a rebind moves holders between branches". Keep the per-key clauses as "if it is `mr`'s kit plate, bind it `@j=`".
- **Code:**
  - `crates/mr-cli/src/create.rs:1273-1293` (checked): the `typed_path_plates` branch, with its comment "so the plates were bound by the stored number". Qualify it as at `:1294ff`, and keep the "re-mint at the stored path" remedy.
  - `crates/mr-cli/tests/jf7_items.rs:121` pins the unqualified text.
  - Better still: when the seeds of the plates' holders are in the run (they were here), seat each plate by the seed that derives it, and refuse a rebind that moves a holder between branches.
- **Manual:** L2564 ("When every such key is an mk1 plate (`mr`'s own kit plates …)") changes in lockstep.

### Minors

#### Seat checks in printed recipes and refusals

**R8-2 No heir recovery line uses the bag sheet's or kit notes' `--seat-check` values, so a wrong bag plate exports a foreign wallet with exit 0, and the remedy given ("compare … with the seat holder's") is one an heir cannot use (J3 F1; merged: J2 N4, J7 N3, J1 §4).**
- **Severity:** Minor (J3), **close to Important; needs spec text.** **Class:** Friction, code with spec. No wrong key reaches a spend: a foreign plate's descriptors find nothing, and given the value, `export` refuses at once.
- **Where:**
  - the sealed bag label's recipe (`mr verify MR1_CARD … --digest D`, then `mr export MR1_CARD --seeds … --keys THEIR_KIT_MK1_PLATES …`) prints two lines above the sheet's values ("give it to every `mr member`, `mr address`, `mr verify` and `mr export`");
  - the open kit's note;
  - the executor-mode heir's note and the executor's own note, though the executor's kit carries the values (J2 N4, J7 N3, J1 §4).
- **Repro (J3):** `wrong.plate0` is carol's key at m/270028'/1'/0', stamped 587b44d1.
  ```
  cd /home/claude/journeys/work/J3-r8; . ./env.sh
  $MR export $OHCARD --network testnet --seeds "$BMS" --keys "$(cat wrong.plate0)" --height 1300000 --time 1989700000 2>/dev/null | grep '^seat @0'; echo "exit ${PIPESTATUS[0]}"
  $MR export $OHCARD --network testnet --seeds "$BMS" --keys "$(cat wrong.plate0)" --seat-check e09ef11b3e129c96:@0=sc:670f-e8f8-5954-a5f6-8b4d-0c45-4d38-ea8c --height 1300000 --time 1989700000 2>&1 >/dev/null | grep '^mr:'
  grep 'bag label' kit_oh_bob_sealed.txt | grep -c -- --seat-check
  ```
  J2's executor case: `cd /home/claude/journeys/work/J2-r8`, then `$MR export "$(cat card23.txt)" --network testnet --seeds "$(cat seed_heidi.txt)" --keys "$(cat p23_0.txt)" "$(cat p23_1.txt)" "$(cat p23_2.txt)" "$(cat p23_3.txt)" --height 1300000 --time 1790000000 | grep '^seat'`.
- **Observed:**
  - The first run gives "seat @0: filled by plate 1, sc:6483-2ff1-… (nothing on this card ties this key to this wallet: compare this seat check with the seat holder's before any deposit)", exit 0.
  - With the value, the second run refuses: "plate 1 has sc:6483-…, not `--seat-check` value 1: its key half differs".
  - The `grep -c` gives 0.
  - Years after the owner's death there is no holder to ask and no deposit to come. The "a scan that finds nothing is not proof" list never mentions the sheet's value.
  - **Passphrase sub-case:** the label sends a passphrase heir to "the mk1 plate of it in a helper's, a co-signer's or another kit", without that kit's value for the seat.
- **Expected:**
  - The label, open-kit and executor recovery lines carry the values: `--seat-check SHEET_VALUES`, or the values themselves (the kit knows them when it prints the label). Gloss: "the `--seat-check` values on the sheet in this bag (this kit's notes; executor carol's kit notes)".
  - The label's `verify --digest` step may also take `--seeds … --keys … --seat-check …`, so that an opened bag ends in "verify: passed".
  - In `export` and `member --for-spend`, the untied line adds ", or give the `--seat-check` value your kit notes or bag sheet give for it".
  - The no-funds list adds "a plate of another wallet: give the `--seat-check` values your kit notes or bag sheet give".
  - The passphrase clause adds ", with that kit's `--seat-check` value for the seat".
- **Code:**
  - `crates/mr-codec/src/kits.rs:2651-2652` (checked; bag label), `:2311-2312` (checked; open note), `:2292-2295` (checked; the executor-heir `export` line) and `:2322` (checked; the executor's note);
  - `crates/mr-codec/src/seating.rs:1391-1395` (checked; the untied line, spec-verbatim L12037-12040);
  - `crates/mr-codec/src/export.rs:634-646` (checked; the scan-finds-nothing list).
- **Spec:** §5c's label, open-note and executor texts, and L12037-12040 (see Spec items).

**R8-3 `member --for-spend`'s recipe commands, steps (1) and (4), drop the run's `--seat-check` values; `export`'s spend line keeps them (J3 F2; merged: J4 N1, J6 N1; residual of round-7 J1 N-1).**
- **Severity:** Minor. **Class:** Bug (a rerun loses its input).
- **Repro (J4):**
  ```
  cd /home/claude/journeys/work/J4-r8; . ./env.sh; loadset c5t.out g5t 1
  SCB=($(grep -o -- "--seat-check b7f97088d6f37cdd:@[0-9]=sc:[-0-9a-f]*" bob.c5t.kit))
  $MR member "${C[@]}" $N $T --epoch 0 --slot 0 --for-spend --seeds "$SB" --keys "${GX[@]}" "${SCB[@]}" 2>&1 >/dev/null | grep -o '`mr member [^`]*`' | grep -c -- --seat-check
  ```
  J3's repro is `sh spend_oh_sc_run.sh 2>&1 >/dev/null | grep -c 'save the JSON.*--seat-check'` (gives 0), then `sh step30.sh 2>&1 >/dev/null | grep '^seat @0'`. J6's is the `member $(cat hot1.card) … --for-spend --compromised … --seat-check cf3f0a5dfb9beee2:@1=sc:90cb-…` line in J6 N1.
- **Observed:**
  - 0 of the 2 printed `mr member` commands carry `--seat-check`.
  - The spend run says "seat @0: filled by plate 1, tied by `--seat-check`". Its step (1) line, run as printed, says "filled by plate 1, sc:670f-… (nothing on this card ties this key …)". So at the import and signer-registration steps, a seat the previous command called tied is called untied again.
- **Expected:** the recipe's `tail` carries every value the run was given (`--seat-check SETID:@i=sc:…`), as `export`'s spend line does.
- **Code:** `crates/mr-cli/src/member.rs:466-482` (checked; `let mut tail = vec![tip_flags]` at :468 gets the tip, `--keys`, `--keys-file KEYS_FILE` and `--seeds` only). `checks` (`:248`) already holds the values. Reuse the builder at `crates/mr-cli/src/export.rs:2722-2757` (checked; `--seat-check {set_id}:@{i}={value}` at :2757). Add a row: `--for-spend` with a value, whose steps (1) and (4) carry it.
- **Manual:** L3018-3022 ("ties the seat on the spend run as it did on this one") holds only once this is fixed.

**R8-4 The `--seat-check` refusals do not use what the run knows: a wallet-half mismatch never names the seats no value covers, never says "copied wrong", and a value given under the wrong seat number is called a wrong key (J4 M1; merged: J8 N5, J1 N-2).**
- **Severity:** Minor (J4 M1). **Class:** Friction, code-fixable. The refusals themselves are right: every case exits 1.
- **Repro 1 (a wrong seed on the NF card, J4):**
  ```
  cd /home/claude/journeys/work/J4-r8; . ./env.sh; loadset cNF.out gNF 1
  awk '/^kit bob/{f=1} f&&/^kit [a-z]+ \(/&&!/^kit bob/{exit} f' cNF.out > bobNF.kit
  SCB=($(grep -o -- "--seat-check f49092f44806f154:@[0-9]=sc:[-0-9a-f]*" bobNF.kit))
  $MR verify "${C[@]}" $N --seeds "$SB2" --keys "${GX[@]}" "${SCB[@]}" 2>&1 | tail -3
  ```
- **Repro 2 (the forged `create` key at an open heir's seat):** J4 M1's second block (`cX.out`, `dave.cX.kit`); also `python3 /home/claude/journeys/work/J8-r8/repro/repro_new.py N5` (CHXO, and a one-digit wallet-half typo).
- **Repro 3 (the right value under the wrong seat number, J1):** `cd /home/claude/journeys/work/J1-r8 && . ./env.sh`, then `$MR $N export $(cat card_wsh.txt) --seeds "$(cat msB.txt)" --keys "$(cat mkA0.txt)" $T --seat-check e09ef11b3e129c96:@1=sc:670f-e8f8-5954-a5f6-8b4d-0c45-4d38-ea8c`.
- **Observed:**
  - **Repros 1 and 2:** every given value gets "the key half matches, but a key differs at another seat, or the value was made for another wallet of this template; compare each seat's value with its holder's, and look for the seat whose key half differs; if none does, do not deposit until each holder's full value matches".
    - Every key half the run can see matches, so there is nothing to look for.
    - The one seat with no value is never named. For bob that is his own seed's seat @1, the likeliest cause; for dave it is @3, where the forged key sits.
  - **The J8 typo case:** the text never says "or the value was copied wrong".
  - **Repro 3:** "seat @1: seed 1 has sc:2c2a-…, not `--seat-check` value 1: its key half differs … check the value against the seat holder's (and the seed's passphrase); or leave the value out". The value is exactly seat @0's in this run.
- **Expected:**
  - **Wallet half:** keep the spec's text and add a clause when every given value's key half matched: "the only seats no value covers are @1 (seed 1): a wrong seed or passphrase there, or a key at seat @1 other than the one the values were made with: compare seat @1's seat check, sc:881d-… (printed above), with the one the creator's run printed". This names nothing as wrong (spec L18779-18784). Add "or the value was copied wrong: re-read it".
  - **Key half:** when the value equals another seat's full value in the run, say "`--seat-check` value 1 is seat @0's seat check: give it as `@0=`", as the `bind it @1=` hint does for plates.
- **Code:** `crates/mr-codec/src/seating.rs:1715-1760` (checked; `value_check`: the key-half text at :1753, the wallet-half text at :1758).
  - For the wallet half, list `i` where `seats[i].is_some() && !checks.contains_key(i)`, with `f.filler.text()`.
  - For the key half, test `all.iter().position(|v| v == check)` before building the text.
- **Spec:** L18779-18784 and L6537 pin the base text; the clauses are additions (see Spec items). J1 §4 also suggests "or a value from this card's kit on another network" for the key-half text, since testnet and mainnet cards share a set id.

**R8-5 On a `--no-fingerprints` card, a co-signer whose seed and kit `--seat-check` values all match in full is still refused, "not confirmed" / "nothing on this card checks its seed" (J4 M2; residual of R7-16).**
- **Severity:** Minor. **Class:** Friction / Bug (the run already proves the seed). **Needs a spec choice** (see Spec items).
- **Repro:**
  ```
  cd /home/claude/journeys/work/J4-r8; . ./env.sh; loadset cNF.out gNF 1
  SCB=($(grep -o -- "--seat-check f49092f44806f154:@[0-9]=sc:[-0-9a-f]*" bobNF.kit))
  $MR verify  "${C[@]}" $N --seeds "$SB" --keys "${GX[@]}" "${SCB[@]}" 2>&1 | tail -3
  $MR address "${C[@]}" $N $T --epoch 0 --slot 0 --index 0 --seeds "$SB" --keys "${GX[@]}" "${SCB[@]}" 2>&1 | grep '^mr:'
  ```
- **Observed:**
  - `verify` ties @0, @2 and @3, then "mr: seat @1 is not confirmed: give its device record, exported at m/270028'/1'/1', or mk1 plate with --keys", exit 1.
  - `address` says "mr: seat @1 is unconfirmed: nothing on this card checks its seed; give its plate or device records, or pass --accept-unconfirmed-seeds", exit 1.
  - Each value's wallet half hashes every seat's key, @1's included (spec L18758). The same run with bob2 is refused at the wallet half (R8-4, repro 1), so the values do test seat @1's key. "Nothing on this card checks its seed" is false here.
- **Expected:**
  - A seed-filled seat with no value of its own counts as tied when at least one given value matches in full: "seat @1: seed 1, tied by the wallet half of `--seat-check` value 1". The refusal stays for a run with no values.
  - Or, if the spec keeps review r234 M-1's reading ("a 64-bit half that matches does not vouch for this seat's key"), the text says why instead of "nothing checks".
- **Code:** `crates/mr-cli/src/verify.rs:712-743` (`unconfirmed_seed_seats`); `crates/mr-codec/src/error.rs:1499` (checked; "unconfirmed: nothing on this card checks …"); `crates/mr-codec/src/seating.rs:1715-1760` (`value_check`: return the full matches so that the seed seats they cover can be marked tied).

**R8-6 A creator-only set that has lost a seed can never tie that seat's extra plate: `verify` and `address` send the user to `--seat-check` values that no kit note or plate label holds, and to a re-mint that prints none either (J7 F1).**
- **Severity:** Minor. **Class:** Bug. The only exit left ("compare this plate's seat check with the seat holder's") invites pasting the plate's own value back, which ties any plate and undoes R7-1's protection.
- **Repro:**
  ```
  cd /home/claude/journeys/work/J7-r8
  ./mr --network testnet verify $(cat cardm.txt) --seeds "$(cat bob.ms),$(cat carol.ms)" --keys "$(cat xm_0.txt)"
  ./mr --network testnet address $(cat cardm.txt) --epoch 0 --slot 0 --index 0 --height 916000 --time 1759300000 --seeds "$(cat bob.ms),$(cat carol.ms)" --keys "$(cat xm_0.txt)"
  grep -c seat-check cm.out rmm.out; grep '^extra plate, set' cm.out
  ```
- **Observed:**
  - `verify` exits 0 with "passed, but seat @0 is only filled … (if they give none, the value `mr verify` with that seat's seed prints …)". That seed is the lost one.
  - `address` exits 1: "… they predate seat checks: re-print them from the kit's re-mint note".
  - The re-mint (`rmm.out`) prints 0 values again: a loop.
  - The label reads "extra plate, set 31713e4101c1a6f6, seat @0, seed C: keep away from seed C".
- **Expected:**
  - Each extra plate's label, or its placement line, carries its seat check: "extra plate, set 31713e41…, seat @0, seed C, sc:8d1d-a199-…: keep away from seed C". The label is stored with another seed's plate, so E57 owner choice 1 (no value beside the seed it tests) still holds.
  - The refusals name that route on a set made without kits, and no longer claim the notes predate seat checks.
- **Code:**
  - `crates/mr-codec/src/kits.rs:1143-1149` (checked; `ExtraPlate::label`) and `:1152-1163` (checked; `placement`). `Kits` has `seat_checks()` at `kits.rs:925` (checked).
  - `crates/mr-codec/src/kits.rs:2548` (checked; `seat_check_values` skips every seat the kit holds a seed for);
  - `crates/mr-cli/src/seat.rs:788` (checked) and `crates/mr-cli/src/verify.rs:829-833` (checked).
  - Add a row: a creator-only set with seed C lost, where `address --seat-check` with the label's value hands out the address.
- **Spec:** §5c's extra-plate label (L3135-3141).

#### Seating and the wrong-key checks

**R8-7 `verify --against` never compares the md1's xpubs with the keys the run holds: a forged upgrade passes as "not checked, since this card carries none", and a true match on a no-fingerprints card is refused (J8 N1).**
- **Severity:** Minor, **close to Important.** It is kept at Minor because the pass is qualified and names the seats. **Class:** Bug (missing check).
- **Repro:** `cd /home/claude/journeys/work/J8-r8 && python3 repro/repro_new.py N1`.
- **Observed:**
  - **N1a:** a forged upgrade (forged keys and witness, no seeds; the PR 50 ruling) gives a card byte-identical to the true UFP card (set ffe3b2de32b9d86a). `verify` of it with the forged plates and forged kit values, `--against` the true keyed md1, exits 0: "verify: passed, but the md1 card was compared at seats @0, @1, @2 and @3 by fingerprint only: the md1 card's xpubs there are not checked, since this card carries none". The run holds every seat's xpub from its plates, and all four differ from the md1's.
  - **N1b:** on the NF card, alice's seed, device record, plates and values `--against` her own keyed md1 give rc 1: "member (0, 0) cannot be compared with the md1 card at seat @0: the md1 card carries its xpub, and this card neither keys it nor declares its fingerprint".
- **Expected:** where the md1 carries an xpub at seat @i and the run has seated a key there (seed, plate or record), compare the chain code and key. Refuse a difference by naming the seat, and count a match as compared by xpub.
- **Code:** `crates/mr-cli/src/verify.rs:381` (checked; `check_against` takes only the card's `Descriptor`), `:214` (checked; `against_mixed`), the call sites `:522` and `:612`, and the texts at `:351-354` (checked). Pass the run's seating in, and use it before the fingerprint and template fallbacks.

**R8-8 In `member --for-spend` and `export`, the `RecordNotAKey` refusal misleads three ways: it says records are keys "only in `create`, `upgrade` and `verify`", it refuses a device record that equals the given seed's key, and its `mk encode` offer has no compare clause and stamps a fingerprint on a `--no-fingerprints` card's plate (J8 N2; merged: J4 N2).**
- **Severity:** Minor (J8 N2). **Class:** Friction / Bug in the remedy. No funds are at risk: a plate minted from a forged record is only "filled", and any value comparison catches it.
- **Repro:** `python3 /home/claude/journeys/work/J8-r8/repro/repro_new.py N2`. J4's: `cd /home/claude/journeys/work/J4-r8; . ./env.sh; loadset c5.out g5 1; $MR export "${C[@]}" $N $T --keys "${GX[@]}" "$(cat rFORGE.rec)" 2>&1 | grep '^mr:'`, then the same record in `address … --index 0`.
- **Observed:**
  - On the NF card, `member` and `address` use the device record to confirm the seed (rc 0). `member --for-spend` and `export` with the same keys give rc 1: "record 1: `export` takes mk1 plates as keys; a `[fingerprint/path]xpub` record is a key only in `create`, `upgrade` and `verify`: give the seat's mk1 plate … `mk encode --xpub tpubDCC2… --origin-fingerprint fe1220d6 --origin-path "m/270028'/1'/0'" --policy-id-stub b8b06dc8`".
  - The record is the given seed's own key, and the seed already fills the seat.
  - The mint is fingerprinted on a card whose plates are `--privacy-preserving`.
  - With J4's `rFORGE.rec` (carol's xpub, bob's fingerprint), `export` offers the `mk encode` line with no "once its seat check matches the seat holder's" clause. `address` has that clause. Manual L311-322 documents its absence ("it carries the record's own fingerprint"), a reason that no longer holds after R7-1.
- **Expected:**
  - A record whose key equals a given seed's key at that seat is accepted as a confirmation, or the refusal says "drop record 1: seed n fills seat @i here".
  - The verb list includes `member` and `address` confirmation.
  - On a no-fingerprints card the offer mints with `--privacy-preserving`.
  - The offer carries `address`'s compare clause.
- **Code:** `crates/mr-codec/src/plates.rs:2125-2160` (checked; `keys_for`/`keys_for_card`, `RecordNotAKey` at :2149, minted with `k.fingerprint` unconditionally); `crates/mr-codec/src/error.rs:1018-1021` (checked; the text at :1020) and `:3542-3549` (checked; `record_not_a_key_tail`).
- **Manual:** L311-322 changes with the fix.

**R8-9 `verify --seat-lines`, the gate `create` names for a typed letter, answers a wrong letter with "give this kit's own seed for this letter (its ms1 plate is labelled J)", a loop; card `verify` names the wrong letter (J3 F3).**
- **Severity:** Minor. **Class:** Bug (verbs disagree).
- **Repro:** `ohJ.out` is from `create … --seat-map C,J --accept-typed-letter @1` (bob's seed is I). `bobJfp_lines.txt` holds its seat-key line.
  ```
  cd /home/claude/journeys/work/J3-r8; . ./env.sh
  $MR verify --network testnet --seeds "$BMS" --seat-lines bobJfp_lines.txt
  $MR verify $(grep -A1 '^card:' ohJ.out | tail -1 | tr -d ' ') --network testnet --seeds "$BMS" --keys "$P0" 2>&1 | tail -1
  ```
- **Observed:**
  - The seat-lines run gives "mr: seat @1, letter J: no given seed has this letter; give this kit's own seed for this letter (its ms1 plate is labelled J)". The plate given is the one labelled J. The line carries fingerprint a18436a0, his seed's, and his seed derives the line's xpub.
  - Card `verify` says exactly what is wrong: "card letter J for seat 1 is wrong: seed 1, letter I, has its fingerprint; re-engrave the card before any deposit".
  - On a `--no-fingerprints` card the seat-lines text is the same, and the sealed kit's `NOFP_LETTER_NOTE` lists only card-verify texts.
- **Expected:**
  - Before refusing on the letter, look for a given seed whose fingerprint is the line's, or that derives the line's xpub at its path. If one is found: "seat @1's line gives letter J, but seed 1 (letter I) has its fingerprint a18436a0 and derives its xpub: the card gives seat @1 a wrong letter: tell the creator, who mints the card again with the right `--seat-map` (here I) and replaces it in every kit", exit 1.
  - Add this text to `NOFP_LETTER_NOTE`'s list for sealed and executor-mode kits.
- **Code:** `crates/mr-codec/src/seatkey.rs:390-405` (checked; the letter filter, then `SeatLineNoSeed` at :402, before the fingerprint check at :406); `crates/mr-codec/src/error.rs:1641-1650`; `crates/mr-codec/src/kits.rs:59` (checked; `NOFP_LETTER_NOTE`).

**R8-10 On a hot card minted from the wrong child's record, the creator's own parent seed is refused as "no seed and no plate given" (J8 N3).**
- **Severity:** Minor. **Class:** Friction (misleading refusal). The checklist's parentage check catches the card itself.
- **Repro:** `python3 /home/claude/journeys/work/J8-r8/repro/repro_new.py N3`. HOTR_wrong (set 18b281987092ce0f) was minted from child 24/1's records with child 24/0's word 1.
- **Observed:** alice's `verify` and `member`, with parent seed A (no passphrase), the kit plates and the values, give rc 1: "seat @2, letter J: no seed and no plate given: the hot seat is child 24/0 of seed A: give the hot child's own words, or its parent seed …". She gave the parent seed. Its child 24/0 has fingerprint 2e5a6fa3, and the card declares 35266b1c.
- **Expected:** "seed A was given, but its child 24/0 has fingerprint 2e5a6fa3, not the card's 35266b1c". Then list the causes: a passphrase on the parent, the wrong child index, or a card minted from another child's record. For the last, send the user to the checklist comparison.
- **Code:** `crates/mr-codec/src/seating.rs:1282-1300` (checked; `filled_descriptor` raises `SeatMissing` without knowing that a parent was tried) and `:1271` (checked; `hot_text`); `crates/mr-codec/src/error.rs:3593-3640` (checked; `seat_missing_text`, "no seed and no plate given" at :3607) and `:3516` (checked; `hot_rederive`). Carry a "parent given, child mismatched (fp X vs Y)" variant through to the message.

#### `create` and the guard

**R8-11 `--check-all-epochs` (and any hand-out past slot 0's last epoch) fails with "member (E, 0) is invalid …" whenever a row outlives slot 0, masking the real refusal of other rows (J2 N2).**
- **Severity:** Minor. **Class:** Bug. It predates PR 60: `reorder_at`'s `ev.member_paths(e, 0)?` dates from b7fc627. The cap (about epoch 13) hides it, so only `--check-all-epochs` and far-epoch hand-outs reach it. **Needs a spec choice** (see Spec items).
- **Repro:** `cd /home/claude/journeys/work/J2-r8 && bash repro8.sh N2`. The script:
  ```
  MR=/home/claude/mnemonic-refugium/target/debug/mr
  # tsmall.txt: wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),after(1000000)),and_v(v:pkh(@2),after(1100000)))))
  # rsmall.txt: keep keep off   (slot 1 turns the latest heir off)
  S=(create --network testnet "$(cat tsmall.txt)" --height 916000 --time 1759300000 --keys-file ksmall.keys --delta-blocks 65536 --no-other-cards-on-these-paths --seat-map C,A,J --role alice=creator:C --role heidi=heir:A --role victor=heir:J --slots rsmall.txt)
  $MR "${S[@]}"                       # exit 0, set 35c3fafd573ecea2
  $MR "${S[@]}" --check-all-epochs    # exit 1
  $MR address "$(cat cards.txt)" --network testnet --epoch 7613 --slot 1 --index 0 --height 916000 --time 1759300000 --beyond-horizon --seeds "$(cat seed_alice.txt),$(cat seed_heidi.txt),$(cat seed_victor.txt)"
  ```
- **Observed:**
  - The capped run mints ("slot 0 ends at epoch 7,612 … slot 1 ends at epoch 7,614").
  - `--check-all-epochs` gives "mr: member (7613, 0) is invalid: a lock is outside its kind's range, so it has no script (spec §5)", exit 1. That is a member nobody asked for, and there is no remedy.
  - On the 16-unit table (`rbR.txt`), the same error (`member (7599, 0)`) replaces row 31's real reorder refusal.
  - `address --epoch 7613 --slot 1`, a valid member, is refused with the same line.
- **Expected:**
  - Past slot 0's last valid epoch E_0 there is no slot-0 order to keep. Skip the slot-0 comparisons there (reorder, far-lock and lock-up window), or compare against slot 0 at E_0.
  - A slot-0 `InvalidMember` never escapes as the verdict on row s.
  - Meanwhile, name the row and the cause: "slot 1 is valid to epoch 7,614, past slot 0's last epoch 7,612: …".
- **Code:** `crates/mr-codec/src/guard.rs:1492-1500` (checked; `reorder_at`), and the same `ev.member_paths(e, 0)?` at `:1909`, `:2090`, `:3560` and `:3616` (checked); `swept_epochs` at `guard.rs:952` (checked): cap the slot-0 comparisons at min(E_s, E_0).

#### Hand-out (`member`)

**R8-12 `member --as md1` prints an `md descriptor` command that md 0.20.3 refuses (exit 1) whenever a seed or record fills one seat and a plate another, while `mr` says md "prints" the descriptor without that seat's key (J1 M-1).**
- **Severity:** Minor. **Class:** Bug (cross-tool). It hits the creator's, a co-signer's and an open heir's own kit run.
- **Repro:**
  ```
  cd /home/claude/journeys/work/J1-r8 && . ./env.sh
  SC1="e09ef11b3e129c96:@1=sc:2c2a-a7d6-d466-dfb9-2261-fbc8-56c3-2841"
  $MR $N member $(cat card_wsh.txt) --epoch 0 --slot 0 $T --seeds "$(cat msA.txt)" --keys "$(cat mkB1.txt)" --seat-check $SC1 --as md1 > md1.out 2> md1.err
  grep 'seats only' md1.err
  PATH=/home/claude/tools/bin:$PATH sh -c "$(grep '^md descriptor' md1.out)"; echo $?
  ```
- **Observed:**
  - `mr` prints `md descriptor md15p874… --network testnet --from-mk1 mk1qp9utyp… mk1qp9utyp… --seat '@1=2f164'`, and says "the `md descriptor` command seats only the plate-filled seats (@1): seat @0 stays without its key in what it prints".
  - md exits 1: "seating refused: this card set does not seat. Completeness is total: every slot must be filled … 1 slot(s) unfilled … @0 [587b44d1/270028'/1'/0']".
  - md's `--help` agrees: `--seat` "never fills a missing-card gap", and `--key` cannot be used beside md1 phrases.
- **Expected:** never print a command the sibling refuses as printed. Either:
  - (a) print md's template form when any seat is seed- or record-filled. J1 checked that it runs and gives the same `#rm3e6pty`: `md descriptor --template 'wsh(or_d(pk(@0/**),and_v(v:pkh(@1/**),after(1260000))))' --network testnet --key "@0=[587b44d1/270028'/1'/0']tpub…" --key "@1=[a18436a0/270028'/1'/1']tpub…"`, with md's `--chain` for members other than (0, 0); or
  - (b) print no md command and say why: "md needs a plate for every seat: give seat @0's mk1 plate to get one".
- **Code:** `crates/mr-cli/src/member.rs:684-711` (checked; `partial_md_note`) and the builder at `:669` (checked).
- **Spec/manual:** spec L9203-9208 and manual L1206-1209 state a behaviour md 0.20.3 does not have.

#### Kits (`upgrade`)

**R8-13 On an `upgrade` set whose md1 keys seats, the bag step's re-mint command (the R7-21 fix) cannot run: `mk encode --from-md1` refuses every keyed md1, and `md decode` shows no xpub (J5 M1).**
- **Severity:** Minor. **Class:** Bug: dead-end recovery advice, new text from the R7-21 fix.
- **Repro:**
  ```
  . /home/claude/journeys/work/J5-r8/env.sh; cd $W
  $MR upgrade $(cat w.keyed) $COMMON --no-other-cards-on-these-paths > cardK.out 2>cardK.err
  grep -o 'or, on an `upgrade` set, the plate of seats[^;]*' cardK.out
  awk '/^\(0, 0\) md1 card/{f=1;next} f&&/^  md1/{gsub(/ /,"");print;next} f{exit}' cardK.out > k00.md1   # 6 strings
  $MD decode $(cat k00.md1) | head -8
  $MK encode --xpub $(cat xa) --origin-path "m/48'/1'/0'/2'" --origin-fingerprint 587b44d1 --from-md1 "$(tr '\n' ' ' < k00.md1)"
  $MK encode --xpub $(cat xa) --origin-path "m/48'/1'/0'/2'" --origin-fingerprint 587b44d1 --from-md1 $(sed -n 1p k00.md1)
  $MK encode --xpub $(cat xa) --origin-path "m/48'/1'/0'/2'" --origin-fingerprint 587b44d1 --policy-id-stub dd28a664   # works
  ```
- **Observed:**
  - The clause reads "… from the md1 with `mk encode --xpub XPUB --origin-path PATH --origin-fingerprint FP --from-md1 MD1` (XPUB, PATH and FP the seat's, as `md decode` of the md1 shows them)".
  - mk refuses both ways: "codex32 decode error: character '1' not in codex32 alphabet" for the six strings as one value, and "wire-format version mismatch: got 9, expected 4" for one string. A keyed md1 is always a chunk set.
  - `md decode` prints no xpub; only `md descriptor` does.
  - The same run already prints the working stub, "(0, 0) stub: dd28a664", and full "kit mk1 plate for seat @i" lines. A plate from `--policy-id-stub dd28a664` passes `verify`.
- **Expected:** "from the md1 with `mk encode --xpub XPUB --origin-path PATH --origin-fingerprint FP --policy-id-stub dd28a664` (XPUB, PATH and FP the seat's, as `md descriptor` of the md1 shows them)". Or point to the kit's own "kit mk1 plate for seat @i" lines.
- **Code:** `crates/mr-codec/src/kits.rs:2440-2448` (checked; `bag_step`'s `from_md1` format string). Add a row that runs the printed `mk encode` line on a keyed upgrade (cardK's shape).
- **Spec/manual:** spec L7214-7215 and L11015-11016; manual L2320. mk's lack of chunked `--from-md1` input is listed under Not mr.

#### Hot family

**R8-14 The parentage pass still says "seed C, with its passphrase, has master fingerprint 587b44d1: add this line to the creator's kit notes" in the same run whose R7-19 warning says that fingerprint "is not the one to keep" (J6 M1).**
- **Severity:** Minor. **Class:** Bug (contradictory advice). The stdout line is the one the user copies into the kit. From then on the kit's offline passphrase test fails on the right passphrase and passes on none.
- **Repro:**
  ```
  cd /home/claude/journeys/work/J6-r8; . ./env.sh; mapfile -t HN < hk0np.txt
  printf 'phone\n' | $MR create --template-preset owner-heir $T --keys "@1=$(cat Kh193.txt)" --role alice=creator:C --role bob=heir:P --round 6 --preset none --hot @0 --hot-child C:24 --first-hot-child C --hot-record C/24/0=journey --hot-key "${HN[@]}" --hot-parent-passphrase no --hot-parent-fp 587b44d1 --sibling "$(cat cold.card)" --word1 @1=weapon > ra.out 2> ra.err; bash card.sh ra.out > recnp.card
  printf '\n\n' | $MR verify $(cat recnp.card) --network signet --seeds "$(cat alice.txt)" --keys "$(cat Kh193.txt)" --hot-record C/24/0 --hot-key "${HN[@]}" --hot-parent-passphrase no --sibling "$(cat cold.card)" --first-hot-child C
  ```
- **Observed:**
  - Exit 0. Stdout: "seed C, with its passphrase, has master fingerprint 587b44d1: add this line to the creator's kit notes", then "verify: passed for hot child 24/0's parentage".
  - Stderr: "warning: seed C as given here, with no passphrase, has master fingerprint 587b44d1, but set 67421ef9ec2a4a29's seat @0 has letter C with fingerprint f54648b1: … the fingerprint this run prints for seed C is not the one to keep".
- **Expected:**
  - When that warning fires, print no "add this line" instruction. Say "seed C (no passphrase) has master fingerprint 587b44d1: not added to the kit notes until the warning above is resolved".
  - The "(no passphrase)" wording itself is r7 N1, ruled a spec-thread item.
- **Code:** `crates/mr-cli/src/verify/parentage.rs:651` (checked; the pass line, printed whenever `!fills_seat`). Have the warning at `:368-384` set a flag, and gate the line on it.

**R8-15 A mistyped parent passphrase, which a given card disproves, gets no hot-child warning in seed-mode `create` (it mints, exit 0), and only the generic "letter differs … mint again and engrave again" refusal at the parentage sitting (J6 M2; residual of R7-19).**
- **Severity:** Minor. It stays Minor because `create` does warn "its passphrase is missing or wrong". **Class:** Friction / verbs disagree.
- **Repro:**
  ```
  cd /home/claude/journeys/work/J6-r8; . ./env.sh; mapfile -t HK < hk0.txt
  printf 'tr0ub4doR\nphone\n' | $MR create --template-preset owner-heir $T --keys "@1=$(cat Kh193.txt)" --role alice=creator:C --role bob=heir:P --round 6 --preset none --hot @0 --hot-child C:24 --first-hot-child C --seeds "$(cat alice.txt),$(cat heir.txt)" --passphrase 1=tr0ub4doR --sibling "$(cat cold.card)" > wpc.out 2> wpc.err; echo $?; grep warning wpc.err
  printf 'tr0ub4doR\ntr0ub4doR\n' | $MR verify $(cat rh1.card) --network signet --seeds "$(cat alice.txt)" --keys "$(cat Kh193.txt)" "$(cat p0.plate)" --hot-record C/24/0 --hot-key "${HK[@]}" --hot-parent-passphrase yes --sibling "$(cat cold.card)" --first-hot-child C
  ```
- **Observed:**
  - **(a) `create`:** exit 0; the card (set f4f14636…) has the typo-child as its hot seat. The only seed-C line is the letter-collision warning, "… seed 1 fills no seat of this card: if it is that seat's seed, its passphrase is missing or wrong". The R5-7 hot-child lead fires only when no passphrase was given.
  - **(b) the parentage sitting:** exit 1, "its letter differs: first check seed C and its passphrase as typed here; if they are right, … mint again and engrave again". The given card's f54648b1 already shows that the typed passphrase is not seed C's.
- **Expected:**
  - **(a)** "hot child 24/0 is derived from seed 1 with the passphrase given here (fingerprint X), but set 67421ef9's seat @0 has letter C with fingerprint f54648b1: if that is seed 1, the passphrase given is wrong, and this child is another seed's: rerun with the right passphrase".
  - **(b)** lead the refusal with "seed C as given here has master fingerprint X, but set 67421ef9's seat @0 has letter C with fingerprint f54648b1: if that is seed C, the passphrase typed here is wrong; type it again".
- **Code:** `crates/mr-cli/src/create/sibling.rs:1476` (checked; `if *parent == x.letter() && !x.has_passphrase()`: add an `x.has_passphrase()` branch); `crates/mr-cli/src/verify/parentage.rs:368` (checked; `if !parent.has_passphrase() && !fills(&parent)`: run the comparison for a passphrase too).

**R8-16 `--hot-on` naming a card with no hot seat, or a card also given as `--compromised`, is refused only after the passphrase prompt; without other history, the history refusal comes first and steers to `--first-hot-child` (J6 M3).**
- **Severity:** Minor. **Class:** Friction.
- **Repro:**
  ```
  cd /home/claude/journeys/work/J6-r8; . ./env.sh
  base() { printf "$1" | $MR create --template-preset owner-heir $T --keys "@1=$(cat Kh289.txt)" --role alice=creator:C --role bob=heir:P --round 9 --preset none --hot @0 --hot-child C:24 --seeds "$(cat alice.txt),$(cat heir.txt)" --passphrase 1=tr0ub4dor "${@:2}"; }
  base 'tr0ub4dor\ntablet\n' --hot-on 67421ef9 --sibling "$(cat cold.card)" >/dev/null
  base 'tr0ub4dor\ntablet\n' --hot-on 67421ef9 --first-hot-child C --sibling "$(cat cold.card)" >/dev/null
  base 'tr0ub4dor\ntablet\n' --hot-on cf3f0a5d --compromised cf3f0a5d --sibling "$(cat hot1.card)" --sibling "$(cat cold.card)" >/dev/null
  ```
- **Observed:** each run first asks "seed C, the hot child's parent, fills no seat, … type it again:". Then:
  - (1) "seed C's hot-child history is missing: … pass --first-hot-child C", with no word that `--hot-on 67421ef9` names a cold card;
  - (2) only on the second try: "set 67421ef9ec2a4a29 has no hot seat …";
  - (3) "set cf3f0a5dfb9beee2 is compromised …; never pass --hot-on cf3f0a5dfb9beee2".

  All three are facts about the given cards alone.
- **Expected:** check `HotOnCompromised` and `HotOnNoHotSeat` (with `--hot`) in the early `--hot-on` pass, before the history check and the prompt.
- **Code:** `crates/mr-codec/src/history.rs:1173-1191` (checked; `HotOnCompromised` at :1174, `HotOnNoHotSeat` at :1177 and :1191) runs after `:975` (checked; `HotChildHistoryMissing`) and after the prompt (`crates/mr-cli/src/create/hotrun.rs`). Move the card-only arms into `crates/mr-cli/src/create/sibling.rs`'s `resolve_id`, where the digest check now lives.
- **Manual:** L2063-2066 lists the early `--hot-on` checks; update it with the fix.

#### Input parsing: `--keys-file`, repeatable flags, mk1 lengths

**R8-17 A `--keys-file` with one display group of 1 or 2 characters per line is refused at line 1 as "seed words (1 word)", though the same groups read as `--keys` values (J7 F2).**
- **Severity:** Minor. **Class:** Bug. The manual promises this form (L68: "a plate copied row by row from its engraving reads"). Round 7 did not try it, so it is not known to be a regression.
- **Repro:**
  ```
  cd /home/claude/journeys/work/J7-r8
  SC=$(for i in 1 2 3; do echo --seat-check $(cat sc23_$i.txt); done)
  ./mr --network testnet verify $(cat card23.txt) --seeds "$(cat alice.ms)" --keys-file kfx/g1.txt $SC   # refused, line 1
  ./mr --network testnet verify $(cat card23.txt) --seeds "$(cat alice.ms)" --keys-file kfx/g2.txt $SC   # refused, line 1
  ./mr --network testnet verify $(cat card23.txt) --seeds "$(cat alice.ms)" --keys-file kfx/g3.txt $SC   # verify: passed
  ./mr --network testnet verify $(cat card23.txt) --seeds "$(cat alice.ms)" --keys $(for i in 1 2 3; do for s in $(cat p23_$i.txt); do echo "$s" | fold -w2; done; done) $SC   # verify: passed
  ```
- **Observed:** "`--keys-file` line 1: key 1: this value looks like seed words (1 word, not echoed) … give the whole plate, in quotes", exit 1, for groups of 1 and 2. 150 of 150 trials failed this way, intact or damaged. "In quotes" means nothing in a file.
- **Expected:** the file reads as the `--keys` values do.
- **Code:** `crates/mr-cli/src/keys.rs:360-410` (checked; `file_keys`). The `groups_only(l)` branch (`:368`) appends only after a key that `is_plate_text`, and `m`/`mk` is not. `merged` (`:514`, checked) also accepts `spells_mk1_start(last)`; mirror that. For file lines, drop "in quotes" (say "join its groups on one line"). The tail is `crates/mr-codec/src/plates.rs:555`. Add rows for groups of 1 and 2 per line, intact and with one substitution.

**R8-18 A repeatable one-value flag given several values gets a message that names neither the flag nor the fix: `--seat-check A B C` is read as card strings ("string 2 … does not start with the prefix mr1"; "epoch and slot are named flags"), and `--bundle-account A B` gives "unexpected argument at position 28" (J7 F3; merged: J6 N3).**
- **Severity:** Minor (J7 F3). **Class:** Friction. `--keys`, `--hot-key` and `--seeds` take several values per flag, so users try the same here. The kit notes print three values for a co-signer.
- **Repro (J7):**
  ```
  cd /home/claude/journeys/work/J7-r8
  ./mr --network testnet verify $(cat card23.txt) --seeds "$(cat alice.ms)" --keys "$(cat p23_1.txt)" "$(cat p23_2.txt)" "$(cat p23_3.txt)" --seat-check "$(cat sc23_1.txt)" "$(cat sc23_2.txt)" "$(cat sc23_3.txt)"
  ./mr --network testnet address $(cat card23.txt) --epoch 0 --slot 0 --index 0 --height 916000 --time 1759300000 --seeds "$(cat alice.ms)" --keys "$(cat p23_1.txt)" "$(cat p23_2.txt)" "$(cat p23_3.txt)" --seat-check "$(cat sc23_1.txt)" "$(cat sc23_2.txt)" "$(cat sc23_3.txt)"
  ```
  The thread re-ran the `address` line: "error: a card argument is not an mr1 string (not echoed); a card is its mr1 strings, and epoch and slot are named flags (--epoch E --slot S)", exit 2. J6's case is the cheap-wallet `create` with `--bundle-account G:84:0 held:84:0 P:86:3` (`cw_13.err`).
- **Observed:**
  - **`verify`:** "string 2 (strings count from 0, as in `mr repair`): the string does not start with the prefix mr1", exit 1. On a two-string card this tells the user their card is damaged.
  - **`address`/`export`:** the card-argument text above, exit 2.
  - **`create`:** "error: unexpected argument at position 28 (not echoed)", exit 2.
- **Expected:**
  - "a card argument is a `--seat-check` value (not a card string): `--seat-check` takes one value; write the flag before each (`--seat-check A --seat-check B`)". Seat-check values are public, so they may be echoed.
  - For `--bundle-account`: "`--bundle-account` takes one value: repeat the flag for each".
  - Or let both flags take several values (`num_args(1..)`).
- **Code:**
  - `crates/mr-cli/src/common.rs:810-863` (checked; the card-argument parser, text at :832): test `mr_codec::seatcheck::parse(s).is_ok()` (`crates/mr-codec/src/seatcheck.rs:62`, checked) before the `mr1_only` branch.
  - `verify`'s card reader: the same test before "does not start with the prefix mr1" (`crates/mr-codec/src/error.rs:1870`).
  - `crates/mr-cli/src/common.rs:1762ff` (checked; the redacted `UnknownArgument` arm) and `crates/mr-cli/src/create.rs:207` (checked; `bundle_account`, no `num_args`).
- **Manual:** L890, L1197, L1317 and L3081 quote `--help`'s "Repeatable". Say "one value per flag" where kit-note values are described. Any `num_args` change updates the chapter in lockstep.

**R8-19 mk1 refusals for a character left out or added name no count, while every mr1 and ms1 counterpart now does (spec PR 58) (J7 F4).**
- **Severity:** Minor. **Class:** Friction. It is also a spec item.
- **Repro:**
  ```
  cd /home/claude/journeys/work/J7-r8
  P=$(cat p23_1.txt); S1=${P%% *}; S2=${P#* }
  ./mr --network testnet verify $(cat card23.txt) --seeds "$(cat alice.ms)" --keys "${S1:0:60}${S1:61} $S2" "$(cat p23_2.txt)" "$(cat p23_3.txt)"
  ./mr --network testnet verify $(cat card23.txt) --seeds "$(cat alice.ms)" --keys "${S1:0:40} $S2" "$(cat p23_2.txt)" "$(cat p23_3.txt)"
  ```
- **Observed:**
  - "key 1, string 1 of 2: the mk1 checksum does not verify and cannot be corrected: … count its characters and check each against the plate", with no number.
  - mr1 says "the string has 64 characters, `mr1` included … compare them with 64"; ms1 says "74 characters, and no ms1 plate has that many".
  - A lone `mk1` gets the checksum text, where a lone `mr1` has its own refusal.
- **Expected:** "; string 1 has 110 characters, `mk1` included (separators not counted): count the engraved characters and compare them with 110".
- **Code:** `crates/mr-codec/src/error.rs:3393` (checked); the CLI pattern is `crates/mr-cli/src/common.rs:214` (checked; `refused_length`). `key_reason` (`common.rs:108-117`) can add the count from the per-string read in `plates::check_plate_strings`.
- **Spec:** L8150-8159 pins the mk1 text without a count.

### Nits

#### Seating texts

**R8-20 A same-letter wrong seed beside a good plate gets the generic "a wrong plate, a wrong seed or a wrong passphrase", though the run knows the seed's fingerprint differs from the card's (J1 N-1).**
- **Severity:** Nit. **Class:** Friction.
- **Repro:** `cd /home/claude/journeys/work/J1-r8 && . ./env.sh`, then:
  - `$MR $N verify $(cat card_wsh.txt) --seeds "$(cat msM.txt)" --keys "$(cat mkA0.txt)" "$(cat mkB1.txt)" 2>&1 | tail -1`
  - the same line without `mkB1.txt`.
- **Observed:** with the plate given, "seed 1 and plate 2 give different keys: a wrong plate, a wrong seed or a wrong passphrase". Without it, the precise "seed 1 has this letter but fp 1db2cfbf, not the card's a18436a0".
- **Expected:** on a card with fingerprints, lead with the fingerprint: "seed 1 has fp 1db2cfbf, not the card's a18436a0 for seat @1: a wrong seed or a wrong passphrase (plate 2 carries the card's fingerprint)".
- **Code:** `crates/mr-codec/src/error.rs:3685ff` (checked; `seed_plate_disagree_text`, only a `same_fp` arm); callers `crates/mr-codec/src/seating.rs:3051` and `:3137`.

**R8-21 A seat that a given seed confirms, with a plate there too, reads "confirmed by plate 2" (J3 F5).**
- **Severity:** Nit. **Class:** Bug (wording). Since R7-1 a plate never confirms; the seed does. Spec L12042 says "never 'confirmed by plate <k>'" for an untied seat.
- **Repro:** `cd /home/claude/journeys/work/J3-r8; . ./env.sh; $MR verify $OHCARD --network testnet --seeds "$BMS" --keys "$P0" "$P1" 2>&1 | grep '^seed 1\|^seat @1'`.
- **Observed:** "seed 1 → seat @1 (agrees with plate 2)", then "seat @1: confirmed by plate 2". `export` gives "seat @6: confirmed by plate 7".
- **Expected:** "seat @1: confirmed by seed 1 (plate 2 agrees)".
- **Code:** `crates/mr-codec/src/seating.rs:3019-3023` (checked; every key fill starts with `Confirmation::Plate`/`Record`, and the seed agreement at :3035 adds nothing); `confirmation_report` at `:1357-1362` (checked; the report cited :1412-1419). Record a `Confirmation::Seed(n)` where `same_key` holds.

**R8-22 An exact duplicate plate is accepted on a fully keyed card but refused on the others (J8 N4).**
- **Severity:** Nit. **Class:** Bug (inconsistency). It is harmless on UK, but a user who meant to give bob's plate gets no hint that it is missing.
- **Repro:** `python3 /home/claude/journeys/work/J8-r8/repro/repro_new.py N4`.
- **Observed:** on UK, carol's plate given twice gives "plate 1 → seat @2 / plate 2 → seat @2 … verify: passed", rc 0. On UPKnf and FP: "plate 1 and plate 2 carry the same key: the same key is given twice; drop one", rc 1.
- **Expected:** the same refusal on keyed cards.
- **Code:** `crates/mr-codec/src/plates.rs:1505-1509` (checked; `DuplicatePlateKey` at :1507). Run the check before the keyed-card path sets plates aside.

#### Hand-out and spend texts

**R8-23 On a -tr card, `member --for-spend` (and `export`'s spend recipe) point to "`mr member --as policy` prints the map", a run that at a spend-time tip refuses the deadline (J1 N-3; residual of r7 J1 N-6).**
- **Severity:** Nit. **Class:** Friction.
- **Repro:** `cd /home/claude/journeys/work/J1-r8 && . ./env.sh; SCT0="d06aaf5ec066e805:@0=sc:cc94-44a4-6215-c7b7-86a1-c56d-9183-356e"`, then:
  - `$MR $N member $(cat card_tr.txt) --for-spend --epoch 0 --slot 0 --height 1260001 --time 1946000000 --seeds "$(cat msB.txt)" --keys "$(cat mkA0tr.txt)" --seat-check $SCT0 2>&1 | grep 'map of policy keys'`
  - the same without `--for-spend`, with `--as policy`.
- **Observed:** the `--as policy` run named exits 1, "deadline: height 1,260,000 (reached): already past". `member --for-spend … --as policy` prints the map.
- **Expected:** in a `--for-spend` run, name `mr member --for-spend … --as policy`. Better: print the policy number in the line ("a signer shows it as Key @2").
- **Code:** `crates/mr-codec/src/handout.rs:372` (checked; in `single_key_lines_of`, `:336`); the caller is `crates/mr-cli/src/member.rs`.

**R8-24 The heir's spend line, run for a member found on an open slot (16/17), is refused with a hand-out reason; the heir file never mentions `--open-slot` (J4 N4).**
- **Severity:** Nit. **Class:** Friction. The refusal itself follows spec L14619-14620.
- **Repro:**
  ```
  cd /home/claude/journeys/work/J4-r8; . ./env.sh; loadset c5.out g5 5
  H=($(grep -o -- "--seat-check b83b7fbcbde2cd88:@[0-9]=sc:[-0-9a-f]*" helen.c5.kit))
  $MR export "${C[@]}" $N $T --seeds "$SF" --keys "${G[@]}" "${H[@]}" > exf.out 2>/dev/null
  L=$(grep -A1 -m1 '^spend line of' exf.out | tail -1); L=${L//EPOCH/0}; L=${L//SLOT/16}; L=${L//HEIGHT/916000}; L=${L//TIME/1759300000}; L=${L//GIVEN_SEED_1/$SF}
  eval "/home/claude/mnemonic-refugium/target/debug/${L}" 2>&1 | grep -v '^seed\|^letter'
  ```
- **Observed:** "slot 16, epoch 0: open … why: in an open member some key can spend sooner than the template allows / override: --open-slot", exit 1. `grep -c open-slot exf.out` gives 0.
- **Expected:** in `--for-spend`, add "to spend this member's funds, add `--open-slot` (its consent covers a spend)". Or say so in the heir file.
- **Code:** `crates/mr-codec/src/guard.rs:229` (checked; the `Guard::Open` reason); a `--for-spend` twin of `handout::DEADLINE_SPEND` (`handout.rs:191`).

**R8-25 The pre-release (499') branch of the R7-12 note in `--for-spend`/`export` points to "(§3)", not the seat and path; `member`/`address` name them (J4 N3; residual of R7-12).**
- **Severity:** Nit.
- **Repro:** `cd /home/claude/journeys/work/J4-r8; . ./env.sh; loadset c5.out g5 1; $MR export "${C[@]}" $N $T --keys "${GX[@]}" "$(cat r499.rec)" 2>&1 | grep '^mr:'`, then compare `member … --keys "${GX[@]}" "$(cat r499.rec)"`.
- **Observed:** `export` says "… with the mk encode line mr create prints for the seat (§3)". `member` says "… for this seat (m/270028'/1'/1')". A kit holder has no §3.
- **Expected:** "is seat @1's, but this release's paths begin 270028': re-mint seat @1's plate … (m/270028'/1'/1')".
- **Code:** `crates/mr-codec/src/plates.rs:2170-2180` (checked; `off_seat_note`, the pre-release text at :2180). `paths` is already passed in.

#### Kit-note texts

**R8-26 The re-mint sheet's typed-numbering clause names only mk1 plates, so a seat-key record bound by its line's leading (stored) number is refused; and the sheet gives no 00000000 for a no-fingerprints line (J2 N3).**
- **Severity:** Nit. **Class:** Friction.
- **Scope:** the `"@<j>=[<fp>/<path>]<xpub>"` form itself stays a spec-thread item (E57; see Spec items). J2's two added points are code: the typed clause (`REMINT_TYPED_KEYS`) came with the R7-18 fix, and the missing 00000000 is a gap in `mr`'s own text.
- **Repro:** `cd /home/claude/journeys/work/J2-r8; grep -h "sheet in the bag: to re-mint" cc.out nf.out | grep -o "this kit's own seats.\{0,330\}"`.
- **Observed:**
  - On the out-of-order card heidi's line is "seat key: seat @4 (typed @3, letter A)". Bound `@3=` (typed), the re-mint gives 6acf48552f68b4cd. Bound `@4=`, as the line leads, it is refused: "`@4=` is given twice".
  - On the no-fingerprints card the line has no fingerprint, and nothing says to write `00000000`. That works: f49092f44806f154, with the ruled `--accept-typed-letter`.
- **Expected:** "each given as the record `"@J=[FP/PATH]XPUB"`, J its line's typed number (`(typed @j)`, else its seat number), FP its fingerprint (00000000 where the line gives none)". The typed clause says "each mk1 plate and seat-key record".
- **Code:** `crates/mr-codec/src/kits.rs:781` (checked; `REMINT_SHEET_KEYS`) and `:797` (checked; `REMINT_TYPED_KEYS`).

#### Input texts

**R8-27 Two placeholders `mr` prints are not named when pasted unchanged: `THEIR_KIT_SEAT_LINES` and `KEYS_FILE` (J3 F4; residual of R7-11).**
- **Severity:** Nit.
- **Repro:** `cd /home/claude/journeys/work/J3-r8; . ./env.sh`, then:
  - `$MR verify --network testnet --seeds "$BMS" --seat-lines THEIR_KIT_SEAT_LINES`
  - `$MR member $S5CARD --network testnet --for-spend --epoch 0 --slot 0 --height 1330000 --time 1992500000 --seeds "$GMS" --keys-file KEYS_FILE`
- **Observed:** "no seat-key line given: `--seat-lines` names no file that exists here, …; check the file name", and "`--keys-file`: cannot read the file: No such file or directory (os error 2)".
- **Expected:** "`THEIR_KIT_SEAT_LINES` is a placeholder from `mr`'s printed text: put the name of a file holding your kit's "seat key:" lines there", and the same for `KEYS_FILE`. Test with `guard::printed_placeholder` before the path lookup.
- **Code:** `crates/mr-cli/src/verify.rs:455-471` (checked; text at :469) and `crates/mr-cli/src/keys.rs:633` (checked).

**R8-28 Surrounding whitespace in a `--seat-check` value, or spaces between its groups, is refused with the usage error (J7 N1).**
- **Severity:** Nit.
- **Repro:** `cd /home/claude/journeys/work/J7-r8; bash repro8.sh` (section N1; output in `repro8.log`).
- **Observed:** a trailing space, or `sc:9ccd cc71 …` as written on paper, exits 2. Dashes and no separator are accepted.
- **Expected:** `trim()` the value, and accept spaces like `-` (one separator kind).
- **Code:** `crates/mr-codec/src/seatcheck.rs:62-100` (checked; `parse` at :62).

**R8-29 A chunk's typed length can match the wrong entry of the card-length list (J7 N2).**
- **Severity:** Nit.
- **Repro:** `cd /home/claude/journeys/work/J7-r8; bash repro8.sh` (section N2).
- **Observed:** the kit says "card length: 129 characters, … in 2 chunks: 1 of 65 and 1 of 64". String 0 with a character left out is refused with "the string has 64 characters". A user sees "1 of 64" and concludes the length is right.
- **Expected:** on a chunked card, add "(string 0 is chunk 0: the first length in that line's list, 65 here, when the kit gives one)" (spec L8586-8590).
- **Code:** `crates/mr-cli/src/common.rs:235` (checked; `KIT_LENGTH_POINTER`; the report cited :232) and `refused_length` (`:214`, checked).

#### Hot texts

**R8-30 On a multi-slot hot card, "at slot s the hot key alone spends now" and "no cold owner key can spend" print once per slot: 34 lines for `--preset classic` (J6 N2).**
- **Severity:** Nit.
- **Repro:** J6's hot1 command with `--preset classic` (`cl.err`): `grep -c 'the hot key alone spends now' cl.err` and `grep -c 'no cold owner key can spend' cl.err` each give 17.
- **Expected:** fold the slots with the same text ("at slots 0-16 the hot key alone spends now: …"), as the slot-end and preset warnings already are.
- **Code:** `crates/mr-codec/src/hot.rs:840-844` (checked; one line per slot); group as `crates/mr-cli/src/create/policy.rs:321` does. The no-cold-owner twin is the same.

## Spec items (for the spec thread)

- **R8-1 (J2 N1):** spec L6587-6588 (`create`'s bind hint; E56's lead and qualification) should cover the plate case: a plate at a typed number's path is either `mr`'s kit plate bound by its stored number or a holder's plate minted at its typed path, and the stub cannot tell them apart.
- **R8-2 (J3 F1; J2 N4, J7 N3, J1 §4):** §5c's bag label, open-kit note and executor lines need the `--seat-check` values in their recovery commands. L12037-12040, the untied line in the recovery verbs, needs "or give the `--seat-check` value your kit notes or bag sheet give". The scan-finds-nothing list and the passphrase clause need the same.
- **R8-4 (J4 M1, J8 N5, J1 N-2):** L18779-18784 and L6537 pin the wallet-half text. The additions are:
  - the uncovered-seat clause;
  - "or the value was copied wrong";
  - "value k is seat @j's";
  - optionally, "or a value from this card's kit on another network" (testnet and mainnet cards share a set id; J1 §4).
- **R8-5 (J4 M2):** L18758 ("a single wallet half that matches proves every seat's key") and L6528-6540 / review r234 M-1 ("a 64-bit half that matches does not vouch for this seat's key") pull in opposite directions. The spec thread chooses whether a full match ties a seed-filled seat with no value of its own.
- **R8-6 (J7 F1):** §5c extra plates (L3135-3141): put the seat check on the extra plate's label. E57 owner choice 1 holds, since that label is stored away from its seed.
- **R8-11 (J2 N2):** §6's reorder test (L14041ff) does not say what the reorder, far-lock and lock-up window tests do at epochs past slot 0's last valid epoch. Code site: `guard.rs:1500`, `:952`.
- **R8-12 (J1 M-1):** L9203-9208 states a partial `md descriptor` that md 0.20.3 refuses. Use md's `--template … --key` form, or no command.
- **R8-13 (J5 M1):** L7214-7215 and L11015-11016 assume `mk encode --from-md1` reads a keyed (0, 0) md1. A keyed md1 is always chunked, and mk 0.12.1 takes no chunk set. Name `--policy-id-stub`, and `md descriptor` for the xpub.
- **R8-19 (J7 F4):** L8150-8159 pins the mk1 "cannot be corrected" text without a count. Spec PR 58 covers mr1 only.
- **R8-7 (J8 N1):** §7 `verify --against` compares by fingerprint where the card carries no xpub. Say that keys the run has seated are compared with the md1's xpubs. This relates to the PR 50 forged-upgrade ruling.
- **J4 §5:** the closing checklist's co-signer line `mr verify MR1_CARD … --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"` (L14966/L15005, `guard.rs:2931`) is printed on fingerprinted cards too, where no record is needed. Since R7-1 it also omits the kit's `--seat-check` values, so the run ends "passed, but … only filled". The tail then sends the user to the values, so it is not blocking.
- **J6 §4:**
  - "the cheap hot wallet … has no heir path" (L16578, `kits.rs:3142`) is printed in the other kits when the heir holds the hot child (`--heir-holds-hot-path`) and can restore it. Drop "has no heir path" when a role lists `hot`.
  - `--hot-on 0c246bd9` (sharing form) asks whether the cheap-wallet-only card is the user's own, although seed G fills its seat @0 with the declared fingerprint. L13045-13060 confirms a parent only through a hot seat; a parent filling a cold seat of the same card is equally strong.
- **J2 N3 / J7 N-3 (all journeys):** L5980 and L16018-16019, the `"@<j>=[<fp>/<path>]<xpub>"` form on the bag sheet. It is still the only `<…>` in any printed text (E57: spec-pinned). The code-side points are R8-26.
- **Still open with the spec thread, seen unchanged:**
  - J7 §4: the bag step's "`mk encode` from each seed's xpub derived there" (no constellation tool derives that xpub);
  - J7 §4: L15253-15256, "@j has no key … exported from that seat's signer";
  - J5 r7 N1: L18036-18046, `--min-lead` beyond the scan;
  - J4 r7 N2: `seating.rs:1517`, "or leave the value out";
  - J1 r7 N-4 and N-5;
  - J6 r7 N1-N3 (E57 fold N2 asks the spec thread to take N1 first: "(no passphrase)" in place of "with its passphrase");
  - J3: the three stderr network lines, and `GIVEN_SEED_1` vs `SEED_1`.

## Manual items (toolkit `45-mr.md`)

- **L2564:** describes R8-1's unqualified plate lead ("When every such key is an mk1 plate (`mr`'s own kit plates …)"). Change it with R8-1.
- **L1206-1209:** the partial `md descriptor` command, which md refuses (R8-12).
- **L2320:** mirrors R8-13's clause ("as `md decode` of the md1 shows them").
- **L3018-3022:** "ties the seat on the spend run as it did on this one" holds for the spend run, but not for its recipe's steps (1) and (4) (R8-3).
- **L68:** "a plate copied row by row from its engraving reads" fails for rows of one group of 1 or 2 characters (R8-17).
- **L890, L1197, L1317, L3081:** the `--seat-check` rows quote "Repeatable". Say "one value per flag" where kit-note values are described (R8-18). If the fix adds `num_args`, update the rows in lockstep.
- **L311-322:** documents the missing compare clause on the `--for-spend`/`export` mint offer (R8-8). Change it with the fix.
- **L2063-2066:** lists the early `--hot-on` checks; add the no-hot-seat and compromised checks with R8-16.
- **No-fingerprints section (J8 §4):** say plainly that the plates and values, not the card, name the wallet. The card, set id and digest are identical across families, heir modes and networks.
- **Checked and consistent, no change:**
  - L481-498: J1 reproduced every `sc:` value and the three vectors from this text alone;
  - L2532-2535: the timings (J2);
  - L1587: "`mr units` prints both" (J2);
  - L39: the placeholder rule (R8-27 is code).
- **Known open:** the `mr` heir walkthrough page is still missing (J3).
- **Any new refusal text** from R8-17, R8-18, R8-19 or R8-27 updates the chapter in lockstep.

## Not mr

- **md 0.20.3 vs mk 0.12.1 chunk-set id (J1 §2, J4 §5).** Still open. md warns on every plate minted by mk 0.12.1's default `mk encode`: "this key card's stamped chunk-set id (2f164) was not derived from its content, which computes d6918 …". This is for the md/mk threads.
- **md's Core 24.2–28.4 note (J1 §4).** md lists Bitcoin Core 24.2–28.4 as refusing the `<0;1>` spelling, which `mr` never prints. For the md thread.
- **mk 0.12.1's `--from-md1` takes no chunk set (J5 M1).** A keyed md1 is always chunked, so `--from-md1` cannot read one. R8-13 stops `mr` from offering it. A cross-repo mk note could add chunked input.

## Needs Core regtest (Brian's box)

Run every command with `--network regtest` and a regtest tip. The full commands are in each report's Core section.

1. **Wrong-key consequences:**
   - **J8 CHXO:** fund the open-heir wallet minted with the forged @3 record. dave's `export` and `scantxoutset` with his kit must find nothing, and his refusal must hold.
   - **J8 PP:** sign with bob's "hunter2" key from `member --for-spend`. The laundered (passphrase-less) plate's key must not sign.
   - **J8 N1 / R8-7:** fund the true md1 K wallet. The forged UFP kit's `export` descriptors must find nothing.
   - **J8 HOTR_wrong:** a spend with alice's child 24/0 must fail (the card's @2 is child 24/1).
   - **J4 R8-8:** a plate minted from `rFORGE.rec`, given to `member --for-spend --as descriptor` and imported, must show an empty `listunspent` at an address funded from `tb1qa8d4h05c…seff4qw`'s member.
   - **J4 cX:** fund alice's (0, 0)/0 of the forged-create set. dave's `export --seeds D` scan must find nothing.
   - **J3 R8-2:** a funded member scanned with the wrong bag plate (`wrong.plate0`) must find nothing.
2. **Executor-mode heir spends:**
   - J1: `spend_exec.sh` (bob's seed with carol's two plates and both values);
   - J3: grace's @6 at `locktime` 1260000 signed by O alone must finalize, and the quorum path signed by O must not;
   - J4: frank's slot-16 spend with `--open-slot` (`"sequence":1`; R8-24), and dave on cNF at slot 15 with `"locktime":1260000`;
   - J7: erin with frank's plates and with the plate re-minted from owen's executor-only line (`newpoh_0.txt`): the @1 `sendall` at `"locktime":1260000` must finalize, and the @0 path must not.
3. **Sealed and owner-heir spends:**
   - J1: the wsh and -tr sealed heir (`spend_tr.sh`, Core v26+ for the leaf), the no-fingerprints card (`spend_nf.sh`, with `--seat-check`), the owner @0 path, and open slot 15's `after(1)` member;
   - J3: owner-heir @1 at `locktime` 1325536, non-final below it; 3of5 heir 1 (bob @5) with `"sequence":65535` and tx v2.
4. **Scan and map on real output:**
   - J1, J3: Core's `unspents[].desc` carries `[587b44d1/270028h/1h/0h/…/chain/i]` and maps to its member; also grace at `[bff1438e/270028h/1h/6h/0/I]`;
   - J7: the lost-device `createwallet`, import, `rescanblockchain` and `listunspent` flow (`hist.out`), then the filled spend line (`spend00.sh`).
5. **Quorum and multi-heir sets (J2):**
   - 2of3-heir 35238b98fc952935: the 2-of-3 `sendall`, and the @3 heir path at 1260000;
   - 3of5-2heirs f3cbe3e2d2064ab8: heidi @5 with `"sequence":65535` and tx v2, from the spend line carrying 6 values; victor @6 at 1260000; and the -tr twin 80f07db8df35328c, with real vsize against 152.25 / 92.0 vB;
   - custom 6acf48552f68b4cd: slot 4 index 3 `tb1q6ptmlj…vy90m3` with `"sequence":4320`, and slot 3 index 3 `tb1qm89eh3…596q5d` after 1,300,000;
   - no-fingerprints f49092f44806f154: heidi at (0, 0) with three values and her `[00000000/…]` record;
   - J4: c5t's quorum `sendall`, bob plus two others in step (4).
6. **Extra plates and re-mints (J7):**
   - creator-only `cardm` after seed C is lost: import `member --for-spend` with seeds I and E plus `xm_0.txt`, and sweep. This confirms that R8-6 blocks only the hand-out, not the spend;
   - the re-minted cards (`rmd_*`, `rmb`, `rmx_*`, `rm12`, `rmes`): one funded address per card.
7. **Upgrade (J5):**
   - fund and import cardA (0, 0) receive 7;
   - the (0, 0) sweep at `locktime` 330000 to (1, 0)/0 `tb1qrs557nr9…27nq9`, final only from block 330001;
   - the export spend line (2, 0) with `deriveaddresses` (expect `tb1q7fmkk0e8…6vqz`);
   - nested cardN, by @0+@1 and by @2 after 330000, with vsize against 141.75 / 124.0 vB;
   - cardT (11, 0) at `locktime` 2146896000 under `setmocktime` (BIP 113);
   - a plate from R8-13's `--policy-id-stub dd28a664` form needs no chain run (`mr verify` suffices).
8. **Hot wallet (J6):**
   - fund hot1 (0,0)/0 and the cheap wallet C/24/0:86:0;
   - sweep after compromise with child 24/0 (the `member … --compromised --as descriptor … --seat-check …` import);
   - the cheap wallet's `export --child … --next 0:C/24/0:86:0` scan;
   - the taproot heir card b0d99259: the `pk(child 24/2)` leaf now, and the `after(1260000)` leaf, with `tb1pv4a0h…klejky` against `deriveaddresses`;
   - the record-minted hot1 (`rh1.card`): the hot path with child 24/0.
9. **Carried (J4):** cFW's `[7e987d63` descriptors signing; R6-1's foreign-plate scan; R5-2's `importdescriptors` positive case.

## Owner rulings respected (not re-flagged)

- **Spec PR 50 / E56 / E57:**
  - `verify: passed, but … only filled` (exit 0) on untied seats (J1, J2, J4, J6, J8);
  - `create`/`upgrade` trusting the given keys or witness when the seat's seed is absent (J8 CR5, CR15, UG6n, HOTR_wrong; J4 cX). The checklist comparison catches it;
  - `--no-fingerprints` cards identical across families, heir modes and networks (E56's R6-1 root; J8 SCFall/SCFallS cells; J4 cNF/cW sharing f49092f44806f154);
  - the `--seat-lines` skip "for the seeds these lines name" (spec PR 31 M-3; J8 SL7, SL8, SL11, SL12).
- **E57 "no change" table:**
  - J1 r7 N-2 (`--horizon` below the field), N-4 (two-round refusal) and N-5 (re-mint note letters);
  - J2 r7 N3 (letterless seats one at a time);
  - J4 r7 N1 (`mr:` vs `error:` on a repeated value; J3 also hit it pasting two kits' notes) and N2 ("or leave the value out");
  - J5 r7 N1 (`--min-lead` text);
  - J6 r7 N1 (its contradiction with R7-19's warning is the new R8-14), N2 and N3;
  - J7 r7 N-3 (the bag sheet's `<…>` form; its code-side points are R8-26) and N-4 (the run's set id not shown);
  - J7 r7 N-1: clap's hot-flag list stays, now followed by the note.
- **E57 owner choice 1:** no seat-check value beside the seed it tests. R8-6's fix keeps it.
- **Earlier rulings, seen unchanged:**
  - E52 residual: bare "seat 1" / "seat 0" (J3, J4, J5);
  - E56 item 9: the refused-`address` trailer stays gone;
  - r5 N3: `--lead 9999y` answers epoch 13;
  - the round-4 J5 Nits N1-N4 and N6-N8;
  - `member --for-spend --compromised` keeping `MR1_CARD`/`HOT_CHILD_WORDS` (spec PR 43);
  - `GIVEN_SEED_1` vs `SEED_1`, and the three stderr network lines (J3, spec thread);
  - J7 §4's two spec-pinned texts (listed under Spec items).
- **R7-1's ruling (Important, not Critical; Brian, 2026-10-06 07:46 UTC):** the fix holds (J1, J4, J8).
- **Severity rulings by the journeys thread for this round (final):**
  - R8-1 Important ✔;
  - R8-2 (J3 F1) Minor, close to Important, needs spec text;
  - R8-15 (J6 M2) Minor, because `create` warns "its passphrase is missing or wrong";
  - R8-7 (J8 N1) Minor, close to Important, because the pass is qualified and names the seats;
  - every other item at its report's severity, with merged items at the highest of their sources.
