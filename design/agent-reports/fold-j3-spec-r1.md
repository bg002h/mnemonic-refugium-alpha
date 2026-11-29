r1: 0C/10I/14M/5N

# Fold J slice J3 spec, review r1 (independent, adversarial)

Branch `spec/fold-j3`, head `38299285`, base `0d0dea9b`. Scope: the whole J3
text (`git diff 0d0dea9b..HEAD` of SPEC, TRACE, FOLLOWUPS, PROCEDURES,
allowlist) and the pre-J3 lines it changed. Reviewer: Opus, high. Read-only;
this file is the only edit.

**Verdict.** J3 is not yet Sonnet-proof. Ten Importants. Six are [design]:
three give a wrong verdict or wrong advice (I-1, I-2, I-5), one sends a user
of a root-mode set to a needless successor with a false "counted as gone"
reason (I-6), and two leave an output undecided (I-3, I-4). Four are
[row-text]: TRACE rows whose printed commands or pinned text fail against
today's binary (I-7 to I-9), or that stop the implementer (I-10). No
Critical.

**Fold accounting (r1, first round).** Of the 10 I, 3 come from the
consensus fold (`15f806e5`/`7ba76f6f`, Opus high): I-1, I-4, I-6. The other
7 come from the author commits (`aa2e3d04`/`d77f5ab4`, Opus high). Minors:
M-1 is [fold]; the rest are [author].

**What I ran** (worktree build `cargo build --locked -p mr-cli`, `mr 0.1.0-dev`
at this head; tip H = 1000000, T = 1900000000 = `m11_common::TIP`; the
checker's fixtures N′ and HS in `/scratch/code/shibboleth/mr-check-scratch/fx`):
- K3c re-run: `mr member <N′> --network testnet --shape 1 --epoch 0 --slot 0
  --for-spend … --seeds "<C>" --keys "@0=<B record>" "@2=<F record>"`: exit 1,
  "mr: record 1: `member --for-spend` takes mk1 plates as keys; …". Gap (a)
  is confirmed.
- The same on HS with `--compromised --for-spend --seeds "<B>" --keys
  "@1=<D record>"`: exit 1, the same refusal (I-8).
- `member --for-spend` on HS with `--seeds "<B>" "<D>" "<E words>"`: exit 0,
  and E fills hot seat @2 ("path @2: your seeds sign it; open now"). So
  AT48's gloss ("for the hot seat: its parent's") runs. A wrong child's
  words give "give the hot child's own words, or its parent seed", so the
  child's own plate form is the CLI's too.
- The tip line: `member --for-spend … --height 600000000`: "tip =
  600,000,000, ≈ 2030-03-17; this must be the current tip". There are
  thousands separators, and the date comes from `--time` (I-9).
- `create` with N's arguments and `--role alice=cosigner:B` in place of
  `creator`: exit 1, "mr: no role is the creator: add `--role
  NAME=creator:LETTERS`" (I-10).
- `ms encode --help`: `--phrase -` reads stdin (the pages' command exists).
  `member` prints "warning: key @0 alone spends now" (page 2's quote
  exists).

## Critical

None.

## Important

### I-1 [design] [fold] — `--held @<h>` cannot keep the hot seat from being "gone"

**Where.** SPEC L23109-23110 (*Carriers*): "the hot seat is gone when its
parent seed has no carrier left and `hot` is given with `--destroyed`".
Read against L22936-22943 (Q1 B: `@<h>` "means the runner holds the hot
child's seed (the hot device, the child's own ms1 plate, or its parent
seed)") and L22894 (`hot` also names "the hot child's own ms1 plate").

**Failure.** HS (hot parent E fills no seat). A fire destroys E's plate, E's
signer and the phone. The spouse's kit, whose role lists `hot`, holds the
hot child's own ms1 plate. The spouse runs `--destroyed ms1@E --destroyed
signer@E --destroyed hot --held @2`. E has no carrier left, and `hot` is
destroyed, so the rule counts the hot seat as gone. That contradicts the
run's own `--held @2`. AT43 then judges every shape that uses @2 without
it: on an owner-heir `--hot @0` set (the owner's only key is X, §7a) it
prints "frozen until height <h>, then spendable by C". At the same time,
AT48 (with <U> = {@2}) says the runner can sweep. The run prints a wrong
verdict, and no line names the re-run, because "A gone hot seat prints no
line of its own". This is not fail-closed. The path needs three
conditions: the parent's plates and signer all destroyed, the phone
destroyed, and the child's plate surviving.

**Fix (SPEC L23109-23110).** Replace the clause with: "the hot seat is gone
when its parent seed has no carrier left, `hot` is given with `--destroyed`,
and `@<h>` is not in `--held` (`@<h>` in `--held` says the runner holds the
hot child's seed: the hot seat keeps that carrier)". In AT43 (L23232-23234),
replace "A gone hot seat prints no line of its own: its parent's seat
carries it." with: "A gone hot seat prints, after the gone card seats'
lines: \"seat @<h> (hot): counted as gone: its parent <P>'s plates and a
signer holding it, and the hot device, are destroyed; whoever still holds
the hot child's own ms1 plate runs this again <rerun>, and the hot seat is
not gone\", <rerun> as above with `@<h>`." Add a row on HS: the run above
gives no hot "counted as gone" line, and the hot seat is in no AT43
verdict as gone.

### I-2 [design] [author] — AT44's `hot` line tells the user to re-create a thief-known wallet

**Where.** SPEC L23240-23242: for `--destroyed hot`, "the hot device is gone:
set up the hot wallet again on a new device from <P>'s same child" (when
its parent seed has a carrier left).

**Failure.** HN: Alice's signer holding B is stolen and her phone is smashed:
`signer@0 --destroyed hot --held @1`. B still has a carrier (its ms1 plate),
so the line prints and tells her to set up the same child of B again. But B
is compromised. The thief derives that child (BIP-85) and its cheap hot
wallet, so new receipts there are the thief's. The same run prints AT40
("your hot wallet's seed is a child of B: sweep it first") and AT47 H-S
("a first hot child of A …, never another child of B"), which contradict
it. `root` plain with a root-made parent plus `--destroyed hot` reaches the
same line. AT42's plain-`hot` line (L23268-23269) has the same reach when a
plain item also names the parent. The advice is wrong and touches funds
(bounded to the cheap hot wallet and the hot seat's key).

**Fix.** L23240-23242: change the condition "(when its parent seed has a
carrier left)" to "(when `@<h>` is not in <R>: its parent seed has a carrier
left and is not compromised); when `@<h>` is in <R>: \"the hot device is
gone: the successor's new hot child replaces it (below)\"". L23268-23269
(AT42, `hot`): "set up the hot wallet again on a new device from <P>'s same
child" only when `@<h>` is in <R> because of `hot` alone. When the run also
compromises the parent: "set up the hot wallet on a new device from the
successor's new hot child (below), never <P>'s same child". Add a row: HN,
`signer@0 --destroyed hot --held @1`, holds the "successor's new hot child"
form and no "same child" line.

### I-3 [design] [author] — AT41, AT43 and AT46 have no form for an empty <list>

This is FOLLOWUPS `mr-fold-j3-at41-empty-list`, re-graded from
`deferred-minor`.

**Where.** AT41 L23256-23260 ("… then make a successor replacing seats
<list>"); AT43's last line L23218-23222 ("then make a successor replacing
seats <list>", the gone seats of the live chain); AT46 L23294-23296 ("seats
<list> compromised"). Each <list> counts only live-chain seats (L23148-23153).

**Failure.** §5f tells the user to name a seed only a retired card carries by
giving that card positionally (L22919-22920). The pages send heirs to do
exactly that (procedure 7). Row `fj3_at48_r_empty` (N positional, `--card
<S>`, `ms1@2 --held @0`) prints "… then make a successor replacing seats "
(empty), "seats  compromised", and "label every copy … (below)" with no
label line below it (AT45 prints one line per live-chain compromised seat:
none). With `--destroyed ms1@2 --destroyed signer@2`, AT43 ends "then make
a successor replacing seats ". The texts are undecided, and as printed they
are wrong instructions.

**Fix.** Add after AT41's definition: "When <list> is empty (no seat of the
live chain uses a compromised seed), AT41 reads instead: \"Treat as stolen
(recommended): take no address from shapes <ids> and sweep in the order
above; no seat of the live chain uses <what>, so no successor is
needed\"." AT46: "the clause \" seats <list> compromised;\" is left out
when <list> is empty." AT43: "the line \"then make a successor replacing
seats <list>\" prints only when <list> is not empty." Extend
`fj3_at48_r_empty` to pin the AT41 form and the AT46 line, and add N
positional with `--card <S>`, `--destroyed ms1@2 --destroyed signer@2
--held @0`, which has no "then make a successor" line.

### I-4 [design] [fold] — an addendum given alone: its live chain, <R> and AT47 are undecided

**Where.** Q6 B (SPEC L22920-22924, L23033-23045) lets an addendum given
without its base card through for `mk1@`, `card`, `journal` and its new
seats' items. Row `fj3_addendum_needs_base` pins "AH alone … `ms1@3 --held
@0`: exit 0" and nothing more. The surrounding definitions do not
cover this case. §5d says "A card read alone is its own live chain"
(L20962), but "live addenda" are defined only against a live base card
(L20957), so AH is or is not "the live chain" depending on the reading.
The compromised seats (L23148-23151) are then {@3} or none. If {@3},
AT47 prints (<R> not empty), but its <card strings> are "the live base
card's strings" (L23363-23367), and none was given.
§5d's Inputs say a row with no live base card prints AT12's text or AT7.
But AT47's own *When no command can be printed* (L23471-23479) lists only
AT7 and check 3.

**Failure.** Sonnet must choose. It can print a `mr create --supersedes`
with no strings (a command that fails as printed), AT12's text with or
without "next:", or no AT47 together with I-3's empty AT41.

**Fix.** Add to *When no command can be printed* (L23471): "When the
positional card is an addendum whose base card is not given (J3-OPEN Q6),
AT47 prints \"next:\" and then \"card <d> is an addendum of set <parent
set id>: a successor replaces its base card's seats too: give the base card
and every other card of this set with `--card`, and run again for the
successor's command\", and nothing else." Add to *The live chain's seats*
(L23148): "When the positional card is an addendum whose base card is not
given, the live chain is that addendum alone, and its compromised and gone
seats are its new seats in `T_c`." Extend `fj3_addendum_needs_base`'s
`ms1@3` case to pin AT41 ("… replacing seats @3"), AT45 for @3, and that
AT47 line.

### I-5 [design] [author] — the runner's and survivors' openings read epoch 0, which is the best case for them

This grades the author's report §4 item 1, a "consequence" choice (gap c).

**Where.** SPEC L23111-23117: openings at "every member (0, s) … epoch 0
holds each path's earliest opening". The rule is used for `T_c` (the
verdict, the sweep order), where the earliest opening is the safe choice.
It is also used, unchanged, for the surviving seats in AT43 (L23205-23206)
and for <U> in AT48 (L23484-23486, the "With <letters>" clause included),
where the earliest opening is the optimistic choice.

**Failure.** On any card with an epoch delta that is older than one Δ, the
heir path of member (0, s) is already open: it is a relict epoch, and
migration keeps funds at the current epoch, where that path is still
locked. Example on an OH-type card (`or_d(pk(@0),and_v(v:pkh(@1),after(…)))`
with a delta), with Bob the heir:
(i) `signer@0 --held @1`: AT38 prints EMERGENCY, but AT48 prints nothing
for the shape, because <U> = {@1} "opens now" at epoch 0. Bob gets no "With
B as well (from their holders or the estate), you can sweep all of it now",
the one line that helps him, while the thief's B path is open at every
epoch.
(ii) `--destroyed ms1@0 --destroyed signer@0 --held @1`: AT43 prints
"shape 0: still spendable now by C (its C path)" and "sweep shape 0 now by
its C path". `member --for-spend` on the funded member then shows the C
path locked for up to Δ.
Both are wrong verdicts on the common path, not fail-closed. No J3 fixture
has a delta on an `after()` path (N, HN, RN use `older()`; NA's
`after(1001000)` is only on the thief's side), so no row can catch it.

**Fix.** In *Paths* (after L23117): "For the thief's keys `T_c` (the
verdict, the sweep order), a path's opening is the least over the members
(0, s). For the surviving seats (AT43) and for <U> (AT48 and its `With
<letters>` clause), it is read instead at the members (e_s, s), s each slot
of the shape, e_s the lowest epoch at which every absolute lock of member
(e, s) is unreached at the tip (`mr current --lead 0 --slot s`'s epoch, where
a deposit made now goes). A deposit at an older epoch opens sooner: after
the first AT43 or AT48 line that a member below e_s could change, print once
\"a deposit still at an older epoch may open sooner: `mr member …
--for-spend` on its member gives its paths\"." Add a fixture OD (OH_TEMPLATE
with `delta-blocks` such that member (0, 0)'s `after()` is reached at the
tip and member (1, 0)'s is not) and two rows: `signer@0 --held @1` prints
AT48's "you cannot sweep shape 0 now … With B as well …";
`--destroyed ms1@0 --destroyed signer@0 --held @1` prints "shape 0: frozen
until height <h1>, then spendable by C …".

### I-6 [design] [fold] — on a root-mode set, "counted as gone" is false when `--root-letters` was not given

**Where.** The counted-as-gone <why> (SPEC L23223-23232). For a seed not
marked root-made it reads "its ms1 plate and a signer holding it are
destroyed". *Carriers* (L23096-23110) counts the root plate only for seeds
that `--root-letters` marks root-made. The first-steps page (L23566-23569)
tells the user to add `--root-letters` only "With `root`".

**Failure.** RN (root mode, the recommended default). Bob's kit, whose role
lists D, holds D's own ms1 plate. A fire destroys that plate and his
signer. Following the page, he runs `--destroyed ms1@1 --destroyed signer@1
--held none` with no `--root-letters`. D is counted gone, and AT43 judges
every shape without D. On a shape where D is needed for every path, it
prints "never spendable again: its funds are lost". AT47 prints a needless
successor replacing D, and the <why> line never mentions that the root
plate (the creator's kit) still carries D. This is a wrong verdict, not
fail-closed. Conditions: a root-mode set, and a root-made seed's own plate
and signer destroyed together; leaving out `--root-letters` is what the
page says to do.

**Fix.** (a) First-steps page, L23566: "With `root`, add `--root-letters`
…" becomes "On a set made with a root (its kit notes have a line \"root …
made letters …\"), always add `--root-letters` with the letters from every
such line in the kit notes of this set's cards (the first card's, and each
successor's made with `--root -`), or from the journal's setup page." (b)
In the counted-as-gone line (L23225), when this run was given no
`--root-letters`, append to <why>: "; if a root made <L>, its root plate
still carries it: run this again adding `--root-letters` with the letters
from every line \"root … made letters …\" in the kit notes of this set's
cards". Add a row: RN, the run above, holds that clause.

### I-7 [row-text] [author] — `fj3_at48_member_runs` passes records to `member --for-spend` (gap a)

**Where.** TRACE L6792: KIT_PLATES = `@0=B0r0 @2=<X0rec>`. `L<i>r<r>` and
`<X0rec>` are records. The Gate column still reads "J3-OPEN Q2".

**Failure.** Confirmed by rerunning K3c (above): exit 1, "record 1:
`member --for-spend` takes mk1 plates as keys". The row's printed command
fails as printed. The spec's gloss (L23522-23527, "KIT_PLATES an mk1
plate") is right; only the row is wrong.

**Fix.** Apply the consensus text's item 9 "New" row verbatim (KIT_PLATES =
HN's mk1 plates for seats @0 and @2, round 0, from the `mk encode` commands
of HN's "kit mk1 plate for seat @0" and "@2" lines, one quoted value each),
and clear its Gate cell.

### I-8 [row-text] [author] — `fj3_destination_rule_lines` passes records to `member --compromised --for-spend`

**Where.** TRACE L6815: `mr member <HN's strings> … --for-spend
--compromised --seeds "<seed B's words>" --keys @1=D1r0 @2=<X0rec> …`.

**Failure.** Measured on HS (same shape of command): exit 1 with the record
refusal, so the destination rule's (b) and (c) lines never print and the
row cannot pass. Seed B already fills @2 (the hot child of B), so @2 needs
no key at all.

**Fix.** "… `--seeds "<seed B's words>" --keys <HN's mk1 plate for seat @1,
round 0>` (the plate the `mk encode` command of HN's \"kit mk1 plate for
seat @1\" line prints) --height H --time T`: exit 0; its destination rule's
(b) and (c) lines are §5f's, its other lines unchanged".

### I-9 [row-text] [author] — `fj3_flag_tip_line_no_check` pins a tip line the shared formatter does not print

**Where.** TRACE L6725: stdout's first line "tip = 600000000, ≈ <date> …
(the build's date for that height)".

**Failure.** §5f takes the tip "as by `member --for-spend`" (L22956), whose
line is measured as "tip = 600,000,000, ≈ 2030-03-17; this must be the
current tip". The height has thousands separators, and the date is
`--time`'s, not "the date for that height". Row
`fj3_verdict_relative_before_absolute` already says "written as the tip
line writes a height". Sonnet must either break the shared formatter or
fail the row.

**Fix.** "… stdout's first line \"tip = 600,000,000, ≈ <date>; this must be
the current tip\" (<date> the UTC date of T, as YYYY-MM-DD; the height
written as every tip line writes it); no refusal". In §5f L22958, add after
"tip = <height>, ≈ <date>": "(as `member --for-spend` writes it: the
height with thousands separators, <date> the UTC date of `--time`)".

### I-10 [row-text] [author] — `fj3_kit_at72`'s third case is a stop-and-ask that the CLI answers

**Where.** TRACE L6813: "N's command with `--role alice=cosigner:B` …
(if `create` refuses a run with no `creator` role, stop and ask): no kit
prints AT52, AT72 or AT73".

**Failure.** Measured: `create` refuses, exit 1, "mr: no role is the
creator: add `--role NAME=creator:LETTERS`". So the case cannot run, and
the implementer must stop. It also follows that AT52's and AT73's
condition "when the run has a `creator` role" (SPEC L23773, L23780) holds on
every run that makes kits.

**Fix.** Replace the third case with: "N's command with `--role
alice=cosigner:B` in place of `--role alice=creator:B`: exit 1, \"mr: no
role is the creator: add `--role NAME=creator:LETTERS`\" (`create` makes no
kit without a creator role, so AT52 and AT73 print on every run that makes
kits)".

## Minor (one line each)

- M-1 [fold] SPEC L22879-22881: "A card string or an ITEM after it is read as its value and refused (step 2)" is false for an `@<i>` ITEM, which is silently read as a held seat (row `fj3_held_values`). Fix: "an `@<i>` after it is read as a held seat, and any other ITEM or card string as a value that step 2 refuses". AT37 shows it, so this is a text-only defect.
- M-2 SPEC L23512-23513: AT48's <chain cards> "for each other card this run was given": when c is not the positional card, write "each card this run was given other than c, the positional card included, in the order given".
- M-3 SPEC L23030-23032: step 7 does not say whether its order is item-major or bullet-major, so `hot ms1@5` on N gives AT79 or the seat refusal. It fails closed, and needs two bad items in one run.
- M-4 SPEC §7 entry L28749-28753: the exit-2 list omits the "give the card's strings" refusal (step 2).
- M-5 SPEC L23269-23271: AT42 `root`'s "run again with `--destroyed root`", followed literally (appended), hits the both-forms refusal. Fix: "in place of `root`". It fails closed.
- M-6 SPEC L23122, L23137: a relative time lock under one day prints "older than 0 days" and "0 days after each deposit" (rounded down).
- M-7 TRACE L6658-6668: the fixture list omits S1P (used by `fj3_at48_no_path`) and HN1 (defined inline only).
- M-8 Run what you print: no row runs H-K's command with a `--retire-child B/24/I` value (the `hk_runs` row leaves it out), none runs AT48's second-form command, and `ms encode --phrase -` (the pages, AT66's route (a)) is run by no row.
- M-9 SPEC L23669: "Do not give it to `--root` (T10 refuses it)". T10 compares only seats carrying a fingerprint, so it does not refuse on a `--no-fingerprints` card. Fix: "(T10 refuses it on a card with fingerprints)".
- M-10 SPEC L22926-22927: "named" reaches the hot seat only through the "fills" rule (L22917-22918) when an item names its parent. Spell it out, "(… an item naming the hot parent's seed names the hot seat too)", and add HN `signer@0 --held @1` to `fj3_out_at49_at50_at51`, with no AT50 line for @2.
- M-11 SPEC L23519-23522: AT48's THEIR_SEEDS gloss has no form for a runner who holds only the hot device (Q1 B lets that runner say `--held @<h>`).
- M-12 A seatless hot parent cannot be named in `--held` at all, not only a root-made one (`mr-fold-j3-root-made-hot-only-parent`). HS with `--destroyed ms1@E --destroyed signer@E --held @2` gives a needless H-N successor. It fails toward a needless successor; widen that FOLLOWUPS entry.
- M-13 SPEC L22863-22875 / Build impact (1): `--card`'s clap shape (one value per flag) is not stated, as `--destroyed`'s is. If `--card` were variadic, `--card "<X>" ms1@2` would swallow the ITEM (it fails closed at decode).
- M-14 AT45's per-shape label ("take no address from shapes <ids>") and §7a step (0)'s card-wide "COMPROMISED: … take no address from it" disagree for a hot loss. Both are safe, but a kit gets two labels.

## Nit

- N-1 SPEC L22776-22777: "and its open questions" is stale (gap b).
- N-2 FOLLOWUPS `mr-fold-j3-build` Companion: "Q1 to Q3 are ruled" is stale (gap b).
- N-3 TRACE L6646-6648: the header still says rows "carry \"J3-OPEN Qn\" … written to the recommended option".
- N-4 FOLLOWUPS `mr-fold-j3-open-questions`: its title and **What** still say "Q1 to Q3" and "rec.".
- N-5 AT46's "seats none left only on signers" reads oddly (WORDING_REVIEW).

## Deferred minors in touched text, re-graded

- `mr-fold-j3-at41-empty-list` is now **I-3** (Important).
- `mr-fold-j3-held-merge-other-holder`, `mr-fold-j3-at46-as-counted` and `mr-fold-j3-root-made-hot-only-parent` (widen: M-12) stay Minor.
- The J2 entries J3 annotated (r1 M3/M16/N2, r2 M6/M7/M10, r3 M4/M6, r4 M4, `successor-consent-flags`) stay deferred. See the design concern on M16 below.

## Gap grades

- (a) Confirmed: Important, I-7 [row-text].
- (b) Both stale texts confirmed: Nits, N-1 and N-2.
- (c) Consequence item 1 (epoch 0 for every opening) is Important, I-5. Exit 0 for every triage, no tip check, chain warnings, AT36, AT45's date, the privacy form, the A skip, kit-line order, the journal page and §7a's several sets are correct as written. The carriers consequence is superseded by Q4 D (see I-1 and I-6).

## Create-input table (every command J3 prints or tells the user to run)

| command (where) | flags vs real CLI at this head | required inputs | result |
|---|---|---|---|
| AT48 `mr member <c> --network --shape --epoch E --slot S --for-spend --height H --time T --seeds … --keys … --seat-check … --card …` | all exist except `--card` (J1, listed new) | `<mr1>`, `--epoch`, `--slot`, `--height`, `--time` present | runs with mk1 plates (K1, K3); records refused (K3c): rows I-7, I-8 |
| Heir page `mr export MR1_CARD --card --network --seeds --keys --height --time` | all exist | `<mr1>` present | OK |
| Pages and §7a `mr lost-or-stolen MR1_CARD ITEM [root --root-letters LETTERS] --card … --held SEATS --network NET --height H --time T` | unbuilt; its own clap shape is consistent: `--held` `num_args(1..)` appended, positionals not required, `--destroyed` one value, `--height`/`--time` required, global `--network` | complete | OK (M-13: `--card`'s shape unstated) |
| AT57, AT66, journal page 1: `mr lost-or-stolen` with every card | partial by design | tip (clap), `--held` (AT33), `--root-letters` (AT34) completed by refusals | each refusal names the gap (`fj3_at66_completed_by_refusals`) |
| AT47 `mr create --supersedes … [--network] [--root-letters] [--room 16] [--root - --root-first-card --seat-map] --replace --keys --word1 --hot-child --retire-child --first-hot-child [--shapes] …` | `--network --room --root --seat-map --keys --word1 --hot-child --retire-child --first-hot-child --shapes --hot-record --hot-key --hot-parent-passphrase --hot-parent-fp --sibling --role` exist; `--supersedes --card --no-other-addenda --root-letters --root-first-card --replace` are J1/J2, listed new | tip, roles and sibling answer in "…" | the composition matches §5d parts 1 to 7 and J2's part 1b/3 order; I-4's case has no strings |
| AT48 gloss `bitcoin-cli getblockchaininfo` `blocks`, `mediantime` | Core RPC fields exist | — | OK |
| `ms encode --phrase -` (pages, AT66 route (a)) | exists, stdin | — | not run by any row (M-8) |
| `mr procedure <name>` pointers (restoring-from-the-root-plate, replacing-a-seat, a-new-set-when-letters-run-out, for-a-co-signer, for-an-heir, J3's seven) | J1 verb unbuilt; every name is a §5c/§5d/§5e/§5f page | — | OK |
| step 2's hint `mr lost-or-stolen MR1_CARD … ITEM …` | a hint, not a command | — | OK |

## Case table (rules, input cases → decided output; undecided cells in bold)

- Step 1/2 (`--held` reads values, Q5 B): `@0 @1` → one list; `--held @0 --held @1` → merged; `none @0` and `none none` → refused; `ms1@2` or an `mr1…` value → value refusal; an `@<i>` after `--held` → silently held (M-1). All decided.
- ITEM kinds × plain/`--destroyed`: every cell is decided by the L22889 table. `--destroyed @<i>`/`@<L>` → AT35. A hot-seat seat ITEM or the child letter → refused naming `hot`.
- Step 7 on an addendum without its base (Q6): every item except `mk1@`, `card`, `journal` and its new seats → refused; the new seats → runs, but **the live chain, <R> and AT47 are undecided (I-4)**.
- Verdict: wait-0 opening with no relative lock → AT38 "now"; wait 0 with a relative lock → AT38 "<spend> older than <n>"; otherwise → AT39 with an absolute <until>; no opening → AT39's second form. All decided (Q3 D); epoch choice I-5.
- Carriers and gone: ordinary seed, root-made seed with or without its `ms1@` named, `--held` seat, hot seat. **Hot seat with `--held @<h>` decided wrongly (I-1)**. **Root-made seed without `--root-letters` decided wrongly by the advice (I-6)**.
- AT43/AT41/AT46 when the live chain holds no affected seat: **undecided (I-3)**.
- AT44 `hot` line with the parent compromised: **decided wrongly (I-2)**.
- AT47 When: <R> empty → none; AT7 → AT7 form; check 3 → new-set form; letters short → AT17; root line (i), (ii), (iii). All decided except I-4.
- AT48: <U> now → no line; now to old deposits → first form; later → second form with its command; none → "No path …"; "With <letters>" excludes `T_c` and gone seats. Decided; openings optimistic (I-5).
- Chain: not-linked → exit 1; AT7, AT74 and chain-wide checks → warnings. Decided.

## Advice lens (each new or changed advice text, followed literally)

Problems found, by text:
- AT44 hot line: I-2.
- AT43 "counted as gone" re-run: runs (`fj3_destroyed_rerun_adding_held`, `fj3_carriers_held_signer`). Its root-mode case is I-6, and the hot seat has no re-run line (I-1).
- AT43 "then make a successor replacing seats": I-3.
- AT48 "you can sweep … sweep with `mr member …`": runs with plates (K1, K3). Its rows are I-7 and I-8, and its silence is I-5.
- AT42 root re-run: M-5.
- AT47 line 7 H-K `--retire-child` hint: follows §7a step (3); not run with a value (M-8).
- AT47 line 10 `--root-letters` placement: valid at any position in clap.

These texts produce no wrong card, no wrong seat binding and no unrunnable command, beyond the problems above: AT33, AT34, AT35, AT79, AT86, AT87, the Q6 refusal, the `--held` refusals, AT50, AT51, the destination rule (b)/(c), §7a step (3), and the root line.

## External facts checked

- BIP-85 derivation `m/83696968'/{app}'/{index}'` from the master key (§5f's compromised-seed paragraph): correct.
- BIP-68/112: relative locks count from the input's confirmation, the time form in 512 s units, as §5f's wait and "older than <n> blocks": correct. `member` itself prints "send once the UTXO has at least 52560 confirmations".
- Core `getblockchaininfo` `blocks`/`mediantime`: correct.

## Design concerns (ungraded, one line each)

- r1 M16/r2 M10 (a letter left out of `--root-letters`) now reaches a funds-safety verdict in J3. A stolen root's seat that the user leaves out is "assumed safe" and carried over by AT47 with the thief's key. O29 = A leaves no input to catch it, so the owner should decide whether AT50's "assumed safe" lines on a `root` run need a stronger warning.

C / I / M / N: 0 / 10 / 14 / 5
