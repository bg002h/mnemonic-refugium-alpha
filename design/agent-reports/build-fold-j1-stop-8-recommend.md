# Fold J1 build, stop 8: recommendations (Q1-Q4)

Reviewer: independent and read-only, on `build/fold-j1` at `8401d7c5`. I ran
six rows by exact name: `fj1_kit_upgrade_room_lines`,
`fj1_kit_addendum_check_line_names_parent`, `fj1_kit_at53_runs`,
`fj1_add_at5_text`, `fj1_add_at5_hot_shape_runs` and `fj1_succ_at4_at5`. All
six fail exactly as the stop file says. I edited nothing except this file.

| Q | Defect in | Option | FYI / ruling | If left unfixed |
|---|---|---|---|---|
| Q1 | test (the RED code is not the plan's code for this row) | 2 | FYI | Minor; blocks the gate |
| Q2 | code (`kits.rs` uses ms1 plates to mean "holds a seed", which is wrong on a later card) | 3, narrowed | NEEDS RULING | **Important** |
| Q3 | test (asserts what neither the plan nor the spec says) | 1 | FYI | Minor; blocks the gate |
| Q4 | test (a `contains` collector written before K's kit copies existed) | 2 | FYI | Minor; blocks the gate |

## Q1: does a sealed heir's kit get AT53?

**The spec says no.** SPEC L21705-21708: "a sealed or executor-mode heir's
kit … carries AT1 or AT2 and AT54 only". AT53 goes in "the creator's, each
co-signer's and each open heir's" kit (L21691-21693). Plan K.2 says the same,
and so does the passing row `fj1_kit_room_line_at53_at54`. The code is right.
UK uses `N_ROLES`, where `bob=heir:C` is sealed by default
(`fj1_common/mod.rs:333`), so the test's loop fails at bob
(`fj1_kits.rs:567`, measured).

**Where the defect is.** The plan's rows table (plan L7118) and its code
block decide this row: `Up::new(OH)` with `Paths::Convention`, and one kit,
`alice`. TRACE L6378 says "its kits' notes hold … AT53". That is true for
Up's single kit and false for UK. The committed RED test is neither the
plan's code nor consistent with TRACE.

**Options.**
- Option 1 makes the test contradict TRACE's literal text ("its kits" hold
  AT53).
- Option 3 contradicts the spec.
- **Option 2** matches the plan, TRACE and the spec.

**Instruction (option 2).**
1. In `crates/mr-cli/tests/fj1_common/mod.rs`, add the plan's `kit_notes(stdout:
   &str, name: &str) -> Vec<String>` verbatim (the plan's "`fj1_common`
   helpers" block). The plan said the lead would add it, and it is absent.
2. In `crates/mr-cli/tests/fj1_kits.rs`, replace the body of
   `fj1_kit_upgrade_room_lines` with the plan's code, changed only in three
   ways:
   - `at53("testnet")` becomes `at53(net(), false)`. `at1` and `AT54` are the
     file's existing imports.
   - Write the m13b items fully qualified: `crate::m13b_common::{Up, OH,
     Paths, minted_card}`, plus `std::collections::BTreeMap`.
   - Keep `crate::m11_common::code` and `out`.
3. Leave `uk()` alone (`fj1_read.rs:1675`, `fj1_add.rs:481` and
   `fj1_kits.rs:591` use it).
4. If `code(&o, 0)` fails, or the AT1 line is not found, STOP. The plan says
   it ran this code against a stand-in, not against the real build.

## Q2: does Carol's AP kit get the check line?

**The spec says yes.**
- §5c L17147-17150: "the kit of each co-signer and open heir whose seed fills
  a seat ends its own-seat notes with the check line".
- §5d L21720-21723 prints the record part "where today's rule prints them
  and nowhere else: a holder's own seat that no shape of the addendum uses
  needs no confirmation". That clause presumes the line is printed for such
  a holder.
- TRACE L6372 requires that Carol's AP notes "each hold exactly one line" and
  runs that line with `--seeds "<F words>"`. It also says "F fills AP's @2 by
  letter".
- Plan K.4 adds the leg "Carol's AP kit notes hold `kits::NOFP_LETTER_NOTE`".
  That leg is reachable only through the same gate.

**Where the defect is: the code.** The stop file names the wrong cause; `--seeds`
is not it. The check-line block is gated on `holds_seed`
(`kits.rs:2765, 2807`), which is true when the kit's ms1 list has a
`Ms1Plate::Seed`. Step A's later-card rule (`kits.rs:1952-1957`, spec
L21815-21817 "a sheet lists only the plates of the new card's new seats")
drops every kept seed's ms1 plate from that list. `main_letters` is the
letters of `changed` only (`chainrun.rs:1325`).

So on every later card without the Fingerprints TLV, each co-signer or open
heir whose seed the card keeps loses three things: `NOFP_LETTER_NOTE`, the
own-seat lines and the check line. The spec still gives them those lines
(L21862: "Where the kit's role lists a seed whose ms1 plate the main list
does not give (a seed the new card keeps …)").

**Options ruled out.**
- Option 1 ships a kit that omits a check line the spec requires.
- Option 2 does not fix the bug: F is not a new seat on AP, so it is not in
  `main_letters`, and Carol's ms1 list stays empty even with `--seeds`. It
  also moves every fixture built on A.

**Instruction (option 3, narrowed so first cards are byte-identical).** In
`crates/mr-codec/src/kits.rs`, `fn kit_notes`:

(a) Directly above the line `if !card.fingerprints && holds_seed &&
matches!(r.role, Role::Cosigner | Role::Heir) {` (`:2807`), add:
```rust
    // Spec §5c ("each co-signer and open heir whose seed fills a seat"),
    // §5d *Kit sheets of a later card*: a later card's main ms1 list leaves
    // out a kept seed's plate, but the role still holds that seed.
    let seeded = holds_seed || (card.later.is_some() && !closed && !filled.is_empty());
```
Then replace `holds_seed` with `seeded` in that `if` only. Leave the
`if holds_seed {` passphrase block (`:2779`) and `:3016` unchanged. Plan K.4
says Carol's AP kit holds no `PASSPHRASE_TEST_NOTE`.

On a first card `card.later` is `None`, so the change has no effect there and
no golden snapshot moves. On a later card:
- A closed (sealed or executor-mode) heir gets nothing new. The spec's check
  line is for co-signers and open heirs only.
- A role whose seed fills no seat of the new card (a replaced seat on a
  successor) gets nothing. Without that exclusion, `NOFP_LETTER_NOTE` would
  tell that holder that "fills no seat of this card" means the card may be
  wrong.

(b) In the `for &i in &own` loop (the "your own seat is confirmed only by
your device record" lines), skip `i` when `card.unused.contains(&i)`. That
set is empty except on an addendum (`kits.rs:805-808`). The reason is spec
L21722: an unused parent seat "needs no confirmation". Do not filter `own`
itself: `!own.is_empty()` still gates the check line, and Carol's only own
seat is unused.

(c) In the test `fj1_kit_addendum_check_line_names_parent`, after the `for kit
in ["carol", "dan"]` loop, add plan K.4's leg:
```rust
    let carol_ap = ap.notes("carol");
    assert!(carol_ap.iter().any(|l| l == mr_codec::kits::NOFP_LETTER_NOTE));
    assert!(!carol_ap.iter().any(|l| l == mr_codec::kits::PASSPHRASE_TEST_NOTE));
    assert!(!carol_ap.iter().any(|l| l.starts_with("your own seat is confirmed only by your device record")));
```

(d) Run every `fj1_` row and the full codec kit suite.
- If any row that passed at `8401d7c5` now fails, STOP.
- If this row fails at a later TRACE leg (Carol's filled-in run), STOP and
  quote the output.
- Re-run P.6's `fold-j1-repin-check.py`. It must print OK with no snapshot
  change.

**Why it needs a ruling.** K.3 says "unchanged condition", so the plan never
decided this condition. The spec decides the behaviour; (a) and (b) are the
narrowest code that meets it.

**If left unfixed: Important.** The kit silently omits a check line the spec
requires (and `NOFP_LETTER_NOTE`) for every kept seed on every later card
without the Fingerprints TLV. Nothing refuses, so the likelihood test's
condition (1) fails.

## Q3: must the AT53 refusal quote the changed value?

**No.** The spec's refusal text names the value by position. §7
`--seat-check` (L6549): "seat @<i>: this run's keys give sc:<x>, not
`--seat-check` value <p>: …". The code matches it (`seating.rs:2069`). The
plan's table (L7119) and K-C3 decide the test: "her first value … given
first …, so the refusal names position 1: stderr holds "not `--seat-check`
value 1"". TRACE's "naming that value" means naming it by position.

Option 2 would change printed text away from the spec. **Option 1** is a
test fix, so FYI.

**Instruction.** In `fj1_kit_at53_runs` (`fj1_kits.rs:~186-205`), replace the
`for (i, v) in carol.iter().enumerate()` loop with the single case i = 0:
1. Set `bad` from `carol[0]` as now (`'0'`→`'1'`, otherwise →`'0'`).
2. Set `changed[0] = bad`, with the order otherwise unchanged.
3. Make the same `at53_run` call.
4. Assert `exit(&o, 1); holds(&err(&o), "not `--seat-check` value 1");`.

Keep the `lacks(&err(&o), "names no card given")` line above it.

## Q4: AT5 copies in co-signer kits

**The code is right.** The spec says (L21733): "Each co-signer's kit notes of
an addendum or a successor carry AT5's lines for the seats its seeds fill".
Plan K.2 item 3 and the passing row `fj1_kit_cosigner_at5` say the same.

**The three tests are too loose.** `lines_with` (`fj1_common/mod.rs:1434`)
collects every line that contains the needle. Measured:
- `fj1_add_at5_text` (`fj1_add.rs:820`) gets Dan's indented copy first.
- `fj1_add_at5_hot_shape_runs` (`:960`) gets 3 lines where it wants 2.
- `fj1_succ_at4_at5` (`fj1_succ.rs:1235`) gets the seat @2 (H) copy first.

TRACE's "A's run: exactly two AT5 lines" means `create`'s own printed lines.
The plan's wording for the AT5 row is "the stdout lines … that start "to
sign for shape "".

Option 1 changes 36 call sites that rely on `contains`. Option 3 contradicts
the spec. **Option 2** is a test fix, so FYI.

**Instruction.** In `crates/mr-cli/tests/fj1_common/mod.rs`, directly after
`lines_with`, add:
```rust
/// The stdout lines of `made` that start with `prefix` (unindented: `create`'s
/// own lines, not a kit note's copy).
pub fn lines_starting(made: &Made, prefix: &str) -> Vec<String> {
    made.lines().into_iter().filter(|l| l.starts_with(prefix)).collect()
}
```
Replace `lines_with` with `lines_starting` at exactly these call sites, with
the needle unchanged:
- `fj1_add.rs:821, 858, 959, 967, 971`
- `fj1_succ.rs:1235`

Change no other call site. All three rows must pass; if one does not, STOP.

## "Applied without asking": verdicts

- `chain: None` in `create.rs` `remint_inputs`: **mechanical**. K.5 item 1
  says `None` on a first card and on `upgrade`.
- `remint_chain`'s `replace` read from `a.replace`: **mechanical**. It uses
  the same `typed_j` parse and gives the same set that step S validated
  before its `i < m` filter (`chainrun.rs:825-837` against `:208-213`).
  That is "the `--replace` seats step S parsed" (K.5 item 2). A dropped seat
  that was named in the note reproduces the original accepted command, so
  the re-mint gives the same card.
- K1/K2 re-anchor: **mechanical**. It was ruled at STOP 7 option 1, and
  `ddcd465f` touches only the plan.

## Minors and nits (one line each; not fixed here)

- M (Q1): the test row deviates from the plan's code; it blocks the gate.
- M (Q3): the test asserts something no text decided; it blocks the gate.
- M (Q4): the collector is too loose; it blocks the gate.
- M: on a later card without the Fingerprints TLV, a sealed heir's kit loses
  `NOFP_LETTER_NOTE`, which its first-card kit has. No spec text decides
  this; file it for the spec.
- M: `fj1_kits.rs` builds its expected texts by calling `mr_codec::chain_text`.
  The plan's rows section says "never a call into `mr_codec::chain_text`",
  so a codec text drift would pass these rows.
- N: the stop file attributes Q2 to "AP's command has no `--seeds`". The cause
  is the later-card main-list filter (`kits.rs:1952-1957`), so option 2 would
  not have fixed it.

0 / 1 / 5 / 1
