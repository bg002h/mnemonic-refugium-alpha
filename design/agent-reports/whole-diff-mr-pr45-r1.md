# Whole-diff adversarial review — spec PR 45/47 build, r1

Scope: `387c6a4..8ba1407` on `claude/project-thread-o0042a` (mr-codec, mr-cli;
`e4198ae` the PR 44 Minors re-check follow-up, the rest spec PRs 45 and 47),
and the toolkit manual commit `9b3daca` (`docs/manual/src/40-cli-reference/45-mr.md`).
Spec: `design/SPEC_refugium_mr1.md` status entries L4320 (Build impact L4389)
and L4482 (Build impact L4534); normative §5c *Minting from the hot child's
public record* L10485-10910, §7 `create` L13350-13395 and the closing
checklist L13877-13900, §7 *Input and output* L12499-12515, §7 `verify`
parentage form L14601-14715, the hint L10084-10088.

## What was run

- `cargo test --locked` (whole workspace, at HEAD, log captured once):
  **2,693 passed, 0 failed, 31 ignored**. Every one of the 87 TRACE rows of
  the "Spec PR 45/47 build log" ran by name and passed.
- `cargo clippy --locked --all-targets -- -D warnings`: clean.
  `cargo fmt --check`: clean.
- Scratch probes (a copy of `pr45_build.rs`'s helpers plus three tests, in a
  separate target dir, removed after):
  - `zz_record_no_fingerprints_accept_typed` — **FAILED** (see I-1).
  - `zz_seed_no_fingerprints_accept_typed` (same inputs, seed L given) — passed.
  - `zz_hot_record_value_not_echoed` (`--hot-record A/24/07=zebra`) — passed:
    clap's message is the allowlist form, "invalid value for '--hot-record …'
    at position 27 (not echoed)", the word absent.
- TRACE: the counts table re-added by script (every row's columns sum to
  Rows; columns sum to Total 2,039); the 87 log rows parsed by Phase/Kind
  give exactly the stated deltas (M9 O+1; M11 P+19 O+3 F+11 A+1; M12 P+1
  O+1; M13a P+23 W+1 O+5 F+4 V+2 A+4; M13b P+4 W+1 F+4 A+2). Each row name
  is exactly one `fn` in the tree. The flag-rows line ("19 flag rows: create
  4, upgrade 4, verify 11") equals the F deltas (M13a 4, M13b 4, M11 11);
  I found no discrepancy between that line and the F column.
- Manual: every `mr create|upgrade|verify --help` flag appears in `45-mr.md`;
  the new rows match the clap doc comments.

## Critical

None.

## Important

### I-1. A record run's pre-pass drops `--accept-typed-letter`: every record mint of a `--no-fingerprints` card with typed letters is refused

- **Where:** `crates/mr-cli/src/create.rs:1940-1952` (the prepass closure's
  `LetterInputs { accept_typed: BTreeSet::new(), md1_keyed: BTreeSet::new(), … }`),
  called from `crates/mr-cli/src/create/hotrun.rs:732-735` at check (e). The
  main pass builds `accept_typed` from `a.accept_typed_letter` only later
  (`create.rs:2071-2082`) and passes it at `create.rs:2087`.
- **Spec violated:** §5c *The parent's fingerprint* (L10645-10656, spec PR 47
  (2)): the pre-pass is to run `create`'s seat-map refusals "among seats that
  are not a hot seat" *before* the parent's-fingerprint steps, the same
  refusals the run makes, not stricter ones; §7 `create`'s
  `--accept-typed-letter` consent (and §9 Q43's "record runs as any run").
  The seed route with the same inputs mints.
- **Failure scenario (reproduced):** `cheap_rec(oh_cold().with(["--no-fingerprints",
  "--accept-typed-letter","@0","--accept-typed-letter","@1","--hot-parent-fp",FP_A]))`
  exits 1 with "seats @0 (letter A) and @1 (letter B): letters typed, not
  checked against a seed: … or pass `--accept-typed-letter @0
  --accept-typed-letter @1`", telling the user to pass the flags already
  passed. The same run with `--seeds A` and no record mints (exit 0). So the
  record route (the desktop app's minting path, which holds no cold seed)
  cannot mint any `--no-fingerprints` card whose typed letters are not all
  confirmed by `--word1`, in `create` or `upgrade`. In `upgrade` the empty
  `md1_keyed` also changes `Error::SeedKeyOtherPath`'s `md1_key` flag
  (`crates/mr-codec/src/seating.rs:3917`), so that refusal, when the
  pre-pass reaches it, reads `create`'s form, not `upgrade`'s.
- **Fix:** compute `accept_typed` (and, in `upgrade`, `md1_keyed` and
  `seat_line_letters`) before the hot plan and pass the same values into the
  pre-pass's `LetterInputs` (a shared builder for both calls, differing only
  in `skip_seat`/`record_letters`, keeps them from drifting). Add rows: a
  record mint of a `--no-fingerprints` card with `--accept-typed-letter`, in
  `create` and in `upgrade`, passing.

## Minor

### M-1. Check (g)'s refusal grows an unspecified "by key" variant, not listed as a build reading

- **Where:** `crates/mr-codec/src/hotrecord.rs:518-523`
  (`if by_key { "key" } else { "fingerprint" }`); mirrored in the manual
  ("by <fingerprint|key>").
- **Spec:** §5c check (g), L10584-10587: the text is fixed, "the record of hot
  child <len>/<i> is set <id>'s hot child <len′>/<i′> by fingerprint: these
  are that child's words …", although (g) also matches by key.
- **Scenario:** a given card with a hot seat but no Fingerprints TLV entry
  there, matched by its Pubkeys/`--sibling-keys` key, prints "… by key: …",
  a text the spec does not have; build readings 9 and 17 and the "Spec gaps"
  paragraph do not list it, so the spec thread will not see it.
- **Fix:** either print the spec's text in both cases, or add it to build
  reading 17 and the spec gaps for the spec thread.

### M-2. The §5c `--hot-on` record test vector is built at another hot seat than the spec's

- **Where:** `crates/mr-cli/tests/pr45_build.rs:359-372`
  (`pr45_hot_on_record_vector_s_then_v`: V on `oh_hot_seeds`, hot at typed
  `@0`, round 1); TRACE build reading 13.
- **Spec:** §5c L10758-10761: "V, minted from the same record values with
  `--hot @1 --hot-on S --sibling S`".
- **Scenario:** the vector's substance (S confirmed by fingerprint, history
  floor 0 = i, the sitting passing) is pinned, but not on the spec's V; a
  regression specific to a hot seat at `@1` of the owner-heir template (the
  heir's seat in the preset) is not covered by the row that names the
  vector.
- **Fix:** build V with `--hot @1` as written (or have the spec thread change
  the vector); keep build reading 13 only if the spec's V cannot be minted,
  saying why.

### M-3. Usage-error rows of the parentage form are weak and partly untested

- **Where:** `crates/mr-cli/tests/pr45_build.rs:1227-1271`
  (`pr45_verify_usage_errors`), `:900-907`
  (`pr45_upgrade_hot_on_without_hot_usage`).
- **Spec:** §7 *Input and output*, L12505-12511: `verify`'s `--hot-key`,
  `--hot-parent-passphrase`, `--hot-parent-fp`, `--sibling`, `--bundle-card`,
  `--retire-child`, `--compromised`, `--first-hot-child` or `--hot-on` without
  `--hot-record` are usage errors.
- **Scenario:** `pr45_verify_usage_errors` asserts `code 2` only and has no
  positive control (its `base` line is never asserted to pass, unlike
  `pr45_create_usage_errors` and `pr47_upgrade_usage_errors`, which the TRACE
  log cites as the controlled ones); its `--hot-key x` case exits 2 because
  `x` is a malformed record, whatever the `requires` rule says; `--sibling`
  and `--bundle-card` without `--hot-record` are not tried at all. If
  `requires = "hot_record"` were dropped from `--hot-key`, `--sibling` or
  `--bundle-card` (`verify.rs:58-77`) the row would stay green.
  `pr45_upgrade_hot_on_without_hot_usage` passes at RED (as the log says) and
  asserts only `code 2`, so any other usage error on that line satisfies it.
- **Fix:** assert `ok` on `base` first; give `--hot-key` a well-formed record;
  add the `--sibling` and `--bundle-card` cases; assert clap's "required
  arguments were not provided" / the missing `--hot-record` (resp. `--hot`)
  in each.

### M-4. `pr45_sitting_other_passphrase_refused` does not pin the rule's `<part>`

- **Where:** `crates/mr-cli/tests/pr45_build.rs:1028-1031` asserts only the
  prefix "hot child 24/{i} of seed A does not match this card and its record:
  its ".
- **Spec:** §7 `verify` step (2), L14660-14672: `<part>` is "the first that
  differs" of letter, master fingerprint, key at the hot seat's path, BIP <p>
  account.
- **Scenario:** a regression that reorders the parts (e.g. names "BIP 86
  account" while the letter differs) or that drops the "first check seed <L>
  and its passphrase …" tail still passes.
- **Fix:** compute which part differs first for the chosen index (letter or
  master fingerprint) and assert the whole text.

## Nit

### N-1. The closing checklist's gloss drops `SIBLING_CARDS` when no card was given

`crates/mr-cli/src/create/hotrun.rs:1163-1165, 1188-1190`. Spec §7 `create`
L13878-13893 gives the command and gloss with `SIBLING_CARDS <history
values>` and "SIBLING_CARDS this run's `--sibling` and `--bundle-card` cards
…" unconditionally. Omitting a placeholder that would name nothing is
sensible, but it is a text change not listed among the build readings. Add
it to the readings (or print the spec's text).

### N-2. Plain `verify --sibling-keys` changed from a usage error (exit 2) to a misleading refusal (exit 1)

`crates/mr-cli/src/verify.rs:72` declares `--sibling-keys` with no
`requires`, and `verify.rs:446-452` refuses it outside the parentage form,
"`--sibling-keys` binds to the `--sibling` or `--bundle-card` before it:
give the card first". Before this diff the flag was unknown to `verify`
(clap, exit 2); now the remedy is one the user cannot follow, since
`--sibling` itself needs `--hot-record`. Fix: `requires = "hot_record"` on
`--sibling-keys`, keeping the order refusal inside the form.

### N-3. Record-run texts name this card's seats by stored number only

The pre-pass's `KnownSeat.seat` is the stored index (`create.rs:1957`), and
the PR 47 and check (f) texts print it as "seat @<j>"
(`hotrecord.rs:357, 365, 376, 396, 436, 449`), where `create`'s convention
for a seat the user typed is `typed_stored` ("typed @j (stored @i)",
`create.rs:678-684`). On a template typed out of first-appearance order,
"seat @1 has letter A but fingerprint …" names a seat other than the user's
typed `@1`. Use `typed_stored` for this card's seats.

### N-4. `--hot-record` and `--hot-parent-fp` trim whitespace before checking

`hotrecord.rs:84-85` (`w.trim()`) and `:94` (`s.trim()`) accept
`"A/24/0= word"` and `" f422b5bc "`; spec §5c (a) L10529-10535 says "eight
hex digits". Harmless, but stricter parsing would match the usage-error
list.

### N-5. Manual: verify step 1 omits the `--hot-key` path check, and mirrors M-1's text

`45-mr.md` "Parentage form" item 1 begins with seed L; spec L14624 "(1) it
checks the `--hot-key` paths (above; r176 N-7), finds seed L …". The
create subsection quotes check (g) as "by <fingerprint|key>" (M-1). Fold
with M-1.

## Funds-safety and secrets: checked and found sound

- Online order (`hotrun.rs:621-800`): both-given refusal, passphrase refusal,
  parent checks, (b) `pick_hot`, (c) `check_tried`, (d) `check_paths` (a
  record not at its path refused first by `parse_record`), (e)
  `one_fingerprint` then the pre-pass and `parent_fp_check` (its four texts,
  `upgrade` tail and warning word for word), (f) `check_not_other_keys`
  (seats, given seeds, then the field; the guardrail branch and its three
  remedies), (g) `cross_check` (compromised first, whatever the entry), (h)
  `check_letter`, (i) `check_floor` without `--hot-on`, then the own-card
  question in its record text and `plan_record`. Matches §5c L10528-10611
  and spec PR 47's placement. Hot seats are excluded everywhere the spec
  excludes them (`skip_seat`, `given_seats`).
- The hot-seat `--keys @j=` check uses the record's key with the spec's "in
  its public record" text (`create.rs:2027-2041`); `upgrade`'s
  `hot_seat_check` compares the record's key and fingerprint with the md1's,
  with the r177 M-4 tail (`uprun.rs:437-470`); the witness check reads the
  record's key.
- `--hot-on` with a record (`history.rs` `hot_on_plan`): entry equality,
  confirmation by the named card's TLV fingerprint or key, the two spec
  texts, history floor = i; the sharing form admits a no-hot-seat card by
  entry equality and refuses a "no" in the spec's text; `--hot-on` with
  `--hot` still needs a hot seat (`HotOnNoHotSeat`). `confirm_record` never
  disproves, so every card naming L raises the online floor (§5c L10701-10712).
- `cross_card_guard_given(HotKeys)`: a record with no key at a seat's path
  leaves that seat undecided (`key_unknown`, `seat_holds`), never "not
  held": the guard is not weakened beyond what §5c risk (7) allows, and the
  sitting's step (5) reruns it with the derived child.
- Parentage form (`verify/parentage.rs`): `--against`'s (0, 0) check first;
  step (1) path check, seed L once, passphrase answer, seat fingerprints,
  the field's two texts, the key check with `--keys`/TLV/md1 and both
  variants; step (2) parts in the spec's order and the seed-L's-own text;
  step (3) with seed L (own-card questions, `--hot-on` checks); step (4)
  floor, lower-index print, `upgrade` refusal keyed on `--against` and a hot
  seat; step (5) BIP-85 children, `hot_child_parent`, the guardrail with the
  derived child; pass lines. Texts match L14624-14708 word for word (build
  reading 4's no-hot-seat pass line aside).
- BIP-85/BIP-32: no derivation changed; the record route derives nothing;
  `account_of` builds the descriptor from the record's xpub and master
  fingerprint; keys are compared by public key and chain code only.
- Secrets: `HotRecord` holds no word (dropped after `word_letter`);
  `CreateArgs`, `UpgradeArgs`, `VerifyArgs` derive no `Debug` and zeroize
  `hot_record`; every refusal is built from letters, indexes, paths,
  fingerprints and set ids; clap's message for a bad value is the allowlist
  form (probe). `HotRecordWordNotInList` prints the nearest list words, as
  `--word1` does (E29 precedent). The device-name and passphrase prompts are
  unchanged.
- Regressions: the changed rows (`m13a_create_flag_hot_on`,
  `m10b_hoton_hint_print`, `m12_fold_usage_error_closed_list`,
  `flag_coverage`) follow spec PR 45 (4)/(5) and the hint L10084-10088; the
  regenerated `m10b_floor_vec_r30m2_cheap_only.json` gains only the sharing
  hint print — no address, path, key or fingerprint changed. The public API
  changes (`HotChildPlan.seed: Option<Seed>`, `cross_card_guard_given(HotKeys)`)
  are mechanical at every call site.
- Windows: the changed file-reading tests normalise CRLF
  (`flag_coverage.rs:87`, `m12_fold_e45.rs:92`); `pr45_build.rs` reads no file.

## The 17 build readings, judged

1. Agree (spec L10627-10634 and FOLLOWUPS `mr-m11-passphrase-prompt`).
2. Agree (L12510-12511).
3. Agree; reasonable where the spec is silent.
4. Agree; the spec's pass text assumes a hot seat.
5. Agree; matches L14705 "for a parent that fills no seat".
6. Agree.
7. Agree (L14646-14651, spec PR 47 (3)).
8. Acceptable; note that (h)'s remedy ("make child … on seed L's signer, and
   give child … too, as tried") is a mint remedy wrapped in the sitting's
   "first check seed <L> …" lead — fine for the spec thread to word.
9. Agree (no spec text).
10. Agree.
11. Agree (L13884-13887).
12. Agree; without it the sharing-form "no" text could not be reached.
13. Disagree as a silent reading: see M-2.
14. Agree.
15. Agree (pre-1.0; every call site updated).
16. Agree (L10620-10626).
17. Agree; add the "by key" variant of (g) (M-1) and the dropped
    `SIBLING_CARDS` gloss (N-1) to the list.

## Tally

C / I / M / N: **0 / 1 / 4 / 5** — **RED** (I-1 blocks record mints of
`--no-fingerprints` cards with typed letters; fix and re-review the pre-pass).
