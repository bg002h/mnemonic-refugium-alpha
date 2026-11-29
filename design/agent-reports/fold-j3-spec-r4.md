r4: 0C/3I/4M/1N

# Fold J slice J3 spec, review r4 (LAST round; independent, adversarial)

Branch `spec/fold-j3`, head `a8dabd93`, base `0d0dea9b`. Scope: the whole
J3 text (`git diff 0d0dea9b..HEAD` of SPEC, TRACE, FOLLOWUPS), the r3 fold
(`e89f88a9` + `b909d668`) and the J3-OPEN-R3 Q1 merge fold (`9f281191` +
`d981c873`) read first. Reviewer: Opus, high. Read-only; this file is the
only edit. Line numbers are at `a8dabd93`.

**Verdict.** Not Sonnet-proof as written: three Importants, no Critical.
By the last-round rule J3 FREEZES; each I below, with its fix text,
becomes a J3-plan must-decide. Two Importants are one fact seen from two
sides: a shape k ≥ 1 names its keys by its own local `@j` (§3 *Shapes*),
`Evaluator::member_key_sets` returns key sets in that local numbering,
and neither §5f's triage (I-1) nor `member --for-spend`'s path list,
which J3's printed commands send the user to (I-2), maps them to card
seats. The third is the r3 fold's heir-page destination (I-3), which
contradicts §7a's heir rule and the output of the command the same page
prints.

**Fold accounting (r4).**
- From the r3 fold `e89f88a9` (Opus, high): 1 I (I-3), 0 C. The M-3
  regrade's widened reach also comes from this fold.
- From the J3-OPEN-R3 Q1 merge fold `9f281191` (Opus, high): 0 C, 0 I,
  1 M (M-4).
- Pre-existing (J3 author text `aa2e3d04` / consensus `15f806e5`, or CLI
  behaviour from before J3): I-1, I-2, M-1, M-2 and N-1.

**r3 Importants, closure (4 of 4 closed):**
- I-1 (`hot` on a retired positional card): closed at L23012-23023 with
  the reviewer's text, plus "(no line when the positional card has no hot
  seat: step 7 refuses `hot` there, AT79)". Row `fj3_retired_hot_warning`
  pins the line and its re-run. Case table below: every case is decided.
- I-2 (`--held` binds by seed): closed at L22959-22969. *Carriers*' two
  `--held` tests and AT50's test are named as reading it this way. Row
  `fj3_held_binds_by_seed` matches the rule. I derived its "With C and F
  as well": on N, <U> is empty, B is in `T_c`, so the fewest seats are
  {C, F}.
- I-3 (heir page command): the command is closed. Measured below: K = 1
  exit 0 and K = 0 exit 0, both as the row pins. The destination clause
  the same fix added is wrong (new I-3).
- I-4 (`--compromised` on the AT48 forms): closed. The AT48 forms are at
  L23614-23624, the older-epoch line under Q1 B at L23194-23203, and the
  "E and S" destination clause at L23656-23659. Re-measured on OD:
  `--compromised` gives exit 0, one "destination (§7a): …" line and no
  "migrate on spend"; plain gives exit 0 and "migrate on spend".

## What I ran

`cargo build --locked` in the worktree (target on /scratch): `mr 0.1.0-dev
(a8dabd93)`. Seeds and records come from
`/scratch/code/shibboleth/mr-check-scratch/fx/N.sh` (B0r0, C1r0, F2r0).
Plates were minted with `mk encode` from `member`'s own refusal line.
Tip `--height 1000000 --time 1900000000`. Scripts are in my scratchpad.

- **RV**, a renumbered-shape card. `mr create --network testnet --shapes
  RV.shapes --seat-map B,C,F --keys @0=B0r0 @1=C1r0 @2=F2r0 --role
  alice=creator:B --role bob=heir:C --role carol=cosigner:F
  --hot-cold-seed --no-other-cards-on-these-paths <tip>`. `RV.shapes` has
  two blocks:
  - shape 0: `template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))`,
    `slots none`, `delta-blocks 52560`;
  - shape 1: `template
    wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),after(999000))))`, `slots
    none`, `delta-blocks 52560`.

  `create` exits 0, set id `bac1e49726d32cad`, digest
  `bf51a0595d812e0a`.
- `mr member <RV> --network testnet --shape 1 --epoch 0 --slot 0
  --for-spend --compromised <tip> --seeds "<B>" --keys <C-plate>
  <F-plate>`: exit 0. It prints:
  - `script: wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),after(999000))))`
  - "member @0 = card @0", "member @1 = card @2", "member @2 = card @1"
  - "the paths of member (0, 0), by what you gave (seats in the card's
    numbering; dates for the tip):"
  - "  path @0, @1: your seeds give 1 of the 2 signatures it needs; the
    rest: @1; open now"
  - "  path @2: nothing you gave signs it: it needs @2; open now"

  In card numbering, @1 is C and @2 is F. The true shortfall is F (card
  @2), and the pkh path needs C (card @1).
- The same run with `--seeds "<C>" --keys <B-plate> <F-plate>`: exit 0.
  It prints "path @0, @1: your seeds give 1 of the 2 signatures it needs;
  the rest: @0; open now" and "path @2: nothing you gave signs it: it
  needs @2; open now". C is in no multi, and C does sign the pkh path,
  open now at (0, 0).
- The same run with `--seeds "<F>" --keys <B-plate> <C-plate>`: exit 0.
  It prints "path @2: your seeds sign it; open now" and "warning: key @2
  alone spends now". F signs no path alone.
- OD (TRACE's command): exit 0, string
  `mr1q2qyyter2scsqzyh40veqyppqqxpxpgnxjakqq08evqhsjxce4v2m2ysrxu46sepra64mgty`.
  Measured `member` runs at E = 0 and E = 1, each plain and with
  `--compromised`:
  - plain, both epochs: stderr holds "migrate on spend", step (3)'s
    "DESTINATION is an address of a wallet of your own, never this
    card's: as an heir spending after the owner, sweep with no change
    out of the card, not to the current epoch …", and the heir line;
  - `--compromised`: the destination rule and no migrate line.
  - `--shape 0` on OD: exit 0. `--shape 1`: exit 2, "mr: this card has 1
    shapes: give `--shape` 0 … 0".
  - One string of OD's 2-string plate: exit 1, "string 1 of a 2-string
    mk1 plate, given without the plate's other strings …".
- Heir page command on N (`--seeds "<C>" --keys <B-plate> <F-plate>`):
  - K = 1: exit 0, "path @1: your seeds sign it; opens 328 days after
    each UTXO confirms". Step (3) reads "DESTINATION is an address of a
    wallet of your own, never this card's: as an heir spending after the
    owner, sweep with no change out of the card, not to the current
    epoch, whose paths open to the other keys before yours …", and the
    heir line prints.
  - K = 0: exit 0, "path 2 of @0, @1, @2: your seeds give 1 of the 2
    signatures it needs; the rest: @0 or @2; open now", and "DESTINATION
    is the address `mr address` gave".
- Code read: `crates/mr-cli/src/member.rs`.
  - L140: `let ev = shape.evaluator()`, the shape's own evaluator.
  - L292-313: `seeds`/`plates` are card seats (`seating.seed_seats`),
    passed unmapped to `handout::single_key_lines_of` and
    `handout::spend_path_lines`.
  - `crates/mr-codec/src/handout.rs` L515-575: `spend_path_lines` iterates
    `ev.member_key_sets(e, s)` (local seats) under the header "seats in
    the card's numbering".
  - `crates/mr-codec/src/card.rs` L1103-1104: "its own `@j` at their card
    seats' paths". `member.rs` L115/L170 maps through `shape.seats()` for
    other lines, never for these.

  FOLLOWUPS `mr-address-compromised-shape-seats` (L2338-2346, tier
  `v0.1-blocker`) fixed the same class in `address` and noted "Also worth
  a look: `handout::single_key_lines`' "key @<j>" on a later shape". No
  open entry covers `member`.

`mr lost-or-stolen`, `member --card` and `create --supersedes` are not
built at this head. The triage rows are checked by reading against §5f.

## Critical

None.

## Important

### I-1 [row-text] [pre-existing]: the triage reads `member_key_sets` without mapping a shape's local `@j` to card seats, so on a shape k ≥ 1 whose keys are renumbered the verdict, the sweep order, AT43 and AT48 compare card seats with local seats

**Where.** SPEC L23165-23173, *Paths*: "A shape's paths are read as
`member --for-spend` reads them (`member_key_sets`, the minimal signing
sets of each spending path of a member) … A set of seats **signs** a path
when one of its minimal signing sets is a subset of it". Build impact (3),
L10198-10200: "the openings … through `Evaluator::member_key_sets`".
*The live chain's seats*, L23237: "Seat numbers are card seats of the
chain". §3 *Shapes*, L11008-11010: "shape k ≥ 1 carries a mapping from
its local `@j` to card seats". AT48's <letters>, L23639-23641: "as `member
--for-spend`'s shortfall text gives them".

**Failure.** `T_c`, <U>, the gone seats and every printed seat and letter
are card seats. `member_key_sets` on a shape k ≥ 1 returns local `@j`
(measured: RV's shape 1 stores `multi(2,@0,@1) … pkh(@2)` for the card's
`multi(2,@0,@2) … pkh(@1)`). §5f never says to map. It points the
implementer at `member --for-spend`, which does not map (I-2), and no J3
fixture has a renumbered shape: N, HN (J4_SHAPE_1 is @0, @1, @2 in
order), HS, OD, OM, NA and NS all number in order. So a build that copies
`member` passes every fj3 row.

On RV, `signer@1 --held @0` (C stolen; the runner holds B):
- Correct reading: C alone spends shape 0 now (pkh(C), lock 999,000
  reached at (0, 0)), and C alone spends shape 1 now by the same path.
- Unmapped build: `T_c` = {1} matches no local set of shape 1 ({0, 1},
  {2}). It prints no "Whoever holds the signer holding C can also spend
  shape 1 now" line and puts shape 1 last in the sweep order ("those
  `T_c` has no opening on last").
- AT48 for shape 1 with <U> = {B}: the right line is "… With F as well …
  by its 2 of {B, F} path". The unmapped build compares local {0, 1}
  with card `T_c` and prints either nothing or "With C as well", C being
  the stolen seed.

That is a wrong EMERGENCY verdict and a wrong order on funds. It does
not fail closed.

**Fix (SPEC).** In *Paths*, after "A set of seats **signs** a path when
one of its minimal signing sets is a subset of it.", add:

"`member_key_sets` gives each set, and each path's keys, in the shape's
own `@j` (§3 *Shapes*: shape k ≥ 1 maps its local `@j` to card seats);
the triage maps every one to its card seat, by that shape's mapping,
before any comparison with `T_c`, the gone seats, the surviving seats or
<U>, and every seat, letter and <path> it prints is a card seat's
(review r4 I-1)."

In AT48's <letters> sentence, replace "as `member --for-spend`'s
shortfall text gives them" with "in card seats, in the form `member
--for-spend`'s shortfall text uses". In Build impact (3), after "through
`Evaluator::member_key_sets`", add "with each set mapped to card seats
by the shape's mapping (review r4 I-1)".

**Fix (TRACE).** Add fixture RV to the fixture list:

"RV (review r4 I-1): `mr create --network testnet --shapes RV.shapes
--seat-map B,C,F --keys @0=B0r0 @1=C1r0 @2=F2r0 --role alice=creator:B
--role bob=heir:C --role carol=cosigner:F --hot-cold-seed
--no-other-cards-on-these-paths` with the tip; `RV.shapes` two blocks:
`template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))`, `slots
none`, `delta-blocks 52560`, and `template
wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),after(999000))))`, `slots none`,
`delta-blocks 52560`; the fixture asserts `member … --shape 1` prints
\"member @1 = card @2\" and \"member @2 = card @1\"."

Add row `fj3_compute_renumbered_shape`, quoting L23165:

| Line | Quote | Test | Kind | Phase | Name |
|---|---|---|---|---|---|
| L23165 | "A shape's paths are read as `member --for-spend` reads them" | (review r4 I-1) RV, `signer@1 --held @0`: exit 0; AT38 "EMERGENCY. Whoever holds the signer holding C can spend shape 0 now without anyone else: C alone meets its threshold. Sweep shape 0 first."; the next line "Whoever holds the signer holding C can also spend shape 1 now: C alone meets its threshold."; "sweep order: shape 0 and shape 1"; no AT48 line for shape 0; AT48 for shape 1 "you cannot sweep shape 1 now with the seeds you hold. With F as well (from their holders or the estate), you can sweep it now by its 2 of {B, F} path."; no line holds "With C"; (codec) `lost::openings` of RV's shape 1 for card seats {@1} is now, and for {@0} none | O | FJ3 | fj3_compute_renumbered_shape |

### I-2 [design] [pre-existing]: `member --for-spend` prints its path list, its shortfall ("the rest: …") and "key @i alone spends" in a shape's local `@j` under the header "seats in the card's numbering", and J3's printed commands send the user there for the answer

**Where.** The CLI defect (measured above) is in `member.rs` L292-313
and `handout.rs` L515-575. J3 routes the user into it in four places:
- the older-epoch line, L23188-23192: "run `mr member … --shape <k> …
  --for-spend …` on its member for its paths";
- AT48's two forms, L23614-23624;
- the heir page's command, L23865-23867;
- procedure 2 step 2, L23732-23734: "`mr member … --for-spend` also
  prints \"key @I alone spends\" for each key that spends alone", the
  race check.

Held item (b), the Opus architect's first, is reproduced and graded
here.

**Failure.** On RV's shape 1, the AT48 command for a runner holding B
(measured, exit 0) says "the rest: @1". Read in the card's numbering, as
its header says, that is C, the stolen seed; the co-signer actually
needed is F. A runner holding C is told "nothing you gave signs it" for
the pkh path that C signs now, and told C gives half of a multi it is
not in. A runner holding F is told "path @2: your seeds sign it; open
now" and "key @2 alone spends now", and F signs nothing alone.

The triage (with I-1 fixed) and `member` then disagree on the same shape,
and the step that tells the user what to sign with is `member`'s. In a
race, "nothing you gave signs it" on the one path the runner can use now
is a wrong result. It does not fail closed: the PSBT fails only at the
signer, after the race may be lost. This is not J3 text, but J3's
older-epoch line names `member`'s path list as the answer ("for its
paths"), so J3 leads into it on every card with a renumbered shape k ≥ 1.
Graded on that.

**Fix (SPEC).** Add Build impact item (13), and its `owed-to-build`
line in FOLLOWUPS `mr-fold-j3-build`:

"(13) mr-cli `member --for-spend` (`handout::spend_path_lines`,
`share_text`'s shortfall, `handout::single_key_lines_of` and the spend
recipe's per-path lines): on a shape k ≥ 1 each key set and seat that
`member_key_sets` gives in the shape's own `@j` is mapped to its card
seat (the shape's mapping, §3 *Shapes*) before it is compared with the
seats the seeds and plates fill, and every seat these lines print is a
card seat, as their header \"seats in the card's numbering\" says; the
`script:` line, the `member @<j> = card @<i>` lines, the descriptor and
the policy are unchanged (review r4 I-2; the class FOLLOWUPS
`mr-address-compromised-shape-seats` fixed in `address`); row
`fj3_member_renumbered_shape_paths`."

**Fix (TRACE).** Add row `fj3_member_renumbered_shape_paths` (its quote
is Build impact (13)'s first clause):

| Test | Kind | Phase | Name |
|---|---|---|---|
| (review r4 I-2; run what you print) RV (I-1's fixture), `mr member <RV's strings> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --compromised --height H --time T`, then: `--seeds "<seed B's words>" --keys <RV's @1 plate> <RV's @2 plate>`: exit 0, stderr holds "  path @0, @2: your seeds give 1 of the 2 signatures it needs; the rest: @2; open now" and "  path @1: nothing you gave signs it: it needs @1; open now"; `--seeds "<seed C's words>" --keys <RV's @0 plate> <RV's @2 plate>`: exit 0, "  path @0, @2: nothing you gave signs it: it needs @0, @2; open now", "  path @1: your seeds sign it; open now" and "warning: key @1 alone spends now"; `--seeds "<seed F's words>" --keys <RV's @0 plate> <RV's @1 plate>`: exit 0, no line holds "your seeds sign it" or "alone spends"; in all three, no line holds "the rest: @1" | O | FJ3 | fj3_member_renumbered_shape_paths |

### I-3 [design] [r3-fold]: the heir page sends a late deposit "to an address `mr address` gives on the live card", which contradicts §7a's heir destination and the step (3) that the page's own command prints

**Where.** SPEC L23864-23873, procedure 7, added by `e89f88a9`:
"sweep it to the live card: run `mr member CARD … --for-spend --seeds
\"YOUR_SEED\" …`, … and send it to an address `mr address` gives on the
live card, never to the card that held it (its \"migrate on spend\" line
does not apply)."

Against it:
- §7a L31948-31951 (normative, the `<destination>` of `member --for-spend`
  on a run with the heir's shape): "an address of a wallet of your own,
  never this card's: as an heir spending after the owner, sweep with no
  change out of the card, not to the current epoch, whose paths open to
  the other keys before yours (§7a)".
- TRACE `fj3_proc_page_heir_chain` runs K = 1 and pins only the path
  line.

**Failure.** The page's reader is an heir with one seed (YOUR_SEED). Its
own command at K = 1 on N (measured, exit 0) signs by the heir's path
("opens 328 days after each UTXO confirms"), and its step (3) and heir
line say "a wallet of your own … not to the current epoch". The page
overrides that: "an address `mr address` gives on the live card".

On S, the live card, that is shape 1 (carried):
`or_d(pk(B),and_v(v:pk(C),older(52560)))`. The deposit lands where B's
holder spends at once and the heir waits 52,560 blocks (about 328 days)
from the new confirmation. On an epoch-axis card it lands behind the
current epoch's heir lock, at least `--min-lead` away. That is the very
destination §7a forbids for an heir. Without the page's clause the user
would follow `member`'s line to their own wallet, so the clause is worse
than saying nothing. Funds are not lost, but they are re-locked away from
the heir and opened to other keys: a wrong destination printed by `mr
procedure`. A Sonnet build prints it verbatim, so nothing in the build
can correct it.

**Fix (SPEC).** At L23871-23873, replace "and send it to an address `mr
address` gives on the live card, never to the card that held it (its
\"migrate on spend\" line does not apply)." with:

"and send it where that run's step (3) says DESTINATION is: when it
names a wallet of your own (you sign by an heir's path, after the
owner), sweep it there with no change, never to a card of this set
(§7a); otherwise to an address `mr address` gives on the live card,
never to the card that held it (its \"migrate on spend\" line does not
apply) (review r4 I-3)."

**Fix (TRACE).** Extend `fj3_proc_page_heir_chain`:

"(review r4 I-3) the page holds \"when it names a wallet of your own (you
sign by an heir's path, after the owner), sweep it there with no change,
never to a card of this set\"; (run what you print) the K = 1 run's
stderr holds \"DESTINATION is an address of a wallet of your own, never
this card's\", and the K = 0 run's \"DESTINATION is the address `mr
address` gave\"".

## Minor (one line each)

- M-1 [pre-existing] (held item (a); r3 M-6, re-graded) L23732-23734: "`mr member … --for-spend` also prints \"key @I alone spends\"" is descriptive, not a command. Typed as printed, it exits 2 (clap: `--epoch`, `--slot`, `--height`, `--time` missing): fails closed. Stays Minor. Its claim inherits I-2 on a renumbered shape, and I-2's fix corrects that.
- M-2 [pre-existing] (held items (b) Opus 2 and Fable 1): on a `--destroyed` run, the older-epoch line's plain `--for-spend` makes `member` print "migrate on spend" toward the current epoch of a shape with a gone seat. Neither AT43's "sweep <shape> now by its <path> path" nor procedure 5's "sweep each shape it lists" names a destination. Measured on OD: where the survivors are heirs, the same run's step (3) and heir line say "a wallet of your own … not to the current epoch", the §7a pairing kept since E53 R3-3. Where the survivors sign an open path, migrating keeps the funds spendable. Not thief-reachable and not lost. Conditions: an owner seat gone on an epoch card, a deposit at an older epoch, and the user following the generic migrate line over the run's two specific lines. Fix: the "E and S" line could add "what is in a shape with a gone seat goes to the successor once it is in every kit".
- M-3 [r3-fold][r3-open-fold reach] (held items (b) Opus 3 and Fable 2; r3 I-4 note, re-graded): `member --compromised`'s destination rule uses hot-loss words ("no key of the lost device") on a seed theft. `e89f88a9` and `9f281191` widened its reach to every AT48 command and to AT43 commands on compromised shapes. Stays Minor: the "E and S" line, on the same run, names procedure 2 step 3 ("a shape of another card already in every kit that uses no compromised seed") as the only destination for a shape of the sweep order.
- M-4 [r3-open-fold] L23199-23203 vs §7a L32010-32011: on a `hot` loss, Q1 B prints a plain `mr member` for a non-compromised shape of a card §7a's label says to give "`--compromised` to every `mr member` and `mr address` on it". To follow its "migrate on spend", the user needs `mr address` on that card, and `address --compromised` refuses (fails closed). The carried shape's addresses are the successor's, so no funds are at risk. B binds; a parenthesis in §7a's label naming this exception would remove the contradiction.

## Nit

- N-1 [pre-existing] (held item (b) Fable 3): the older OD rows (`fj3_od_at48_reads_e_s`, `fj3_od_at43_reads_e_s`) say "OD's kit plate for seat @0 (one quoted value)" for a 2-string plate. `fj3_od_at43_compromised_older_epoch` says "its two strings in one quoted value". One string alone exits 1, naming the missing string (measured).

## Deferred minors in touched text, re-graded (`e89f88a9` / `9f281191` changed their text)

- r3 M-1 (older-epoch line printed once, bound to the first shape): the
  Q1 B text sits in that sentence. It stays Minor: every compromised
  shape's AT48 line prints its own command with `--compromised`, so the
  single line never leaves a sweep-order shape without a safe command.
  Adapting OM's plain shape-0 command to `--shape 1` is a user edit.
- r3 M-2 (THEIR_SEEDS empty under `--held none`) and r1 M-11: the "E
  and S" line was touched. Stays Minor: it fails closed, exit 2, naming
  `--seeds`.
- r3 M-4 (the warning's <L> undefined for a seat only the live chain
  has; the hot line's class): touched by `e89f88a9`. Stays Minor: step 7
  refuses.
- r3 M-5 (no row runs a `--held` warning's re-run): `e89f88a9` added the
  `hot` row with its re-run. The `--held` case is still unpinned. Stays
  Minor.
- r3 M-6 is M-1 above, and the r3 I-4 note is M-3 above.
- r1 M-1 (a value after `--held` read as its value) and
  `mr-fold-j3-held-merge-other-holder`: the `--held` paragraph was
  extended by I-2's by-seed rule, which changes neither. Both stay Minor.
- r1 M-2 (AT48's <chain cards> when c is not the positional card): the
  AT48 forms were touched. Stays Minor.
- None is now C or I.

## Create-input table (commands J3 prints or tells the user to run)

| command (where) | flags vs binary / J1 spec | required inputs | result |
|---|---|---|---|
| `mr lost-or-stolen MR1_CARD ITEM --card OTHER_CARD --held SEATS --network NET --height H --time T` (proc 1) | verb not built; §5f *Invocation*; `--network` is global (`main.rs` L54, `global = true`) | card, ITEM, `--held`, tip | by reading: valid; ITEM before `--held` as required |
| `… MR1_CARD root --root-letters LETTERS --card … --held …` (proc 3) | as above; AT34 satisfied | the same, plus letters | valid |
| `… MR1_CARD --destroyed root --root-letters LETTERS …` (proc 5) | `--destroyed` takes one value | the same | valid |
| AT43 re-runs ("adding `--held @<i>`", "in place of `--held none`", "adding `--root-letters`") | Q5 B merges | — | valid |
| retired warnings: "run this again with the live card <d′> as the card and this one with `--card`" (seat lines and r3 `hot` line) | prose re-run | — | valid; `fj3_retired_hot_warning` and `fj3_at48_r_empty` pin it |
| AT48 forms and the older-epoch line: `mr member <c> --network <net> [--shape <k>] --epoch E --slot S --for-spend [--compromised] --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>` | `member --help`: all present except `--card` (J1 §5d L20941-20944, not built); `--compromised` is a bare bool, refused only without `--for-spend` (L106) | `--epoch`, `--slot`, `--height`, `--time`, card | measured exit 0 on OD (E = 0 and 1, both flags), N shape 0 and 1, RV shape 1; outputs wrong on RV (I-2) |
| heir page `mr member CARD --network NET --shape K --epoch E --slot S --for-spend --seeds "YOUR_SEED" --keys KIT_PLATES --height H --time T` | all flags exist | as above | measured K = 1 and K = 0 exit 0; destination clause wrong (I-3) |
| heir page `mr export MR1_CARD --card OTHER_CARD --network NET --seeds … --keys … --height H --time T` | `export --card` exists | — | the row runs it |
| `mr procedure <name>` (seven pages) | J3 adds | — | by reading |
| AT47 `mr create --supersedes …` | J1/J2 build | — | by reading (J1/J2 frozen) |
| `bitcoin-cli getblockchaininfo` `blocks`, `mediantime` | Core RPC fields | — | correct |

## Case tables (rules the r3 and Q1 folds wrote)

**Retired-card `hot` line (L23012-23023):**

| case | output |
|---|---|
| positional live | no line |
| retired; live hot child equal | no line |
| retired; parent, length or index differs | line, in step 7's place |
| retired; live chain has no hot seat | no line (its condition is false) |
| positional has no hot seat | AT79 refuses |
| `--destroyed hot` | line |
| `hot` given twice | once |

All decided.

**`--held` by seed (L22959-22969), per card c:**

| case | output |
|---|---|
| held seat's letter equal on c | held |
| letter differs on c | not held |
| held seed fills several seats of c | all held |
| `@<h>` held, c's hot child = positional's | c's hot seat held |
| `@<h>` held, c's hot child differs | not held |
| held seat's seed is c's hot parent | c's hot seat held |
| `none` | nothing held |

All decided.

**Older-epoch flag (L23194-23203):**

| case | output |
|---|---|
| line follows AT48 | `--compromised` |
| follows AT43 of a compromised shape | `--compromised` |
| follows AT43 of a non-compromised shape | plain (also on a card with a compromised shape) |
| no plain item (`T_c` empty) | plain |

All decided.

**"E and S" destination clause (L23656-23659):**

| case | output |
|---|---|
| shape in the sweep order | procedure 2 step 3's destinations; never a card in the sweep order |
| shape outside the sweep order | `member`'s own destination (M-2) |
| `--destroyed`-only run | vacuous |

Decided. The gone-seat destination is M-2.

**Heir page destination (L23871):**

| case | output |
|---|---|
| owner's or co-signer's path | live card: consistent with `member` |
| heir's path | live card: contradicts §7a and `member` (I-3) |

## Advice lens

- r3 `hot` line: followed literally, the re-run binds `hot` to the live
  child, and HN is not compromised; correct for a device that held X1.
- `--held` by seed: AT37, AT48 and *Carriers* agree on N → S.
- The heir page fails (I-3).
- Each `--compromised` command was run: the destination rule prints and
  no migrate line.
- Q1 B: the plain command prints "migrate on spend" on OM's shape 0.
  That is safe from the thief, see M-2 and M-4.
- `member`'s path list fails the lens on renumbered shapes (I-2).

## Run what you print

New and changed rows that run their command:
- `fj3_od_at48_reads_e_s`, `fj3_od_at43_reads_e_s`,
  `fj3_od_at43_compromised_older_epoch`,
  `fj3_om_at43_not_compromised_older_epoch` (the fold measured them; I
  re-measured OD);
- `fj3_at48_member_runs`, `fj3_at48_member_no_plates`;
- `fj3_proc_page_heir_chain` (I re-measured K = 0 and K = 1).

Rows that pin text only:
- `fj3_held_binds_by_seed`: AT48's command for N's shape 0 is not run;
  it is analogous to `fj3_at48_r_empty`'s;
- `fj3_retired_hot_warning`: its re-run is a triage run, not built;
- the heir page's `mr address` on the live card.

## External protocol facts

- BIP-85: the general form `m/83696968'/{app}'/{index}'` and the BIP-39
  application `m/83696968'/39'/{language}'/{words}'/{index}'`, L22855-22856
  (r3 N-1's fold). Correct.
- BIP-379 heights: OD's last valid epoch 9,493 has lock 999,000 +
  9,493 · 52,560 = 499,951,080, under 500,000,000; epoch 9,494 would
  cross into time. Correct.
- Core `getblockchaininfo` `blocks` and `mediantime`: correct.
- The BIP-113 boundary for time locks is r2 M-2 (deferred), unchanged.

## Design concerns (ungraded, one line each)

- The local-`@j` class (I-1, I-2, and `address`'s earlier fix) suggests a cross-verb audit of every place that reads `member_key_sets` or `member_paths` of a shape k ≥ 1 against card seats (`single_key_lines` in hand-outs, `create`'s per-shape lines); out of J3's scope.
- AT72's yearly "move any late deposit to the live card" is right for the creator; I-3's per-run destination may belong in §5c's "For an heir" page too.

0 / 3 / 4 / 1
