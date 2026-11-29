# FOLD-e48 — build erratum E48 (M13b `upgrade`) folded into SPEC_refugium_mr1.md

Source: build branch `claude/project-thread-o0042a` (head `ac195bd`),
`design/SPEC_ERRATA_mr_v0_1.md` §E48 (written against `bb1c05b`; (1),
(6), (8), (10), (14) changed and (17) added by the M13b review fold),
checked against `crates/mr-cli/src/create/uprun.rs`,
`create/sibling.rs`, `create.rs`, `crates/mr-codec/src/upgrade.rs`,
`error.rs` and `crates/mr-cli/tests/m13b_upgrade_hot.rs` on that ref.
Build FOLLOWUPS: `mr-spec-errata-e48`, `mr-spec-upgrade-sweep-at-tip`.
Base: `8db2fe2` (the E47 fold, PR 17, pushed, not merged). Not
committed.

## Readings folded (each *default*, E48; status letters in brackets)

- "What `upgrade` is" [a], (1) order of admission [b], (2)
  `--no-fingerprints` refused [c], (5) no typed column [f], (6) the md1
  given back [g], (7) collision advice [h], (8) skips [i], (9) proof
  lines [j], (11) "none" [k], (14) the hot seat against the md1 and in
  §4's rule [q]: §7 `upgrade`, new "**How `upgrade` runs**" list at the
  end of the bullet (a *Keys* item there states the keyed-seat
  refusal, `uprun.rs` L192, and that every unkeyed seat's key comes
  from `--keys`, E48 (15)); "The md1 being upgraded is not its own
  sibling" now points to it. (8)'s mint check also lands in §3 (the
  admitting-encoder paragraph); (14)'s rule rerun also in §4 (the
  sentence "The refusal of a seating that differs from the rule can
  then arise only on an `upgrade`") and a pointer in §5c's r39 I-1
  upgrade vector ("refused before the proof").
- (3) witness whenever any seat is unkeyed [d]: §7 `upgrade` ("A
  witness is required for a keyless md1 (§4), and, *default* (E48), for
  any md1 with a seat its Pubkeys TLV does not key …", the build's
  refusal text), the refusal list ("that has an unkeyed seat and comes
  with no seating witness"), §4 ("`upgrade` of a keyless card, and of
  any card with a seat its Pubkeys TLV does not key …").
- (4) stub refusal relaxed only by `--funded-address` [e]: §2 stub
  paragraph.
- (10) deadline and sweep prints [k], answer (a) sweep trigger [l],
  answer (c) `--as descriptor` [n]: §6 "Deadlines are checked where a
  member is produced", new "**The trigger at the tip**" and "**The
  prints**" sentences; §6 *Ranges and bounds*' r51 N-2 sentence now
  names the sweep message as the one place the finality lag counts;
  §7a step (3) says which `--as` fits which use and that a printed
  command names `--as descriptor`.
- Answer (b), fully keyed card needs neither `--keys` nor `--seeds` [m]:
  §7 `member` (new sentence after the output list), §7 `address`
  (parenthesis after the synopsis), E45's closed list in "Input and
  output" ("given no keys or seeds on a card with a seat its Pubkeys
  TLV does not key"), and the sweep print (§6: `--keys <mk1…>` only on a
  card with an unkeyed seat).
- (12) flag set [o]: §7 `upgrade` synopsis (`[--keys @i=… …]` optional,
  `[--keys-file <file>]`, `--sibling <mr1|md1> [--sibling-keys …]`) and a
  parenthesis after it (less `<template>`, `--template-preset`,
  `--round`, `--min-deposit`; `--index`/`--change` conflict with the
  descriptor witnesses).
- (13) r24 M1 vector on testnet [p]: §5c r24 M1 vector (testnet at
  `m/48'/1'/0'/2'`, `@0`/`@1` keyed by the md1's TLV, a witness since
  `@2` is unkeyed, `--first-hot-child C`, as the build's
  `m13b_upgrade_vec_r24m1_shared_parent_letter`); a pointer bullet in
  §7 `upgrade`.
- (15) shared parent letter in both verbs' hot-child run [r]: §5c.
- (16) `hot` rerun at epoch 0 and the first receivable epoch [s]: §5c
  "Listing `hot`".
- (17) resolved origin path in kit notes [t]: §7 `create`'s every-kit
  origin-path line.

Status block: new entry "Build errata E48 fold, reviewed at r68" (counts
TBD) after the output-allowlist ruling entry, readings (a)–(t), a
7-item **Build impact** list.

## The four questions

- **(a) Sweep trigger at the tip** (E48 (10), `mr-spec-upgrade-sweep-at-tip`).
  Checked against Core's semantics: `IsFinalTx(tx, nBlockHeight,
  nBlockTime)` returns final when `nLockTime < (nLockTime <
  LOCKTIME_THRESHOLD ? nBlockHeight : nBlockTime)`; for the next block,
  `nBlockHeight` = tip height + 1, and under BIP 113 `nBlockTime` is the
  previous block's (the tip's) median time past. So a height lock n is
  final in the next block iff n ≤ tip height, and a time lock t iff t <
  tip MTP. The spec's `--time` is the tip's median time past (§7), so
  §6's strict "before the tip" is exact for times and one off for
  heights. Default: a height deadline at or before the tip counts as
  past (the message reads "now"), a time deadline only before
  `--time`. This matches §7a ("a height at most the tip's height; a time
  below the tip's median time past") and the build's `member
  --for-spend` print ("final at the next block once the tip's height is
  at least it", which the spec does not quote). Build impact (3): the
  build must change (`sweep_00`, `m13b_upgrade_sweep_trigger_text`).
  Not changed: §6's deadline-guardrail tie rule ("a lock exactly at the
  tip passes" under `--min-lead 0`, E36, r50 I-1, a *default*): it
  guards a new deposit, not coins already there; the same finality lag
  applies to it, which §6 already states and does not model (r51 N-2).
  Whether the guardrail should also refuse a height lock at the tip
  under lead 0 is left for review (see below).
- **(b) Fully keyed card, `member`/`address` without keys or seeds.**
  Adopted. Checked for conflicts: E45's closed list (the usage error
  narrowed to a card with an unkeyed seat, still a named post-parse
  check, exit 2); `verify` already takes `--keys` and `--seeds` as
  optional; `export`'s synopsis still requires `--keys` or `--seeds`,
  left unchanged (not asked; a fully keyed card's heir would give seeds
  to spend anyway), noted for review; r35 I-1 keeps `member --as policy`
  refused when no seat comes from a seed or plate, so the new sentence
  says `--as policy` still needs one. §2's "`member` and `address`
  require mk1 cards, or seeds seated by the card's seat map" concerns
  the seats a card does not key and is left as is. Build impact (4): the
  build changes M11's `member`/`address` and the sweep print.
- **(c) `--as policy|descriptor`.** The printed step (3) names `--as
  descriptor`: §7a step (4) sweeps by "Sweep on stock Core", which
  imports `member --for-spend --as descriptor`'s `importdescriptors`
  JSON (`"active": false`, `"timestamp": 0`); `--as policy` stays
  available to register the member on a signer. Build impact (5).
- **(d) Witness whenever any seat is unkeyed; r24 M1 on testnet.**
  Adopted (the safer reading; consistent with the operator's "Upgrade
  works only when it is unambiguous, and refuses otherwise"). The r24 M1
  vector now names the witness it needs and `--first-hot-child C`.

No answer contradicts an owner ruling recorded in the spec.

## Not folded

- E48 (1)'s parenthesis about when the build used to parse the witness
  descriptor, (6)'s about what the build first set aside, (14)'s
  "Before, …" history beyond one sentence: build history.
- The build's test and function names beyond the Build impact list.

## Notes for review

- (14)'s rule rerun changes what `upgrade` refuses (a hot seat on a
  shared origin path of a card without fingerprints, since the
  amendment below); marked as the
  build's reading in §7 and the status entry.
- The sweep message and the deadline guardrail treat a height lock
  exactly at the tip differently under `--min-lead 0` (message "now";
  guardrail passes). Kept at r68 m-5 with the reason stated in §6 (see
  "r68 fold" below).
- `export` needs neither `--keys` nor `--seeds` when every card is fully
  keyed (r68 m-3, *default*, Build impact (4)).
- `git diff` '-' lines (against `8db2fe2`): 36 after the r68 fold; see
  "r68 fold" below for the count and check. Added lines over 83 columns:
  only the `member` synopsis lines (96 and 85), in the synopsis style.

## r68 fold

Review r68 (0 Critical / 1 Important / 6 Minor / 4 Nit), all folded
with the reviewer's wording, adapted only for accuracy against build
`ac195bd`.

- **I-1 (mainnet vectors).** The reviewer's 4-step fix, exactly. §5c's
  r24 M1 parenthesis now says the build refuses mainnet minting while Pr
  is unregistered (plan D7, §9 Q35) and that the spec states no such
  refusal. The r21 I2 vector keeps `m/48'/0'/0'/2'` and says the build
  runs it on testnet at `m/48'/1'/0'/2'`. The §7 vectors paragraph adds
  that the build runs every `create` and `upgrade` vector off mainnet
  (plan D7) and that a vector's network changes no outcome but its
  paths' coin type. The §7 bullet's "and the build refuses to mint one"
  stays: it describes the build, not the spec.
- **m-1.** The r39 I-1 upgrade vector names its card (a Fingerprints
  TLV, no Pubkeys TLV), its seating witness (the wallet's descriptor)
  and where it is refused (before the proof, by the declared
  fingerprint, §7 `upgrade`).
- **m-2.** §2's `member`/`address` requirement is scoped to seats the
  Pubkeys TLV does not key, and the derivation sources now include the
  card's own xpubs.
- **m-3 (export).** Extended. Checked against the spec and `export.rs`:
  on a fully keyed card every seat is filled by the Pubkeys TLV
  (precedence (a0)), and the only seed-dependent parts of export (bundle
  entry accounts, child discovery) already have a no-seeds path that
  runs as in any run given no seeds. Nothing in export's seating or
  discovery needs a seed or plate on such a card. The synopsis group is
  now optional; a run with a card that has an unkeyed seat and neither
  flag is still refused. Recorded in status (m), *default*, and Build
  impact (4): `export.rs` `run` must stop refusing when every card is
  fully keyed.
- **m-4.** Build impact (3) now says `sweep_00` has `v < now` on both
  axes and must use `v <= now` for heights.
- **m-5 (tie rule).** Kept E36's tie rule. §6 now says why: the
  guardrail tests the lead the user asked for, so under `--min-lead 0` a
  lock at the tip is accepted as the user's choice, while the sweep
  message only reports spendability. Nothing in the spec's text makes
  that untenable. Noted in status (l).
- **m-6.** "`--first-hot-child C` (the mandatory history input, §7; the
  refusal comes before the history check)". The reviewer's "the CLI
  replay rule" was replaced with the spec's own term for the input.
- **n-1.** Dropped "and `member --for-spend`'s print".
- **n-2.** The `upgrade` synopsis shows `[--bundle-card <mr1|md1>
  [--sibling-keys …] …]`.
- **n-3.** "only on a minted card with a seat its Pubkeys TLV does not
  key (that is, an md1 that was not fully keyed; …)".
- **n-4.** The `member` and `address` synopses show the key group as
  optional, `[(--keys … | --seeds … …)]`.

Status header: "reviewed at r68 and r69", with r68's counts filled
(all folded) and r69 TBD.

'-' lines against `8db2fe2`: 36, each read. 16 are intended
replacements: 9 synopsis lines (`upgrade` keys, sibling and
bundle-card; `member` 2; `address` 2; `export` 2), the refusal list's
"keyless" (2), the E45 list (1), the §2 m-2 rewrite (3, one of which is
unchanged text re-wrapped), and `export`'s "strings; *default*, E46);
the output begins" (1, words kept, split into two sentences). The
other 20 are mid-line insertion points with every word kept. No vector
or requirement was lost. No reading contradicts an owner ruling.

## r69 fold

Review r69 (0 Critical / 1 Important / 1 Minor / 0 Nit), all folded.

- **I-1 (a vector's network).** The §7 vectors paragraph's r68 sentence
  "a vector's network changes no outcome but its paths' coin type" was
  wrong: the same paragraph says `--network` also selects the address
  format, the extended-key serialisation and the tip anchor, and that
  off mainnet the height/time check only warns. Replaced with the
  reviewer's exact sentence: "The build runs every `create` and
  `upgrade` vector off mainnet (plan D7). A vector's network changes its
  paths' coin type, its addresses and extended-key versions, its tip
  anchor, and a mainnet tip-check refusal into a warning (below); its
  seating, verdicts and refusals otherwise stay the same (E48)."
  Mirrored in status item (p), tagged r69 I-1.
- **m-1 (`export`'s exit code).** Took the first option, matching the
  build (`export.rs:208`, `Failure::fail`): the refusal of a run with a
  card that has an unkeyed seat and neither `--keys` nor `--seeds` now
  reads "(exit 1: unlike `member` and `address`, not in E45's closed
  list; *default*, E48)". Mirrored in status (m) and Build impact (4)
  (the build keeps that refusal, exit 1, for a card with an unkeyed
  seat). E45's closed list is unchanged.

Status header: "reviewed at r68 to r70", with r69's counts filled (all
folded) and r70 TBD.

'-' lines against `8db2fe2`: still 36, the same set checked at r68.
Every r69 edit changed only lines this fold added; two status lines it
lengthened were re-wrapped. No vector or requirement was lost. Added
lines over 83 columns: only the `member` synopsis lines (96 and 85), in
the synopsis style. No reading contradicts an owner ruling.

## Amendment (bfd0721)

The build updated E48 at `bfd0721` (its review r2 fold, `c357f4e`):
(6) and (14) changed again, (18) added, (19) records answer (b) as
built, and (3) and (10) record answers (d), (a) and (c). Edited on the
working tree over local commit `54ecb82`; not committed.

- **(14) the rule is the minted card's.** §7 `upgrade`'s "The hot seat
  in §4's rule": each seat's slot declares the fingerprint the minted
  card will carry (the md1's declared one, else the key's or seed's,
  none under `--no-fingerprints`); with fingerprints step (1) seats each
  plate by its own and the upgrade is issued; so the refusal arises on
  a card without fingerprints, with the build's remedy text (drop
  `--no-fingerprints`, or `create` on a new account), and on a card
  with fingerprints, reached only by a declared `00000000`, "`upgrade`
  keeps the md1's keys: `create` a card on a new account". The old
  "Before this reading, … on an md1 without fingerprints …" sentence
  is replaced, and the run-timing sentence added (the rule runs with
  the binding check before the seeds are read when every card
  fingerprint is known then, and always once the letters are). "goes
  through steps (2) and (3)" became "goes through the rule", since with
  fingerprints step (1) seats it. §4's "can then arise only on an
  `upgrade`" now adds "and there only on a card without fingerprints
  (`--no-fingerprints`) or through a declared `00000000`". Status (q).
- **(6) the md1 given back.** Diff against the fold: the fold set aside
  a given md1 whose declared fingerprints and *known* keys agreed; the
  build now sets aside only the md1 itself (payload equal) or a keyed
  copy whose **every** seat's key is known and equal, with no declared
  fingerprint that differs. A given md1 with a seat whose key is
  unknown is left to the collision test ("one key on two cards", or
  refused as undecidable with the `--sibling-keys` advice). §7 and
  status (g) updated.
- **(18) the bundle list's count.** New §7 `upgrade` bullet; §7
  `create`'s 16-entry refusal notes that `upgrade` counts such a
  `--bundle-card` only after its set-aside. Status (u).
- **(19) a fully keyed card needs no keys.** Already said by the fold
  (status (m), §7 `member`, `address`, `export`); added to §7 `export`
  that its exit-1 refusal comes "once the cards are read", as (19)
  says. Build matches (`export.rs` refuses only when a run's card is
  not fully keyed; `member.rs`, `address.rs`).
- **Spec-thread answer (i).** Beside E45's closed list: `member` and
  `address` given neither flag read the card first, so a card string
  that does not decode gets its refusal (exit 1) before the usage
  error; the list is unchanged (*default*). Worded "does not decode"
  rather than "unreadable": a card value refused as seed words or an
  ms1/mk1/md1 string is itself exit 2 in the list. Status (v).
- **Spec-thread answer (ii).** §6's trigger now says a height deadline
  equal to the tip prints "now" even with a lead in force, since it
  spends in the next block (*default*). Status (w).
- **Status entry.** Head `bfd0721`; review line "reviewed at r68 to
  r71", r70 filled (0 Critical / 0 Important / 0 Minor / 0 Nit), r71
  TBD. Build impact rewritten at `bfd0721`: (3) the sweep trigger, (4)
  the fully keyed card and (5) step (3)'s `--as descriptor` now match
  the build (they differed at `ac195bd`); (6) notes the rule on the
  card's fingerprints; (8) to (10) added for (u) to (w).

'-' lines, working tree against `54ecb82`: 60, each read. They are the
replaced status lines (header, head, (g), (q), the "No wire change"
line that now carries (u) to (w), and the old Build impact (1) to
(7)), the §4 "arise only on an `upgrade`" tail, §6's "So under
`--min-lead 0` …" sentence (every clause kept), the E45 and 16-entry
lines (split at the insertion point, every word kept), the hot-seat
paragraph (the "md1 without fingerprints" history sentence replaced
as asked; the refusal text kept and extended by the remedy), the md1
given back (rewritten to the strict set-aside; the "another wallet"
sentence kept), and `export`'s refusal line (words kept). Dropped as
build history only: Build impact (3)'s
"`m13b_upgrade_sweep_trigger_text` changes". Against `8db2fe2`: 38, the 36 checked at r68 to r70
plus the E45 and 16-entry lines above. No vector or requirement was
lost. Added lines over 83 columns: only the `member` synopsis lines.
No reading contradicts an owner ruling.

## r71 fold

Review r71 (0 Critical / 1 Important / 1 Minor / 1 Nit), all folded
with the reviewer's proposed fixes. Checked against `bfd0721`
(`uprun.rs` `card_slot_fingerprint`, `with_remedy`).

- **I-1 (the rule is general).** The five steps:
  1. "The rule is the minted card's" through the run-timing sentence
     moved out of the hot-seat paragraph into §7 `upgrade`'s *Keys*
     bullet, opened with "§4's rule, for every seat the md1 does not key
     (a `--keys` binding and the hot child's key alike), is the minted
     card's (the build's reading, which relaxes what `upgrade` refused;
     *default*, E48)", both remedy texts kept there. The general remedy
     quotes the rule's own text ("…: an heir would seat it wrong …")
     rather than the hot child's example.
  2. The hot-seat paragraph keeps only that the child's key goes
     through the rule with the others (*Keys*, above), named "the hot
     child's key", with its example refusal and "with the remedy *Keys*
     gives", and the `create` sentence.
  3. §7's refusal list: "(on the minted card's fingerprints, *Keys*
     below)" after "differ from what §4's seating rule would give".
  4. Status: the rule split out of (q) into a new reading (x), in the
     reviewer's words plus m-1's `00000000` wording and the run-timing
     clause; (q) now ends "the rule being (x)'s".
  5. Build impact (11): "(x): matches the build since its review r2
     fold (`card_slot_fingerprint`, `with_remedy`; `m13b_fold_r2`)".
     Build impact (6) no longer carries the rule.
- **m-1 (`00000000`).** Verified in `card_slot_fingerprint`: a key's
  `00000000` on a card that adds the TLV is left open for a seed. §4's
  tail and the *Keys* text now read "a `00000000` fingerprint, declared
  by the md1 or given by a record no seed replaces (§9 Q38)"; status (x)
  the same.
- **n-1.** Status (v) now ends "(§7 "Input and output"; E48 (19), as
  built)".

Status header: "reviewed at r68 to r72", with r71's counts filled (all
folded) and r72 TBD.

'-' lines, working tree against `54ecb82`: 61, each read. They are the
set checked at r71 plus the refusal list's "`@i=` bindings differ …"
line and the *Keys* bullet's "md1's stored numbering, under §4's
rule." line, both extended at the end with every word kept. The
hot-seat paragraph's old lines keep the refusal text (now "…"
elided after the rule's text, the whole of it given in *Keys*). No
vector or requirement was lost. Against `8db2fe2`: 39, the 38 checked
before plus the refusal list line. Added lines over 83 columns: only
the `member` synopsis lines. No reading contradicts an owner ruling.

## r72 fold

r72 (`REVIEW-mr1-r72.md`): 0 Critical / 0 Important / 0 Minor / 1 Nit.
n-1 folded with the reviewer's wording (status (x): the refusal was the
M13b build's, which the M13b fold extended to the hot child's key); not
re-reviewed.

## Amendment (e808d37)

The build closed M13b at `e808d37`; E47 and E48 are final there. PR 17
folded E47 as of build `23b6c35`, and is frozen, so every E47 change
since then is folded here too. `git diff 23b6c35 bfd0721` of the
errata file has no E47 change, so E47's changes are those of the M13b
review r4 to r10 folds, all inside `git diff bfd0721 e808d37`. Edited
on the working tree over local commit `ecfa2a2`; not committed.

**Owner rulings recorded** (Brian, 2026-10-01 01:17, in the build
thread; FOLLOWUPS `mr-m13a-allowlist-refusal-texts` resolved at build
`7c0720e`), as rulings, not *default*, in a new status entry:

1. The allowlist's refusal texts stay as they are; no narrower entry
   (a file path, one ASCII word on no BIP-39 list) is quoted again.
   Written into §7 "What `mr` quotes"; the E47 fold's Build impact (3),
   which left the question to the owner, now says the ruling closed it.
2. A fingerprint `00000000` decides nothing: it identifies no seat and
   is never compared, beside E29 (which still governs what a minted
   card declares). Written into §2 beside E29. The "§9 Q38" citations
   for "`00000000` not compared" (§7 `upgrade` hot seat, status (q))
   now cite this ruling, as the build replaced its own "§9 Q38"
   citation (review M13b r7 m-3). §9 Q38 (refuse or warn on a
   `00000000` record) stays *open*: the ruling does not settle it. The
   citations "(§9 Q38)" beside "a record no seed replaces" stay,
   since they refer to such a record.

**E47 changes** (new status entry "Build errata E47 amendment",
readings (a) to (f), all *default*):

- `--sibling-keys` placement (§7 `create` "Card values and their
  keys"): identification (bound, Pubkeys TLV key, declared
  fingerprint, the one open seat left); unbound fills of every open
  seat they may be; the partial-set refusal ("give every key of that
  path, or bind each with `@i=`"); the "cannot each take a seat"
  refusal; the wrong-fingerprint and contradicts-the-TLV refusals; the
  existing path, seat, count and repeat refusals; known versus
  identified keys; unidentified fills known for collisions, undecided
  for the per-seat readers; the residual (a foreign key given as the
  card's own on a card without fingerprints is the user's word; build
  review M13b r6's "Residual risk").
- The collision test over every known key and every seat at a new
  seat's path, `00000000` deciding nothing, then (letter, path), else
  undecidable; a collision on undistinguished seats names them.
- §5c: the guardrail reads each seat's identified key, so a given
  `mr1` card's Pubkeys TLV keys are evidence (the coordinator's
  *default*), and candidate keys for undistinguished seats; "any card
  given" includes md1 cards, every seat cold, forward order only (the
  coordinator's *default*), with the md1 refusal texts; the md1
  `upgrade` sets aside not read.
- The cross-card-impossible print: `00000000` as no fingerprint; an
  md1 whose Pubkeys TLV keys a seat not listed.

**E48 changes** (E48 entry):

- (6): rewritten in §7 `upgrade` "The md1 given back": "it is the md1"
  (identified keys equal their own seat's; multiset only for
  undistinguished fills and only on the md1's payload) and "it has the
  md1's payload" (its own note); a mirror wallet and a differing key
  make another wallet; an md1 with the md1's payload whose unbound
  `--sibling-keys` fill seats its fingerprints do not tell apart is
  refused, exit 1, with the build's text; "tell apart" = every seat of
  the group declares a fingerprint and all differ (review M13b r11
  n-2). Status (g).
- The `upgrade` remedies (new §7 `upgrade` bullet "The guardrail's
  remedies"): the forward guardrail refusals and the `--hot-on` floor
  refusals (`HotOnNewerChild`, `HotOnSharesIndex`). Status (y), Build
  impact (12).
- (14): the binding's own check runs before the seeds always; only
  the rule's comparison waits (review M13b r3 m-1). The *Keys* bullet
  and status (x).
- Status: head `e808d37`; reviews "r68 to r73", r72 filled (0 / 0 / 0
  / 1 Nit, folded), r73 TBD; Build impact at `e808d37`, every item
  matching the build.

**Not folded / left open:**

- E47's question whether the cross-card-impossible print is meant for
  runs without `--seeds` at all (it can appear only there): left for
  the spec thread.
- §4's heir seating (step (1), a slot that declares a fingerprint) is
  not re-read under ruling (2) by this fold: the ruling's text is
  general, but the build applies it in the cross-card, history and
  `upgrade` readers, and this fold names only those (§2). Flag for
  review whether step (1) with a declared `00000000` needs a sentence.
- Build history (the r4 to r10 sequence), test names beyond Build
  impact.

**'-' lines.** Against `ecfa2a2`: 59, each read: the replaced E48
status lines (header, source, the ruling list, (g), (q), the (x)
tail, Build impact (1) and (11)); the E47 entry's Build impact (3)
line (words kept, extended); §2's E29 line (words kept, split, "on
it" now "on such a record"); the cross-card print, the allowlist
"under the ruling" line and the collision test line (words kept,
extended); `--sibling-keys`' "Its keys map … value k")" (replaced by
the placement rule, the refusal text kept); the *Keys* run-timing
sentence (replaced as E48 (14) now reads); the hot seat's "§9 Q38's
unknown fingerprint" (replaced by the ruling); and "The md1 given
back" (rewritten; every earlier case kept: the keyed copy, the notes,
the bundle list, the unknown-key case with both refusal texts, the
differing key). Against `8db2fe2`: 48. No vector or requirement was
lost. Added lines over 83 columns: only the `member` synopsis lines.
No reading contradicts an owner ruling.

## r73 fold

Review r73 (0 Critical / 4 Important / 3 Minor / 2 Nit), all folded
with the reviewer's proposed texts.

- **I-1 (ruling (2)'s scope).** Scoped to what the build applies, which
  is what the owner agreed to ("the build treats it as deciding
  nothing"). §2 now reads: in `mr`'s own cross-card and history tests
  `00000000` identifies no seat and is not compared (placement, the
  collision test, the guardrail, confirmation and `--hot-on`, the
  letter-reuse warnings, the cross-card-impossible print, `upgrade`'s
  hot-seat check); §4's seating rule (md's own test), `upgrade`'s
  binding check and seating rule, and its given-back test compare the
  declared bytes. Added the reviewer's sentences to §4 step (1) and to
  "The md1 given back" (twice). The rulings status entry restated
  ("not compared in `mr`'s cross-card and history tests, as the build
  treats it"), and the E47 amendment's Build impact (3) now names
  `real()`, `hot_seat_check` and the byte comparisons. This answers the
  earlier open note on §4 step (1).
- **I-2 (`--hot-on` on candidate keys).** §5c's forward branch now has
  the "deriving none" case, the fingerprint and `--hot-on` routes and
  the letter preference; confirmation says a hot seat filled so is
  disproved when the child is none of those keys. Status (d) adds
  "unless `--hot-on` names the card".
- **I-3 (the refusal's precedence).** The lead-in of "The md1 given
  back" excepts the refusal case, and the refusal paragraph opens with
  "a given md1 that the bullets above would set aside … is neither set
  aside nor read as another wallet". A same-payload card with a
  differing key stays under the first "not set aside" bullet.
- **I-4 (the cross-card-impossible print).** No behaviour change: the
  print stays as built. Status (f) of the E47 amendment ends with the
  reviewer's *open* sentence, and a new §9 Q39 states the problem and
  the reviewer's suggested default (print on runs with `--hot-child`
  for each given md1 with a seat nothing decides; drop "on a run given
  no seeds" and the "no seat letters … no `--seeds`" words), labelled
  as the spec thread's recommendation pending a decision. This answers
  the earlier open note on the print.
- **m-1.** Status (g): "(they tell them apart only when every seat of
  the group declares one and all differ)".
- **m-2.** §7 placement: "(a key that carries no fingerprint, or
  `00000000`, is never refused for it: it decides nothing, §2)".
- **m-3.** §5c's three route lists now say "identified key (its
  `--sibling-keys` xpub, else its Pubkeys TLV key, below)".
- **n-1.** Build impact (12): "(`hotrun::guard_failure`: the four
  forward refusals, `HotOnNewerChild` and `HotOnSharesIndex`)".
- **n-2.** §7 placement refusals: "and paths, never a key's text nor a
  fingerprint".

Status: E48 entry "reviewed at r68 to r74", r73 filled (0 Critical / 4
Important / 3 Minor / 2 Nit, all folded), r74 TBD; the E47 amendment
entry "reviewed with the E48 fold at r73 and r74".

'-' lines against `ecfa2a2`: 65, each read: the 59 checked at r73,
plus §4 step (1)'s "takes the one key that satisfies it" line (words
kept, extended) and five §5c route-list lines (every word kept,
"`--sibling-keys` xpub" now inside "identified key (its
`--sibling-keys` xpub, else its Pubkeys TLV key, below)"). No vector
or requirement was lost. Added lines over 83 columns: none in this
diff. No reading contradicts an owner ruling: ruling (2) is now
written to the scope the owner agreed.

## r74 fold

r74 (`REVIEW-mr1-r74.md`): 0 Critical / 0 Important / 0 Minor / 1 Nit.
n-1 folded with the reviewer's wording (the §5c print paragraph points to
§9 Q39); not re-reviewed.

## Q39 default

Spec thread, 2026-10-01 (the build agreed): §9 Q39's recommended
default is adopted and Q39 closed as *default*. Edited on the working
tree over local commit `14182e9`; not committed.

- **Trigger.** Checked the spec for a hot child without `--hot-child`:
  there is none. `--hot` needs `--hot-child` (a usage error otherwise),
  `--first-hot-child` and `--hot-on` need it too, and the hot-child
  search runs only from `--hot-child`'s parent, in `create` and in
  `upgrade` (§5c, §7). So the trigger is written "a run given
  `--hot-child` (in `create` or `upgrade`)"; `upgrade` keeps the md1's
  hot child.
- **§5c print paragraph** rewritten: one line per given md1 card with a
  seat that no fingerprint, identified key or candidate key decides;
  "the cross-card hot/cold check was not possible for md1 <policy id
  prefix>'s seats @i, …: no fingerprints and no `--sibling-keys` tie
  them to the hot child (§5c)"; a declared `00000000` is no fingerprint
  there (ruling (2) as scoped); a seat its Pubkeys TLV keys is decided
  and not listed (the old "an md1 whose Pubkeys TLV keys a seat is not
  listed", now per seat); the md1 `upgrade` sets aside is not listed.
  "On a run given no seeds" and "no seat letters … no `--seeds`" are
  dropped.
- **§5c md1 paragraph:** "Where nothing decides, nothing prints"
  became "no refusal and no letter-only line prints …; the
  cross-card-impossible print (below) names such seats".
- **Status (f)** of the E47 amendment entry: no longer *open*; states
  the as-built behaviour and the adopted default. Build impact (1) now
  excepts (f)'s trigger and text, and a new Build impact (4) says the
  build must change after its M14 (`create.rs` `crosscard_impossible`).
- **§9 Q39** closed as *default*.
- **Status lines:** E48 entry "reviewed at r68 to r75", r74 filled as
  it was, r75 TBD; the E47 amendment "reviewed with the E48 fold at
  r73 to r75".

'-' lines against `14182e9`: 41, each read: the status header, the
r74 lines and the E47 amendment's header (re-dated); status (f)'s open
sentence and Build impact (1) and (3) tail (replaced as above, words
of (3) kept); the §5c "Where nothing decides" line; the eleven lines
of the old print paragraph (replaced; the `00000000` and Pubkeys TLV
points kept); and the seventeen lines of the open Q39 (replaced by the
closed text, the problem statement kept). No vector or requirement was
lost; no added line is over 83 columns; no reading contradicts an owner
ruling.

## r75 fold

Review r75 (0 Critical / 0 Important / 2 Minor / 2 Nit), all folded
with the reviewer's proposed fixes.

- **m-1.** The E47 fold entry: reading (p) adds "(superseded: the
  print's trigger and text are §9 Q39's, closed 2026-10-01; the E47
  amendment entry below)", and Build impact (11) adds "(as built then;
  the spec now differs, the E47 amendment's Build impact (4))".
- **m-2.** E47 amendment status (f): "does not list a seat its Pubkeys
  TLV keys (as built, it does not list an md1 whose Pubkeys TLV keys
  any seat, or that was given `--sibling-keys`)"; Build impact (1):
  "and (f) but for its trigger, its selection (per seat) and its text
  (4)".
- **n-1.** Status (f) and §9 Q39: "so it appears only where there is no
  hot child and so nothing to check" (in (f), the clause "which has no
  hot child" dropped beside it, to avoid saying it twice).
- **n-2.** §9 Q39 now opens in §9's convention: "39. (Closed as
  *default*, spec thread 2026-10-01, the build agreeing: the print runs
  on `--hot-child` runs.) **The cross-card-impossible print** (E47,
  §5c). …".

Status: E48 entry "reviewed at r68 to r76", r75 filled (0 Critical / 0
Important / 2 Minor / 2 Nit, all folded), r76 TBD (a Minor-only
re-check); the E47 amendment "reviewed with the E48 fold at r73 to
r76".

'-' lines against `14182e9`: 46, each read: the 41 checked at the Q39
fold, plus the E47 fold entry's (p) line and Build impact (11)'s two
lines (words kept, extended) and two more lines of status (f) (its old
whole-card clause, replaced by the per-seat clause with the as-built
reading kept). No vector or requirement was lost; no added line is over
83 columns; no reading contradicts an owner ruling.

## r76

r76 (`REVIEW-mr1-r76.md`, a Minor-only re-check): 0 / 0 / 0 / 0.
