# REVIEW-mr1-r135 — the PR 31 and PR 32 build readings fold

## Scope

- **The fold.** I read commit 53f1b359
  (`git diff 1f53d2e2..53f1b359 -- design/SPEC_refugium_mr1.md`), the
  status entry "The PR 31 and PR 32 build readings, reviewed at r135
  and on" (L3650-3714) and every body hunk it adds.
- **Sources.** I compared each quoted text against:
  - the build's FOLLOWUPS entries `mr-spec-pr31-build-defaults` (1) to
    (12) and `mr-spec-pr32-build-defaults` (1) to (9)
    (`git show origin/claude/project-thread-o0042a:design/FOLLOWUPS.md`);
  - the PR 31 build reviews `whole-diff-mr-PR31.md` (M-3, M-4, N-2,
    N-1, N-5) and `whole-diff-mr-PR31-minors-r1.md` (nit 1);
  - the build source on that branch: `crates/mr-codec/src/kits.rs`
    (`kit_notes`, `bag_label`, the hot-child warning), `seatkey.rs`
    (`parse_one`, `convention_last`, `check`), `guard.rs` (the closing
    checklist, `passphrase_seed_lines`), `error.rs` (the `SeatLine*`
    texts), `crates/mr-cli/src/verify.rs` (`run_seat_lines`,
    `read_capped`), `create.rs` (the md1-copy lines), `create/kitrun.rs`
    (the kit listing) and `create/seedrun.rs` (`nofp_consequences`).
- **Consistency.** I checked the new texts against §1a's kit rules,
  §3's digest and set-id rules, §5c *Heir card modes*, §6 "Unengraved
  sets", §6 "How far `create` checks" and its reorder hand-out text,
  §7's kit listing, *Placement*, kit notes and `verify --seat-lines`,
  and §7a's uses of the recorded digest.
- **M-3.** I walked the skip rule through seat maps, seat = letter, the
  hot line's two letters, bundle and `held` entries, shared letters, a
  wrong typed letter, a mistyped seed and a truncated set of lines.
- **Line lengths.** No line the fold adds is over 78 characters. No
  model ID appears.
- **Line numbers** are those of the spec at 53f1b359.

## Verdict notes

- **Quotes match the build.** Every quoted print agrees, byte for byte
  where I could check, with the FOLLOWUPS entry and the source:
  - the bag label with DIGEST filled in and `n_of(…, "mk1 plate")`;
  - the kit listing's bag, label, sheet and "card: none (…)" lines,
    between the mk1 line and "  notes:";
  - the checklist's sealing clause and digest parenthesis, each gated
    on a sealed heir;
  - the passphrase step's three holder cases and the joining words
    ("; for a holder whose card is sealed or with an executor, the
    holder compares …");
  - the `--no-fingerprints` heir clause, once per closed heir in
    `--role` order;
  - both `upgrade` md1-copy lines;
  - every `verify --seat-lines` refusal: the file cap, the malformed
    line, no `--seeds`, the fingerprint, network and unused-seed
    failures;
  - the `--check-all-epochs` help.
- **The status entry's claim about the parser holds.**
  `seatkey::convention_last` matches only `[pr, _, last]` all hardened
  with `pr == layout::PROVISIONAL_PR`, and `layout.rs:231` sets
  `PROVISIONAL_PR = 499`. So Build impact (4) is a real change.
- **The status entry and the body agree.** PR 31 (1)-(10) and (12),
  (11) left; PR 32 (1)-(8), (9) left; M-3, M-4 and N-2 each appear in
  the body, the status entry and Build impact (1)-(3) in the same
  words. The gloss claim is right: 4f602c4f put the 20.5 to 21.4 years
  erratum in the purpose-number entry (L3626-3628 at that commit).
  §7 *Placement*'s "(above)" for the cannot-restore lines points at
  L11320-11321, which is above.
- **N-2 is clean.** The only two "without opening the bag" texts are
  the hot-child warning (L7126-7129, now with the executor-mode form)
  and the checklist clause (L10018, gated on a sealed heir).
- **M-3 hides no seat error that the lines would catch.** The per-line
  checks run first, and each needs an agreeing seed:
  - a wrong typed letter leaves its line with no seed of that letter;
  - a mistyped seat seed fails its line;
  - a bundle-only seed that by chance has a line's letter fails that
    line.

  The skip can hide only a seat whose line is missing (M-1). The kept
  failure fires on a legitimate seed (M-2).
- **M-4 is consistent but costs a check.** §1a (L3758-3761, L3801)
  makes the executor-mode heir's kit the only kit with no card, so
  §6's "every kit that holds a card" names the same set of kits as
  §3's exception. But the line it drops is the heir's only check of
  the card the executor later hands over (I-1).

## Critical

None.

## Important

### I-1. M-4 drops the only record that lets an executor-mode heir check the executor's card

- **Where:**
  - §3 (L5281-5287): the executor-mode heir's kit "prints the set id
    line alone".
  - Build impact (2) (L3706).
  - §6 (L10062-10063).
- **Why:**
  - The executor-mode heir's recovery starts from another kit's card.
    §5c's note says so (L7131-7135: "only with that kit, or with the
    card of another kit").
  - §3 says that the set id does not prove the horizon or the
    own-wallet marks and that `verify --digest` does (L5296-5300).
  - §7a relies on the kit's recorded digest:
    - L13772-13775: "the kit's recorded card digest (§3) confirms it";
    - L13792-13795: a scan that finds nothing may come from a card
      "whose horizon field is longer than this one's (§3: 'if this
      kit's recorded card digest differs from this card's, this is not
      the engraving the owner last recorded')".
  - With the line gone, this heir cannot tell the executor's current
    card from an older card of the same set id with another horizon.
    The executor may be a lawyer who holds several cards. The default
    scan can then miss funds, and nothing tells the heir.
  - The PR 31 review that M-4 rules on proposed rewording the line,
    not dropping it ("…: the card with this digest is with executor
    <helper>").
  - The digest is a checksum and reveals nothing (§3, L5288-5290). The
    sealed heir's bag label already prints it outside the bag.
- **Fix:**
  - In §3, replace "and so prints the set id line alone" with: "and so
    prints, after the set id line, 'card digest <d>: the card with this
    digest is with executor <helper>; when you have it, run `mr verify
    MR1_CARD --network <net> --digest DIGEST` on it first' (*default*,
    the PR 31 build's review M-4: the every-kit words would send that
    heir looking for a card the kit is not meant to hold)".
  - Restore §6's "in every kit" (drop the L10062-10063 parenthesis).
  - Rewrite Build impact (2) and the status entry's M-4 clause to the
    reworded line.
  - This also settles M-3 and N-2 below.

## Minor

### M-1. M-3's skip passes a run whose lines are incomplete, and the note does not say so

- **Where:**
  - §7 `verify` (L12477-12482).
  - Build impact (1) (L3702-3705).
  - Status entry (L3679-3683).
- **Why:**
  - A kit's notes print one seat-key line per seat its seeds fill
    (L7150-7155). Take an heir with seat seeds I and J who pastes the
    notes with the J line cut off, or gives lines copied from an
    earlier kit.
  - Before the fold, that run failed "seed 2 agrees with no seat-key
    line". After it, the run passes with "seed 2 (letter J) fills no
    seat in these lines: not checked here". Seat J is then never
    checked, and the run ends "verify: passed" (`verify.rs`
    `run_seat_lines`).
  - The tool cannot tell this case from a bundle-only seed: the lines
    carry no role and no bundle list.
  - The body's reason, "such a seed is right", overclaims. The skip
    also covers a stray or wrong seed, and the seed of a missing line.
  - The spec names neither the note's stream nor what the run ends
    with.
- **Fix:** keep the skip, word the note for both cases, and qualify
  the pass. At L12479-12482 write: "… and is skipped, with 'seed <n>
  (letter <L>) fills no seat in these lines and is not checked: if it
  is one of your kit's seat seeds, a seat-key line is missing from what
  you gave' on stdout before the closing line, which then reads
  'verify: passed for the seeds these lines name' (*default*, the PR 31
  build's review M-3: a seed the kit holds for its bundle list only, or
  a hot child on a card with no hot seat, fills no line, and failing it
  would tell the heir their kit is wrong)". Mirror the note text in
  Build impact (1).

### M-2. The kept failure still fires on a legitimate seed that shares a line's letter

- **Where:**
  - L12477: "That last failure is for a seed of a letter some line
    has".
  - Build impact (1): "fails `SeatLineSeedUnused` only for a seed of a
    line's letter".
- **Why:**
  - §3 expects an heir to hold extra seeds that share a used letter:
    "`export` derives `held` accounts from every seed it is given …
    even when two seeds share a used letter" (L4553-4555). A
    bundle-only seed also has its letter by chance, 1 in 16, and the
    letters-distinct rule is printed advice, not a refusal (L4550-4552).
  - An heir whose bundle-only seed has the seat seed's letter therefore
    still fails "seed <n> agrees with no seat-key line: a wrong seed or
    passphrase, or another kit's seed". That is the harm M-3 set out
    to remove.
  - Keeping the failure for such a seed catches no seat error that the
    per-line checks miss. Every line has already needed its own
    agreeing seed, so an unused seed of a used letter is surplus,
    exactly like one of an unused letter.
- **Fix:** pick one of:
  - (a) Skip every seed that agrees with no line, with M-1's note. This
    is the uniform rule, and the note covers the missing-line case.
    Build impact (1) then reads "never fails `SeatLineSeedUnused`; …".
  - (b) Keep the narrow rule, but say in the body that a bundle-only or
    `held` seed sharing a seat's letter still fails here, and that the
    heir leaves it out of `--seeds`. Make the checklist's seat-line
    step (L10015-10017) say "give only the seeds that fill your kit's
    seat-key lines".

  (a) is the safer wording. It never hides a seat error the lines
  catch, and it never fails a right kit.

### M-3. The §6 digest narrowing is not in the printed checklist or in Build impact

- **Where:** L10062-10063: "record the set id and the card digest (§3)
  in every kit (the digest in every kit that holds a card, so not an
  executor-mode heir's, §3)".
- **Why:**
  - The build prints "record the set id <id> and the card digest <d> in
    every kit, with the horizon and own-wallet marks printed beside
    them, …" (`guard.rs`, the closing checklist).
  - Build impact (2) changes only the kit notes, and (5) says every
    other folded text is the build's. So the spec's step now differs
    from the print, and the creator is still told to record the digest
    in the executor-mode heir's kit that the notes no longer give it.
- **Fix:**
  - If I-1 is taken, drop the parenthesis.
  - Otherwise, add to Build impact (2): "and the closing checklist's
    record line reads '… the card digest <d> in every kit that holds a
    card, …' when the run has an executor-mode heir". Also make the
    parenthesis a quoted print.

### M-4. Two rules for the kit note's lock-up suffix remain in the body

- **Where:** §7 kit notes (L11556-11558, then L11563-11566).
- **Why:**
  - The body keeps the old condition "(on a lock-up row created without
    `--lockup-no-window`, '…, or refuse for a short lock-up window; …')"
    and then reads it as "on a lock-up row whose window `create`
    passed".
  - The status entry (L3693-3696) says the two differ for a row given
    `--lockup-no-window` with no need. That case can happen: an unneeded
    consent warns and is not refused.
  - For that row the first rule gives no suffix and the second gives
    one. A reader sees two rules for one case.
- **Fix:** at L11556-11557, replace "on a lock-up row created without
  `--lockup-no-window`" with "on a lock-up row whose window `create`
  passed, `--lockup-no-window` given or not". Shorten the read-as
  clause to the cases it adds (a row whose window `create` refused has
  none).

## Nits

### N-1. The seat-line refusal writes `m/Pr'/…`, which `verify --seat-lines` cannot know, and is circular

- **Where:** L12444-12446: "a line whose origin path is the
  convention's `m/Pr'/coin'/(32·r + i)'` and whose last index mod 32 is
  not its seat".
- **Why:**
  - Pr is "the card's purpose number" (L4710), and this form reads no
    card. Under the freeze it is the version's 270028, which Build
    impact (4) states.
  - A path that is "the convention's … (32·r + i)'" has last mod 32 = i
    by definition, so the condition reads as never true.
- **Fix:** "a line whose origin path has the convention's shape,
  `m/270028'/<coin>'/<k>'` all hardened (§3), and whose k mod 32 is not
  its seat".

### N-2. "after the set-id and digest lines" no longer fits every kit

- **Where:** L11578.
- **Fix:** if I-1 is not taken, write "after the set-id line and, where
  printed, the digest line".

### N-3. "the build's at `c142bff` and its PR 31 minors fold" misplaces the minors fold

- **Where:** L3712-3713.
- **Why:** the PR 31 minors fold is f49c1b6, which is not an ancestor
  of c142bff. "its" reads as part of that commit.
- **Fix:** "the build's at `c142bff` (PR 32) and `f49c1b6` (the PR 31
  minors fold), both on the build branch".

### N-4. Two `--seat-lines` file texts are not quoted, though the status entry says the failure texts are

- **Where:**
  - Status entry (10) (L3667-3669): "file reading and its failure
    texts".
  - §7 (L12434-12438).
- **Why:**
  - `read_capped` also prints "`--seat-lines`: cannot read the file:
    <reason>" and "… stream did not contain valid UTF-8". Neither is
    quoted.
  - The build checks "reads no card" and "checks seeds" before it reads
    the file. The body lists them after.
- **Fix:** quote both texts after the 1 MiB refusal, and add "a card
  or no `--seeds` is refused before the lines are read".

### N-5. "a line's letter" is ambiguous for the hot line

- **Where:** L12477 and Build impact (1).
- **Why:** the hot line names two letters, "of seed <P>, letter <C>"
  (L7157-7158). The build compares a seed against <C> only.
- **Fix:** "a letter some line's seat is filled by (the hot line's <C>,
  not its <P>)".

### N-6. The marked-row sentence is hard to parse

- **Where:** L9638-9640: "A marked row's hand-out is unchanged: it
  warns, with 'deposit before' when the order holds at the tip, the
  at-tip line being the unmarked row's under the flag".
- **Fix:** "A marked row's hand-out is unchanged: it warns, with
  'deposit before' when the order holds at the tip, and prints no
  at-tip line, which only an unmarked row under `--reorder-slot`
  prints".

Counts (new findings): C / I / M / N = 0 / 1 / 4 / 6
