C=0 I=1 M=5 N=3

# Whole-diff review JF8-C r1: spec PR 64 build, items (2)-(6), (8), (10)-(14)

Reviewer: independent, adversarial, read-only. Range `9b0460ca..7143612b` (RED `2e702047`, GREEN `0c55ee0c`,
docs `3e050823`, test-only fold `8bb3dbff`, report `7143612b`) and toolkit `5d06d6cc`. Every command below was
run on a fresh build of `7143612b` (rust 1.85.0, `CARGO_TARGET_DIR` off `/tmp`, lld); the RED tree was built
separately from `git archive 2e702047`. Advice texts were followed in bash 5, zsh and fish. **dash is not
installed on this machine** (no busybox; `/bin/sh` is bash), so dash was not run. All scratch (target dirs,
probe copy, fixtures, logs) is deleted.

## Critical

None.

## Important

### I-1. The "seat map unverified" line, followed as printed, is a usage error (exit 2) wherever the holder's kit holds no plate and no value

`crates/mr-codec/src/seating.rs:5374` (item (11); spec §5c L11491-L11510)

The line this diff rewrites, `mr verify MR1_CARD --network <net> --seeds "THEIR_SEED" --keys THEIR_KIT_PLATES
THEIR_KIT_SEAT_CHECKS`, is printed on every seed-less `create`. It is also printed for a holder whose kit holds
every seed, and so neither mk1 plates nor `--seat-check` values. Both placeholders are then empty, and the
command as printed ends in a bare `--keys`.

- **Scenario A.** `create wsh(multi(2,@0,@1,@2)) … --role alice=creator:A,B,C` with fingerprints. This is the
  shape of every `m13a_fold_r5` snapshot.
  - alice follows "seat 0: … the holder of that seed must run …" with her kit's contents.
  - `mr verify <card> --network testnet --seeds "<seed A>" --keys` gives `error: a value is required for
    '--keys <mk1…|records>...' but none was supplied`, exit 2. This happens with seed A alone and with all
    three seeds.
  - With `--keys` dropped, the same run passes.
- **Scenario B (newly reached through M-1).** An owner-heir card with `--hot @0`, `--no-fingerprints` and
  `alice=creator:A,B`. The line for seat 1 drops `"THEIR_DEVICE_RECORD"`, so alice's literal run is again the
  bare `--keys`, exit 2. The pre-diff text kept the record, so `--keys` had a value there.

Provenance:
- In Scenario A the base binary (`9b0460ca`, text `--keys THEIR_KIT_PLATES`) gives the same exit 2. It is not
  introduced by this diff, but this diff rewrote the line and kept the dead end. The spec's text at L11496 has
  the same form.
- It is the operational face of the implementer's ST-C1 (placeholders printed where the kit gives no value).
  ST-C1 records the wording question but not that the printed command cannot run.

Fix direction (spec thread, with ST-C1): print `--keys …` only when the holder's kit holds a plate, a value or
the record, or say "leave `--keys` out when your kit holds no plate and no value".

## Minor

### M-1. The "seat map unverified" line's kit-values test diverges from the kit notes on a hot-seat card, dropping the record where the kit gives no value

`crates/mr-codec/src/seating.rs:5357-5371` against `crates/mr-codec/src/kits.rs:2703` (`kit_gives_values`)

`create_letters` decides "the holder's kit notes give values" with its own heuristic: some unkeyed seat's letter
is not in the role's letter set. `kit_gives_values` instead uses `KitCard::covered`, which counts the hot seat
as held by any role that lists the hot child's parent. On a hot card the hot seat's letter is the child's
letter, which no role lists, so the heuristic says "values" for a kit that has none.

Reproduced on owner-heir `--hot @0 --hot-child A:24 --no-fingerprints --seat-map C,B --accept-typed-letter @1
--role alice=creator:A,B`:
- alice's kit has `mk1 plates: none` and no `--seat-check` line.
- The seat 1 line nevertheless reads `--keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, without the record.
- The spec (§5c L11505-L11506) prints the record "only where the holder's kit notes give no value", so here it
  should have been printed.

Outcome: the command is the I-1 usage error. With the record restored, the run still fails ("seat @0 is not
confirmed"), so no wrong card is accepted. The divergence is real, and no row covers a hot card here.

Fix: use `kit_gives_values` (or `covered`) in place of the letter heuristic.

### M-2. The move's step (2), followed at any kit that holds a seed, is refused for that kit's own seat

`crates/mr-cli/src/create/sibling.rs:1226` (item (11))

`mr verify NEW_CARD --network testnet --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` at alice's kit (plates
@1, @2 and their two values) is refused: "seat @0, letter A: no seed and no plate given: give seat @0's seed
with `--seeds` …", exit 1. bob's and carol's kits are refused the same way for @1 and @2.

The refusal names its remedy, so the run is recoverable. It is pre-existing: the base binary with the base text
gives the same refusal. It is spec-verbatim (L18463). The executor's line, whose helper kit holds every plate,
passes. A spec-thread item: step (2) needs `--seeds "THEIR_OWN_SEED"` at a kit that holds seeds.

### M-3. The placeholder refusal for the two new placeholders tells the user to put keys where `--seat-check` arguments go

`crates/mr-cli/src/keys.rs:92` (reached by item (2)'s new words)

Pasting `THEIR_KIT_SEAT_CHECKS` or `EXECUTOR_KIT_SEAT_CHECKS` unchanged (bare, in the `--keys` position where
the recovery lines print them) gives: "`THEIR_KIT_SEAT_CHECKS` is a placeholder from `mr`'s printed text: put
the mk1 plates or `[fingerprint/path]xpub` records, each in quotes there".

Followed literally with the open heir's export:
1. Putting the kit's plates there gives "plate 1 and plate 3 carry the same key: … drop one".
2. Dropping them gives an export with exit 0, with each plate "only filled". That is the pre-R8-2 state the item
   exists to end.
3. The untied line then names the values, so the run is recoverable.

`jf8_pr64_2_new_placeholders_are_named_when_pasted` pins only the "is a placeholder" prefix, and the Build impact
(2)'s "new placeholders in R8-27's placeholder test" is deferred to JF8-D. The toolkit manual's "Printed
placeholders" row documents the same "for a key" text. Fix: a seat-check placeholder's remedy reads "put the
`--seat-check` arguments your kit notes or bag sheet give, each with its flag (or nothing, when they give none)".

### M-4. `jf8_pr64_4_a_value_confirms_a_hot_child_filler_too`'s RED failure is item (13)'s, and its value is the run's own

`crates/mr-cli/tests/jf8_pr64.rs:900` (RED failure at RED L921, which is HEAD L931)

At the base the row fails on its precondition: the untied line is absent, because the base prints the seeds'
refusal alone. That is item (13)'s merged refusal, not item (4)'s confirmation. Its RED therefore does not show
that item (4)'s hot-child confirmation can fail.

The value it then gives is the `sc:` that the refusal itself printed over the run's keys, which is circular. It
proves the mechanics, but it would also pass an implementation that confirmed from any self-computed value.

Fix: take the value from `create`'s kit notes, or compute it from the known child and plate keys as the other
rows do with `fx.sc`.

### M-5. `mr-guard-sweep-speed` Status contradicts itself

`design/FOLLOWUPS.md:1131`

The appended sentence ends "… Cost figures: build 3's open-scan-cost-d38eff6 measurement. Closed." It directly
follows "The entry stays open for the owner's close.", and the field still reads `**Status:** \`open\``. The
coordinator's text was not available to this reviewer, so verbatim-ness is not confirmed; the contradiction
stands either way. Either the entry is closed (Status and the preceding sentence change) or "Closed." refers
only to the ruling (and should say so).

## Nit

- **N-1.** The toolkit manual `45-mr.md` (at `5d06d6cc`) L540 and L617 add two double-backtick spans whose
  content ends in a backtick: ``…give it as `@0=` `` and ``…pass `--accept-unconfirmed-seeds` ``. They render in
  CommonMark, but they break the house rule.
- **N-2.** The passphrase holder's checklist line (`guard.rs:3077`), followed literally with the kit's plates,
  record and values, ends "verify: passed, but seat @0 is only filled". The values' wallet halves cover @0's
  record key, but Q31 ("a seat a plate or record fills still needs its own value") leaves it untied. This is
  spec-conformant; flagged for the spec thread.
- **N-3.** The hot-key other-coin text "rerun with `--network main`" (`hotrecord.rs:255`), followed on a testnet
  `create` whose other inputs are testnet, meets mainnet-only refusals (the tip anchor first). This is
  spec-verbatim and is the plate twin's form.

## Advice table (every text added or changed, followed literally)

All rows ran in bash, zsh and fish, and the three shells gave byte-identical output in every row. Plates were
minted with the `mk encode` command `create` printed (mk 0.13.0) and pasted bare as engraved, in 5-character
groups. Values were taken from the kit notes or bag sheet `create` printed. HEIGHT/TIME are 1000000/1900000000.

| # | Text (item) | Case | Result |
|---|---|---|---|
| 1 | Bag label `verify --digest D`, then `export … --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS` (2) | fp 2-of-3, carol sealed | verify exit 0, "card digest: matches"; export exit 0, @0 and @1 "tied by `--seat-check`", @2 confirmed by the Fingerprints TLV |
| 2 | same | forged plate @0 (stranger's key, owner's fp) | exit 1 at the key half, "seat @0: plate 1 has sc:…" |
| 3 | Bag label passphrase clause: borrowed plate "with that kit's `--seat-check` value", `--seeds` dropped (2) | carol's seed passphrased; alice's @2 plate and @2 value | exit 0, all three plates tied |
| 4 | Open kit note `verify --digest`, then `export … THEIR_KIT_SEAT_CHECKS` (2) | fp; `--no-fingerprints`; nofp with co-signer holding B,C | all exit 0, every plate tied (nofp: seed @2 "confirmed by `--seat-check` value 1") |
| 5 | Executor-mode heir's note and executor's line (`EXECUTOR_KIT_PLATES EXECUTOR_KIT_SEAT_CHECKS`) (2) | MULTI fp, OH fp, MULTI nofp | verify exit 0; export exit 0, plates tied |
| 6 | Untied report line "give the `--seat-check` value … for set X, seat @i" (2) | export without values, then with them | untied, then tied |
| 7 | Nothing-found cause "give the values … which refuse such a plate" (2) | forged plate plus sheet values | refused at the key half (row 2) |
| 8 | Wrong-seat "give it as `@0=`" (3) | export, member, verify; `@0=sc:…` and `ID:@0=sc:…` | export and verify tie @0; member goes on to the next refusal (seat @2's own value), as designed |
| 9 | Co-signer/open-heir checklist line (11) | fp sealed bob; nofp bob; nofp co-signer B,C; nofp open carol; fp open carol | all end "verify: passed" |
| 10 | same, record kept | nofp, bob holds A,B,C (one "THEIR_DEVICE_RECORD") | exit 1, "seats @1, @2 are not confirmed …"; with three records, passes. Singular placeholder, pre-existing |
| 11 | Executor checklist line `--keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` (11) | exec MULTI, OH, nofp | "verify: passed" |
| 12 | Passphrase holder's line (11) | MULTI, seed A passphrased, alice's kit | exit 0, "passed, but seat @0 is only filled" (N-2) |
| 13 | "Seat map unverified" line (11) | fp sealed and nofp: each holder, own seed and all held seeds | passes, except a co-signer given only "that seed" (missing his other seat; refusal with remedy) |
| 14 | same | creator holds every seed (fp, and nofp kept-record) | **exit 2, bare `--keys`** (I-1); nofp single record refused for the other seats |
| 15 | same | hot `--no-fingerprints`, alice holds A,B | **exit 2**, record dropped (M-1, I-1) |
| 16 | Move step (2) (11) | each kit of a moved MULTI set | digest step passes; keys step refused for the kit's own seat (M-2) |
| 17 | Extra plate label value: `address`/`verify` "(for an extra plate, the value on its label)" (5) | creator-only fp, nofp, OH two-seed | address hands out; verify ends bare "verify: passed" |
| 18 | Placement ending (5) | 10 snapshots, 5 fixtures, 4 vectors, checked by an independent script | ending present exactly where seed M's seats plus extras stored with M are every seat |
| 19 | `SeatsUnconfirmed`/merged refusal "or your kit notes' values" (4)(13) | nofp, seed B, plates @0,@2 | one refusal (untied lines first); `--accept-unconfirmed-seeds` lifts only the seeds' half; with values, hands out |
| 20 | verify remedies "or your kit notes' values" (4) | nofp, seeds only | refused; one value confirms every seed seat, "verify: passed" |
| 21 | `member --as md1` note "give seat @1's mk1 plate to get one" (8) | fp keyless MULTI, seed B | note printed; given the plate, `--from-mk1` command printed; md 0.20.3 runs it, exit 0, renders `wsh(multi(2,…))` |
| 22 | mk1 count "each string … but its last has 111" (10) | strings minted by mk 0.13.0 | non-last string 111, last 102/108; count right when typed as engraved groups, hyphenated, and last-first |
| 23 | Re-mint note `--accept-typed-letter @j` (13) | nofp, seeds A,B,C; seeds A,B plus `@2`; OH_SWAPPED, seed of typed @0 only | re-mint from the note gives the recorded digest and `verify --digest` matches; typed numbering correct on the swapped template; without the new consents, refused |
| 24 | Placeholder refusal for the new words (2) | pasted unchanged into `--keys` | remedy says "put the mk1 plates or records" (M-3) |
| 25 | Hot-key other-coin "rerun with `--network main`" (14) | mainnet record at m/86'/0'/0' on a testnet create | text as spec; rerun meets the mainnet tip anchor (N-3) |
| 26 | Parentage pass line, "type it again" lead (14) | rows `jf8_pr64_14_*` (passphrase fixture) | not re-run in shells (no shell-visible quoting); texts compared verbatim to spec L19584-L19594 and L19663-L19673 |

## Snapshot hunk table (every moved line vs `9b0460ca`)

Method: an undo script paired every `-`/`+` line pair across the 16 snapshots and 5 vectors. It reverted only the
intended PR 64 text edits, then required equality. **0 unpaired, 0 mismatched lines.** No epoch, address,
verdict, digest, set id or refusal moved. Every snapshot card declares fingerprints, so the co-signer line's
record removal is correct there.

| File | Moved lines, by class |
|---|---|
| m12_golden export_oh_history / export_oh_plates | untied value clause ×2, nothing-found line +1 each |
| m12_golden export_r21_seeds / export_try_seatings | nothing-found line +1 each |
| gs__create_height31_out, pe__create_height8_out | seat-map line +THEIR_KIT_SEAT_CHECKS ×16, label `sc:` ×16, co-signer line ×1 each |
| m13a_fold_r5 3of5 / decaying / older12 / stress | seat-map ×7/14/12/16, labels ×7/14/12/16, co-signer ×1 |
| m13a_fold_r5 block_table_seeds / nums / oh / oh_tr / role_vault / word1_abandon | seat-map ×2, labels ×2, placement ending ×2, co-signer ×1 (two-seed cards, where the ending applies) |
| vectors c1_same_seed_multi2 / hot_no_cold_owner_key / heir_older2400 | placement ending ×3/×2/×2 (A,A,B: both places cover every seat; verified) |
| vector kit_vec_card_length | executor placeholder and gloss ×2 |
| vector refuse_seat_unconfirmed | `SeatsUnconfirmed` values clause ×1 |

Regenerating GS and PE from this build is circular for this fold alone, but harmless: the script shows that the
only moves are the three intended classes.

## Verified

- **Full suite at `7143612b`:** `cargo nextest run --locked`, 3301 run, 3301 passed, 31 skipped. `cargo clippy
  --locked --all-targets -- -D warnings` exit 0; `cargo fmt --check` exit 0. Core 31/31 was taken as settled
  and not re-run.
- **RED (`2e702047` built separately).** 74 rows: 61 fail and 13 pass. The 13 passing rows match the report's
  guard list exactly, and each was read: it asserts a text or refusal that must stay, and could fail. 60 of the
  61 fail at an assertion on their own item's text or behaviour (extracted per row). The exception is M-4.
  The fold `8bb3dbff` only adds assertions, following the `@0=` remedy. No RED row was weakened between RED and
  GREEN; `jf8_pr64.rs` is unchanged apart from that fold.
- **Re-pinned existing rows.** Changed values moved from "another seat's sc" to `nobody_sc` (the new wrong-seat
  text is pinned by `jf8_pr64_3_*`). `jf7_n_j1n1`'s `lacks("--seat-check ")` still catches a flag in the spend
  line. `jf6_s50_1_…q31_stands` was flipped as superseded, with Q31-for-no-value re-pinned in
  `jf8_pr64_4_no_value_still_refused`. No weakening found.
- **TRACE.** The 75 JF8 Part C rows are exactly the 75 test functions of `jf8_pr64.rs` and
  `jf8_pr64_codec.rs`. All 160 `jf8_` functions repo-wide are TRACE rows. All 75 quotes were found by script in
  their cited spec lines. The phase table re-sums: every row's columns equal its Rows, and the columns equal the
  Total, 2623 with P 1019. JF8 is 151 (P 151).
- **Spec fidelity, item by item.** Spec texts were compared verbatim with the build:
  - (2): bag label, passphrase clause, executor note and line, open note, untied line, nothing-found cause and
    its order;
  - (3): key-half network clause, wrong-seat text, wallet-half "copied wrong" and bracket;
  - (4): confirmers line, `SeatsUnconfirmed`, verify refusal and warning;
  - (5): label, placement ending, untied refusal, verify ending;
  - (6): new `against_mixed` arm;
  - (8): all four `md_lines` branches and both notes;
  - (10): count tail;
  - (11): co-signer record condition, executor and passphrase-holder lines, move step;
  - (12): (a) hot-heir note, (b) `parent_seat_confirms`, including the two-fingerprint exception;
  - (13): merged refusal and re-mint gloss;
  - (14): pass-line forms, refusal lead, other-coin record.

  Deviations: only those the implementer lists as ST-C1 to ST-C7, plus M-1.
- **Items (15) and (16) need no build.** `pre_release_tail` is at `plates.rs:1447` with three call sites in
  `seating.rs`, and the five `b3n_` rows pass. `open_somewhere` (`guard.rs:1425-1461`) is uncapped and
  unchanged.
- **No gap in items (1), (7) and (9).** Rows exist for every test the Build impact names: (1) `jf8_r8_1_*` and
  `jf8_a_r1/r2/r3_*`, covering (a)-(d), records/mixed, both tie refusals, the `--word1` form, the digest step,
  the moved kit and the swapped `--role`; (7) `jf8_r8_11_*` plus the two `jf8_a_r2` rows, including
  `--check-all-epochs` minting and "open: no"; (9) `jf8_b_advice.rs`.
- **Wrong-key / wrong-branch probes.** None weakens a refusal.
  - A value confirms seeds only on a both-halves match, and every wallet half hashes every seat's key.
  - Q31 holds: no value leaves the seed unconfirmed, and a plate seat still needs its own value.
  - A key-half-only match confirms nothing.
  - The merged refusal still refuses, and `--accept-unconfirmed-seeds` does not lift the untied half.
  - `--against`'s new arm only adds a key comparison where it previously compared by fingerprint or refused;
    forged plates are now refused. The ordering change is ST-C4.
  - (12)(b) confirms only on a derived xpub or a declared non-zero fingerprint, and never with two fingerprints
    on the letter. The disprove question is ST-C5.
  - Bounds were checked for possible panics: `parts.get(string - 1)` (string is 1-based), `seated[&i]` (guarded),
    `stored_to_typed[&i]` (non-hot stored seats).
- **E58 and manual.** E58 Part C's claims and the toolkit manual `5d06d6cc` were spot-checked against binary
  output (confirmed-by line, wallet bracket form, wrong-seat text, `--against` refusal, md notes, mk1 count,
  label and placement, parentage forms): all match. Bare `<x>`: none outside code spans in the changed lines of
  E58, TRACE, FOLLOWUPS, the build report and the manual. The double-backtick spans are N-1.
- **Not verified.** The coordinator's verbatim `mr-guard-sweep-speed` sentence (not available; see M-5).
