# Whole-diff adversarial review: JF3 Importants (FIXLIST-r3 R3-1 … R3-7), r1

Reviewer: independent adversarial reviewer (Claude Opus 5.5), 2026-10-04.
Branch `claude/project-thread-o0042a` at `ff42734` (pulled, up to date).
Commits reviewed: batch I-a `74e2dfe` (RED), `0c4d270` (GREEN), `65f45c0`
(docs); batch I-b `122b9d5` (RED), `1f82002` (GREEN), `ff42734` (docs);
toolkit `9b2f538`, `6d92f1a` (`docs/manual/src/40-cli-reference/45-mr.md`).
Spec: `design/SPEC_refugium_mr1.md` at master `3c2331b` (fetched; §1a
L3201-3209, §7 "Restoring the cheap hot wallet" L10588-10609).

## VERDICT: GREEN — 0 Critical / 0 Important / 6 Minor / 2 Nit

## Gates run (once, captured to file)

- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast >
  target/tmp/jf3-imp-r1.txt`: exit 0; **2046 passed, 0 failed, 31 ignored**.
- `cargo fmt --check`: clean. `cargo clippy --locked --all-targets -- -D
  warnings`: clean.
- TRACE rows by exact name: the JF3 section ("Journeys round 3 fix log")
  names 35 rows (18 batch I-a + 17 batch I-b); all 35 appear as `ok` in the
  captured run (nextest is not installed on this box, so the count is taken
  from the one `cargo test` capture, not an `-E 'test(=…)'` run).
- m9_guard `every_error`: the three new variants (`HotChildHistoryDisproved`
  ×2, `DeclaredFingerprintMistyped` ×3, `SeedLanguageHint`) are listed;
  `HotOnCardNotGiven`, `KeyedSeatMismatch` pre-existed.
- Ignored Core rows (`crates/mr-cli/tests/m14_regtest.rs`): grepped for every
  changed text (DESTINATION, restore lines, "derived from seed", "hot-child
  history", grouped keys, fingerprint texts). Only L160 reads the `sendall`
  line by its command shape (unchanged); the `--first-hot-child A` mints are
  on fresh seeds with no disproved card (no new warning). No row pins a
  changed text. Not run (no bitcoind here).
- CI on `ff42734`: run 37192361759, **success** (`65f45c0`: 37186759195,
  success).

## Probes (built `mr`, scratch under `target/tmp/review-jf3/`, removed)

Fixtures from `/home/claude/journeys/work/J1-r2/` and `J6-r2/` (no `*-r3`
dirs exist); mk1 plates minted by a temporary ignored test calling
`mk_codec::encode` (removed; no mk CLI on the box).

- R3-2: card minted from record `[587b44d2/…]` (mistyped for 587b44d1).
  `verify --seeds A,B --keys @0=rec @1=rec` → exit 1,
  `DeclaredFingerprintMistyped` text (bound and unbound). `member`/`address`
  with records → exit 1, but with the old "no given seed has its
  fingerprint … a wrong seed or a wrong passphrase?" text (Minor m1).
  `member --for-spend` with plates → exit 0, warning + "seat 0 is
  fingerprint-disputed: the policy is offered for display only"; the JSON
  carries `[587b44d2/499h/1h/0h]` (Minor m2). Correct cards: `export`
  seeds+plates on card_wsh, `verify` seeds+records, a passphrase card
  (alice `hunter2`) verify with bob + records → no false refusal or warning.
- R3-1: verify card_wsh with plates grouped by space, `-`, `,`; unquoted
  groups; uppercase groups; a 2-string plate as two values in either order;
  a keys file with CRLF lines and rows of 8 groups (space and hyphen) → all
  exit 0, stdout identical to the unbroken plates. Interleaved A0 B0 A1 B1 →
  exit 1, "string 1 of a 2-string mk1 plate, given without …". An ms1 string
  appended in an mk1 value is not merged (refused). A group mistyped with a
  valid bech32 char → checksum refusal naming `mk repair`; mistyped with
  `b` → "neither an mk1 plate nor a record" (Nit n1). Nothing secret
  echoed (keys are public; no seed words in any keys message).
- R3-5 (J6 hot1.card, made with passphrase `tr0ub4dor`; alice given
  without it): run 1 → exit 1 `HotChildHistoryDisproved` naming set
  21c2508df4ce95f1, entry C/24/0, `--passphrase 1=PASSPHRASE`, no
  `--first-hot-child`. Run 2 with `--first-hot-child C` → exit 0, stderr
  warning, history line "…is not this seed's child, so it is not seed C's
  hot-child history", and "this child is derived from seed C with no
  passphrase: if seed C has one, stop …".

## Findings

### Critical
None.

### Important
None. The items the brief asked to judge for Important:

- **R3-2 recovery choice (keep the declared fingerprint, seat disputed).**
  Not a silent watch/spend: addresses do not depend on the origin
  fingerprint, so `export`'s scan finds the funds either way; `--for-spend`
  warns twice on stderr and the policy form is display-only. The JSON's
  descriptors carry the disproved fingerprint, so a hardware signer of the
  seed will not sign that PSBT (see m2) — a usability gap at recovery, not
  a loss: the seed is in hand and the warning names the true fingerprint.
  Before this batch, (a) already kept a record/plate fingerprint silently;
  only the (a0)-with-supplier path changed (seed's → declared). Owner
  choice 1 in E53. Minor.
- **R3-2 "not fixed" cases.** (i) Seeds alone on an unkeyed fingerprinted
  card: still refused (no false pass). (ii) A seed whose fingerprint is
  another seat's: `create` refuses two seats with one fingerprint and two
  letters ("equal master fingerprints need one letter"), so a copy-pasted
  fingerprint cannot mint a two-letter card; no false pass found. (iii)
  No-fingerprint card, unkeyed, seeds alone: refused. None reaches
  Important.
- **R3-5 `--first-hot-child` warn-not-refuse.** The refusal no longer
  offers the flag; a user who types it anyway gets a stderr warning naming
  the disproved card and the missing passphrase, and stdout's passphrase
  line now says "with no passphrase: if seed C has one, stop". The minted
  child is of a seed the user holds (empty passphrase), and the cold paths
  are unaffected. Spec §5c makes a disproved card no history input, so the
  warning is the spec-closest reading. Minor at most (m4).
- **R3-7 export/--for-spend read the matched list without consent.**
  Violates spec §1a (master L3209 "This is a hint, never a seating"; and
  the consent rule, L3220-3226, "every verb that takes `--seeds` refuses a
  seed it would derive in another language … unless given
  `--accept-seed-language <n>`"). But the owner's fix list orders it
  ("export/--for-spend warn and export seats the match"), E53 records it as
  an erratum and owner choice 5, the consent warning text is printed, and
  the match needs a 32-bit fingerprint hit (≤ 9·k·2^-32 by chance). No funds
  risk. Minor (m3): the spec erratum is not routed to the spec thread.

### Minor

- **m1 — `member`/`address` diagnose a mistyped *record* fingerprint as "a
  wrong seed or a wrong passphrase?".** `crates/mr-codec/src/seating.rs`
  (records never supply a key in `member`/`address`, so (a)'s
  `declared_fp_check` is not reached; the (b)/(e) refusal fires). Repro:
  card minted with `--keys "@0=$(sed s/587b44d1/587b44d2/ recA0.txt)"
  "@1=$(cat recB1.txt)"`, then `mr --network testnet member CARD --epoch 0
  --slot 0 --height 916000 --time 1759300000 --seeds ALICE --keys
  "@0=<bad record>" "@1=<recB1>"` → exit 1, "seed 1 has this letter but fp
  587b44d1, not the card's 587b44d2: a wrong seed or a wrong passphrase?".
  Refused (no false pass), but it sends the user to doubt a correct seed;
  `verify` with the same inputs names the mistyped fingerprint. Suggest:
  when a given record at the seat's path carries the declared fingerprint
  and the seed derives the record's xpub, use the R3-2 text.
- **m2 — at recovery the disputed seat's descriptors carry the fingerprint
  the seed disproved, with no spend remedy.** `seating.rs:1874-1879`
  ((a0): seed fp → declared when a supplier declared another; before this
  batch the seed's was used), `:2063-2065` ((a): declared kept, as before);
  warning text `error.rs` `fp_mistyped_text(…, true)` ends "re-mint … before
  any deposit", which does not apply once funds sit on the card. Repro:
  above card, `member … --for-spend --seeds ALICE --keys <plate @0 fp
  587b44d2> <plate @1>` → JSON `pk([587b44d2/499h/1h/0h]tpub…)`. A signer
  holding 587b44d1 will not sign that PSBT. Suggest (owner choice 1): either
  use the seed's fingerprint in the recovery verbs, or add to the warning
  "to spend funds already on this card, use `[<fp>/…]` (the seed's) in the
  descriptors".
- **m3 — R3-7's spec erratum is not routed.** E53 R3-7 calls the
  export/--for-spend seating an "erratum to §1a's 'never a seating'", but
  FOLLOWUPS `mr-journeys-rerun-fixlist-r3` (R3-7 line) lists no spec item,
  and the consent rule (§1a L3220-3226: without `--accept-seed-language`
  the seed is refused) is not named as amended either. Add both to the
  spec thread's items, as R3-5's passphrase line is.
- **m4 — R3-5: `--first-hot-child` beside a disproved card exits 0.**
  `crates/mr-cli/src/create/hotrun.rs:436-462`. A stderr warning beside a
  long stdout is easy to miss when the user then funds the hot child. A
  refusal with an explicit override (the fix list's first option) would
  be safer; owner choice 4 records it.
- **m5 — hot seat on a card without fingerprints: a supplying plate's
  mistyped fingerprint is neither compared nor kept.** `seating.rs:1907-1924`
  passes `self.seat_fp[iu]` (None on such a card), not
  `fill.master_fingerprint` (the plate's), to `declared_fp_check`, then sets
  the seat's fingerprint to the child's. Opposite of the seed path at
  `:1831-1843` (which compares with the supplier's and keeps it). The
  output uses the correct (child's) fingerprint, so no wrong-fingerprint
  output; but `verify` passes a plate whose fingerprint is mistyped, which
  E53 R3-2 says is refused ("else … the origin fingerprint of the plate or
  record that filled the seat"). Not reproduced on the CLI (no keyed
  no-fingerprint hot card fixture here); read from the code.
- **m6 — R3-7 in the read verbs names only the first match when two lists
  match.** `crates/mr-cli/src/seat.rs:230-237` returns
  `SeedLanguageHint` for `matches.first()`; the recovery branch handles the
  two-list case (`langs.len() > 1` → warn only), the read verbs do not. A
  2^-32 event; mention every matching list in the hint.

### Nit

- **n1 — an mk1 group mistyped with a non-bech32 character (`b`, `i`, `o`,
  `1`) is refused "neither an mk1 plate nor a `[fingerprint/path]xpub`
  record".** `crates/mr-codec/src/plates.rs` `is_mk1_group` ends the string
  at that group, so the key reads as a plate plus a stray piece. The same
  mistype in an unbroken plate gives a character error. Suggest: a piece
  after an mk1 string that is all alphanumerics but not all bech32 → "plate
  string <j> holds `<c>`, not in the mk1 alphabet".
- **n2 — TRACE phase-close count.** nextest is not installed on this box
  (CLAUDE.md says it is); the 35 rows were counted from the `cargo test`
  capture.

## Checked and found correct

- R3-1: `join_mk1_groups` never joins ms1/mr1/md1 strings, records (`[`),
  bindings (`@`), or a word with b/i/o/1; values of groups alone and keys-file
  lines of groups alone join only after a plate; `continues` requires an
  unbound value of the same chunk set, new indexes, within the count, and the
  previous plate not yet decoding; interleaved plates never merge;
  `incomplete_plate` names the lone string before mk-codec's cut text;
  `card_strings` splits only at pieces starting `mr1`. CRLF and hyphen/comma
  separators handled.
- R3-3: `SweepTo` texts match E53 and the manual; heir/owner/plates-only/
  `--compromised` destinations; the `sendall` lines and the `inputs`
  sentence (E52) are unchanged; `HEIR_SWEEP` still printed after
  migrate-on-spend on the heir's run (owner choice I-a 1).
- R3-4: `check_bindings` runs the path check first, then at a keyed seat
  accepts only the card's xpub (key and chain code) and refuses anything else
  with `KeyedSeatMismatch`; unkeyed seats keep `BindingDiffers`;
  `apply_bindings` stays with the recovery verbs (spec §7 L8566).
- R3-6: `restore_text` matches master `3c2331b` §7 word for word for the
  seed's own entry and the child entry (`m/83696968'/39'/0'/<len>'/<i>'` from
  `bip85` constants); one caller (`export.rs:2017`), one line per purpose,
  the written purpose first (`child_purposes`); manual matches.
- R3-7: searched only for `0x00` plates without `--seed-language`;
  `00000000` excluded; the passphrase is kept in `in_language`; only the
  list's name is printed; nine derivations per such seed.
- Manual (`45-mr.md`, toolkit `9b2f538`, `6d92f1a`) matches the code texts;
  no flag added or removed, so the flag-coverage lint is unaffected.
