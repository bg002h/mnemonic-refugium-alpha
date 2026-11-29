**⚠** r1: 0C/4I/7M/2N

# Review r1: W-14 stage 3 spec (design/SPEC_w14_stage3_root.md @ 00504711)

Reviewer: independent adversarial review, r1 of at most 3, all lenses, one slice.
Base e329ab29; head 00504711. mr built at e329ab29 in /scratch/cache/rev-w14s3-r1-master
(CARGO_TARGET_DIR /scratch/cache/rev-w14s3-r1-target).
Origin tags: [fold 00504711] = Opus architect texts, script-applied; [author] = Opus implementer, medium.
r1 is the first round: no finding comes from a previous round's fix commit.

## Findings (appended as found)

### I-1 [author] Row `w14s3_gate_restore_line` can never pass `--built` (contradictory checks)

- Location: `design/SPEC_w14_stage3_root.md:540-541` (row `w14s3_gate_restore_line`).
- Failure: line 540 `built-stdout-has: seat @1 letter D: child of this root at index 274132: matches`
  and line 541 (unprefixed, so it also runs with `--built`) `stdout-lacks-part: letter D`. The gate's
  `lacks-part` is "no line holds the text" (`scripts/w14s3-spec-gate.sh:30-31`, `check()`), and the
  line 540 requires holds "letter D". On a correct build both cannot hold, so §11 item 24
  ("`--built` passes on the build") is unmeetable: the implementer must either edit the spec's
  rows or ship a failing gate. Today's mode hides it (line 540 is build-owed there).
- What the row means to pin (4.2 table, "`--letters` given, letter not named", matched: "nothing
  (STOP 2)"): D's words are not printed. No text-only check can say that, because D's per-seat line
  legitimately contains "letter D".
- Fix (RUN, in a scratch worktree at 00504711 against master's mr: default mode 20 run, 4 NOT RUN,
  0 not as expected; a plant `stderr-lacks-part: R1B` is caught, FAIL with B's words named):
  1. `scripts/w14s3-spec-gate.sh`, in `check()`, before `if k == "exit":` insert
     ```
             if k != "exit":
                 v = re.sub(r"\b(R\d[B-P])\b", lambda m: FX.get(m.group(1), m.group(1)), v)
     ```
     and add to the header's item 3: "A check's text may name a child fixture (`R1D`); it is
     replaced by that child's words."
  2. Spec line 541: replace `stdout-lacks-part: letter D` with the two lines
     `today-stdout-lacks-part: letter D` and `stderr-lacks-part: R1D`.

### I-2 [author] Which master mask readers become "root-made" is left to the implementer; the natural reading refuses every root run

- Location: `design/SPEC_w14_stage3_root.md:342` (4.3 item 3, "Every root's 15 children are computed"),
  `:354-358` (item 8's output list), `:803-808` (§11 items 7-8).
- Master reads a root's mask through `RootRun::lists`/`letters`/`children` at many sites
  (`crates/mr-codec/src/app/create/rootrun.rs@e329ab29`): L63, L71 (`kit_root`), L209 (T5/AT25
  `made_by`), L514, L612, L621, L633 (`join_seed_set`), L694, L767, L841 (the one-root line),
  L890 (the hot child's plate), L953 (T8); `create.rs@e329ab29` L2172 (AT80's deferred check),
  L2185 (has-no-key tail), L4485 (heir check lines via `kit_root`). §11 item 8 names four of them
  (`seat_children`, `root_made`, `signer_check`, `prints_words`) plus "the kit readers"; 4.3 item 8
  lists outputs, not sites. Not named anywhere: `join_seed_set`, `kit_root`/`KitRoot::letters`
  (which also has no field for the index line's "its plate names letters <list>"), the one-root
  line's condition, the hot-child plate's `r.lists(*parent)`, T5's `made_by`, AT80.
- Concrete failure: item 3 makes `RootRun::children` hold 15 children (the push loop at L450-458
  is the one item 7 cites). `join_seed_set` (L627-640) then joins all 15 to the seed set, and
  `unnamed_seed_check` (`create.rs@e329ab29:L1481-1497`) refuses each child that fills no seat
  and whose letter no role names: "seed … (letter E, fp …) fills no seat of this card, and no
  bundle entry or role names letter E: a wrong seed, a wrong passphrase, or another card's seed?"
  on every root run with fewer than 15 seated letters (a false refusal). The opposite natural
  choice, joining the plate's named letters' children as master does, refuses row
  `w14s3_gate_create_t11m_warning` the same way (ROOT3 names E, no seat or role has E).
  Only joining root-made children works; the spec never says so. The suite would turn red, so the
  implementer STOPs (fails closed), but the point is undecided.
- Fix (add to 4.3 as item 9, and to §11 item 8's list): "Every master site that reads a root's
  mask (`RootRun::lists`, `RootRun::letters`, `RootRun::children`, `KitRoot::letters`) reads the
  root's root-made letters (the seat→root map, item 4) instead, except: the mask warnings (3.3)
  and the expected set (section 2), which read the letters its plate names; T5/AT25's `made_by`
  (`rootrun.rs@e329ab29:L206-210`), which reads all 15 children; and AT80's deferred check
  (`create.rs@e329ab29:L2171-2173`), which keeps reading the plate's named letters (it runs before
  key matching). `join_seed_set` joins each root's root-made children only. `KitRoot` keeps
  `letters` as the root-made letters with their indexes and gains the plate's named letters for
  the index line." (AT80 on a G1 hot parent: see M-list; design question whether it should move
  after key matching.)

### I-3 [author] The has-no-key root tail can never print: its new condition requires a key

- Location: `design/SPEC_w14_stage3_root.md:219-222` (3.3, "The has-no-key refusal's root tail …
  its condition … reads 'an expected seat of a root'"), with section 2's definition at `:106-108`
  ("Expected seat of root n … a non-hot **keyed** seat whose letter root n's plate names").
- Failure: the has-no-key refusal fires only for a seat with no key
  (`crates/mr-codec/src/app/create.rs@e329ab29:L2183-2196`). A keyless seat is never "keyed", so
  read literally it is never an expected seat, and the tail always becomes "`mr` never generates
  a seed". The root tail, the one text that tells the creator how to get the missing key
  (`mr child --network NET --letters L`, root N typed at its prompt, load with no passphrase,
  export at the path: `error.rs@e329ab29:L407-414`), disappears for the commonest sitting mistake
  (a forgotten `--keys` for a planned letter). The refusal still refuses (fails closed), but the
  remedy is lost and a literal implementer cannot tell whether that was meant.
- Fix (replace 3.3's last sentence): "The has-no-key refusal's root tail keeps its text …; its
  condition 'a seat whose letter is in a mask' reads 'a non-hot seat whose letter root n's plate
  names, unless (a), (b) or (c) of section 2 excludes it' (the expected-seat test without
  'keyed': the seat has no key yet); two plates naming the letter: the lower-numbered root."

### I-4 [author] The no-seat remedy's command, followed literally on a one-root run, exits 2

- Location: `design/SPEC_w14_stage3_root.md:855` (§11 item 19, the no-seat remedy: "run `create`
  again without this root's `--root -`") and `:775-776` (§10's NOT RUN reason: "the no-seat
  remedy's `create` without `--root -` (master's form, run by every non-root create test)").
- Failure: the run being repaired is the first sitting's step 5 form, `mr create … --root -
  --root-first-card …`. Dropping only `--root -` on a one-root run leaves `--root-first-card`,
  which clap requires `--root` for. RUN on master e329ab29 (ROOT4's no-seat run minus `--root -`,
  keys from ROOT2's B and D): `mr create … --root-first-card --keys … --seeds … --role
  alice=creator:B,D --role bob=heir:D --seat-map B,D --preset none
  --no-other-cards-on-these-paths` → exit 2, "error: the following required arguments were not
  provided: --root <->". The same command without `--root-first-card` → exit 0. §10's reason is
  therefore wrong: no non-root test carries `--root-first-card`. Fails closed, but the page's
  printed remedy is unrunnable as printed.
- Fix (item 19's second bullet): "- **The no-seat remedy** (the no-seat refusal), when no seat of
  yours is meant to hold this root's child: every seat has a seed of its own, so run `create`
  again without this root's `--root -` (and, if no `--root -` is left, without
  `--root-first-card`), and destroy this root's paper and its draw record (it was never
  engraved)." §10's NOT RUN reason becomes: "the no-seat remedy's `create` (RUN by review r1 on
  master: without `--root -` and `--root-first-card`, exit 0; without `--root -` alone, exit 2)",
  or better, a gate row running the one-root no-seat fixture without both flags, `exit: 0`.


## Minors (one line each; likelihood conditions listed)

- M-1 [author] AT80's deferred hot-parent check (`crates/mr-codec/src/app/create.rs@e329ab29` ~L2172, `r.lists(q)`) is not named in 4.3 item 8: if it keeps reading the plate, a new root that grows the hot parent at an unnamed letter (a G1 seat) is falsely refused. Fails closed; conditions: (1) a supersedes run with a new root, (2) the hot parent replaced by that root's child, (3) its letter not named on the plate. Covered by I-2's fix if AT80 is listed there.
- M-2 [author] G5's form is not stated (a `Guard` verdict through `refusal_text`, or a plain failure with hand-written why/override lines); the printed text is identical either way, so only test plumbing differs.
- M-3 [author] G11 on a run without `--root` (`--accept-grown-cosigner` on a plain or addendum create) is not decided: the rule says "no co-signer's seat root-made", which is vacuously true, so exit 2 with G11's text is the literal reading; clap `requires = "root"` would also exit 2 with a different text. Exit 2 either way; conditions: (1) the flag given (2) without `--root`.
- M-4 [author] 3.2 places "no fingerprint, default walk" "after that seat's per-seat line", while 4.2 item 2 puts every per-letter line after all per-seat lines; with two seats the two readings order lines differently. No wrong data; the 4.2 table is the more specific text, but say "in 4.2's per-letter block" in 3.2.
- M-5 [author] A cross-root grow (root 2's child sitting at a letter only root 1's plate names) is an expected seat of root 1, so T20 refuses it with passphrase advice, against the two-roots warning's "the key match says". Fails closed; conditions: (1) two roots, (2) a seat grown from the root whose plate does not name its letter while the other root's plate does.
- M-6 [author] Default walk with an empty walked set (a card whose only seats are letter A and the hot seat, no `--letters`): no per-seat or per-letter line, neither master refusal fires (the hot seat carries a fingerprint, nothing fails), and 4.2 item 4 gives exit 1 with no line saying why. Conditions: (1) a card with no non-A, non-hot seat, (2) no `--letters`. Fix: one line "nothing to walk: every seat of this card is letter A or the hot seat; name letters in `--letters`".
- M-7 [author] The default-walk no-fingerprint advice "name it in `--letters` to print its words unchecked" also reaches a seat holding an independent seed at that letter: following it prints the root's child words, which are not that seat's seed. They print under the "not checked against this card (no fingerprint)" heading, so the holder is warned; conditions: (1) a fingerprint-less seat (2) holding an independent seed at a letter the plate does not name.

## Nits

- N-1 [fold 00504711] E77 cites "step 4's parenthesis", but STOP 9's ruling deletes step 4's whole sentence: cite the sentence.
- N-2 [author] The no-card usage refusal's advice for a plate that names no letter suggests growing every letter; for a non-letter-A plate (G10a) its words 1-2 mean nothing, so the hint should say "name letters in `--letters`" only.

## Mandatory checks (results)

1. Create-input table: every section 9 and section 10 command checked against `mr --help` and clap at e329ab29 (`/scratch/cache/rev-w14s3-r1-target/debug/mr`, "mr 0.1.0-alpha.1 (e329ab29)"). `mr child --letters`, `--card`, `create --root-letters`, `--root-first-card` exist on master; `--accept-grown-cosigner` is the one new flag and section 8 L392-393 lists it as new. `mr root --letters none` / `NONE` is refused on master with clap's possible-values list (exit 2), matching 4.1 item 1's statement that `none` is added to that list. Only I-4's printed remedy fails as printed.
2. Case table per rule: T4/G10a, G1, G5, G6, G10b, G11, G14, T17, T20, T23, AT27, AT28 and the 4.2 per-letter table read cell by cell; undecided cells are I-2 (which readers become root-made), I-3 (dead root tail), M-2, M-3, M-4, M-6.
3. Advice lens: every new remedy and hint followed literally; I-4 (no-seat remedy, exit 2 as printed), M-5, M-7, N-2.
4. Run what you print: gate default mode on master reproduced (20 run, 4 NOT RUN, 0 not as expected; log `/scratch/cache/rev-w14s3-r1-gate.log`); I-1 and I-4 fixes run. Text-only rows: section 8 Rust rows (not gate-run by design).
5. Deferred minors: `w14s3-spec-4` graded deferred-minor, correct: the closing checklist's verify line ("SEEDS_YOU_HOLD every word set `mr child` printed for this card") and stdout "seat 1: letter C typed, not checked against a seed … must run `mr verify … --seeds`" both catch the missing "together" set, so it fails closed. `w14s3-spec-1`..`-3` are in text this spec does not change in a way that alters their grade.
6. External facts: BIP-39 English list (bip39 2.2.2): anxiety = 80 = 0b1010000 → B and D, abandon = 0; ROOT1 "anxiety about" (B,D), ROOT3 "arch absorb" (B,D,E), ROOT4 "absurd above" (E); mask 0 gives "abandon" plus a word among the first 8 (4.1 item 3 correct). `--time 1900000000` = 2030-03-17 UTC (G1 row's date correct). BIP-85 BIP-39 application path wording unchanged from master.

## Which mr refusals can a stage-3 run reach that no spec rule pre-empts

- `unnamed_seed_check` / `unnamed_seeds_early` (`create.rs@e329ab29` L1411-1499), through `join_seed_set` (I-2).
- AT80's deferred hot-parent check (M-1).
- G11 on non-root runs (M-3).
- Two seeds sharing a letter (seating.rs) if root-made children join the seed set for all 15 letters (I-2).

## Design concern (ungraded)

- A plate that names letters while the card governs means two sources of truth for one root's letters; a later stage should say which one an offline restorer without the card trusts.

## Fold accounting

r1 is the first round: 0 of these findings come from a previous fix commit. [fold 00504711] items: N-1. All others [author].

C / I / M / N: 0 / 4 / 7 / 2
