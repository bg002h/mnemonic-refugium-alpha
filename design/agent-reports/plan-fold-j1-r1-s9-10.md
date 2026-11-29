r1-s9-10: 0C/7I/5M/5N

# J1 build plan review r1, slice s9-10 (Steps 9 K and 10 P; §8.4 letter E)

Reviewer: Opus, independent. Plan `design/PLAN_build_fold-j1.md` at `9b9763c3`; slice L6170-7575 and L14354-15476.

## How this was checked

The probes ran in a scratch worktree `scratch-j1-r1-s9-10` off `9b9763c3`, which has since been removed. In it:
- I applied every edit block in plan order (L, the Header script, D, R, E, U, W, C, A, S, H, V, X, K, P). The `touch` steps were done as printed.
- I ran P.2's three generator commands as printed: `pages exit 0`, `root_procedures.in unchanged`, and the head of the file as expected.
- `cargo build --locked --all-targets` exited 0.
- The fj1_proc rows and the two re-pinned tests: `11 tests run: 11 passed` (all nine `fj1_proc` rows, `m13a_create_print_table_fixed` and `m12_fold_usage_error_closed_list`).
- I built a K.4 stand-in for first cards: the plan's snippet with the I-1 rename, and step A's `chain_cards`/`at5_lines` stubbed. Results:
  - `fj1_kit_upgrade_room_lines`, as the plan writes it with the plan's `kit_notes`/`kit_values` helpers: PASS.
  - A probe of N's kits: Alice and Carol carry AT1, then AT53, then AT54, consecutive. Bob (sealed) carries AT1, then AT54, with no AT53.
- The full suite on that stand-in: `3769 tests run: 3737 passed, 32 failed`. The non-fj1 failures are exactly P.6's list (gs, pe, eight m13a_fold_r5), plus `m1_cli::corpus_drift_gate`, which is step W's corpus and outside this slice.
- P.6's re-pin commands as printed, then `fold-j1-repin-check.py`: `repin-check: OK`, with 12 files, each `AT1/AT2 +1, AT53 +1, AT54 +1, slot +1`. This matches the plan's measurement.
- `mr procedure` edge cases: an empty name, a mixed-case name, `--network` before and after the verb, and two names. All behave as P.3 says.

## Critical

None.

## Important

### I-1 [author e35a06a9; K.5 line fold-Q1-15 eba86fb9]: K.4's code does not compile as written, and K.5's create.rs line breaks with it

- **Where:** PLAN L6261-6272 (K.4) and L6310 (K.5 item 2).
- **What goes wrong:** K.4 rebinds `let chain = mr_codec::chain::Chain::read(&kit_chain)…`. This shadows `run_numbered`'s `chain: Option<chainrun::ChainRun>`. Two later lines then use `chain` as that Option:
  - K.4's own line `kc.at5_lines = chain.as_ref().map(|x| …at5_lines(x, …))`;
  - K.5's `if let Some(ch) = &chain { kc.remint.chain = … }`, placed after K.4 at create.rs:3404-3411.
- **Measured:** pasting K.4 as written gives `error[E0599]: no method named 'as_ref' found for struct 'mr_codec::chain::Chain'`, and rustc notes the shadowed binding. With the binding renamed, it compiles.
- **Also measured:**
  - clippy 1.85.0 refuses `.chain(crate::create::chainrun::chain_cards(&chain).into_iter())` (`useless_conversion`, `-D warnings`);
  - the one-line `kc.at5_lines = …` fails `cargo fmt --check`.
- **Effect:** K's run prints `build exit 0`/`clippy exit 0` as expected values, so the implementer must improvise a rename. The plan says K.4 "could not be compiled" (L6457), but its text is still what gets typed.
- **Fix:** replace the K.4 block with:
  ```rust
      let kit_chain: Vec<Card> = std::iter::once(c.clone())
          .chain(crate::create::chainrun::chain_cards(&chain))
          .collect();
      let kit_ch = mr_codec::chain::Chain::read(&kit_chain)
          .expect("the chain was read and checked at step 3 of the chain run");
      kc.room_line = mr_codec::chain::room_line(&kit_ch, &kit_chain);
      kc.newer_card_notes = c.header.room > 0 || c.header.link.is_some();
      kc.addendum = matches!(
          c.header.link,
          Some(mr_codec::header::CardLink::Addendum { .. })
      );
      kc.at5_lines = chain
          .as_ref()
          .map(|x| crate::create::chainrun::at5_lines(x, &c, &strings, network))
          .unwrap_or_default();
  ```
  Then add one sentence: "`chain` stays the run's `Option<ChainRun>`; K.5's `if let Some(ch) = &chain` reads it." I compiled this form; clippy and fmt are clean on these lines.

### I-2 [author e35a06a9]: a later card's kits read `kc.fingerprints = !a.no_fingerprints`, not the new card's TLV, so the addendum check line (Build impact (35)) never prints on AP

- **Where:** PLAN K.4, L6253-6273. Code at `53113fef`: create.rs:3360 `kc.fingerprints = !a.no_fingerprints;` and kits.rs:2600 `if !card.fingerprints && holds_seed && matches!(r.role, Cosigner | Heir) {`. The check line sits inside that block.
- **The fixtures:** AP is "A's command with `--addendum-to NP`" (`fj1_common::ap`, no `--no-fingerprints`). AXP is likewise without the flag. Step A writes the header's Fingerprints TLV "only when `chain.fingerprints`" (L3352), which is false for NP's addenda. TRACE `fj1_later_card_after_card_without_fingerprints` makes A on NP "with and without `--no-fingerprints`" valid. Neither step A nor K sets `kc.fingerprints` from the chain run; I grepped the plan for `kc.fingerprints`, `chain.fingerprints` and `run.fingerprints`.
- **What happens on AP:** `card.fingerprints` is true on a card with no TLV. In Carol's and Dan's AP kits:
  - no check line at all, so K.3 never runs;
  - no NOFP letter note;
  - no own-seat record note;
  - `card_counts` prints the "this kit's card lets a thief … test passphrase guesses offline" note on a card that carries no fingerprint;
  - `needs_consent` (create.rs, `a.no_fingerprints || …`) drops the `--accept-typed-letter` consent from the re-mint note.
- **Effect:** row `fj1_kit_addendum_check_line_names_parent` (home K; it expects exactly one "your check:" line in each of Carol's and Dan's AP notes) fails at GREEN K. Nothing in step K explains the failure, so the implementer must stop or choose a fix.
- **Fix:**
  - Add to K.4, after the block above:
    ```rust
        // A later card writes the Fingerprints TLV only when its chain run
        // says so (step A, A-3; step S, S-2 item 7): the kits read the card.
        if let Some(run) = &chain {
            kc.fingerprints = run.fingerprints;
        }
    ```
  - Add to K.4's prose: "`needs_consent` reads `!kc.fingerprints` in place of `a.no_fingerprints`."
  - Add a K row leg: "AP's kits: Carol's notes hold the NOFP letter note (`kits::NOFP_LETTER_NOTE`) and no `PASSPHRASE_TEST_NOTE`."
- **Outside K (one line, for slice A's reviewer):** the other `a.no_fingerprints` readers in `run_numbered` on a chain run (key read, `letters` `fingerprints:`, the closing lines at create.rs:3761/3803 of the scratch tree) have the same gap.

### I-3 [fold-Q1-15 eba86fb9]: E111's Q4 leg "no note begins "seat @1 (" or "seat @2 ("" fails on a correct build

- **Where:** PLAN L14363 (edit E111), and the step 9 table L6348.
- **Why:** `kit_notes` prints `"seat @{i} (letter {}): origin path {}"` for every card seat `0..card.n()` (kits.rs:2829 at base). A's KitCard keeps one entry per card seat 0…m−1 (A-3, L3347), so Alice's A notes hold "seat @1 (letter C): origin path m/270028'/1'/1'" and "seat @2 (letter F): origin path …/2'". The leg's target is K.5 item 4's re-mint seat-source lines ("seat @1 (letter C): mk1 plate"), but its test text catches the origin-path lines too.
- **Effect:** the row fails at K, or the implementer suppresses spec-unspecified origin-path lines. AT53's own gloss points holders at that kit-sheet line form.
- **Fix:** replace in E111 "no note begins "seat @1 (" or "seat @2 (" (A's unused parent seats)" with: "no note begins "seat @1 (" or "seat @2 (" but the two lines "seat @1 (letter C): origin path m/270028'/1'/1'" and "seat @2 (letter F): origin path m/270028'/1'/2'" (A's unused parent seats get no re-mint key-source line)".

### I-4 [author e35a06a9]: `fj1_kit_helper_at53_runs`'s decided check "no note contains `--seeds`" fails on a correct build

- **Where:** PLAN L6352.
- **Measured:** NH (N's command plus `--role hal=helper`) at base plus all edits. hal's kit notes already hold "`--seeds`" in today's re-mint note ("…else by its record with that seed given in `--seeds` from the kit that holds it…").
- **Effect:** the row fails at K whatever AT53 prints.
- **Fix:** replace "hal's NH notes hold `at53_helper("testnet")` and no note contains `--seeds`" with "hal's NH notes hold exactly one note starting "When a newer card for this set reaches you: ", and it equals `at53_helper("testnet")` (which holds no `--seeds`)".

### I-5 [kit_values(&N.create…) author e35a06a9; a.made_output fold-Q1-15 eba86fb9]: the step 9 rows call fixture fields that do not exist; the helpers take `&Output`, the fixtures hold `String`

- **Where:** PLAN L6348 (`kit_notes(&a.made_output, "alice")`), L6349 (`kit_values(&N.create, "carol")`), L6355 (`&NP.create`, `&AXP.create`), and the helpers at L6362/L6383 (`o: &std::process::Output`).
- **The mismatch:** `fj1_common::Made` (edit R) has `stdout: String` and no `made_output` or `create` field. The fixtures `n()`, `a(&n)`, `np()` and `ax(&np)` return `Made`.
- **Effect:** the implementer must choose how to reach the output: add a field to `Made`, re-run `create_output`, or parse `Made::stdout`.
- **Fix:**
  - Make both helpers take `stdout: &str` and iterate `stdout.lines()`. In `kit_notes`, replace the `crate::m13a_common::lines(o)` call and the `all(o)` panic text with `stdout.lines().map(str::to_owned).collect::<Vec<_>>()` and `stdout`.
  - Write each row's argument as `&n.stdout`, `&a.stdout`, `&s.stdout`, `&r.stdout`, `&np.stdout` or `&axp.stdout`. AXP is `ax(&np)`.
  - In `fj1_kit_upgrade_room_lines`, write `kit_notes(&crate::m11_common::out(&o), "alice")` (twice).

### I-6 [fold-Q1-15 eba86fb9]: K.5's `have` list leaves open whether `--card` items and `--no-other-addenda` print together

- **Where:** PLAN L6314: "then, for each `d` in `ch.cards`, format!("`--card` with card {d}"), or "`--no-other-addenda`" when `ch.no_other_addenda`".
- **Why it matters:** both can be given in one run. Spec step 4 (L21910-21918) refuses `--no-other-addenda` only beside an addendum of the live base card, so `--card <retired predecessor>` and `--no-other-addenda` together are valid. Spec L23526-23529 lists "`--card` with each other card given … then `--no-other-addenda` when none of them is an addendum".
- **Effect:** the "or" reads as an alternative. An implementer who prints only the `--card` items writes a re-mint note whose re-mint is refused ("needs every addendum of card <d> with `--card`, or `--no-other-addenda`"): a recovery input left out.
- **Fix:** "then, for each `d` in `ch.cards` in order, format!("`--card` with card {d}"); then, when `ch.no_other_addenda`, the item "`--no-other-addenda`" (both print when both were given)".

### I-7 [author e35a06a9; re-grade of deferred r4 M-9 in this slice's text, L6942-6951]: AT53's "every card in this kit as `--card`" fails as printed after a §4 move

- **The author's premise is false.** It says the spec puts no other set's `mr1` card in a kit. But §4's order of a move, step (4) (spec L13248-13257), says: "Keep the old card and its plates in every kit … marked "old set <set id>: keep until `mr export` on it finds nothing"".
- **The path:** a set made by a move, with a default room of 16 so its kits print AT53, receives a later card while the old card is still kept. A literal follower gives the old set's card as `--card`, and `verify` refuses not-linked: "card <d> names no card given: it is not a later card of this set; ask the sender", exit 1.
- **Grade:** it fails closed, but a printed command fails as printed on a path the spec's own order of a move creates, so the likelihood test keeps it Important. An `upgrade` card's kit also keeps "the (0, 0) md1 card printed with it" (`remint_upgrade_keys`), which "every card in this kit" also reaches.
- **Fix:** do not change frozen AT53 in J1. In §3.3 and at L6942, replace the r4 M-9 bullet with: "r4 M-9: re-graded Important. §4's order of a move step (4) keeps the old set's card in every kit, so AT53's "every card in this kit as `--card`" includes a card the run refuses as not linked (an `upgrade` kit's md1 likewise). Filed as spec must-decide `mr-fold-j1-at53-other-set-card` (FOLLOWUPS, status `open`, owning phase: next J1 spec round, as AT81 was); J1 builds AT53 as written." Then add that FOLLOWUPS entry with the reproduction above.

## Minor

- M-1 [eba86fb9] L6319: K.5 item 5 says `remint_later_keys` and `remint_letter_seats` are appended by "edit block R41/R42 … (below)". They are in R44 (L14332, L14340, applied at RED), and nothing follows below. An implementer who appends them meets a duplicate-definition compile error. It fails closed. Fix: say "(edit R44, already applied at RED)".
- M-2 [author] L6833: P.7 lists the guard's export run as `export --seeds --epochs 0..0`. E104's `card_runs` (L14794-14796) and its module doc give `export --seeds` with no `--epochs`. The code binds, so this is a doc mismatch.
- M-3 [author] L6775-6786: P.6's `<step>` and `<RED>` placeholders are not runnable as printed (`<RED>` is a shell redirect), and RED's hash is derived only at step 11 (L7579). Fix: print `RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: fold J slice J1')")` before the check, and pass `"$RED"`.
- M-4 [eba86fb9] L6310: `remint_chain`'s `replace` = "the `--replace` seats step S parsed". `ChainRun` has no such field; step S parses them inline (S-2 f, L4019), and `run.changed` is every seat on a room successor. Say: "`a.replace` parsed again with `typed_j`, ascending".
- M-5 [eba86fb9] Run what you print: no row re-mints a later card from its K.5 note. The Q4 legs pin text only, and "A's command run twice" checks determinism, not the note. Followed literally (advice lens), the notes for A, S and R list exactly the inputs of their fixture commands (`--addendum-to`/`--supersedes`, `--no-other-addenda`, `--word1 @i=` or `--replace @2`, `--room 16` with "no `--horizon`", roles, keys, tip, consents, sibling). So it is consistent but ungated.

## Nit

- N-1 L6443: "This step's questions are in §3.2 ()." The reference is empty.
- N-2 L6351: `fj1_common::record_at(seed B, 2, 1, testnet)` has four arguments, but the helper is `record_at(seed, seat, round)`, with the network fixed at `NET`.
- N-3 L6801-6802: P.6's "fail before re-pinning" list includes `m13a_create_print_table_fixed` and `m12_fold_usage_error_closed_list`. Edits P11 and P12 fix those, not re-pins; I measured both as PASS once P is applied.
- N-4 E106 L15440: the diff parser treats a removed content line starting "-- " or an added one starting "++ b/" as a header and skips it. No snapshot has such a line today (grep: none).
- N-5 L6809: P.7 says the capture runs "after every step-R edit"; the capture test is E104 (step E). Step 1.5's order (after D, R, E, U) is the binding one.

## Mandatory checks, in brief

- **Create-input table:**
  - `mr procedure [name]`: clap takes one optional positional plus the global `--network`. A second name is clap's error, exit 2. An unknown or empty name is usage, exit 2. All measured.
  - `create`/`upgrade --room n`: unchanged inputs; the help is AT19 in `-h` and `--help` (row passes).
  - P.2's generator commands and P.6's commands run as printed, apart from the placeholders (M-3).
  - The step 9 and step 10 gate and commit blocks use only existing flags.
  - AT53's kit-note command and the helper and addendum check-line commands use `verify` flags that exist (`--card`, `--seeds`, `--keys`, `--seat-check`).
- **Case table, K.2:**

  | Kit | Notes it carries |
  |---|---|
  | creator, co-signer, open heir, heir with no mode | AT1/AT2, AT53, AT54 |
  | sealed or executor heir | AT1/AT2, AT54 |
  | helper | AT1/AT2, AT53 (helper form), AT54 |
  | room 0 on a later card | AT53, AT54 only |
  | first card with room 0 | none of these |
  | co-signer of a later card | AT5 lines for seats in `seed_filled` |

  Every cell is decided, and the spec agrees.
- **Case table, K.3:** an addendum (with or without the record) gets the addendum line; any other card gets today's line. Decided, but it is unreachable on AP (I-2).
- **Case table, K.5:** decided except I-6 and M-4.
- **Advice lens:**
  - AT53 (kit and page): I-7.
  - Helper AT53: runs per the row; r6 N-1 stays a Nit.
  - The addendum check line: runs per the row once I-2 is fixed.
  - AT54 and AT1: no command.
  - AT19: consistent with `upgrade`'s `--room` refusal.
  - K.5's re-mint notes: M-5.
  - `unknown_procedure`'s remedy `mr procedure`: runs, exit 0.
- **Run what you print:**
  - Rows that run printed commands: `fj1_kit_at53_runs`, `_addendum_check_line_names_parent`, `_at53_record_where_sheet_gives_no_value`, `_helper_at53_runs`, `_at53_sheet_values_confirm_without_fingerprints`.
  - Rows that pin text only: `fj1_kit_room_line_at53_at54`, `fj1_kit_cosigner_at5` (AT5 is run by step A's rows), `fj1_kit_upgrade_room_lines`, every `fj1_proc_*`, `fj1_room_help_text` and `fj1_create_slot_table_line`. The "For a co-signer" page's AT53 copy is the kit-note command with `NET`.
- **Deferred minors in this slice's text:**
  - r6 M-1: closed; the D1 text carries the pointer (verified in R44).
  - r6 N-1, r5 N-2 and r2 N-2: stay Nit.
  - r4 M-9: now Important (I-7).
  - X2C M-1: Minor. With I-2 fixed, the own-seat note prints again in Carol's AP kit.
- **External facts:** none new in this slice; the BIP texts are not touched.

## Ungraded design lines (outside the question)

- `create`'s closing checklist line "each co-signer … runs `mr verify MR1_CARD --network …`" also prints on an addendum run, without `--card`. The spec's J1 text changes only the kit check line. Followed on an addendum without the Fingerprints TLV, it meets AT10 or "no seed and no plate given", as the spec's own (35) sentence says.

0 / 7 / 5 / 5
