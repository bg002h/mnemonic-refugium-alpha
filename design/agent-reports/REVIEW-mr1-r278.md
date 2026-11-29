# REVIEW-mr1-r278: spec fold "Seat advice simplified", after the r277 fold

- Diff reviewed: `git diff 2b344039 24dce897 -- design/SPEC_refugium_mr1.md
  design/FOLLOWUPS.md scripts/trace-quote-allowlist.txt`, branch
  `claude/project-thread-2nr09c`, head `24dce897`. Master `2b344039`
  holds the journeys round 8 build, merged into the fold at `19cfacd1`.
- Commit read in full: `24dce897`, the r277 fold, and its message. Its
  substantive spec change is limited to the §4 entry. I filtered the
  137 hunks of `git diff 19cfacd1 24dce897` by text with digits ignored,
  and 5 hunks remain: item (15), the Build impact opening, items (5) and
  (6), item (7), and the test list. Every other hunk only renumbers
  lines. The message names two *defaults*:
  - the build's `declared` list may stay in the mixed-md1 text;
  - the `jf8_e_pr67.rs` and `jf8_pr63.rs` mixed-reason tests move to the
    tests to be rewritten.
- Previous reviews: `REVIEW-mr1-r274.md` (1/4), `r275` (0/2), `r276`
  (0/1) and `r277` (0/2). FOLLOWUPS `mr-r275-deferred-minors`,
  `mr-r276-deferred-minors` and `mr-r277-deferred-minors` are not
  re-reported.
- Inventory: `/mnt/project-files/handoffs/r8/seat-advice-inventory.md`
  (65 texts, 28 replaced, 37 kept; A1 and A13 KEEP).
- Build read at `2b344039` with `git show`. Every file, line and test
  that the Build impact cites was opened; see "r277 I-1 is fixed".
- md-cli 0.20.3 and md-codec, read from source in
  `/home/claude/descriptor-mnemonic/crates`:
  - `parse/keys.rs` `parse_key`: depth 3 or 4 only, the payload is
    `bytes[13..78]`;
  - `parse_fingerprint`: any 8 hex digits, `00000000` included.
- Spec lines are at `24dce897`.

## Checks that passed (no finding)

### r277 I-1 is fixed: the Build impact is buildable against `2b344039`

The opening (L8794 to L8798) now reads "at `2b344039`: the fix-list
thread's build as merged to master `2b344039`, journeys round 8 Part F
included; line numbers at that commit".

- **Item (5)** (L8818 to L8841).
  - `upgrade.rs` `admit` is at L282, and the refusal is at L343.
  - In `error.rs`, `Md1FingerprintsMixed` spans L3393 to L3403, with the
    variant at L3398. Its `#[error]` text is the build's "…: this md1
    declares master fingerprints for only some seats ({}), and `upgrade`
    refuses it", exactly as quoted.
  - `git grep md_route 2b344039 -- crates` finds only two comments in
    `jf8_e_pr69.rs`, so `md_route` really is gone.
  - At `d5e3616f`, L368 to L401 is `md_route`, from its doc comment to
    its closing brace. Its dependencies still exist at `2b344039`:
    `keyed_xpub` (L360) and `Network`.
  - The default (the `declared` list stays before the pointer) is data
    and asks for nothing. It overrides no ruling.
- **(5a).**
  - `uprun.rs` `seed_check` spans L377 to L400 and is called at
    `create.rs` L2383 (`uprun::seed_check(u, &letters.by_seed,
    hot_seat)?`).
  - `error.rs` L1493 is `SeedDisprovesMd1Fingerprint`, and its plain
    text is at L1491.
  - The kept text that (5a) asks for is §4 L11321 to L11352. That text
    and the restored `md_route` give a buildable refusal:
    - `seed_check` holds `up`, so the md1's keyed xpubs and declared
      fingerprints are at hand;
    - the build stops at the first seat, so (5a)'s "<F> for each
      disproved seat" is a stated change to make.
- **(5b).**
  - `hot_seat_check` spans L543 to L578, and L560 is the "check
    `--hot-child`, the history inputs and seed {l}'s passphrase" `fix`.
  - (5b)'s condition matches §7 `upgrade` L21024 to L21035: the md1
    keys the hot seat with the child's key, and its declared F, not
    `00000000`, differs from G.
  - On the record form and the unkeyed form, see Note 3.
- **Item (6)** (L8841 to L8848).
  - `uprun.rs` L289 is `BindingNotSatisfying` with `tail:
    String::new()` at L293.
  - `error.rs` L1181 prints `{tail}` after the parenthesis. Setting the
    tail to ": <pointer>" therefore gives the spec's text (L20975 to
    L20976).
  - In the xpub check, L343 is the "exactly" arm and L347/L348 is the
    "another key" arm.
  - `SeedKeyOtherPath` spans `seating.rs` L5275 to L5299, and the error
    is at L1466 to L1480. `seed_key_other_path_cause` is at L3522, and
    `check_not_other_keys` spans L440 to L493.
- **Item (7)** (L8898 to L8907) excepts `md_route`.
  - `error.rs` L1569 is "no master fingerprint known".
  - `export.rs` L1892 and L2391 are the two "undecided" texts.
- **Items (1) to (4), (6a), (6b).**
  - `main.rs` L39 and L111 (`after_help = PRESIGNED_MOVES`, L90 to L94);
    `seat.rs` L573 to L584 and L582.
  - `plates.rs`: L1112, L1139 ("bind it `@{other}=`"), L1287, L1291,
    L1356, L1360, L1369 to L1379, L1414, `compare_text` L2156 to L2177
    and `bind_hint` L2327 to L2345.
  - `seating.rs`: L3174 to L3205, `CHECK` L5734, the ties L5739 to
    L5801, `create_letters` L5455 to L5481.
  - `create.rs` L1064 and L1159 to L1390; `platelead.rs` L89 to L190.
  - `error.rs`: L290, L685, L748, L814, L836, L854, L1182, L1584 to
    L1594 and L1616.
  - `hotrun.rs` L517, `sibling.rs` L392 and `verify.rs` L720.

  Each says what the spec claims.
- **Test list** (L8907 to L8952). Every named test, helper and constant
  exists at `2b344039`:
  - `jf8_e_pr69.rs`: L532, L561, L677, `mixed_refused` L659 and
    `MIXED_HEAD` L655.
  - `jf8_f_a2.rs`: L72, L161 and L181.
  - `jf8_f_pr70.rs`: L227 to L337.
  - `jf8_e_pr67.rs`: L135, with its head at L149. `jf8_pr63.rs`: L188,
    with its head at L202. Both pin the build's reason "this md1
    declares master fingerprints for only some seats", which the spec's
    reason replaces, so the default that moves them to the rewritten
    tests is right.
  - `m9_guard.rs` `every_error` L4531 and the value at L5603.
  - Every `jf3`, `jf4`, `jf6`, `jf7`, `jf8_items`, `jf8_runprint`,
    `m13a` and `m13b` name; the `jf8_items.rs` helpers `follow` (L866),
    `assert_remint_first`, `assert_no_seat_claimed`, `refusal_check` and
    `pr64_lead` (L839).
- **"May pass as they are."**
  - `jf8_b_advice.rs` L394, L524 and L742 and `m13b_fold_r10.rs` L260
    and L269 quote only "the md1's Fingerprints TLV declares no
    fingerprint for seat @<i>: ", which the spec's text keeps.
  - `m13b_upgrade_core.rs` L402 quotes "… is another key: `upgrade`
    keeps the md1's keys", which the spec keeps before "; <the seat-key
    pointer>" (L20913 to L20915). It uses `has` (contains), so it
    passes.
  - See Note 2 for one helper the list leaves out.

### r277 I-2 is fixed: FOLLOWUPS agree

- **`mr-jf8-cd-spec-items`** (L1267). The Superseded line now reads
  "md's route, removed by the build at `42874537`, is restored for the
  texts whose fingerprints `mr` proves …, and its shell test runs
  through those texts (`mr-seat-advice-simplified`; review r277 I-2)".
- **`mr-jf8-final-a-spec-items`** (L1319). Its Status now says that the
  seed refusal's text and route, with its binding tail, and the derived
  child's form are kept and still owed by `mr-seat-advice-simplified`
  (§4 Build impact (5a), (5b)).
- **`mr-fold-h-seat-advice-simplified`** (L1546).
  - Its What lists as replaced only the hot seat's record form and the
    unkeyed "check `--hot-child`" form, and marks the seed route, its
    binding ending and the derived child's route form as KEPT and built
    by `mr-seat-advice-simplified`.
  - The residue is recorded as answered by step 3. I re-checked that:
    - FP_i enters only beside the export whose xpub step 3 encodes at
      that seat (L16938 to L16946);
    - `pubkeys` discards an md1 whose key there is not the export's
      (L16947 to L16951);
    - step 4 binds the export, whose pasted record carries its own
      fingerprint, so a mistyped FP_i is refused at the keyed binding
      (L20970 to L20976);
    - step 5's `mr verify` with the seed refuses before any deposit.
  - It has "Companion: `mr-seat-advice-simplified`".
- **`mr-seat-advice-simplified`** (L1942).
  - Its Where now cites lines at master `2b344039`.
  - What (3) reads "`md_route` restored and the two kept route texts
    built (§4 Build impact (5a), (5b)); the other kept texts unchanged".
  - It has "Companion: `mr-fold-h-seat-advice-simplified`".
- **No new Critical or Important.** One wrong record about the TLV-less
  warning was added; it is below the bar (Note 1).

### Refusals unchanged

`24dce897` changes no spec text outside the §4 entry, so no refusal's
condition, its place in the run's order or its exit code changes. The
places r277 checked are unchanged apart from line shifts:

- the mixed md1 (L14740 to L14766);
- the plate texts (L11215 to L11240, L11360 to L11387);
- the off-path and tie refusals (L11486 to L11542);
- the letter refusal (L13032 to L13046);
- check (f) (L16442 to L16469);
- *Keys*, the binding refusals and the hot seat (L20912 to L21057).

### Rulings

The two new *defaults* override none of the rulings below:

- Q38 (`00000000` kept, and accepted by md's `parse_fingerprint`);
- "Refuse mixed md1" (the `declared` list is data inside the refusal,
  whose condition and place are unchanged);
- R8-1;
- R7-1;
- "On the label";
- "Keyed seats only";
- the hot/cold guardrail;
- "Keep uncapped";
- the stop rule.

### §4 entry citations

Every range in items (1) to (15) lands at `24dce897`. I opened the first
and last line of each:

- the rule, L16858 to L16870;
- the procedure, L16872 to L16978;
- the kept list, L17003 to L17039;
- the md route, L17041 to L17071;
- §4: L11215 to L11240, L11331 to L11334, L11349 to L11352, L11360 to
  L11387, L11486 to L11542 and L11570 to L11573;
- §5c: L13002/3, L13010/11, L13032 to L13046, L14740 to L14766 and
  L15325 to L15337;
- §7: L16442 to L16469, L19299/300, L19726 to L19729, L20371 to L20376,
  L20912 to L20940, L20970 to L20992, L21033 to L21052, L21157 to L21163,
  L22280 to L22297 and L23451/2.

### Trace quotes

`python3 scripts/trace-quote-check.py` at `24dce897` reports 2760 quotes
of spec text, "198 pieces: 0 new, 198 allowlisted; 0 stale allowlist
entries; 0 unparsed". `24dce897` changes no allowlist row.

## Critical

None.

## Important

None.

## Sweep table: §5c *If a seat's key is in doubt* (procedure L16872 to L16978)

`24dce897` changes no line of the procedure, the pointer, the kept list,
<the md route> or any refusal text. Steps at `24dce897`:

| Step | Lines |
| --- | --- |
| S1 | L16879 to L16898 |
| S2 | L16899 to L16921 |
| S3 lead | L16922 to L16924 |
| S3a | L16925 to L16931 |
| S3b | L16932 to L16953 |
| S3c | L16954 to L16961 |
| S3d | L16962 to L16969 |
| S4 | L16970 to L16972 |
| S5 | L16973 to L16978 |

The commands are r277's: S3b `md encode`, then `md inspect --json`
`pubkeys`; S3a `mk encode`, or the export given in place; S4 the rerun;
S5 `mr verify`, `--digest` and the role table.

Every cell of r277's table (cells 1 to 41) still holds, by r277's
derivation, with spec lines shifted by +68. The exceptions are the
cells whose outcome r277 marked "I-1: not built at master". The spec
now owes those through Build impact (5a) and (5b), so I re-derived them
literally against the spec and the build:

- **Cell 1(a): fully keyed md1, cold keyed seat, seed typed, md1
  declares C, the seed has F.**
  1. Admission passes, since every seat is declared.
  2. `seat_keys`: no binding.
  3. `create_letters` warns (L5257).
  4. `seed_check` refuses with (5a)'s text (§4 L11326 to L11338).
  5. <the md route> is filled by `mr` from the md1's own keyed xpubs
     (depth = origin length, parent `00000000`), with
     `--fingerprint @i=F` and every other seat's declared value. A
     `00000000` is kept, and md accepts it.
  6. `md inspect`, then `md encode "TEMPLATE" …`, gives the md1 with F.
  7. The rerun with the same seed issues, and the card declares F, the
     seed's.

  Outcome: correct card. With a binding `@i=` carrying C, the tail sends
  the user to the signer's record, which carries F. Rerun with the old
  binding instead and the keyed binding refusal fires (C ≠ F) and points
  to the procedure. No wrong card.
- **Cell 1(a) variants on a partly keyed or keyless md1, a seat the md1
  does not key.**
  - The route prints no `--key` there.
  - The witness, which `upgrade` requires for an unkeyed seat, checks
    the key on the rerun.

  Outcome: correct card, or refused by the witness.
- **Cell 1(a), swap with one seed given** (the md1 declares F_A at B's
  seat and F_B at A's seat).
  - On a keyed md1, `SeedKeyOtherPath` (`create_letters`, before
    `seed_check`) fires first and points to the procedure.
  - The route with `--fingerprint @k=F_A` kept is not reached.
- **Cell 5: hot seat the md1 keys with the child's key, declared F, not
  `00000000`, other than G.**
  1. (5b) prints §7's derived-child text with <the md route> and G (L21027
     to L21035) in place of L560's "check `--hot-child`".
  2. The re-encode gives G at the hot seat, with the md1's own keys.
  3. The rerun's `hot_seat_check` passes (G = G, the key unchanged).

  Outcome: correct card. r265 I-2's dead end is gone.
- **Cells 16 and 23: the unkeyed G form.** These are unchanged: pointer,
  then S1's child export, S2 by fingerprint only, S3b's G from the
  export, S4, and the witness.
- **Recovery rows 38 to 41, first `create` and re-mint.** These are
  unchanged since r277.

The input form makes no difference for (5a): a device export, mk1 plate
or `@i=` binding never reaches `seed_check`, which needs a given seed.
For (5b) the record form ends with the pointer (S1 to S4, r277 cell 6).

## Notes (below the reporting bar)

1. **The TLV-less warning is recorded as built, but it is not.**
   - `mr-jf8-final-a-spec-items`' Status (FOLLOWUPS L1319) says "the
     TLV-less warning is built, in `create`'s text (`seating.rs` L5261
     at `2b344039`)".
   - In `upgrade`, `create_letters` prints L5257's own text instead
     ("typed @{j}: master fingerprint {f} is declared for its key …:
     the declared fingerprint was mistyped; signers match keys by
     master fingerprint"). That text lacks the "mint the seat's mk1
     plate with `--origin-fingerprint <fp>`, never from the record"
     that §4 L11313 to L11321 gives `upgrade`.
   - `jf8_f_pr70_1_tlvless_md1_mistyped_record_beside_its_seed_issues_with_the_seeds`
     pins only "deadbeef".
   - `mr-fold-h-seat-advice-simplified` says the warning is "built by
     `mr-seat-advice-simplified`", which does not owe it (What (3): "the
     other kept texts unchanged").
   - No wrong card results: the card carries the seed's fingerprint.
   - Suggest: "the TLV-less warning in `upgrade` prints its own text
     (`seating.rs` L5257), not `create`'s (L5261); owed by
     `mr-seat-advice-simplified`". Add it to Build impact (5a).
2. **A helper missing from the test list.**
   - `jf8_f_pr70.rs` `seed_refusal` (L204 to L208) pins the build's word
     order: "the md1 card declares … for it, but seed {n}, which derives
     its key, has {f}". The spec's order is "seed <n>, which derives its
     key, has master fingerprint <F>, but the md1 card declares <C>".
   - The helper sits outside the cited L227 to L337. Name it with the
     `jf8_f_pr70_1_*` tests.
3. **(5b) and the key arm.** (5b) points at L560, the `fix` string that
   the key-mismatch arm (L566) shares with the fingerprint arm (L573).
   - §7 L21045 to L21047 ("stays only where the md1 does not key the hot
     seat") read literally also drops the advice from the key-mismatch
     arm, where the child really is wrong and the advice is right.
   - The kept list (L17025 to L17026) keeps it.
   - Suggest that (5b) say "(the fingerprint arm, L573; the key arm,
     L566, keeps L560's advice)".

r278: C/I = 0/0
