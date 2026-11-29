# REVIEW-mr1-r277: spec fold "Seat advice simplified", after the r276 fold and the merge of master

- Diff reviewed: `git diff origin/master 19cfacd1 -- design/SPEC_refugium_mr1.md
  design/FOLLOWUPS.md scripts/trace-quote-allowlist.txt`, branch
  `claude/project-thread-2nr09c`. Master `2b344039` holds the merged
  journeys round 8 build. `19cfacd1` merges it into the fold.
- Commits read in full:
  - `001d1376`, the r276 fold, read with `git diff 2fb70557 001d1376`
    (number-only changes filtered out) and its commit message. The
    message names one *default*: step 1's "an md1 that keys the seat" is
    read as an md1 that keys every seat.
  - `19cfacd1`, the merge. It changes no spec line
    (`git diff 001d1376 19cfacd1 -- design/SPEC_refugium_mr1.md` is
    empty). It resolves FOLLOWUPS and adds two allowlist rows.
- Previous reviews: `REVIEW-mr1-r274.md` (1/4), `r275` (0/2) and `r276`
  (0/1). FOLLOWUPS `mr-r275-deferred-minors` and
  `mr-r276-deferred-minors` are not re-reported.
- Inventory: `/mnt/project-files/handoffs/r8/seat-advice-inventory.md`
  (65 texts, 28 replaced, 37 kept).
- Build read at master `2b344039` with `git show`:
  - `crates/mr-codec/src/upgrade.rs`: `admit` L282, the mixed refusal
    L343. `md_route` is gone.
  - `crates/mr-codec/src/error.rs`: `BindingNotSatisfying` L1182,
    `SeedDisprovesMd1Fingerprint` L1493, "no master fingerprint known"
    L1569, `Md1FingerprintsMixed` L3398.
  - `crates/mr-cli/src/create/uprun.rs`:
    - `seat_keys`, with the keyed binding refusal at L289 (`tail:
      String::new()`);
    - the xpub check, L343 and L348;
    - `seed_check`, L377 to L398;
    - `hot_seat_check`, L543 to L575.
  - `crates/mr-cli/src/create.rs` L2378 to L2384 (the `seed_check` call).
  - `crates/mr-codec/src/hotrecord.rs` `check_not_other_keys` L440.
  - `crates/mr-codec/src/seating.rs`: `create_letters` L5219,
    `SeedKeyOtherPath` L5288, `LetterFingerprintDisagree` L5472.
  - Tests `crates/mr-cli/tests/jf8_e_pr69.rs`, `jf8_f_a2.rs`,
    `jf8_f_pr70.rs`, `jf8_f_pr71.rs`, and `crates/mr-codec/tests/m9_guard.rs`
    L5603.
  - Commits `42874537` (A2 fold: mixed and keyed-binding refusals plain,
    `md_route` removed) and `d8afc2e7` (scope change: remedy texts
    reverted, `seed_check` added plain).
- md-cli 0.20.3 and md-codec, read from source in
  `/home/claude/descriptor-mnemonic/crates`:
  - md-cli `parse/keys.rs` `parse_key`: depth 3 or 4 only, payload
    `bytes[13..78]`;
  - md-cli `parse/template.rs` L2976 to L2992: no `--fingerprint` means
    no Fingerprints TLV;
  - md-cli `cmd/encode.rs`: the unseatable-template advisory warns only,
    and keyed cards are exempt;
  - md-codec `to_miniscript.rs` `assemble_origin_and_xkey`: depth is the
    origin path's length, and the parent fingerprint is 0;
  - md-codec `derive.rs` `xpub_from_tlv_bytes`.
- Owner ruling 2026-10-06 21:25 UTC: Critical and Important only.
- Spec lines are at `19cfacd1` unless marked.

## Checks that passed (no finding)

### r276 I-1 is fixed

- **Step 3's md1 bullet** (L16864 to L16885) now reads "XPUB_i, for the
  seat being fixed, the xpub of its holder's export (where its holder
  cannot export, a lost or sealed seed, the md1's own, and then no
  `--fingerprint` at all)". It ends "with the md1's own xpub at every
  seat they match by construction, and the new md1, given no
  `--fingerprint`, declares no fingerprints".
- **Step 1** (L16811 to L16830) says a holder who cannot load the seed
  exports nothing. In `upgrade` of an md1 that keys every seat, step 3
  uses the md1's own key there. On an md1 that does not key the seat,
  the plate and the witness take over.
- **Step 2** (L16831 to L16853) says "nothing is compared there, the key
  being the md1's". **Step 3's lead** (L16854 to L16856) says the same.
- **r276's cell**, followed: a fully keyed, mixed, funded md1 whose seat
  @2's seed is lost.
  1. Admission refuses (L14672 to L14698).
  2. S1: no export for @2.
  3. S3b: `md encode "TEMPLATE" --key @0=X0 --key @1=X1 --key @2=X2
     --network N`, with every Xi from `md descriptor`. That xpub has
     depth equal to the origin's length, which `parse_key` admits for 3
     or 4 steps; see Note 5. md-cli then writes no Fingerprints TLV.
  4. `md inspect --json` gives equal `pubkeys`.
  5. S4 reruns `upgrade` on the TLV-less md1.
  6. Seat @2 has no fingerprint source, so the run stops at the kept
     "seat 2: no master fingerprint known: … or pass
     `--no-fingerprints`" (L14667 to L14669).
  7. With `--no-fingerprints`, the card is issued without fingerprints.
  - The card is correct: every key is the md1's. This takes one more run
    than the fix said; see Note 1.
- **The ruling's reason** is true again. "Refuse mixed md1" now reads
  "or with no fingerprint at all (on an md1 that keys every seat, from
  its own keys where a seat's holder cannot export, review r276 I-1)".
  Its condition, its admission before any line is printed, and its exit
  code are unchanged. The partly keyed case stays r275 Note 7
  (deferred).
- **No new Critical or Important from the fix.** I followed the new
  "cannot export" branch from every refusal that points to the procedure
  on a fully keyed md1:
  - *Keys*' "another key";
  - the binding refusal at a keyed seat, and its swap form;
  - `SeedKeyOtherPath`;
  - the letter refusal;
  - check (f) keyed-hot;
  - the mixed md1.

  In each case every xpub is the md1's, so `pubkeys` match by
  construction, and the card carries the md1's keys with no
  fingerprints. That is the md1's own wallet, and `upgrade` keeps the
  md1's keys anyway.
  - The protection that S3c's "a key no holder's export gives is
    another wallet's" gave is skipped only at a seat whose holder cannot
    export. There the outcome before the fold was the same: drop the
    binding and upgrade with the md1's keys.
  - No typed value enters.

### Refusals unchanged

Neither `001d1376` nor the merge changes any refusal's condition, its
place in the run's order or its exit code:

- the mixed md1 (L14672 to L14698): the reason gains a parenthesis only;
- the plate texts (L11145 to L11170, L11285 to L11319);
- the off-path and tie refusals (L11418 to L11474);
- the letter refusal (L12964 to L12978);
- check (f) (L16374 to L16401);
- *Keys* (L20844 to L20872), the binding refusals (L20889 to L20924) and
  the hot seat (L20925 to L20984): unchanged since r276, apart from line
  shifts.

### Rulings

The fold's *defaults*, including `001d1376`'s, override none of these
rulings:

- Q38 (`00000000` kept in S3a and S3b);
- "Refuse mixed md1" (above);
- R8-1 (preamble L16806 to L16809, S3d);
- R7-1;
- "On the label";
- "Keyed seats only" (the bag step is kept);
- the hot/cold guardrail (S3c, check (f));
- "Keep uncapped".

### §4 entry citations

Every range in items (1) to (14) lands at `19cfacd1`:

- the rule, L16790 to L16802;
- the procedure, L16804 to L16910;
- the kept list, L16935 to L16971;
- the md route, L16973 to L17003;
- §4, L11147 to L11172, L11263 to L11266, L11281 to L11284, L11292 to
  L11319, L11418 to L11474 and L11502 to L11505;
- §5c, L12934/5, L12942/3, L12964 to L12978, L14672 to L14698 and L15257
  to L15269;
- §7, L16374 to L16401, L19231/2, L19658 to L19661, L20303 to L20308,
  L20844 to L20872, L20902 to L20924, L20965 to L20984, L21089 to L21095,
  L22212 to L22229 and L23383/4;
- the FOLLOWUPS cite of `mr-r262-deferred-minors` N-2, L9564 "Engrave
  those same cards".

### Trace quotes and the two new allowlist rows

`python3 scripts/trace-quote-check.py` reports "0 new, 198 allowlisted;
0 stale allowlist entries; 0 unparsed".

Both rows the merge added quote text that master's spec holds and the
fold removes:

- **`jf8_f_pr70_2_u1_unkeyed_binding_with_another_fingerprint_refused`**
  quotes "a key at the seat's path that carries <F>, present, not
  00000000". Master L20538 has it: PR 70's two-branch unkeyed binding
  text. At `19cfacd1` that text reads "<F> present and not `00000000`".
  The refusal it tests still stands (L20902 to L20908).
- **`jf8_f_pr71_1_cold_seat_bound_with_its_holders_record_issues`**
  quotes "where the md1's key is the signer's, the binding equals it and
  carries the re-encoded fingerprint, so the rerun issues". Master L20445
  has it: PR 71's binding sentence, which the fold drops.

See Note 2 for the §4 entry's list of stranded rows.

### The merge resolution of `mr-pr70-prescription-spec-items`

- It keeps the fold's Superseded line and master's Status, and adds
  "the spec fold carries M-3 and N-1 in `mr-seat-advice-simplified`".
- `mr-seat-advice-simplified` does carry both.
- The resolution is acceptable. What is left are record tidy-ups only;
  see Note 3.

### Build impact items that still hold at master

These items name code that master still has unchanged, or only shifted
in line numbers:

- **(1)** `main.rs` `Cli`, `PRESIGNED_MOVES` (L91, used at L111).
- **(2)** `seat.rs`, `plates.rs` `check`, `check_satisfies_in` and
  `bind_hint`. No change between `d5e3616f` and `2b344039`.
- **(3)** `create.rs` `seat_keys` and its off-path lines, and
  `platelead.rs`. Also `seating.rs` `CHECK` and the tie texts, and
  `error.rs` `Word1Disagrees`, `SeatMapDisagreesSeed` (L1616) and
  `BindingNotSatisfying`.
- **(4)** `create_letters` and `LetterFingerprintDisagree`. Master adds
  only the `00000000` skip.
- **(6)** `SeedKeyOtherPath`, `seed_key_other_path_cause` (L3522), the
  xpub check, `hot_seat_check` and `check_not_other_keys`.
- **(6a)** and **(6b)**.

The exceptions are I-1 and I-2.

## Critical

None.

## Important

### I-1. The §4 entry's Build impact, items (5), (6), (7) and the test list, names code master removed at `42874537` and texts master has already changed. It does not name the build work master now lacks: the kept md-route texts.

- **Location.**
  - The §4 entry's **Build impact**, L8768 to L8894:
    - item (5): "`md_route` (L378) stays, for the kept texts";
    - item (6): "the keyed binding refusal (L285 to L306, its `md_route`
      call L289)";
    - item (7): "No change: … the bag step's lines";
    - the test list: "`jf8_e_pr69.rs` (…
      `jf8_e_pr69_5_mixed_refusal_names_the_source_and_the_route`, the
      helper `filled_route`)" and "`m9_guard.rs` (`every_error`, the
      `Md1FingerprintsMixed` route at L5605)".
  - FOLLOWUPS `mr-seat-advice-simplified`, What (3): "the kept texts and
    `md_route` (L378, now printed only by the kept texts) unchanged".
    Its Where gives "lines at `e85efe53`".
  - The texts that §5c says print `md_route` (L16973 to L16976):
    - §5c *A seed that disproves a declared fingerprint* in `upgrade`
      (L11250 to L11284);
    - the derived hot child's form (L20959 to L20968).
- **What a builder meets at master `2b344039`.**
  1. `upgrade::md_route` no longer exists. `42874537` deleted it: "no
     caller left", "no printed `md encode`, `--fingerprint @`, `FP_`,
     `XPUB_` or re-encode text remains in crates/*/src". `git grep
     md_route 2b344039 -- crates` finds nothing. So "`md_route` stays"
     and "its `md_route` call L289" name code that is gone.
  2. The items' changes are already partly built.
     - `Md1FingerprintsMixed` (error.rs L3398) has field `declared`, not
       `route`. Its text is "…: this md1 declares master fingerprints for
       only some seats (it declares one for …), and `upgrade` refuses it".
     - The keyed binding refusal (uprun.rs L289) has an empty `tail`.
     - Neither ends with the pointer. The mixed text also differs from
       the spec's: "`upgrade` keeps an md1's fingerprints, so it takes an
       md1 that declares one for every seat or one without the TLV: <the
       seat-key pointer>". Item (5) as written does not say which.
  3. The tests named for rewriting are gone:
     - `jf8_e_pr69_5_mixed_refusal_names_the_source_and_the_route` and
       `filled_route` no longer exist (now `…_names_its_seats_and_no_route`,
       L677);
     - `m9_guard` L5605 is `declared: vec![1]`.

     The tests that now pin the texts this fold changes are not named:
     - `jf8_f_a2.rs` `jf8_f_a2_1_p1b_mixed_md1_refused_plainly_naming_its_seats`
       (L72) and `jf8_f_a2_1_no_mixed_md1_refusal_prints_a_route` (L161).
       These assert the build's mixed head and "no route".
     - `jf8_f_a2_1_keyed_seat_binding_refusal_prints_no_route` (L181).
     - The `jf8_f_pr70_1_*` tests (L227 to L337), which pin
       `SeedDisprovesMd1Fingerprint`'s plain text.
  4. The kept route texts are not built, and Build impact never asks for
     them.
     - The fold keeps §5c *A seed that disproves a declared fingerprint*
       in `upgrade` (inventory A1). The spec gives its whole text,
       ending "re-encode it, giving <F> for seat @<i> and every other
       seat its declared fingerprint: <the md route>" and the binding
       tail.
     - It also keeps the derived hot child's form (A13), ending "<the md
       route>".
     - Master prints neither:
       - `seed_check` (uprun.rs L377 to L398) returns
         `SeedDisprovesMd1Fingerprint`. That text is "seat @<i>: the md1
         card declares master fingerprint <C> for it, but seed <n>, which
         derives its key, has <F>", with no route, no binding tail and no
         pointer. Its doc comment says "the remedy text is spec fold H's".
       - `hot_seat_check` (L543 to L575) still prints "(check
         `--hot-child`, the history inputs and seed <L>'s passphrase)"
         at a hot seat the md1 keys with the child's key. That is r265
         I-2's dead end: every input it names is right.
     - Item (7) says "No change" and item (5) says "`md_route` stays", so
       a builder who follows the items literally leaves both cases as
       they are:
       - a user with the right seed and an md1 that declares a wrong
         fingerprint gets a refusal with no route and no pointer;
       - a user with the right hot child at a keyed hot seat with a
         wrong declared F gets "check `--hot-child`".

       Both are dead ends on a correct key, in texts the fold says it
       keeps.
- **Why it matters.** The items are unbuildable as written: they name
  code that no longer exists, call work done that is half done, and leave
  out the work master now lacks. The build is pinned to happen once,
  "before journey round 9".
- **Fix text.** Rebase the Build impact on master `2b344039`:
  - Opening: replace "(the fix-list thread's build, branch
    `claude/project-thread-o0042a`, head `d5e3616f`, whose code is
    `e85efe53`'s; line numbers at that commit; …)" with "(the fix-list
    thread's build as merged to master `2b344039`, journeys round 8 Part
    F included; line numbers at that commit; …)". Remap every line cited
    in (1) to (6c).
  - Item (5): replace "(5) The mixed-md1 refusal: `mr-codec/src/upgrade.rs`
    `admit` (L282, the refusal L340 to L356), `error.rs`
    `Md1FingerprintsMixed` (L3373 to L3381); `md_route` (L378) stays, for
    the kept texts." with this text: "(5) The mixed-md1 refusal, built
    plain at `42874537`: `upgrade.rs` `admit` (L282, the refusal L343),
    `error.rs` `Md1FingerprintsMixed` (L3398), its text the spec's
    (§5c *Fingerprints on every card*), ending with the pointer in place
    of the build's '…, and `upgrade` refuses it' (*default*: keep the
    `declared` list after the reason). `md_route`, removed at `42874537`,
    is restored from `d5e3616f` (`upgrade.rs` L366 to L401), with each
    XPUB_i and FP_i filled in as §5c *If a seat's key is in doubt*'s <the
    md route> states, for the kept texts only: (5a) `uprun.rs`
    `seed_check` (L377 to L398) and `Error::SeedDisprovesMd1Fingerprint`
    (L1493) print §5c *A seed that disproves a declared fingerprint*'s
    `upgrade` text in full, <F> for each disproved seat, the binding tail
    where a binding there carries <C>; (5b) `hot_seat_check` (L543 to
    L575), at a hot seat the md1 keys with the child's key and a declared
    F, not `00000000`, other than G, prints §7 `upgrade`'s derived-child
    text with <the md route>; its record form and the unkeyed form end
    with the pointer (item (6)); tests: each printed route run through a
    shell on mainnet and testnet, and the rerun with the re-encoded md1
    issued."
  - Item (6): replace "the keyed binding refusal (L285 to L306, its
    `md_route` call L289)" with "the keyed binding refusal (L289, its
    `tail` empty since `42874537`: set to the pointer)".
  - Item (7): after "the bag step's lines", add "(but not `md_route`,
    restored by item (5))".
  - The test list:
    - replace "`jf8_e_pr69_5_mixed_refusal_names_the_source_and_the_route`,
      the helper `filled_route`" with
      "`jf8_e_pr69_5_mixed_refusal_names_its_seats_and_no_route`";
    - replace "the `Md1FingerprintsMixed` route at L5605" with "the
      `Md1FingerprintsMixed` value at L5603";
    - add "`jf8_f_a2.rs` (`jf8_f_a2_1_p1b_mixed_md1_refused_plainly_naming_its_seats`,
      `jf8_f_a2_1_no_mixed_md1_refusal_prints_a_route`,
      `jf8_f_a2_1_keyed_seat_binding_refusal_prints_no_route`: their
      'no route' assertions stand, their heads gain the pointer) and
      `jf8_f_pr70.rs` (the `jf8_f_pr70_1_*` refusal texts, which gain
      §5c's text and route)".
  - FOLLOWUPS `mr-seat-advice-simplified`:
    - What (3): replace "the kept texts and `md_route` (L378, now printed
      only by the kept texts) unchanged" with "`md_route` restored and
      the two kept route texts built (§4 Build impact (5a), (5b)); the
      other kept texts unchanged";
    - Where: replace "lines at `e85efe53`, the code of head `d5e3616f`"
      with "lines at master `2b344039`".

### I-2. After the merge, no open FOLLOWUPS entry owes the kept md-route texts. The build's own tracker of this fold tells the builder to replace them.

- **Location.** FOLLOWUPS at `19cfacd1`:
  - `mr-jf8-final-a-spec-items` (L1319).
    - The fold's Superseded line says "(1) stands for the refusal of a
      seed that disproves a declared fingerprint, its text and route
      kept …, and for the derived hot child's form … and the warning on
      an md1 without the TLV".
    - Master's Status, kept by the merge, reads "`resolved d8afc2e7` for
      its refusals (the seed refusal, plain; …), every remedy text
      `superseded-by-fold-H`".
  - `mr-fold-h-seat-advice-simplified` (L1546), master's tracker of this
    fold, which the build will follow.
    - Its What lists, as replaced by fold H, "the seed refusal's md route
      and the binding's ending; the TLV-less warning in `create`'s text;
      the hot seat's texts (r265 I-2, r266 I-2)". r265 I-2 includes the
      derived child's route form.
    - Its "Spec text" line says "the superseded texts … fold H removes
      or replaces them".
  - `mr-jf8-cd-spec-items` (L1270), the fold's Superseded line. It reads
    "Item (5): md's route is kept, unchanged, … its shell test runs
    through those texts". Master removed that route and its shell test
    (`42874537`; `jf8_e_pr69.rs` lost about 690 lines).
- **What happens.**
  1. The spec keeps four texts: the seed refusal's route and binding
     tail, the derived child's G route, and `upgrade`'s TLV-less warning
     in `create`'s text. Inventory rows A1 and A13 and the kept list
     (L16935 to L16945) list them, marked "not yet built".
  2. The entry that owed them is closed. It is marked "resolved" with
     "every remedy text superseded-by-fold-H".
  3. The tracker the build follows says fold H replaces those same
     texts.
  4. The fold's own `mr-seat-advice-simplified` says they are
     "unchanged" (I-1).

  Read literally, the records give the builder three answers for these
  texts: closed, replaced and unchanged. None of them is "build them".
  - Master's tracker also carries a "residue" that fold H "must answer":
    an md1 re-encoded with a fingerprint from the believed holder's
    signer and rerun without the binding issues the C-1 / C-2 wrong
    card, exit 0. The residue is still marked open. The fold answers it
    in step 3: FP_i enters only beside that holder's export xpub, and
    the `pubkeys` check discards an md1 whose key there is not the
    export's. No record says so, so the tracker stays open against a
    question the spec has closed.
- **Why it matters.** It is unbuildable as written. The build that
  follows these records leaves the kept route texts plain, or ends them
  with the pointer against the fold's decision. Both are the dead ends
  I-1 describes. The fold is the place to reconcile this: master's
  tracker names "the spec thread (fold H)" as its first owner.
- **Fix text.**
  - **`mr-jf8-final-a-spec-items`**, at the end of its Status, add: "The
    spec fold "Seat advice simplified" keeps item (1)'s seed-refusal
    text and route (with the binding tail), the derived hot child's form
    and the TLV-less warning: built plain at `d8afc2e7`, their texts are
    still owed, by `mr-seat-advice-simplified` (§4 Build impact (5a),
    (5b))."
  - **`mr-fold-h-seat-advice-simplified`**:
    - In its What, replace "the seed refusal's md route and the
      binding's ending; the TLV-less warning in `create`'s text; the hot
      seat's texts (r265 I-2, r266 I-2)" with this text: "the hot seat's
      record form (r266 I-2) and the 'check `--hot-child`' form where
      the md1 does not key the hot seat (r265 I-2), each ending with the
      pointer; the seed refusal's md route and binding ending, the
      derived hot child's route form and the TLV-less warning are KEPT
      by fold H (inventory A1, A13) and built by
      `mr-seat-advice-simplified`".
    - Under "The residue", add: "Answered by fold H's procedure, step 3
      (§5c *If a seat's key is in doubt*): FP_i is taken only from the
      export whose xpub is encoded at that seat, and `md inspect --json`
      `pubkeys` discards an md1 whose key there is not that export's, so
      the C-1 / C-2 card is not reached by following it."
    - Add the line "Companion: `mr-seat-advice-simplified`".
  - **`mr-seat-advice-simplified`**: add "Companion:
    `mr-fold-h-seat-advice-simplified` (the build's tracker of this
    fold)".
  - **`mr-jf8-cd-spec-items`**, Superseded line: replace "md's route is
    kept, unchanged, for the texts whose fingerprints `mr` proves (…),
    no longer printed by the mixed-md1 refusal; its shell test runs
    through those texts" with "md's route, removed by the build at
    `42874537`, is restored for the texts whose fingerprints `mr` proves
    (…), no longer printed by the mixed-md1 refusal, and its shell test
    runs through those texts (`mr-seat-advice-simplified`)".

## Sweep table: §5c *If a seat's key is in doubt* (procedure L16804 to L16910)

Steps:

| Step | Lines |
| --- | --- |
| S1 | L16811 to L16830 |
| S2 | L16831 to L16853 |
| S3 lead | L16854 to L16856 |
| S3a (plate or record) | L16857 to L16863 |
| S3b (md1 fingerprint) | L16864 to L16885 |
| S3c (md1 key) | L16886 to L16893 |
| S3d (`create`) | L16894 to L16901 |
| S4 | L16902 to L16904 |
| S5 | L16905 to L16910 |

Commands, as the spec gives them:

- **S3b:**
  `md encode "TEMPLATE" --key @i=XPUB_i --fingerprint @i=FP_i … --network NETWORK`,
  with XPUB_i from `md descriptor MD1_STRINGS --network NETWORK` or the
  export, then `md inspect --json` on the old and the new md1, comparing
  `descriptor.tlv.pubkeys`.
- **S3a:**
  `mk encode --xpub XPUB --origin-fingerprint FP --origin-path "PATH" --policy-id-stub STUB`,
  or "give the export in its place".
- **S4:** rerun `mr` with `--keys "@j=RECORD"` or `--seeds`.
- **S5:** each holder's `mr verify` line, plus
  `mr verify MR1_CARD --digest DIGEST` and the role table.

Outcomes are read literally against the spec at `19cfacd1`. Where the
outcome depends on a kept text that master has not built, I-1 is marked.

### `mr upgrade`: fully keyed md1

`md descriptor` prints every xpub for this md1.

| Seat kind | Seed typed (`--seeds`) | Device xpub export | mk1 plate | `@i=` binding |
| --- | --- | --- | --- | --- |
| cold keyed seat | 1 | 2 | 3 | 4 |
| hot seat | 5 | 6 | 7 | 7 |
| heir or sealed seat | 8 | 9 | 9 | 9 |
| foreign seat, mk1 plate | 10 | 10 | 11 | 10 |
| seed filling several seats | 12 | 12 | 12 | 12 |
| passphrased seed | 13 | 13 | 13 | 13 |

1. *Correct card.*
   - Case (a): the seed disproves the declared fingerprint. The kept
     text's route (L11250 to L11284) leads to a correct card; I-1: not
     built at master.
   - Case (b): `SeedKeyOtherPath`'s pointer (L20861 to L20866) leads to
     the procedure:
     1. S1;
     2. S3b with A's export at seat @i: `pubkeys` differ, so the new md1
        is discarded;
     3. S3c: B's export matches;
     4. S3b with B's FP;
     5. S4.
2. *Correct card, or no card for a passphrase-less export.* *Keys*'
   "another key" (L20844 to L20848) leads to the procedure.
   1. S1: the export.
   2. S3b: `pubkeys` match.
   3. S4.
   - With a passphrase-less export, S3c finds no holder: "do not
     upgrade".
3. *Correct card.* *Foreign plates* (L11285 to L11319) prints sc:<x>,
   then the pointer.
   1. S1.
   2. S2 by `pubkeys`.
   3. S3a: give the export in the plate's place.
   4. S4.
4. *Correct card.* The keyed binding refusal (L20902 to L20908): S1, then
   S3b/S3c, then S4.
5. *Not reached through the procedure.* The derived child's kept form
   (L20959 to L20968) prints the md route with G. Followed, the card is
   correct. I-1: master prints "check `--hot-child`" instead (a dead end).
6. *Correct card.* The record form (L20969 to L20977) leads to the
   procedure.
   1. S1: the child's export.
   2. S3b with G′: `pubkeys` match.
   3. S4.
   - Where the child's key is at a cold seat, S3c's guardrail says "move
     with `mr create`". No card.
7. *Correct card.* As cell 6. Check (f) keyed-hot (L16374 to L16401)
   leads to the procedure.
   1. Seat @j's export.
   2. S3b: re-encode with FP_j.
   3. Where the md1's key at @j is the child's, S3c's guardrail stops it.
8. *Correct card.* The holder exports, as the cold keyed seat.
9. **Fixed by r276 I-1.** The holder cannot export.
   1. S1's new sentence applies.
   2. S3b runs with the md1's own xpubs and no `--fingerprint`;
      `pubkeys` match by construction.
   3. S4 reruns, and the run stops at "seat <i>: no master fingerprint
      known" (L14667).
   4. With `--no-fingerprints`, the card is correct, with no
      fingerprints. See Note 1.
10. *Correct card.* As the cold keyed seat.
11. *Correct card.* S3a: "give the export in its place" (the STUB is
    r275 Note 4).
12. *Correct card.*
    - S1 exports at each seat's path.
    - S3c: "one seed in two seats takes one letter".
    - S4 with the seed.
    - The letter refusal (L12964 to L12978) leads here too.
13. *Correct card with the passphrase; no card without it.* `pubkeys`
    discard a passphrase-less export. For a forgotten passphrase, see
    Note 6.

### `mr upgrade`: partly keyed md1

`md` prints no xpub for this md1.

| Seat kind | Seed typed (`--seeds`) | Device xpub export | mk1 plate | `@i=` binding |
| --- | --- | --- | --- | --- |
| cold keyed seat | 14 | 14 | 14 | 14 |
| cold unkeyed seat | 15 | 15 | 15 | 15 |
| hot seat | 16 | 16 | 16 | 16 |
| heir or sealed seat | 17 | 17 | 17 | 17 |
| foreign seat, mk1 plate | 18 | 18 | 18 | 18 |
| seed filling several seats | 19 | 19 | 19 | 19 |
| passphrased seed | 20 | 20 | 20 | 20 |

14. *Correct card, or no card.* S3b takes each keyed seat's xpub from
    its export. `pubkeys` prove it, or S3c applies.
15. *Correct card, or refused by the witness.*
    - S2 compares the fingerprint only.
    - S3b runs with no `--key` for this seat.
    - S4 binds the export, and the witness (L11495) checks it.
16. *Correct card, or refused by the witness.*
    - Keyed: as cell 14.
    - Unkeyed: the G form (L20978 to L20984) leads to the procedure. S1
      is the child's export, and the witness checks it.
17. *Unkeyed: correct card.* S1's last sentence applies: the plate and
    the witness. *Keyed with no export: a dead end* (r275 Note 7,
    deferred). r276's fix and its default keep this as written: "keys
    every seat".
18. *Correct card.* As cell 14 or cell 15; S3a: give the export.
19. *Correct card.* As in the fully keyed md1 (S3c, one letter).
20. *No card, as it should be.*
    - Keyed: `pubkeys` discard the export.
    - Unkeyed: the witness refuses it.

### `mr upgrade`: keyless md1

The md1 has no Pubkeys TLV.

| Seat kind | Seed typed (`--seeds`) | Device xpub export | mk1 plate | `@i=` binding |
| --- | --- | --- | --- | --- |
| any cold seat | 21 | 21 | 22 | 21 |
| hot seat | 23 | 23 | 23 | 23 |
| heir, foreign, several seats, passphrased | 24 | 24 | 24 | 24 |

21. *Correct card, or refused by the witness.*
    - S2 compares fingerprints only.
    - S3b runs with no `--key`. Both `pubkeys` are absent, so they are
      equal.
    - S4 binds the exports, and the witness checks each key.
22. *Correct card, or refused by the witness.* As cell 21; S3a: give the
    export.
23. *Correct card, or refused by the witness.* The G form leads to the
    procedure: S1, the child's export; the witness checks it.
24. *Correct card, or refused by the witness.*
    - A seat with no export leaves out its FP, so S3b has "no
      `--fingerprint` at all".
    - The plate fills the seat (S1's last sentence).
    - The witness refuses a passphrase-less key.

### First `mr create` (no md1, no card)

| Seat kind | Seed typed (`--seeds`) | Device xpub export | mk1 plate | `@i=` binding |
| --- | --- | --- | --- | --- |
| cold seat | 25 | 26 | 27 | 28 |
| hot seat | 29 | 30 | 30 | 30 |
| heir or sealed seat | 31 | 32 | 32 | 32 |
| foreign seat | 31 | 32 | 32 | 32 |
| seed filling several seats | 33 | 34 | 34 | 34 |
| passphrased seed | 33 | 35 | 35 | 35 |

25. *Correct card.* The tie refusals (L11450 to L11466) lead to the
    procedure. S4 gives the seed, which gives the letter.
26. *Correct card if the plan is right.* The off-path refusal (L11426 to
    L11439) leads to the procedure.
    1. S1: export at "this seat's path", which the refusal names.
    2. S3d: bind by the typed number.
    3. S4.
    4. S5: the role table.
27. *Correct card.* A holder-minted plate: S3a, give the export; then S4.
28. *Correct card if the plan is right.* Accepted exposure (L11466 to
    L11474). S5's role table is the check.
29. *Not applicable:* `mr` derives the child.
30. *Correct card.* S1: the child's export.
31. *Unreachable.* The creator does not hold that seed.
32. *Correct card.* The holder exports (S1).
33. *Correct card.* S4 with the seed.
34. *Correct card.* S1 exports at each seat's path.
35. *Card for the key exported.*
    - A passphrase-less export makes the card for that key (S1).
    - S5: the holder's `verify` with the passphrase refuses before any
      deposit.

### `mr create`: re-mint from the kit (the card exists)

| Seat kind | Seed typed (`--seeds`) | Device xpub export | mk1 plate | `@i=` binding |
| --- | --- | --- | --- | --- |
| any | 36 | — | 37 | — |

36. *Correct card.* S3d uses the seat map in stored order; S5 checks
    `--digest`.
37. *Correct card.* The kit plate is bound by its kit line's typed
    number (S3d); S5 checks `--digest`.

### Recovery (`verify`, `export`, `member --for-spend`)

| Seat kind | Seed typed (`--seeds`) | Device xpub export | mk1 plate | `@i=` binding |
| --- | --- | --- | --- | --- |
| heir or sealed: fingerprint-less or foreign plate | 38 | — | 39 | 40 |
| other seats | 41 | 41 | 41 | 41 |

38. *Correct.* The seed proves its key.
39. *Correct reading.*
    - S2's heir branch: compare the printed sc:<x> (L11147 to L11150,
      L11296 to L11300) with the kit's `--seat-check`.
    - If they match, `export` takes the plate with a warning.
    - If the key halves differ, use another kit's plate or the seed.
40. *Unreachable.* Those verbs mint no card, and the kept "undecided"
    text applies (L23383/4).
41. *Correct.* The holder is present: S1 to S4.

Unreachable cells and why:

- The hot seat with a seed typed, in `upgrade`: `mr` derives the child.
- Heir or foreign seeds in a first `create`: the creator does not hold
  them.
- `@i=` in recovery: no card is minted.
- Exports in a re-mint from the kit: the kit carries the plates.

## Notes (below the reporting bar)

1. **S4 and the no-fingerprint md1.** After S3b's no-fingerprint
   re-encode, S4's rerun stops at "seat <i>: no master fingerprint known
   … or re-mint its plate with its origin fingerprint, or pass
   `--no-fingerprints`". For a lost or sealed seed, its "re-mint …
   origin fingerprint" branch asks for a value nothing proves. Build
   impact (6c)'s test, "issued, its card declaring no fingerprints",
   needs `--no-fingerprints`. Suggest in S4: "(after step 3 encoded no
   `--fingerprint`, pass `--no-fingerprints`)".
2. **Stranded TRACE rows.** The §4 entry's list (L8885 to L8894) and
   `mr-seat-advice-simplified` (5) leave out the two rows the merge
   allowlisted:
   - `jf8_f_pr70_2_u1_unkeyed_binding_with_another_fingerprint_refused`;
   - `jf8_f_pr71_1_cold_seat_bound_with_its_holders_record_issues`.
3. **`mr-pr70-prescription-spec-items`.**
   - Its Superseded line says M-1 and M-2 "go with the texts they
     concern", while its Status says they are "filed on their own", and
     `mr-pr70-prescription-m1` and `-m2` stay `open`.
   - `-n1`'s Status is `superseded-by-fold-H`, though the fold carries
     N-1 in `mr-seat-advice-simplified`.
4. **`mr-jf8-build-spec-items`.** Its Superseded line says the mixed
   refusal "is still owed as stated". The Status the merge kept reads
   `resolved 50d8f5a9`. Suggest appending "(text now owed by
   `mr-seat-advice-simplified`)".
5. **md's depth limit.** "`md descriptor` prints every xpub … at the
   depth of its origin path, which `md encode --key` takes" (§4 item
   (14), S3b) holds only for origin paths of 3 or 4 steps:
   - md-cli `parse_key` admits depth 3 or 4;
   - md-codec sets depth to the path's length.

   An md1 with another depth gets a loud md refusal at S3b.
6. **A forgotten passphrase.** S1's "cannot load the seat's seed (lost,
   or sealed for an heir)" does not name a forgotten passphrase. A
   holder who exports without it reaches S3c's "a key no holder's export
   gives is another wallet's: do not upgrade" on a correct md1. Suggest
   "(lost, its passphrase forgotten, or sealed for an heir)".

r277: C/I = 0/2
