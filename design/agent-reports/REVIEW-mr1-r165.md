# REVIEW-mr1-r165: re-review of the journeys round 5 fold (r164 fold check)

Adversarial re-review of the uncommitted `git diff` of
`design/SPEC_refugium_mr1.md` (status entry "Journeys round 5 spec
items", L3975), after the fold of `REVIEW-mr1-r164.md` (0 / 1 / 4 / 4).
Sources: build `fde4412` (`crates/mr-cli/src/export.rs`, `member.rs`,
`verify.rs`, `create/sibling.rs`, `crates/mr-codec/src/handout.rs`).
Read-only.

**C / I / M / N: 0 / 0 / 4 / 4**

Line numbers are from the working-tree spec.

---

## r164 findings: fold check

- **I-1** (the sealed label's device-record route): fixed. The label
  (L7782-7792) now says that `export` takes mk1 plates, and sends the
  heir to an mk1 plate of each of their own seats from another kit.
  It also states the limit honestly ("without it `export` cannot find
  this set's funds until `mr` takes passphrases"). The rationale names
  §7 `export` and FOLLOWUPS `mr-m11-passphrase-prompt`, and status (6)
  is corrected.
  - The route is sound. By the one rule (L7493), every kit that does
    not list a seed holds an mk1 plate of that seed's seats, so the
    plate exists somewhere unless the creator lists every seed and no
    other role exists. Even then the creator's extra plate exists
    (L7990ff).
  - The examples the label names leave out the most common sources
    (M-1).
- **M-1** (executor print vs prose): fixed (L10823-10830). The print is
  conditional ("retire that copy when it lacks … or when executor
  <helper>'s kit already keeps an md1, else put it into that kit as its
  one md1"), and status (3) matches. The sealed form was not given the
  matching "else" (M-2).
- **M-2** (the md1 rule split): fixed at the general line
  (L10795-10805), the §6 prose (L10776-10794), the Kits listing tails
  (L12722-12743, conditional on added fingerprints), the re-mint note
  (L12503 "never an old md1 that lacks the fingerprints"), and status
  (3). The rule is consistent at §4, §5c, §7 and §7a, apart from M-2
  and N-1/N-4 below.
- **M-3** (`member`'s line): fixed. §7 `member` (L13828-13837) quotes
  the line. It matches `handout::cheap_hot_wallet_line` word for word
  apart from the scan command, which Build impact (9) changes. `member`
  requires `--height H --time T` (synopsis L13535), so the tip is known
  there. See M-4 for the glosses and network, and N-2 for the condition.
- **M-4** (all seeds passphrased): fixed in both executor texts
  (L7835-7838, L7853-7855) and in the sealed label.
  - Checked against the build: `export` with `--keys` alone and no
    `--seeds` is valid. The synopsis's alternation (L14061) and E48
    allow it, and `given_seeds_flag` returns "" for no seeds. A
    helper's kit holds a plate of every seat (L7586), so "the plates
    still find the funds" is true.
  - The body's "you spend them with your signer" is compatible with
    this. Status (6) is not (M-3).
- **N-1** (§4 step (4)): fixed (L6234-6236).
- **N-2**: fixed (L13415-13420), but not carried into Build impact
  (M-4).
- **N-3**: fixed. The tests are named in Build impact (9).
- **N-4**: optional, and not taken. That is acceptable.

---

## Minor

### M-1. The sealed label's plate sources name kits a family set often lacks, and its "cannot find" claim is false on a card that keys the heir's seats (§5c L7786-7792; status (6) L4049-4053)

**Problem.**

- **The examples.** The label says "from another kit of this set that
  holds one, a helper's or a co-signer's, say". In the common family
  set (a creator listing every seed, and heirs), neither kit exists.
  The plates of heir H's seats are then:
  - in every other heir's bag (sealed);
  - in the creator's extra plates (L7990-8003), which the creator
    stores "with the creator's copy of seed <M>'s ms1 plate", outside
    any kit.

  An heir reading the label years later, with no helper or co-signer,
  is told only of kits they do not have, and then that "`export`
  cannot find this set's funds". They would conclude that the funds
  are out of reach when they are not.
- **Keyed seats.** On an upgrade card whose Pubkeys TLV keys the heir's
  seats, `export` needs no plate for those seats (E48, L14070-14073).
  It also needs none on a fully keyed card. "this bag holds no mk1
  plate of your own seats … without it `export` cannot find" is false
  there, and `mr` knows which seats the card keys.
- **A missed route.** The heir's own kit already holds, outside the
  bag, a seat-key line with each own seat's xpub and origin path
  (L7871-7874). That is exactly the key `export` lacks, but `export`
  has no way to take it. Under §1a's exception this line is already
  the accepted offline passphrase test, so taking the xpub from it
  breaks nothing in the sealed-bag model.

**Fix.**

- Name the real sources: "another kit's mk1 plate of that seat (a
  helper's, a co-signer's, another heir's bag, or the creator's extra
  plate of that seat)".
- Print the "holds no mk1 plate … cannot find" tail only for own seats
  the card does not key.
- Optionally open a FOLLOWUP for `export --seat-lines` (or `--keys`
  taking a seat-key line), which would make the sealed heir
  self-sufficient.

### M-2. The sealed per-heir print and §6 prose leave a heir's md1 copy that does not lack the fingerprints neither placed nor retired (§6 L10812-10822, print L10815-10820; status (3) L4014-4016)

**Problem.** The sealed form reads "put the (0, 0) md1 card printed
above into the bag … and retire that copy when it lacks the
fingerprints the printed one declares". The prose matches: "the heir's
copy being retired when it lacks fingerprints …".

When the heir's copy does not lack them, which covers both the
byte-identical case and the bits-only case, nothing says where that
copy goes. The bag gets "the md1 card printed above", a new engraving
by the plain reading, and the heir's copy stays in the creator's
keeping. That copy is neither the bag's md1 nor retired. It goes
against the §6 rule "every other copy is retired".

The executor form was given the missing branch in this fold ("else put
it into that kit as its one md1"). The sealed form was not.

**Fix.** Add the matching branch to the sealed print, the prose and
status (3): "…; when it does not lack them, put that copy into the bag
as its md1".

### M-3. Status (6) says no-`--seeds` `export` gives "no spend lines", but the build and the body say otherwise (status L4047-4048)

**Problem.** Status (6) reads "so the command still finds the funds,
with no spend lines when no seed is given".

- In `fde4412:export.rs:1056-1083`, a spend line is pushed for every
  seating whose seats are all filled (`choice.seats.missing()` is
  empty), whether or not any seed was given. `given_seeds_flag` then
  just omits `--seeds`.
- The body (L7837-7838) says "the plates still find this set's funds,
  and you spend them with your signer", which is consistent with the
  build.

Only the status entry is wrong, but it is the build's change list.

**Fix.** Change status (6) to "…still finds the funds, its spend lines
keyed by the plates alone, signed with the heir's signer".

### M-4. Build impact leaves out two changed prints (status Build impact (1), (9))

**Problem.**

- **(1)** Build impact lists only "the keyless pass line". The "across
  forms" pass line also changed: it gains ", and its origin path"
  (L13416, review r164 N-2). The build's text (`verify.rs:370`) lacks
  that clause, and so do the tests that pin it (`jf2_items.rs:1398`,
  `1434`, which use `contains` on a prefix and would still pass).
- **(9)** Build impact says only that `member` "prints the same
  `--child` command with its own tip". The body (L13834-13835) says its
  "command and glosses [are] those of `create`'s compromised line".
  `handout::cheap_hot_wallet_line` prints no gloss of MR1_CARD or
  HOT_CHILD_WORDS today.
- **(9), network.** The spec's command has `--network <net>`, but the
  build's `cheap_hot_wallet_scan_command` prints the literal `NETWORK`.
  Build impact (9) does not say whether the network is filled in, for
  either verb.

**Fix.**

- Add to (1): "`verify.rs`'s across-forms pass line gains ', and its
  origin path'".
- Add to (9): "`member`'s line gains the MR1_CARD/HOT_CHILD_WORDS
  glosses, and both verbs fill `--network` with the run's network".
- Or, if the glosses are meant only for `create`, reword the body at
  L13834.

---

## Nits

### N-1. The general `upgrade` line reads as a contradiction in the bits-only case (L10795-10805)

The line's head says "keep only the (0, 0) md1 card printed above …",
and its bits-only tail says "… either engraving re-mints the same
card, so keep yours". Consider a head of "keep only one (0, 0) md1
card, the one printed above or (below) yours, …", or making the head
itself conditional.

### N-2. `member`'s cheap-hot-wallet line fires on a card whose child entry names a parent other than the lost device's (L13828)

`create` splits its line by whether the card's child entry names the
lost parent L (§5c L9335-9373). Its third form ("no child entry of L,
or one naming another parent") has no scan line and no "the thief can
drain".

`member` cannot know L, and prints the line "on a card with a child
entry" (`member.rs:558`, `if let Some(hot) = &sc.hot`). On a
cold-seat-compromised card whose child entry is another, unlost child,
it therefore tells the user that the thief can drain that cheap hot
wallet. This is the build's existing behaviour, now written into the
spec.

Consider "a cheap hot wallet whose child was on the lost device", or
record the limit.

### N-3. The sealed label puts the own-seat plate beside the passphrased seed without saying to separate them afterwards (L7786-7790)

The one rule keeps an own-seat plate out of the heir's kit so that the
kit gives no offline passphrase test (L7495-7499). The seat-key line
already gives that test under §1a's exception, so this is not a break
of the model. A short "and return it to its kit afterwards" would keep
the one rule's intent.

### N-4. The re-mint note's first clause still says "the (0, 0) md1 card printed with it" (L12503)

In the bits-only case the kit keeps its old engraving, not the printed
md1. The added "never an old md1 that lacks the fingerprints" implies
this but does not state it. Consider "the (0, 0) md1 card printed with
it (or an engraving that differs from it only in its bits)", matching
§6 L10776.

---

## Checked and found sound

- **The executor no-`--seeds` claim.**
  - `export` runs with `--keys` alone: the synopsis gives `(--keys … |
    --seeds …)`, and §5c L8506/L8559 show seeds and keys combined.
  - The executor's kit (a helper's) holds a plate of every seat,
    including the hot seat, so the plates fill every seat and the funds
    are found.
  - The R5-1 dependency stays recorded in Build impact (6).
- **The md1 rule split.**
  - Fingerprints added means engrave the printed md1 and retire the old
    copies; a bits-only difference means keep the old engraving. This
    agrees across:
    - §6 prose and the general print;
    - the executor print;
    - the Kits listing's two conditional tails;
    - the re-mint note;
    - §5c's bag and *Moves* text;
    - §4 step (4);
    - §7a's move.
  - The exceptions are M-2 (the sealed per-heir branch) and N-1/N-4
    (wording).
  - The "differs" cause rests on §7 `upgrade` L12974-12979, where P is
    a re-serialisation of the decoded payload.
- **The §7 `member` quote.** It matches `mr-codec/src/handout.rs:738-749`
  word for word ("the cheap hot wallet {entry}: the thief can drain it
  at once (see what it holds with `…`); sweep what it holds first, if
  you can race the thief, to (a) or (c) above, and count it as lost
  (§7a step (2))"), with only the command replaced. The line prints
  after `destination_rule()`, which the "(a) or (c) above" relies on.
  It is reached only under `--for-spend --compromised`
  (`member.rs:553-560`).
- **The executor `verify --keys` line** (§6 L10866-10869): `verify`
  takes `--keys` without `--seeds` (synopsis L13263-13264).
- **Status entry.** Items (1)-(5) and (7)-(9) match the body. Item (6)
  carries M-3. The Build impact items map to every changed print,
  except the two that M-4 names. "No wire change" is correct.
