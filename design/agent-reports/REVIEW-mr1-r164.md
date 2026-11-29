# REVIEW-mr1-r164: re-review of the journeys round 5 fold (§4, §5c, §6, §7, §7a)

Adversarial re-review of the uncommitted `git diff` of
`design/SPEC_refugium_mr1.md` (status entry "Journeys round 5 spec
items, §4, §5c, §6, §7, §7a"), after the fold of
`REVIEW-mr1-r163.md` (0 / 1 / 6 / 6). Sources: `FIXLIST-r5.md`,
`design/agent-reports/RECON-mr1-journeys-r5.md`, build `fde4412`
(`export.rs`, `handout.rs`, `member.rs`, `address.rs`). Read-only.

**C / I / M / N: 0 / 1 / 4 / 4**

Line numbers are from the working-tree spec.

---

## r163 findings: fold check

- **I-1** (which md1 is kept): fixed. Rule (a), the printed md1, now
  appears in the §6 prose, the general `upgrade` print and its differs
  line, both per-heir prints, the sealed-bag listing, the new "  md1:"
  kit line, the `upgrade` re-mint note, §5c's bag and Moves text, and
  §7a. It is recorded in Build impact (3). Two residual
  inconsistencies are M-1 and M-2 below.
- **M-1** (pass-line precedence): fixed (L13336-13343). A keyless pair
  always gets the keyless line. A keyed/keyless pair, or two keyed
  cards of different presence, gets the "across forms" line. Two keyed
  cards of the same presence compare ids. All cases are covered and
  none overlap.
- **M-2** (seat naming): fixed by restating the build's order
  (L13320-13323), "the first found in the check's order (every seat's
  xpubs and fingerprints first, then the origin paths)". This matches
  `against_mixed`.
- **M-3** (marking, listing, executor's two copies): fixed. The marking
  is printed with <id> filled in, in the general line and the re-mint
  note. Every kit's listing names the md1. The executor keeps one md1.
  The prose and print disagree on when the heir's copy is retired
  (M-1 below).
- **M-4** (moves and re-mints): fixed in §5c (L7858-7886) and in §7a
  step (4) (L14911-14913). §4's order of a move is unchanged (N-1).
- **M-5** (export lines): partly fixed. The HEIGHT/TIME gloss, the
  `EXECUTOR_KIT_PLATES` placeholder and the R5-1 dependency are in
  place. **The passphrase clause added for sealed kits is wrong** (I-1
  below). r163's own suggested fix ("give its device record in
  `--keys`") had the same error.
- **M-6** (compromised line): fixed. `<h>`/`<t>` are filled with the
  run's tip, the cheap-wallet-only form drops "first", and
  HOT_CHILD_WORDS has its BIP 85 gloss. Every verb that prints the
  line knows its tip: only `create` and `upgrade` print it, and both
  require `--height H --time T` (L11716-11717, L12798). `address
  --compromised` refuses and prints no scan line (`address.rs:101`).
  `member` is in M-3 below.
- **N-1**: fixed (L6129-6132). **N-2**: fixed. **N-3**: fixed (wording,
  `seatkey.rs`). **N-4**: settled. The new sites are quoted, and the
  §6 open-heir and passphrase lines keep the bare form, which the
  status entry records. **N-5**: fixed (the bag label names the md1).
  **N-6**: recorded as unchecked in status (7), but not added to
  FOLLOWUPS. That is acceptable.

---

## Important

### I-1. The sealed bag label's passphrase clause sends the heir to a route `export` refuses (§5c bag label L7741-7745; status (6) L4033-4036)

**Problem.** The bag label now ends: "(a seed with a passphrase,
which `mr` does not take: leave it out of `--seeds` and give its seats'
device records in `--keys` beside the plates)". The status entry
repeats this ("at a sealed kit give its seats' device records in
`--keys`") and cites §6 "Unengraved sets", but that route belongs to
`verify`, not `export`.

`export` does not take device records:

- §7 `export` (L14632): "`export` takes mk1 plates, never records".
- The build agrees: `fde4412:export.rs:1995-1996`, "`export` takes no
  record". The missing-seat text there offers only "its mk1 plate with
  `--keys`, or seed {l} with `--seeds`".

A sealed heir's bag holds mk1 plates only "for every other seat"
(L7724, the one rule at L7451). By that rule the heir's own seats
have no plate, and §5c gives the reason: an own-seat plate beside the
seed would allow an offline passphrase test.

So a passphrase holder who follows the label fails twice. The record
in `--keys` is not read as a key, and the seat it was meant to fill
stays empty. `export` then refuses with "nothing to export for card
<c>: … seat @<i> … is missing". The heir is reading this label years
later, in the middle of a recovery.

The executor-mode clauses are correct, because the executor's kit
holds a plate for every seat, the heir's own included.

**Fix.** Choose one:

- **(a)** Print the limit honestly: "(a seed with a passphrase, which
  `mr` does not take: `mr export` cannot fill its seats yet, so leave
  it out and use §7a's route for those seats …)". Open a FOLLOWUP for
  `export` passphrase or record support.
- **(b)** Make `export` take a device record as a seat's key, as
  `verify` does. This changes L14632 and `export.rs`, and Build impact
  (6) must say so.

In both cases, fix status (6) and its rationale ("`export`, like
`verify`, takes no passphrase, §6 'Unengraved sets'" implies `verify`'s
record route carries over, and it does not).

---

## Minor

### M-1. The executor-mode per-heir print retires the heir's md1 copy unconditionally, but the §6 prose retires it only in two cases (§6 L10734-10739 vs L10748-10753; status (3))

**Problem.**

- The prose says the heir's copy is retired "when it differs from the
  printed one or when the executor's kit already keeps one".
- The executor-mode print says "… the (0, 0) md1 card printed above,
  kept once in executor <helper>'s kit …, is the re-mint input, so
  retire that copy".
- Status (3) follows the print ("name the executor's one md1
  (retiring the heir's copy)").

Take an executor (a helper role) whose kit has no md1 yet, with a
printed md1 that matches the heir's copy byte for byte. The prose
moves that copy into the executor's kit. The print has it destroyed,
and a new one engraved.

**Fix.** Pick one reading. Either make the print conditional ("…
retire that copy, or put it in executor <helper>'s kit when that kit
has none and it matches the print"), or simplify the prose to "the
heir's copy is retired".

### M-2. "Engrave it from this print" in every kit, and "never an old md1 that differs", go further than §6's rule and the re-mint facts (§7 Kits listing L12646, L12658; re-mint note L12425-12426; §6 L10718-10723)

**Problem.**

- §6 says a kit engraves the printed md1 only "where it differs from
  the old engraving". The bag-listing tail and the new "  md1:" line
  say "(engrave it from this print)" on every `upgrade` run, including
  when the printed md1 matches the user's card byte for byte, so a
  matching copy could have stayed.
- One "differs" cause is serialization only. "P differs from the input
  bits" covers cases such as a non-minimal varint (L12894-12897), and
  in those cases `upgrade` re-serializes P from the decoded payload. An
  old md1 that differs only in its bits therefore re-mints the same
  card, which goes against the re-mint note's "never an old md1 that
  differs from it". It also makes the "differs" print order a
  re-engraving of every kit's md1 for no gain.
- The same holds, given the same plates or seeds, when fingerprints
  were added. There the printed md1 does have a real advantage: it
  declares the fingerprints itself, so a record-keyed seat no longer
  needs the seed from another kit at re-mint. The rule is defensible
  in that case.

The rule asks for nothing impossible, but its stated reason ("an
`upgrade` card is re-minted from that md1 alone") is not the deciding
fact for a serialization-only difference.

**Fix.**

- Make the kit-listing tails conditional, "(engrave it from this
  print where it differs from your md1 card)", or drop the parenthesis
  and leave it to the general line.
- Either limit the "engrave and retire" order to added fingerprints,
  and let a serialization-only difference keep the old copy, or keep
  the stricter rule and record in §6 that it is chosen for uniformity,
  not because the old md1 fails.
- Soften "never an old md1 that differs from it" to match.

### M-3. Build impact (9) changes the scan command shared with `member --for-spend --compromised`, whose line the spec never describes (Build impact (9); `fde4412:handout.rs:727-749`, `member.rs:554-559`)

**Problem.** `cheap_hot_wallet_scan_command` is used in two places:

- `create/sibling.rs:1176`, the compromised line;
- `handout::cheap_hot_wallet_line`, which `member` prints under
  `--compromised` (`member.rs:558`). FIXLIST R5-6 lists `member.rs:559`.

Build impact (9) says to replace "`handout.rs`'s scan command with the
`--child` form, the tip filled in", which would change `member`'s line
as well. The spec does not quote that `member` line anywhere: §7
`member` (L13738-13743) gives only §7a's destination rule, and §7a
step (2) (L15172-15173) gives no command. So the build's `member` text
would change with no spec text to check it against.

`member` does take `--height H --time T` (L13450), so the tip is known
there and filling it in would work.

**Fix.** In Build impact (9), say whether `member`'s cheap-hot-wallet
line takes the same `--child` form with its own tip. Quote that line
in §7 `member` or §7a step (2) (or add a FOLLOWUP), so that the spec
covers it.

### M-4. The sealed and executor passphrase clauses do not cover an heir whose every seed has a passphrase (§5c L7741-7745, L7783-7786, L7798-7800)

**Problem.** "leave it out of `--seeds`" leaves `--seeds ""`, or no
`--seeds` at all, when every seed the heir holds has a passphrase. The
printed command then has an empty quoted value. At an executor's kit
the right command is `mr export MR1_CARD --network <net> --keys
EXECUTOR_KIT_PLATES --height HEIGHT --time TIME` with no `--seeds`. It
finds the funds but gives no spend lines, and the clause does not say
so.

This becomes moot for sealed kits under I-1 (a).

**Fix.** Add "(drop `--seeds` when every seed has one: the plates
still find the funds, and you spend with your signer)".

---

## Nits

### N-1. §4's order of a move and `create`'s printed order do not mention the md1

§4 step (4) (L6194-6204) and the printed order of a move (L12039-12043)
still list "the old card and its plates". §5c and §7a now cover the md1
of an `upgrade` card. A pointer in §4 step (4) would close r163 M-4's
"§4/§7a" ask: "(an `upgrade` card with its (0, 0) md1, §5c)". `mr`
cannot tell whether a `--sibling` came from `upgrade`, so the printed
order can stay as it is.

### N-2. The "across forms" pass line still omits origin paths

That pair compares origin paths too (L13310-13312), but its pass text
(L13332-13335) names only xpubs and fingerprints. The new keyless line
names paths. Consider "…, else its fingerprint, and its origin path".

### N-3. Build impact (9) leaves out the tests that pin the old compromised text

The build's tests assert the single "deadline: its hot path's opening,
or now …" form and the `SEED_<L>`/`HEIGHT`/`TIME` scan command. Name
them, as items (2) and (8) do for their tests.

### N-4. Heading says §4, but status (1) is the only §4 item

It is accurate, since the N-1 wording is in §4 L6129. Optional: add
"(§4 wording only)" to make the scope clear.

---

## Checked and found sound

- **`EXECUTOR_KIT_PLATES`**:
  - It is defined once in §7 "Input and output" (L11522-11524) as a
    bare kit-plate placeholder.
  - It is used only in §5c's executor-mode heir note and the
    executor's line, each glossed.
  - It fits the kit's contents. A helper's kit holds an mk1 plate for
    every seat, the hot seat included, since a helper lists no parent
    seed (L7451-7455). Those plates fill every seat for `export`, with
    or without the heir's seeds.
  - The R5-1 dependency (seeds kept beside plate-filled seats) is in
    Build impact (6).
- **Compromised line**:
  - The three forms match §7a's cases.
  - `--next 0:<entry>` is an entry target, so `export`'s "emits no
    member" refusal does not apply to it (L14668-14669), even though
    the child words fill at most one seat.
  - `--child 1=` with the words as the only seed is valid.
  - "first" now appears only on the hot-seat form.
  - The tip is known wherever the line prints (`create`, `upgrade`).
  - The §7 `create` summary (L12052-12063) agrees with §5c.
- **Printed-md1 rule across sites**: §5c sealed (L7725-7729), the
  label, the executor note (no md1 in that kit, as it should be), §5c
  Moves (L7858-7886), §6 prose and prints, the Kits listing, the
  re-mint note and §7a (L14911-14913). Apart from M-1 and M-2, these
  all name the printed md1, its marking and its retirement with an
  old card. It never asks for an md1 that cannot be made: `upgrade`
  always prints it, and the differs line names the cause `upgrade`
  already detects.
- **`verify --against`**:
  - It is complete over keyed/keyless × presence.
  - The keyless id is the template id, so it excludes paths and
    fingerprints, which is consistent with §2.
  - It is not a byte compare, for the reason stated.
- **Status entry**: items (1)-(5) and (7)-(9) match the body. Item (6)
  carries I-1's error. The Build impact items map to the changed
  prints, apart from M-3 and N-3.
