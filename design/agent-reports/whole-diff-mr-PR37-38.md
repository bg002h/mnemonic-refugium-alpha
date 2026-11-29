# Whole-diff adversarial review: spec PR 37 + PR 38 build (`pr37-build`)

Reviewer: independent whole-diff reviewer (read-only), 2026-10-05.
Scope: `git diff 10a326d6a 33cd560` (RED `ed5bb65`, GREEN `6d3f106`, RED
`c80f3b2`, GREEN `2c399ce`, docs `33cd560`), with design/SPEC and the spec
reports used as reference, not reviewed. Toolkit manual `251c2d4`
(an ancestor of `claude/project-thread-o0042a` HEAD `111d827`).
Spec: PR 37 `6605fdbf` (status entry "The PR 31 and PR 32 build readings"),
PR 38 `c3b90a15` (status entry "The desktop app's spec asks, §9 Q43 to Q45").

**Verdict: GREEN, 0 C / 0 I / 2 M / 3 N.** M-1 is a pre-existing test-harness
race outside this diff. It is real: I confirmed it from the code but did not
reproduce it.

## What was checked, and held

- **`verify --seat-lines` skip (PR 37 (1)), `crates/mr-codec/src/seatkey.rs` `check`.**
  A wrong seed can no longer pass silently as "skipped":
  - Every line still needs its own agreeing seed.
  - A seed of a line's letter whose passphrase is wrong fails that line in
    one of two ways. If the line carries a fingerprint, it fails with
    `SeatLineFingerprint`, because the master fingerprint differs and the
    line's candidates come out empty. If the line has none, it fails with
    `SeatLineXpub`, because no candidate agrees.
  - A wrong seed of the right letter fails the same way.

  A seed is skipped only in the two cases the spec allows (L12607-L12619 at
  `6605fdb`):
  - Its letter has no line among those given. This is the "missing line"
    case, and the stdout note names it.
  - It is a second seed of a fingerprint-less line's letter, and another
    seed of that letter agrees ("the line passes when either agrees").

  A kit whose every seed is skipped cannot pass: zero lines is refused ("no
  seat-key line given"), and with one line or more at least one seed must
  agree. The language search (`language_matches`) still runs before `check`,
  so a `0x00` plate read in the wrong list is refused with its hint, not
  skipped.

  Ordering also holds. Network, letter and fingerprint checks run over every
  line first; after that, the first unagreed line fails. The failure lists
  one text per candidate: the seed the fingerprint picks, or every seed of
  the letter. Exit codes are 1 for each refusal and 0 for a pass.

  These texts are byte-identical to the spec:
  - the skip note;
  - "verify: passed for the seeds these lines name" (`verify.rs:293`, the
    only `--seat-lines` success path);
  - the failure texts.

  `SeatLineSeedUnused` is removed everywhere.
- **Executor digest line** (`kits.rs` `digest_line`). It is byte-identical
  to §3 L5370-L5373 at `6605fdb`, with DIGEST filled in, the placeholder
  `MR1_CARD` and the card's network. It comes right after "set id". Every
  other kit keeps the every-kit line.
- **Hot-child warning.** An executor-mode heir's warning drops " without
  opening the bag"; a sealed heir's keeps it (§5c L7224-L7226).
- **Move prints** (`create.rs:2615-2642`, `sibling.rs`):
  - Step (2)'s new words match §7 L11931-L11933.
  - The every-kit clause matches §5c L7320-L7322, with the old set's id. It
    is printed in every move run, open heir included, after step (4).
  - The heir clause matches L7323-L7326 and is printed only with a sealed
    or executor-mode heir.
  - The history print carries both clauses after its "other origin paths"
    line, and neither after a compromised card's line (`if !hit`), as
    L7329-L7332 say.
- **Lock-up suffix revert.** Spec L11681 at `6605fdb` reads "on a lock-up
  row whose window `create` passed, `--lockup-no-window` given or not".
  GREEN restores exactly the pre-`e62c46c` condition, `!window_needed`
  (`kits.rs:2328`, `:2411`), and removes `KitCard::lockup_no_window`. The
  retired row asserted the opposite of the new rule, and the replacement
  `pr37_create_kit_note_lockup_suffix_with_no_window_flag` pins the new
  rule. Both the retirement and the replacement are correct.
- **ms1 restore note (PR 38):**
  - I extracted `kits::MS1_RESTORE_NOTE` from the spec (L11909-L11939 at
    `c3b90a1`) and joined its lines on whitespace: it matches the spec byte
    for byte (2,144 chars).
  - It is printed once, through `card.ms1_restore_note && !ms1.is_empty()`.
  - `Ms1Plate` includes `HotChild`, so a hot-only kit gets it, as FOLLOWUPS
    default (6) says.
  - Both `create` and `upgrade` set the flag through `run_numbered`; this is
    the only `KitCard::new` outside the corpus.
  - Placement: it sits before every line the §7 *Placement* rule orders, so
    it is never placed between two of them.
  - Across all CLI snapshots, every snapshot has as many restore notes as
    kits with a non-"none" `ms1 plates:` line.
- **`--seed-language` note.** It reads "give the plate of letter <L> as …"
  (§1a L3984-L3990) and is byte-checked by `pr38_kitnote_seed_language_names_letter`.
  No "give this plate" text remains anywhere.
- **The note's external facts.** I fetched BIP-93's current text from
  bitcoin/bips master. ms-codec's details come from the vendored source.
  - Prefix `ms` + `1` + threshold `0` + 4-char id `entr` + share index `s`
    is 9 chars (BIP-93 L69-L76).
  - The regular checksum is 13 chars. ms1 plates of at most 34 bytes keep
    the expanded length at or below 93; vendored `codex32::from_seed` uses
    the short checksum for data under 51 bytes.
  - The charset `qpzry9x8gf2tvdw0s3jn54khce6mua7l` is correct.
  - Leftover bits: BIP-93 decoding drops an incomplete group of at most 4
    bits and does not require it to be zero. The note's "(all 0s)" is
    accurate for ms-codec, whose vendored `from_seed` pads with zero bits.
  - BIP-93's master seed lengths of 16/20/24/28/32/64 bytes are what the
    corrected §1a now says.
  - Plate lengths are 50/56/62/69/75 chars (`0x00`) and 51/58/64/70/77 chars
    (`0x02`, ms-codec `VALID_MNEM_STR_LENGTHS`). None is 48, 74 or 127, the
    lengths Coldcard accepts.
  - The language byte order matches ms-codec `MNEM_LANGUAGE_NAMES`.
  - `ms decode --language` exists (ms-cli `8fef227`).
  - BIP-39's last-word arithmetic (7/6/5/4/3 entropy bits, a 4-8 bit
    checksum) is correct.
  - I did not re-verify the Coldcard and SeedSigner firmware claims myself;
    for those I relied on `FACTCHECK-mr1-codex32-kitnote.md`.
- **Secrets:**
  - `SeatLineXpub` carries only seat and input positions.
  - The skip note prints a position and a letter, both public per the spec.
  - The restore note is a constant.
  - No new write path appears outside `out.rs`, and
    `m13a_fold_r5_single_writer_source_scan` is unchanged and passes.
- **Changed tests are spec-mandated.** None is weakened:
  - `pr31_verify_seat_lines_failures` now expects the skip and exit 0.
  - `pr31_create_move_line` checks the every-kit clause, then the heir
    clause.
  - `m13a_create_print_order_of_move` checks step (2)'s new words.
  - The two hot-warning rows now cover both modes.
  - `m9_guard`'s fixtures follow the new error type.
  - The pr31 rows that check passing runs still match the new last line as
    a substring, and the pr37 row pins that line exactly.
- **Snapshots.** Each of the 11 regenerated snapshots gains exactly one
  line, the restore note, and loses none.
- **TRACE:**
  - 16 new rows; the quotes are on the cited lines, except the two in N-1.
    Every named test exists.
  - Per-phase deltas from a parse of `10a326d` against `33cd560`:
    - M10a: +4 A, +2 O.
    - M11: +1 P, +2 O.
    - M13a: +5 O, +1 W, −1 retired.
    - M13b: +1 O.
  - This totals +15, which agrees with the table's 1,785 → 1,800 and its
    per-kind columns.
- **Manual** (`45-mr.md` @ `251c2d4`): it matches the spec and code texts
  (skip note, passed line, executor digest line, hot warning, move clauses,
  lock-up suffix, restore note verbatim, seed-language note). No flag
  changed.
- **Gates I ran** (own target dir, no `--release`; nextest is not installed
  here, so I used `cargo test` per binary):
  - Passed: `pr37_build_readings`, `pr38_kit_notes`, `pr31_heir_cards`,
    `pr32_guard_horizon`, `m13a_create_sibling`, `pr37_seatkey`,
    `m10a_kits`, `m9_guard`, `m13a_fold_r5` (22/22, 93 s).
  - `cargo fmt --check` and `cargo clippy --all-targets -D warnings` are
    clean.

## Critical

None.

## Important

None.

## Minor

**M-1 (pre-existing, outside this diff): the M13a guard's scratch files
race, which explains the `m13a_fold_r5_ten_languages_nfc_nfkd` flake and
can also mask a leak.**

`crates/mr-cli/tests/m13a_guard/mod.rs:517-525` (`file`) names the scratch
file by `prefix` + hash(value) and writes it through
`m11_common::scratch` (`crates/mr-cli/tests/m11_common/mod.rs:408-412`). That
call is `std::fs::write`: open with O_TRUNC, then write. `guard()`
(`mod.rs:440-460`) runs every (case, value) job on 16 threads. The chain:

1. In `language_shapes()` (`mod.rs:319-353`), the English, Czech and
   Portuguese wordlists are pure ASCII. I checked: vendored bip39's
   `portuguese.rs`, czech and english have 0 non-ASCII bytes; spanish has
   334. So for those three languages the "nfc" and "nfkd" values are
   identical strings.
2. Their jobs for the `upgrade --slots line` case (`file("uslots", x)`,
   `mod.rs:1014`) therefore rewrite the same path concurrently.
3. One job's truncate can land while the other job's `mr` reads the file.
4. An empty `--slots` file parses to zero rows (`create.rs:659-697` drops
   empty lines), which is a valid "slot 0 alone" card. `mr` exits 0.
5. The guard reports "upgrade --slots line / portuguese nfc: accepted",
   which is exactly the observed failure.

There is a second, worse face. The baseline value `zzzz` is shared by every
`guard(&every_verb_cases(), …)` test (`m13a_fold_r5.rs:47, 54, 59, 66`).
Those tests run concurrently, as threads under `cargo test` or processes
under nextest, and all write the same `…-<hash(zzzz)>.txt` files. A baseline
run that reads an emptied file is accepted and prints full kits. `shown()`
(`mod.rs:101-120`) then discounts every planted piece that appears in that
baseline text, so a real leak could pass silently. The harness never asserts
that the baseline was refused.

I did not reproduce it: one run of the binary passed 22/22. I confirmed it
from the code.

Fix:
- Make the name unique per call, e.g. `format!("m13a-r5-{prefix}-{:016x}-{}-{}.txt", h.finish(), std::process::id(), N.fetch_add(1, SeqCst))`
  with a `static N: AtomicUsize`. Writing a temp file and `rename`-ing it
  into place would also work.
- In `guard()`, assert that every baseline run exits non-zero, so a
  baseline that was accepted cannot mask a leak.
- The same pattern (a fixed scratch name shared by tests running at once)
  deserves a grep across the other `scratch(` callers.

Owner: the M13a guard thread (FOLLOWUPS `mr-spec-pr37-build-defaults`
"Also (c)" already records the suspicion; this confirms it and adds the
masking risk).

**M-2: three spec rules this build touches have no test that tells the
right behaviour from the wrong one.**
- (a) The compromised card's history-print line takes neither clause (§5c
  L7329-L7332 at `6605fdb`; `create.rs:2634-2641` `if !hit`). No test
  checks that the every-kit or heir clause is absent after "set <id> is
  compromised: …" (`m13a_create_hot.rs:352`, `:783` assert only the line).
  Deleting the `if !hit` would print both clauses after a compromised
  card's line and pass every test.
- (b) "a row whose window `create` refused needs `--lockup-no-window`
  already and has no lock-up suffix" (§7 L11686-L11688). The two suffix
  rows (`pr32_create_kit_note_lockup_suffix`,
  `pr37_create_kit_note_lockup_suffix_with_no_window_flag`) both have a
  passing window. As far as I can see, nothing pins the
  `&& !window_needed` arm (`kits.rs:2411`), the exact condition this build
  restored.
- (c) The ms1 restore note is tested in creator, heir (sealed, executor and
  open) and helper kits only. A co-signer's kit is untested, and so is a
  kit holding only the hot child's plate (FOLLOWUPS default (6), which the
  build itself calls untested).

Fix: one row each.

## Nit

**N-1: two PR 38 TRACE rows cite a line one off from their quote.** In
`design/TRACE_mr_v0_1.md:4588`, `pr38_kitnote_seed_language_names_letter`
cites L3984, but its quote "plate of letter <L> as …" is on L3985 at
`c3b90a1` (L3984 ends "give the"). In `:4590`, `pr38_create_ms1_restore_note`
cites L11464, but the quote "the **ms1 restore note** (below), …" is on
L11465. The other 14 new rows are exact.

**N-2: the PR 37 TRACE rows cite lines at `6605fdb`.** The branch's spec is
`c3b90a1`, so from L3798 on those lines are shifted by PR 38's insertions.
The build log says so, which is the established convention. It is still not
"live" lines; a note giving the shift, or re-citing at `c3b90a1`, would save
the next reader a lookup.

**N-3: `kits.rs:2063-2070`.** `digest_line` was inserted between
`bag_label`'s doc comment and `bag_label`. rustdoc now joins the bag-label
paragraph onto `digest_line`'s docs, and `bag_label` (now at `:2086`) has
none. Move the three bag-label `///` lines down to `bag_label`.

## Counts

C 0 / I 0 / M 2 / N 3. **GREEN.**
