# FOLD — stress-2 minors into `SPEC_refugium_mr1.md`

- **Base:** `origin/master` 38d6fee (after the r37 fold). **Inputs:** `/mnt/project-files/reviews/stress2/STRESS2-{ENCODING,FACTCHECK,FUNDS,JOURNEY,PROTOCOL,RECOVERY}.md` at 21ea850, with `STRESS2-VERIFY-A.md` and `-VERIFY-B.md` used to settle severities.
- **Scope:** every Minor and Nit finding, the reports' provisional-decision comments, and the three Importants that VERIFY moved down to Minor: FUNDS I3 (V5), FUNDS I5 (V7) and ENCODING I2 (V10). All other Criticals and Importants were folded in the stress-2 fold and r26 to r37 and are not listed here.
- **Dispositions:**
  - FOLD: fixed in this round.
  - ALREADY-FIXED: the current spec already covers it.
  - DEFER-OWNER: the fix would change a decided behaviour, so the text is unchanged.
  - REJECT: the finding is wrong, or it contradicts an owner ruling.
- **Counts (51 rows):** 33 FOLD (2 of them in part), 15 ALREADY-FIXED, 2 DEFER-OWNER plus 1 partial (the Q17 part of ENC M4), 1 REJECT.
- Status-block entry: "Stress-2 minors fold" (after r37).

| Report | Finding | Disposition | Spec section | Note |
|---|---|---|---|---|
| ENCODING | I2 (Minor per V10): §5a step 3 "epoch invalid" | FOLD | §5a Evaluation step 3 | Now "that member invalid; others unaffected"; epoch-21 vector (slot 1 ends at 20, slot 0 at 30,440). |
| ENCODING | M1: bundle-list entry order not canonical | FOLD | §3 Bundle list, "Entry order (D)" | Entries are written ascending by encoded bits. A non-ascending list is refused after the list's other rules. Vector added. |
| ENCODING | M2: no-op operations give second encodings | FOLD | §5a, "Row canonicality is syntactic" | Documents the accepted no-ops. Refusing them is marked *open* for the owner. No behaviour change. |
| ENCODING | M3: U field raw vs U − 1 | FOLD | §3 Header fields | U is written raw. 0 and 17–31 are refused when U is read. Vectors: U = 16, 0 and 17. |
| ENCODING | M4: Q17 overstated; single vs chunked form unstated | FOLD (part) + DEFER-OWNER (part) | §3 Canonical bytes, "Which form" | Folded: one string iff ⌈total_bits/5⌉ ≤ 80, else `split`'s layout over the unadmitted bytes, plus a vector. Deferred: downgrading the owner-closed Q17. |
| ENCODING | M5: known md1 payload versions unstated | FOLD | §3 Versioning | Exactly {4, 8}, checked by `mr` before md-codec (checked in `header.rs`). Refusal vector: version 12. |
| ENCODING | N1: path-less list omits `pkh`, `sh(wpkh)` | FOLD | §3 Layout | Adds BIP 44/49 (checked in `canonical_origin.rs`) and their decode vectors. |
| ENCODING | N2: epoch limit vs chain fit when S is not 2^k | FOLD | §5 Branch | ⌊2²⁸/S⌋ − 1 is stated as normative, with the S = 3 example (89,478,485). |
| ENCODING | N3: "non-minimal varint" undefined | FOLD | §3 Canonical bytes | Minimal means equal to `write_varint(value)`. Applies to header varints too. |
| ENCODING | Provisional: keep child ≠ parent letter rule out of frozen list | ALREADY-FIXED (moot: Q25 ruled) | §3 Bundle list; §9 Q25 | Q25's consequences were closed by the owner ("Keep all", 2026-09-28), so the rule no longer rests on a provisional ruling. |
| FACTCHECK | M1: `scantxoutset` `desc` carries origins | ALREADY-FIXED | §7 export, quick mode | Corrected by stress-2 I4. |
| FACTCHECK | M2: quick scan Core versions unstated; parse error loops | FOLD | §7 export, quick mode | Needs v24 for `wsh`, v26 for `tr` leaves (release notes). A parse error means upgrade the node. Also stated in the heir file. |
| FACTCHECK | M3: hot-child search odds; bundle/sibling letters; `--hot-on` refusal | FOLD | §5c Hot seed from a BIP-85 child; `--hot-on` | Folded: the odds, a warning when the child's letter is another seed's on a sibling or bundle card, and a `--hot-on` refusal that names its cause. Not done: counting those letters as not free, which would change Q25's base rule. The finding offered a warning as an alternative. |
| FACTCHECK | M4: block letter ≠ initial | ALREADY-FIXED | §5c Seed letter | Stress-2 I5 added the block table and `--word1`. |
| FACTCHECK | N1: §6 "≈ 114 days" | ALREADY-FIXED | §6 Δ as a duration | Already reads "≈ 102 days at 9 minutes; §4's 114 at 10". |
| FACTCHECK | N2: default-scan time omits probe | FOLD | §7 Batches by script count | Now "about 4.5, and about 5.4 with its probe call". |
| FACTCHECK | N3: "87 bits when Pr < 512" | FOLD | §3 Decision and reason; §5b | Now "at most 87 bits", with 84 below 256. |
| FACTCHECK | N4: "4 bits out of at least 128" | FOLD | §5c Privacy | Now "at most 4 bits, leaving at least 124 unknown random bits". |
| FACTCHECK | N5: `scantxoutset` sees only confirmed UTXOs | FOLD | §7 export, quick mode | "Confirmed unspent outputs; the mempool is not scanned". |
| FUNDS | I3 (Minor per V5): `current --lead` ignores `older()` | FOLD | §7 `current`; §7 preset table | Prints each `older()` path's per-deposit opening and warns below the lead, with the answer unchanged (VERIFY-A's fix, not FUNDS' refusal). Heir 1's per-UTXO duty now appears in the preset line. |
| FUNDS | I5 (Minor per V7): `hot` in an heir kit spends today | FOLD (owner ruling 2026-09-29: Require a flag) | §5c Kits by role, §5c owner-heir preset, §7 kit notes and synopses | The heir spend-today test is rerun with the hot seat counted as held (slot 0, 660 s). When it fires, the kit note does not suggest `hot`, and an heir role listing `hot` is refused unless given `--heir-holds-hot-path`. The r21 I3 vector keeps `bob=heir:H,hot` with the flag; the `owner-heir --hot @0` case stays refused by the every-seat rule. |
| FUNDS | M1: letter-gated fingerprint seating | ALREADY-FIXED | §5c precedence step (e) | Stress-2 I5. |
| FUNDS | M2: child depends on parent passphrase | ALREADY-FIXED | §1a, §5c | Stress-2 I6. |
| FUNDS | M3: parent plate alone spends the hot path | FOLD | §7 create prints; §10 | New print for the hot child's parent, and a §10 sentence. |
| FUNDS | M4: rerun of `create` can move the hot child; `--hot-index` | DEFER-OWNER | §5c; §7 create | A new `--hot-index` would override Q25's ruled search ("first free index"). The required first-address step (stress-2 I3) already catches the move. |
| FUNDS | M5: kits give watch-everything, no note | FOLD | §7 create prints | Adds a privacy line to every kit's notes. |
| FUNDS | M6: wrong Core fact in quick-scan rationale | ALREADY-FIXED | §7 export, quick mode | Stress-2 I4. |
| FUNDS | N1: 12-word refusal bypassable; 117 overstated | FOLD | §5c Making a lettered seed | 117 applies to a whole chosen word. A letter chosen by random pick within the block leaves 124. Without `--seeds` the refusal cannot fire. The refusal stands. |
| FUNDS | N2: presets share an on-chain fingerprint | FOLD | §7 Template presets | Privacy note, printed beside the menu. |
| FUNDS | Provisional: BIP-85 base 8000 + k instead of 0…15 | REJECT | §1a; §9 Q25 | Contradicts the owner's closed Q25 ruling that indexes 0…15 are reserved ("Keep all", 2026-09-28). |
| FUNDS | Provisional: child discovery pass | ALREADY-FIXED | §7 export, Child discovery scan | Stress-2 I3. |
| FUNDS | Provisional: own letter never free (endorsed) | ALREADY-FIXED (moot: Q25 ruled) | §9 Q25 | Ruled. No action. |
| JOURNEY | M1: `--time` range after 2038 | FOLD | §7 tip definition | `--time` takes any u32 with i64 arithmetic. The lock bound applies to lock values only. Vector: 2,200,000,000. |
| JOURNEY | M2: replaced seed reusing its letter | FOLD | §4 Order of a move; §7 create prints | The move keeps the replaced seed's ms1 plate. `create --sibling` warns when a fingerprint shows another seed with the same letter. |
| JOURNEY | M3: quick scan needs Core v24/v26 | FOLD | §7 export, quick mode | Same edit as FACTCHECK M2. |
| JOURNEY | N1: BitBox02 warning is per export | ALREADY-FIXED | §3 Exporting a key at Pr | Stress-2 I12. |
| JOURNEY | Provisional: index-0 phone wallet unnamed | ALREADY-FIXED | §7 export, Child discovery scan | Stress-2 I3 scans children 0…15. |
| PROTOCOL | PM-1: Krux also makes a lettered seed on device | FOLD | §5c firmware facts | Specter DIY and Krux. The 24th-word devices can supply words 2–23 from a throwaway seed. |
| PROTOCOL | PM-2: signer key caps not warned | FOLD | §7 presets (signer warnings) | Adds the key count (Liana key counted) and the Ledger 15, BitBox02 20 and Coldcard 20/34 line. |
| PROTOCOL | PM-3: repeated placeholder not BIP 388 registrable | FOLD | §7 presets (signer warnings) | `create` warns. Refusing is *open* for the owner. |
| PROTOCOL | PM-4: BitBox02 loses Liana label after leaves removed | ALREADY-FIXED | §7 Template presets | r26 M6 covers any member whose row switches a leaf `off`, the hot leaf included. |
| PROTOCOL | PM-5: no software known to sign the hot seat | FOLD | §9 Q13; §10 | Added to the Q13 gate. §10 says none is recorded. |
| PROTOCOL | PN-1: "choosing word 1 fixes 11" is a whole word | FOLD | §5c Making a lettered seed | Same edit as FUNDS N1. |
| PROTOCOL | PN-2: BitBox02 Lightning uses 19534', not 39' | FOLD | §1a BIP-85 convention | Clarifies that the reservation concerns the BIP-39 application only. |
| RECOVERY | M1: wrong parent passphrase blamed on seed | ALREADY-FIXED | §5c (d); §7 found-nothing causes | Stress-2 I6. |
| RECOVERY | M2: non-English mnemonics | ALREADY-FIXED | §1a; §5c language rules | r33 M-2 to M-4 and r34 M-5, M-6: `--seed-language`, the `0x02` plate, refusals and consent. |
| RECOVERY | M3: time-bound raise "decides whether" a new version | FOLD | §3 Time fields | It now requires a new version value, consistent with the frozen per-member validity rule. |
| RECOVERY | M4: `--history` gap 20 weaker than Core rescan | FOLD | §7 export `--history` | The Core rescan is named the complete path. The gap-20 output carries a printed caveat. The frozen gap is unchanged. The "consider gap 1000" option is not adopted. |
| RECOVERY | M5 (provisional): opt-in BIP-85 sweep | ALREADY-FIXED | §7 export, Child discovery scan | Stress-2 I3, on by default. |
| RECOVERY | M6: without `mr` nothing recovers; paths on no plate | FOLD (part) | §7 create prints (kit notes) | Kit notes print each seat's rebuilt path and a "read by `mr`, keep the spec with the kits" line. The (0, 0) descriptor per kit is not added. |
| RECOVERY | N1: `--hot-child` with a full bundle list | FOLD | §7 create (bundle flags) | Refuses more than 16 entries, the hot child's counted. |

## DEFER-OWNER items (verbatim from the reports)

1. (Resolved: owner ruling 2026-09-29, "Require a flag"; see the table row.) **FUNDS I5 / VERIFY-A V7:** "Do not suggest `hot` in an heir kit's note when the heir spend-today test, with `hot` counted as held, fires at slot 0. Require `--heir-holds-hot-path` there, or steer the owner to a `cosigner` role."
2. **FUNDS M4:** "Add `--hot-index <i>` (checked: the child's letter must be free, and the flag is refused otherwise). `create` prints the chosen index as the value to pass on any rerun, and the closing checklist makes 'the hot device shows fingerprint <fp> and first address <addr>' a required step." The required step is already in the spec (stress-2 I3); only the flag is deferred.
3. **ENCODING M4 (part):** "Downgrade Q17 from a v1.0 gate to 'optional convenience'."
