r1 b2-read-verbs-manual: 0C/1I/5M/2N

# Whole-diff review, fold J1 build, slice b2 (read verbs + toolkit manual)

Reviewer: Opus, independent. Head 69082217 (base 29d99ab8); toolkit PR #107
f31364c6 (base 68a4de1e). Slice: `crates/mr-cli/src/{address,current,decode,
child,verify,verify/parentage,common,upgrade,procedure,main}.rs` and
`docs/manual/src/40-cli-reference/45-mr.md` + `docs/manual/tests/cli-subcommands.list`.
r1: no previous round, so no finding comes from a fix commit.

Method: read the slice diff in full; built `mr` from a `git archive` of
69082217 (target off /tmp, `/scratch/code/shibboleth/review-b2-target/`);
dumped the TRACE fixtures N, NP, A, AP, A2, AX, S, SA, R, X through a scratch-only
test (`fj1_common` builders, nothing in the repo touched); ran every printed
command shape below against them; 16 one-line mutations against the fj1/m11/
fi4/b1 rows (267 tests, baseline green).

## Important

### I-1 [build; plan T12 text] Manual's AT4 and AT5 blocks are truncated, under a "printed word for word" claim

- Where: toolkit f31364c6 `45-mr.md:5269` (AT4) and `:5273` (AT5); the
  section says at `:5151` "The texts below are printed word for word". Plan
  source: `design/PLAN_build_fold-j1.md:9398` (and the AT5 block after it),
  copied verbatim by `plan-edits.py`.
- Failure (measured): both code blocks stop at `... --index I --seeds ` /
  `... --height H --time T --seeds ` and end there. What `mr create` prints
  (fixture A, `A.stdout:255`) continues `"KIT_SEEDS" --keys KIT_PLATES
  KIT_SEAT_CHECKS --kits-updated <d> --height H --time T --card "<parent>"`,
  then the KIT_SEEDS/KIT_PLATES/H/T glosses. The manual drops the two clauses
  that are the J1 point of AT4, `--kits-updated <d>` and `<chain cards>`. A
  reader who rebuilds the address command from the manual gets AT3 or AT10.
  Both refuse cleanly, but the manual statement is false as written. My
  extractor (`run/` script: every ```text block in "Later cards" against
  `chain_text`/`chain` literals) matched 26 of 28 blocks. The 2 misses are
  these two. AT11's and AT12's composed forms match the observed output.
- Probable cause: the plan's text extraction cut each line at the first
  `"` (`"KIT_SEEDS"`).
- Fix: replace both blocks with the full templates. Use spec §5d *The
  `--kits-updated` gate* AT4 and *AT5* text with its `<...>` placeholders, as
  `chain_text::at4`/`at5` (`chain_text.rs:190`, `:221`) print it. Extend the
  manual lint (or the plan's word-for-word check) so that a ```text block in
  this section must equal a `chain_text` item modulo placeholders.

## Minor

- M-1 [build] `child.rs:96` reads the positional card with bare `read_card`
  before `read_chain_cards` (`:100`). So `mr child --check <bad card> --card
  <N>` prints `mr: the mr1 checksum does not verify ...` without "card 1: "
  (measured). The other six verbs print "card 1: ". The manual paragraph
  (`45-mr.md:48`, STOP 11) lists `child`, and STOP 11 measured only a bad
  `--card` value. This fails closed and the text is still correct. Fix: under
  `!a.chain.is_empty()`, read through `read_chain_cards` and take `cards[0]`.
- M-2 [stop-5] No test pins the STOP 5 prefix. `grep 'card 2: '` over
  `fj1_*.rs` finds none, and mutation m5 (no prefix on card 1) survives.
  The manual paragraph has no regression net.
- M-3 [build] These behaviours have no row (each mutation survived all 267
  rows):
  - m2: the AT11 `seed_seats` leg (`verify.rs:1098`, a seed on a Pubkeys-keyed seat).
  - m3: X5.1 keeps the hot parent seed (`verify.rs:1061ff`).
  - m4: X5.1 keeps an `@i=`-bound key.
  - m8: AT12's "printed once" dedup (`verify.rs:1174`). It matters: `verify A
    --card N --card N --card A` would otherwise repeat lines. I measured it
    correct with dedup.
  - m10: the no-key branch's unused-seat `--seat-check` warning (`verify.rs:936`).

  Every behaviour I measured is correct today. These are not tests that
  cannot fail. They are legs no test reaches.
- M-4 [build; plan V3] `verify --hot-record` (`verify.rs:598`) returns
  before the chain read, so it prints no AT1/AT2 on a card with room > 0.
  Spec §5d *The room signal* says `verify` prints it "whenever the room is
  above 0", "right after the card digest line". The parentage form prints no
  card-digest line, so the spec leaves its position undefined there, and plan
  V3 says nothing. This is a creator-only form, and nothing is wrong or
  refused.
- M-5 [build] The manual (`45-mr.md:5154`) says the room line is "first on
  stderr" for "the hand-out verbs, `current` and `export`". Under STOP 5 Q1
  the seed prints come first. `member --for-spend` (not a hand-out) also
  prints it, which I measured. The wording is inaccurate but nothing is
  wrong for the holder.

## Nits

- N-1 [build] Graded as asked: `create` says "`--card` value 1: ..." (and
  "`--addendum-to` value 1: ..."; `chainrun.rs:178` via
  `sibling::read_one`/`nth`), where the reading verbs say "card 2: ".
  This is not a defect. It follows create's existing `--sibling` value k
  convention (spec L27310), it names the flag and the position
  unambiguously, and the manual correctly leaves `create` out of the prefix
  sentence.
- N-2 [build] An other-card `--seat-check` refusal in a chain run reads
  "seat @0: this run's keys give sc:..., not `--seat-check` value 1". It
  does not say which card's seat @0, though the value number does tell
  them apart.

## Checks done (summary)

**Create-input table / run what you print.** These printed shapes ran green
as printed, on the fixtures:
- AT4 `mr address A --network testnet --epoch 0 --slot 0 --index 0 --seeds ..
  --kits-updated dA --height --time --card "N"`: exit 0, the same address as A
  alone.
- AT6's remedy `mr address S --card N --kits-updated dS`: exit 0.
- AT3's `mr verify <card> --digest <d>` on A, S, A2, R: exit 0 each.
- AT3's `mr member A --for-spend --as policy --card N`: exit 0.
- AT10's `--card <parent>`: `verify A --card N --keys N.plate0 A.plate3`
  passes, and without `--card` it gives AT10.
- AT74 gap remedy (`verify A2 --card N --card A`): passes.
- AT53 / "For a co-signer" step 1, walked as Carol after S: `verify S --card N
  --seeds F H --keys N.plate0 N.plate1` plus the four kit values: "belongs to
  your set", H still live, F replaced, verify passed.
- `mr procedure` with an unknown name: refused, exit 2, as the text says.

clap: `--help` for decode, current, child, procedure, address, verify and
upgrade, and a script comparing every new flag's help with its manual row
(16/16 equal). Conflicts all exit 2:
- `--card` with `--seat-lines`;
- `--kits-updated` with `--for-spend`;
- `child --card` without `--check` or without a card;
- `--kits-updated abc` (prints the KITS_UPDATED_USAGE text).

Upper-case `--kits-updated` is accepted.

**Case tables (measured).**
- AT3: link `Some` with no or wrong value refuses with dCard; a first card
  with a wrong value refuses; the right value runs. AT6 is checked before AT3
  (m6 is killed by `fj1_read_retired_handout_refused_then_runs`).
- Chain refusals in `verify`, hand-out `address` and `child`: not-linked
  (N --card X), AT7 (N --card S --card R), AT74 gap (A2 --card N, "2 … 2"),
  AT74 overlap (A --card AX --card N, names A). Each exits 1 before any
  stdout line. In `decode` and `current` the same cases warn and go on, and
  not-linked refuses.
- Order: not-linked, then AT7, then AT74, then chain-wide checks
  (`Chain::read`/`warnings`). The chain checks run before AT10 and before
  seating, as STOP 9 leg 2 says.
- decode: the link line, then AT2/AT1, then AT8/AT9. Checked on S, SA
  without and with A ("its chain card was not given", then "carried"), R
  (all swept), and A ("new seats @3").
- AT12: link lines in both orders; still-live before replaced; one replaced
  line per input at a retired seat; inputs that fill only other cards are
  removed and reported (N --card S with seed H).
- e_hi set-wide: N's addresses for shapes 0 and 1 are equal with and
  without `--card A --card A2`.

**Advice lens.** I followed literally every new text in this slice: the
"card <n>: " prefix, AT1/AT2, the not-linked text, AT7, AT74, AT3, AT6, AT10,
the current later-card line, the unused-parent-seat line, AT19 (byte-equal
to the spec), the unknown-procedure text, and the three pages, which match
the manual byte for byte, as does the list. None gives a wrong card, a wrong
seat binding or an unrunnable command. Three spec-level concerns are listed
below and not graded.

**False-PASS hunt.** These mutations are killed:
- m1: AT12 replaced always (6 rows);
- m6: AT6 order;
- m7: current later line;
- m9: other-card checks off (3);
- m11: AT12 x via pred;
- m12: decode Refuse;
- m13: address Warn;
- m14: child without chain;
- m15: verify Warn (3);
- m16: decode without report (4).

The survivors are listed in M-2 and M-3.

**External facts.** AT4's `getblockchaininfo` fields `blocks`/`mediantime`
are correct for Core. No other protocol fact is new in this slice.

**Master regression.** For a first card without `--card`, the only changes
I see are J1's gains: AT1, AT11, and the `--supersedes` entry leaving
`REMOVED_FLAGS`. The guard row covers them.

## Design concerns (ungraded, one line each)

- The not-linked rule names the positional first card ("card <dN> names no card given: it is not a later card of this set; ask the sender") when the stranger is the `--card` value; this is spec-literal.
- AT2 on a retired addendum (`decode A --card N --card S`) pairs the live chain's room with the retired parent's set id; spec-literal.
- AT12's "replaced" text says "your seed" when the input was a plate.

## Cross-slice pointer (member slice, not counted)

`mr member A --card N --for-spend --as policy --seeds B0 G3` step (4) prints
`  seat @1: ` and `  seat @2: ` with no check. These are A's unused parent
seats: the empty strings from `seat_checks_used` reach `handout.rs:1218`
unfiltered. This is a STOP 6 Q1 print site.

0 / 1 / 5 / 2
