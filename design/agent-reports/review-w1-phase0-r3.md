r3: 0C/0I/3M/2N

# Review: W1 spec PHASE-0 loop, round r3 (FINAL)

Reviewer: Claude Sonnet 5.5 (claude-sonnet-5-5), agent type reviewer, medium. 2026-11-15.
Read-only on /scratch/cache/wt-mr-refugium-os, head 86e539b25 (spec last changed ebe8f6875), mr master 4e927cc7.
Not run: the spec gate (coordinator PASS); no row can run before the build. Read against the shipped code at 4e927cc7: `create.rs` clap, `rootrun.rs` (assign_seats, excluded, signer_check, no_seat_refusal), `child.rs` (seat loop and letter loop), `error.rs` K63/K66/K67/K68/T24, `guard.rs` K42, `kits.rs`, `root_procedures.in`.

Verdict on the one question: Sonnet can build phase 0 from the spec; I found no Critical or Important. Every funds-path gate fails closed (record check, T10, has-no-key, no-seat refusal, exit codes). Minors below.

## 1. Resolution (r1 and r2 C/I of this loop)
| Item | Status | Quote |
|---|---|---|
| r1 I-1 heir plate check | RESOLVED (moot by B51) | "a hand-back it writes never holds an heir's, co-signer's or executor's grown seed with one" (:829-831); ST-RR-08 span 2 keeps "that has no passphrase of its own" |
| r1 I-2 heir passphrase rehearsal | RESOLVED (moot by B51, ST-C-18 reworded) | ST-C-18: "checked by `mr child --check` in 'Rehearsing the root', which asks it" |
| r1 I-3 hot search, root-made parent | RESOLVED | §14.4 last row "refused after the record check, exit 1, ST-RR-19, no card"; ST-RR-19 text; row `ms_rr_hot_search_refused` |
| r1 I-4 ST-RR-05 order | RESOLVED | :773-774 "on a tie, the lowest-numbered item below"; tie row in `ms_rr_record_holds_together` |
| r1 I-5 G_RS_REHEARSAL_BASE | RESOLVED | :1580 "is the frozen J3 base's fold-J form of that line ... unchanged" (matches `fj3_kits.rs` L355 const, hash-compared) |
| r1 I-6 ST-C-08 "can" promise | RESOLVED | ST-C-08 now "and, if `mr child` asks, each grown seed's own passphrase (empty for none)"; B51 sentence at :829 |
| r1 I-7 phone wallet seed passphrase | RESOLVED (moot by B51) | §5 "(the child has no passphrase, §8.5)"; hot texts only name the parent's passphrase via `hot-parent-passphrase` |
| r1 I-8 re-mint row | RESOLVED | row `ms_rr_remint_grown_passphrase` (:1536) |
| r2 I-1 `ms_rr_hot_search_refused` exit 2 | RESOLVED | :1535 "J4's flags unchanged (they hold `--hot-child B:24 --hot @2 --first-hot-child B`, no `--hot-record`), plus B's child words in `--seeds`" ; matches clap: `--hot-child` is `Option<String>` (create.rs:269), no second copy |

## 2. Create-input table (commands printed in scope, vs clap at 4e927cc7)
| Printed command | Flags exist / shape | Result |
|---|---|---|
| ST-RR-07 `mr-sitting verify --plan PLAN --hand-back HAND_BACK --root <n>` | §3 :85 synopsis has all three | ok |
| ST-RR-19 `--hot-record --hot-key --hot-parent-passphrase --hot-parent-fp` | all exist; `--hot-record` `requires_all hot_child, hot_key, hot_parent_passphrase` (create.rs:285): `--hot-child` is already on the command line the user is re-running, so literal following works | ok (r2p-m1 filed for the fp source) |
| ST-RR-17/18, ST-C-15 `--passphrase <n>=…` | `--passphrase` Vec<String>, `<n>=` by position (create.rs:243-246) | ok |
| ST-RR-04 `--keys-file` | exists | see N-1 |
| ST-RR-14 / §14.1 `--root-record <file>`, group `<--root <->|--root-record <file>>` | `--root` has `value_name = "-"` (create.rs:96); `--root-first-card`, `--accept-grown-cosigner` have `requires = "root"` today, group change listed | ok; see M-2 for stale help |
| K63/K66/K67/K68 changed spans | `mr child --check --network NET --letters L MR1_CARD`, flags exist | ok |

## 3. Case table (checked)
- §14.1 conflicts: `--root -`, `--addendum-to`, `--supersedes`, twice: each decided (clap, exit 2). `--root-letters` etc. need `later_card` which `--root-record` conflicts with: refused.
- §14.2 refusal order and ties: items 1-6 decided with the line-named rule; ties 2/4/6 on a `child` line go to the lowest item. Same-root duplicate prints "in root 1 and in root 1" (row pins it): decided.
- §14.5: (a) fp differs, (b) path/xpub differs, (c) no record: decided; runs before the no-seat refusal (shipped `no_seat_refusal` is "after all key matching"), so a record mismatch is never masked.
- §14.9 item 2 (which letters asked): cases (a)/(b) decided; non-walked seats cannot differ from "the walked seats" in the default walk (shipped loop skips non-walked letters; the only unwalked seats are A and the hot seat, which cannot match). Items 3-5 decided; rows pin them.
- Mixed seats (one seat of L matches, one fails): never asked (§14.9 item 2 "a letter with a matching seat is never asked"); matches shipped `any_match` branch.

## Findings

No Critical. No Important.

## Minors
- M-1 (pre-fold, 2fb215d9a, Opus 5.5 medium) §14.4 K33 row vs §14.5 (:810, :834-838). The seat to root map is by fingerprint only (no xpub derivation), while the record check skips seats K33's exclusions leave out (co-signer, executor, no-role letter, `--seeds` letter). Shipped `assign_seats` uses `child_key_is` (derivation), so there such a seat with the child's fingerprint but another path/xpub is NOT root-made; here it is root-made and its xpub is never compared with the hand-back's record. A card is then minted with a seat key that is not the sitting's, only when two unusual conditions hold: a seat of an excluded class and a key with the child's fingerprint but a different path or xpub. Fails open on that seat, so Minor not I by the likelihood test (two conditions). Fix text (a one-line build choice, not a must-decide): in §14.5 after "the shipped expected-seat rule)" add "; a seat the seat to root map (§14.4) gave to a root is checked all the same, whatever K33's exclusions say".
- M-2 (pre-fold) Shipped help texts that now misdescribe a `--root-record` run are not listed as changed: `ROOT_FIRST_CARD_HELP` ("this `--root` run", chain_text.rs:2174), the `--root-label-set-id` doc ("only with `--root -`", create.rs:98-99) and K29's refusal text Q31 ("give it with `--root -`", kept unchanged at :747 on purpose). ST-RR-14 covers only the new flag. Fails closed (words only). Fix: add to §21 item 16 "and `--root-first-card`'s, `--accept-grown-cosigner`'s and `--root-label-set-id`'s help read '`--root -` or `--root-record`'; the manual's rows likewise".
- M-3 (38f63c662 Sonnet 5.5 medium, §14.10 / B49 STOP-8 scope) Two pointers printed in a `--root-record` run lead to procedure text kept as shipped for a `--root -` sitting: ST-RR-13 ends with the "The first sitting" pointer (its steps 3-4 are `mr root`, `mr child`, L146 "with no passphrase", `create --root -`), and the shipped no-seat refusal (kept by §14.4, G5/G6 row) ends with "When create refuses a root" (step 7, L291: "wipe it, load the words `mr child` printed ... with no passphrase"). §14.10's reasoning ("pages that only a `create --root -` sitting reads") is false for these two pointers. A creator whose own grown key has a passphrase and who follows step 7 wipes a signer and reloads without the passphrase; `create` then refuses again at ST-RR-06 (a): fails closed, needs a no-seat refusal in a root-record run (seats not mapped to the root) plus a passphrased own key. Fix text (build owns, FOLLOWUPS `owed-to-build`): list L146, L291 in §14.10's changed rows with the ST-C-01 form ("with the passphrase that seed was given when it was made, or with none if it was given none"), or say the two pointers in a root-record run print ST-C-... unchanged and accept the cost in §14.10.

## Nits
- N-1 (pre-fold) ST-RR-04's advice "give its keys with `--keys-file`" does not say that a key block's `record @<j>=…` line is a keys-file line only after its leading word `record` is removed (§5 :369 "a valid `--keys-file` line (Q13)"; Q13 is `@i=<card>`). Fails closed.
- N-2 (d389a8b1d, Opus) ST-RR-17 reads "…never `create`: give each with the passphrase … in `--passphrase <n>=…`": the colon after "never `create`" can be read as contradicting the next clause (root's passphrase never in `create`, a seed's does). Suggest "never `create` for the root's; for a seed's own: give each with …".

## Fold accounting (r3 findings by source)
pre-fold / earlier folds: M-1 (2fb215d9a, Opus 5.5 medium), M-2 (pre-fold), M-3 (38f63c662, Sonnet 5.5 medium), N-1 (pre-fold), N-2 (d389a8b1d, Opus 5.5 medium). From r1 fold (47d6f68e3, a005aa08f, a78c38620, Sonnet 5.5 medium): 0. From B52 fold (7d36adfaa, Haiku 5.5): 0. From r2 fold ebe8f6875 (Haiku 5.5 medium): 0.

## Checks 4-6
- Consistency: §14.7 exit list, §14.8 map, E84-E86, ST-RR-19 and the row agree. Already filed and not repeated: r2p-m1..m4 (ST-RR-19 fp source, `ms_rr_remint` B source, E84 omits ST-RR-19, E86/§14.10 opening without B51).
- Advice lens: ST-RR-06, -11, -17, -18, ST-C-03/04, -05..-19 followed literally cannot give a wrong card or binding; every wrong input is refused by the record check or the fingerprint matches. ST-C-04's "run again and type it" is runnable.
- Run what you print: rows `ms_rr_*`, `ms_child_pass_*`, `ms_child_words_end_text` name a fixture (J1/J1p/J3/J4, FX1) and an exit code or output. Rows that pin only text: `ms_stop7_*` (five rows), `ms_rr_reads_only_its_fields` (stdout byte-equal), `ms_rr_hot_record_route` (no exit-1 case). Design concern (ungraded): `mr child`'s prompt cannot tell a creator's letter from an heir's (B51 is kept by the sitting only); accepted in §14.4.

Model: Claude Sonnet 5.5 (claude-sonnet-5-5).

0 C / 0 I / 3 M / 2 N
