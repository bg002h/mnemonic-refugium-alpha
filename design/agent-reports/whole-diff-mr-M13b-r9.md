# Whole-diff review r9: M13b `mr upgrade`, the r8 fold (`23ce43e..bbcb26d`, toolkit `53e836b`)

## Verdict: RED

**0 Critical, 1 Important.** There are also 1 Minor and 1 Nit.

**The fold itself is correct.**
- It fixes r8 I-1 and r8 m-1 as reported. Every mutation of the new md1 route that the matrix is built to catch fails its cells.
- The `undecided_group` change causes no `mr1` regression.
- The md1 route stays out of floors, confirmation, `--hot-on` and `resolve_id`.
- TRACE, E47, E48, FOLLOWUPS and the manual agree with the code, with one exception: the claim that "the md1 set aside … holds the child by construction".

**The Important finding.** `upgrade`'s set-aside, which the fold now depends on, can set aside **another wallet's** md1 as "the md1 card being upgraded". Setting it aside skips both the collision test and the new md1 guardrail. The card is then issued silently, although that md1's own Pubkeys TLV proves the hot child sits on one of its cold seats (I-1 below).

## Critical

None.

## Important

### I-1 (r9): a different wallet's md1 with the same keys in other seats is set aside as "the md1 being upgraded", skipping the md1 guardrail and the collision test

**Where.**
- `crates/mr-cli/src/create/sibling.rs` `upgraded_md1` (L596-L622) and `keys_agree` (L630-L645).
- A given md1 is `Upgraded::Is` ("keyed copy") when all of these hold:
  - it has the same template id and paths (`may_be_upgraded_md1`);
  - every seat's key is known;
  - no declared fingerprint differs **per seat**;
  - its keys match the new seats' keys **as a multiset per origin path, whatever seat each is at**.
- The multiset reading came from r4 I-1, for unbound `--sibling-keys`, whose seat cannot be told. It is also applied to keys whose seat *is* identified: a Pubkeys TLV key, or a bound `@i=` key.
- `set_aside_upgraded` then drops the card (`create.rs` L1431-L1434) before `collision_check` (L1459) and before `md1_history` (L1498).

**Probe.** File deleted; copy at `/home/claude/scratch-m13b-r9/zz_probe_r9_final.rs`, output in `probe_head.txt` and `probe_head4.txt`.
- **The run.** `upgrade` of an OH md1 (`or_d(pk(@0),and_v(v:pkh(@1),after(…)))`) with both seats at `m/48'/1'/7'/2'` and `--hot @0` (the hot child 24/0 of seed A).
- **P7, the given card.** A **mirror wallet** on the same template and path: its Pubkeys TLV keys @0 with the heir's key and @1 with the hot child. The test asserts `sw.xpub(0)==up.xpub(1)` and `sw.xpub(1)==up.xpub(0)`. It has no Fingerprints TLV. So it is a different script and a different wallet, and the hot child fills its cold heir seat @1.
  - `--sibling` and `--bundle-card` both **exit 0**, with "`--sibling` md1 b77c8d2b: it is the md1 card being upgraded, not its own sibling (§7): set aside". The card is issued with no refusal and no collision. As `--bundle-card`, the mirror wallet is also dropped from the bundle list.
  - Not set aside, the same card would be refused twice over: by the collision test (the same xpub at the same path on seat @0 vs its seat @1) and by the new `md1_forward` (its seat @1's TLV key is the hot child).
- **P8, the same route through bound `@i=` keys.** The md1 given back, with `--sibling-keys @0=<heir record> @1=<child record>` (records carrying `00000000`). It is set aside as "it is the md1 card being upgraded" (exit 0).

**Why it is Important.**
- §5c ("any card given with `--sibling` or `--bundle-card`", no override) and §7 ("the md1 being upgraded is not its own sibling"; a collision is refused with no override) are both bypassed. The build holds identified-seat evidence and issues the card anyway. This is the r6, r7 and r8 I-1 class.
- The configuration is realistic. Mirror owner/heir wallets are a common family pattern: Alice-owner/Bob-heir and Bob-owner/Alice-heir, on one template and one account path. The hot device's loss then lets a thief spend the mirror wallet once its heir branch opens.
- The fold's own text is false for this card:
  - E47 "A given md1 in the hot/cold guardrail";
  - E48 (6) "The md1 set aside here is not read: its hot seat is the child's by construction";
  - the manual `45-mr.md` L463-L464 "The md1 that `upgrade` upgrades, given back, is set aside and not checked: its hot seat holds the child".
- This mechanism predates the fold (r4). But r8's fix relies on the set-aside to exempt exactly one card, so the gap now makes its no-override refusal incomplete.

**Fix, with rows.**
- In `upgraded_md1`'s keyed-copy test (and in `keys_agree` for the `SamePayload` route), require each **identified** key (`g.identified_keys[i]`: bound, TLV or fingerprint-placed) to equal seat i's key. Keep the multiset comparison only for the undecided keys (`g.undecided[i]`), whose seat cannot be told.
- A card that fails this falls through to the collision test and `md1_forward` as before.
- Rows:
  - P7 (the TLV-keyed mirror md1) as `--sibling` and as `--bundle-card`: refused;
  - P8 (bound swapped keys): refused;
  - the r4/r5 rows `…_shared_genuine_copy_set_aside` (unbound, any order) must stay green.
- Correct E47, E48 (6) and the manual in lockstep.

## Minor

### m-1 (r9): the matrix is fixed in three dimensions it does not vary, and four mutations of `md1_forward` survive it

Mutations were run on `m13b_fold_r8_matrix` and reverted; outputs are in `/home/claude/scratch-m13b-r9/mut/`.

| Mutation | What it does | Result |
|---|---|---|
| M4 | `history.md1_cards.iter().take(1)`: only the first given md1 is read | 0 cells fail |
| M5 | seat @0 of an md1 never examined | 0 cells fail |
| M11 | `md1_forward`'s empty-`may` fallback replaced by `[0]` | 0 cells fail |
| M12 | `md1_forward` ignores fingerprints when narrowing an undistinguished group | 0 cells fail |

- **Why they survive:**
  - the holder is always at md1 seat @2 (M5);
  - every run gives exactly one md1 (M4);
  - no md1 combines an undistinguished fill with a partial Fingerprints TLV (M11, M12).
- **HEAD behaves correctly on the first two dimensions.** My probe P1 (holder at @0 and at @1, via Fingerprints TLV, Pubkeys TLV and bound keys) is refused on the right seat. P2 (two md1s, the holder second, and then first) is refused.
- **Fix.** Add rows:
  - the holder at @0;
  - two md1s with the holder second;
  - a shared-path md1 that declares fingerprints for @0 and @1 (other seeds) but not for @2, filled unbound, with the child among the keys: expect "fills md1 …'s seat @2".

## Nit

- **n-1 (r9, predates the fold).** Both new refusals end "let the search take another child". In `upgrade` the child is fixed by the md1's own hot seat, so the search cannot take another. The `mr1` refusals already carry the same tail. An `upgrade`-specific remedy would read better, for example "this md1 cannot be upgraded with that hot seat beside it; give the other card up or move its funds".

## r8 findings: status

| Finding | Status | Evidence |
|---|---|---|
| r8 I-1: the guardrail never read a given md1 | **Fixed**, but see r9 I-1 for the set-aside hole | See the mutation list below |
| r8 m-1: the TLV route of the two letter warnings had no row | **Fixed** | W1 and W2 (r8's own mutations) each fail 3 tests: 2 matrix cells plus `m13a_create_r8_hot_child_letter_tlv_another_seed` or `m13a_create_r8_letter_reuse_tlv_another_seed` |
| r8 n-1: `from_card`'s TLV fallback unreachable from the CLI | Unchanged; not a defect | — |

Mutations of the r8 I-1 fix (the md1 rows cover every route):

| Mutation | What it does | Cells failing |
|---|---|---|
| M1 | `md1_forward` not called | 10 of 24 in each md1 row |
| M2 | `md1_cards` not assigned | 10 of 24 in each md1 row |
| M3 | the undistinguished-group part removed | 2 of 24 |
| M6 | `undecided_group` reverted to `seat_letters.len()` | 2 of 24 |
| M7 | the md1's candidates dropped | 2 of 24 |
| M8 | `xpubs` in place of `identified_keys` | 2 of 24 |
| M10 | fingerprints dropped | 2 of 24 |

**The r8 probe, re-run.** The matrix cells reproduce it: an md1 with a Pubkeys TLV, a Fingerprints TLV, bound `--sibling-keys` or unbound identified `--sibling-keys` (divergent per-seat paths), × `--sibling`/`--bundle-card` × `create`/`upgrade`. Each is refused "hot child 24/0 of seed A fills md1 <prefix>'s seat @2: …". Case (d) (no evidence) is issued with no line. My P1 re-runs the shared-path forms at seats @0 and @1.

## Audit of the matrix (146 cells)

- **The count checks out:**
  - forward: 6 routes × 2 holders × 2 flags = 24 cells, times 4 (kind × verb) = 96;
  - the upgraded md1 given back: 2;
  - reverse: 24 × 2 verbs = 48.
- **Evidence is as the route says.**
  - For `mr1` cards, `try_mint` asserts that the minted card carries exactly its route's TLV.
  - For md1 cards, `md1_fps = (route == Fps)` and `fully_keyed` only for Tlv. The records carry real fingerprints. The md1 has no Fingerprints TLV on the key routes, so placement is by path or binding, as named.
  - The UnboundFill md1 has no declared fingerprints, so the group is all 3 seats, which matches the expected "@0, @1 or @2".
- **The outcomes are precise.** Every refusal asserts exit 1, no `card:` line and the full refusal text. Issued cells assert exit 0.
- **Weak spots.** The md1 "other" cells and the md1 NoEvidence cell assert absence only. That is correct for "silence", but it does not prove the guard ran. The "child" cells prove that.
- **Dimensions missing:** see m-1 (seat position, several md1s, partial fingerprints) and I-1 (the md1 set aside that is not the upgraded wallet).
- **Probed, and correct at HEAD:**
  - several md1s: P2;
  - the upgraded md1 given back alongside another md1 holding the child: P4, set aside and then refused on the other;
  - `00000000` at the holder seat with a TLV key: P5, refused by the key; with no key, issued silently, per E47;
  - an md1 seat at the new card's own hot-seat path `m/499'/1'/32'`: P6, refused by the collision test (xpub, or fingerprint and path).
- **Mixed md1 + `mr1`.** Not probed. The code runs the two loops independently, and the `mr1` loop only returns early on a refusal.
- **Runtime.** The file's 8 tests take 23.6 s under `cargo test` (opt-level 2). That is acceptable.

## `undecided_group` and non-interference

- **`(0..paths.len())` is safe for `mr1` cards.** `from_card` builds `paths` from `resolved_paths` for the same n seats as `seat_letters`, and the old early return still covers a card without paths.
- **The whole workspace is green:** 1,644 passed and 0 failed (`full.txt`, `cargo test --locked --workspace`; `cargo-nextest` is not installed on this box).
- **The md1 route touches nothing else.** `md1_cards` is assigned at `create.rs` L1498, after `hotrun::history`, `plan` (floors, confirmation, `--hot-on`, `resolve_id`) and the set-aside. It is read only at `history.rs` L1285-L1289, in the forward order, and never by `confirm`, the reverse order or `hot_on`.

## Adversarial checks on the whole fold

- **Allowlist.** The two new texts quote only bounded public typed values: word count, index, parent letter, the md1's 8-hex id prefix (already printed as "md1 <prefix>") and seat numbers. They go `Error` → `Failure::from` → `public_text` → the `out.rs` sink. No key text, user fingerprint or secret is printed. The probes' hot-child words appear only on the seed-print channel.
- **Exit codes.** Both variants exit 1. There is no new `Failure::usage`, so the exit-2 closed list (`m12_fold_e45`) is untouched.
- **Fixtures.** Both variants are in `every_error` (`m9_guard.rs` L4514-L4527). `m9_guard_separators_error_display` checks the fixture list against the declared variants and passes.
- **Windows line endings.** `check()` normalises `\r\n`, and the new texts are single lines.
- **TRACE recount, by independent parse** (8-cell rows, escaped pipes honoured, 13 RETIRED rows excluded):
  - Total **1,577**: D 95, P 364, W 66, O 298, F 196, V 192, A 366;
  - M13a 299 (P 114, W 18, O 94, F 53, V 5, A 15); M13b 155 (P 47, W 4, O 20, F 53, V 6, A 25);
  - no row name is duplicated;
  - by exact name against the captured run: M11 229/229, M12 140/140, M13a 299/299, M13b 155/155.
- **E47, E48 (6), FOLLOWUPS `mr-spec-errata-e47`/`e48` and the manual `53e836b`** agree with the code and with each other, except for the set-aside claim in I-1.
- **Clean-up.** The probe file and its binaries are removed, the tracked tree is clean (`git status` empty) and no background processes remain.

## For the spec thread

- **The md1 in "any card given".** §5c should say explicitly that a given md1's seats are all cold for the forward order, and that the reverse order and `--hot-on` do not apply to it. The build does this as E47's reading.
- **When is a given md1 "the md1 being upgraded"?** §7 names the rule but not how to tell. The build matches unknown-seat keys as a multiset per path, which I-1 shows is too loose for identified keys. The spec may want to pin the rule to "the same descriptor, and every identified key equal per seat".
- **`00000000` against E29, and the Pubkeys TLV route in §5c.** Both are still open from r8.
