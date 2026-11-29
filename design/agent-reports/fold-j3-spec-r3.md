r3: 0C/4I/6M/1N

# Fold J slice J3 spec, review r3 (independent, adversarial)

Branch `spec/fold-j3`, head `a4e34c5e`, base `0d0dea9b`. Scope: the whole J3
text (`git diff 0d0dea9b..HEAD` of SPEC, TRACE, FOLLOWUPS), with the r2 fold
(`fc3c0a18` + `c38594bb`, Opus high) read first. Reviewer: Opus, high.
Read-only; this file is the only edit. Line numbers are at `a4e34c5e`.

**Verdict.** Not yet Sonnet-proof: four Importants, no Critical. All four are
**[design]**; none is [row-text]. One is a residue of r2 I-1's fix (I-1,
[r2-fold]); three are pre-existing (I-2 undecided `--held` binding across
cards, I-3 the heir page's `mr member …`, I-4 AT48's sweep command leading
to `member`'s "migrate on spend" advice on a compromised shape).

**Fold accounting (r3).** Of the 4 I, 1 comes from the r2 fold
(`fc3c0a18`, Opus high): I-1, whose warning covers seat items and `--held`
but not `hot` (the r2 reviewer's fix text had the same scope; the fold
applied it faithfully). Of the 6 M, 5 come from the r2 fold (M-1 to M-5);
M-6 and N-1 are pre-existing. I-2 is pre-existing (consensus fold
`15f806e5`), made visible by the r2 warning's own wording. I-3 and I-4 are
[author] (`aa2e3d04` / `15f806e5`).

**r2 Importants, closure (4 of 4 closed as specified):**
- I-1: closed for seat ITEMs and `--held` seats (page L23636-23642, AT57
  L23875-23877, AT66 L23888-23892 and §5c, journal L23828-23829, §7a
  L31945-31947, warning L22978-22992, row `fj3_at48_r_empty` L6809 with
  the re-run). Residue: `hot` on a retired positional card (new I-1).
- I-2: closed. The older-epoch line prints the whole command
  (L23158-23162), "E and S" placement decided (L23602-23603, N-2's
  parenthetical L23156-23157), row `fj3_od_at43_reads_e_s` runs it
  (fold measured exit 0). The same "…" class survives in the heir page
  (new I-3).
- I-3: closed. e ranges over valid members, fallback E_s
  (L23145-23148); "sooner or later" and e ≠ e_s (L23154-23158); new row
  `fj3_od_e_s_past_slot_end`. I checked the fallback against §5
  L13317-13343: every `after()` of a kind shifts by that kind's Δ and
  `create` refuses a lock kind with no delta (measured: "mr: a time
  after() needs its delta, and the header carries none"), so no lock is
  constant in e except under a clamp at low epochs; the E_s fallback is
  reached only when the slot is exhausted, as the row shows.
- I-4: closed (L23374-23376; row `fj3_out_privacy_only`). Checked both
  removal orders on the template: <list> and <ids> empty gives "…
  because REASON)"; <list> empty only gives "…REASON); shapes <ids>
  stopped"; <ids> empty only gives "…; seats <list> compromised".

**What I ran.** `cargo build --locked -p mr-cli` in the worktree (target on
/scratch): `mr 0.1.0-dev (a4e34c5e)`. `mr --help`, `member --help`, `export
--help`. Fixture OD rebuilt in the scratchpad with TRACE's command (exit 0,
string `mr1q2qyyter2…mgty`, the fold's). Measured:
- `member <OD> --epoch 0 --slot 0 --for-spend … --keys "<P0>" "<P1>"` (no
  `--seeds`): exit 0, "path @1: the devices of your plates sign it; open
  now". The same with `--seeds` and no value: exit 2, "a value is required
  for '--seeds <seeds>...'".
- `member <OD> … --for-spend` stderr holds "migrate on spend: when you
  spend from an older epoch anyway, send the change and this member's
  other UTXOs to the current epoch at the same slot …" and its step (3)
  "DESTINATION is the address `mr address` gave". With `--compromised`
  added, on OD (no hot seat): exit 0, the migrate line replaced by
  "destination (§7a): never a member of a compromised card; …" and (a) to
  (c).
- `mr export <N> --network testnet --height … --time …` (no keys): exit 1,
  "mr: export needs the keys: --keys MK1_PLATES or --seeds SEEDS".
- A mixed-kind template with only `delta-blocks`: `create` exit 1 (above).
`mr lost-or-stolen`, `member --card`, `create --supersedes` are not built
at this head; the triage pins are checked by reading.

## Critical

None.

## Important

### I-1 [design] [r2-fold]: the retired-card warning omits `hot`, so a retired positional card still silently binds `hot` to the old child and the live hot seat is reported safe

**Where.** *The chain*, L22978-22992: the warning covers "each seat ITEM
and each `--held` seat @<i>"; `hot` is neither (step 7 L23073 defines a
seat ITEM as `@<i>`, `ms1@<i>`, `signer@<i>`). *What it computes*
L23109-23110: plain `hot` adds "the hot seat of `c` when `c`'s hot entry
names the positional card's hot child".

**Failure.** Chain HN → HN1 (an H-K successor: hot child 24/0 → 24/1, row
`fj3_compute_hot_child_match` L6761). The phone holding 24/1 is stolen. The
holder gives HN, the retired card, positionally (the step-2 refusal "give
the card's strings: `mr lost-or-stolen MR1_CARD … ITEM …`" does not say
which card; the page now does, but the r2 fold added the warning exactly
to catch this choice): `mr lost-or-stolen <HN> hot --card "<HN1>" --held
@0,@1 …`. `hot` binds to child 24/0: only HN's shape 1 is compromised;
HN1's hot seat is not in `T_c`. AT41 prints "no seat of the live chain
uses the hot device, so no successor is needed", AT47 does not print, and
EMERGENCY names "shape 1 of card <dHN>" only. HN1's shape 1, which the
thief's X1 spends alone now (the AT40 row's "X0 alone meets its
threshold" form), is never named. No warning prints, since no seat item or
`--held` seat is given. Not fail-closed: a wrong verdict on funds. By the
likelihood test it stays Important.

**Fix.** L22991-22992, replace "(a dropped seat, §5d *Dropping a seat*);
the run goes on (review r2 I-1)." with "(a dropped seat, §5d *Dropping a
seat*); and, in its place in step 7's order, for `hot` (plain or with
`--destroyed`) when the live chain has a hot seat whose child differs from
the positional card's (another parent, length or index): \"warning: card
<d> is retired: `hot` names its hot child <P>/<len>/<j> (letter <X>); the
live chain's hot child is now <P′>/<len′>/<j′> (letter <X′>): if the
device held <X′>, run this again with the live card <d′> as the card and
this one with `--card`\", <P>/<len>/<j> and <X> the positional card's hot
entry and child letter, <P′>/<len′>/<j′> and <X′> the live chain's; the
run goes on (review r2 I-1; review r3 I-1)." Add row `fj3_retired_hot_warning`:
HN positional with `--card <HN1's strings>`, `hot --held @0,@1`: exit 0;
stderr holds "warning: card <dHN> is retired: `hot` names its hot child
B/24/0 (letter X0); the live chain's hot child is now B/24/1 (letter X1):
if the device held X1, run this again with the live card <dHN1> as the
card and this one with `--card`"; (run what you print) HN1 positional with
`--card <HN's strings>`, `hot --held @0,@1`: exit 0, no stderr line holds
"is retired", AT47's hot line reads "… the next hot child of B, above
index 1, the stolen child's, …". Build impact (2) gains the `hot` line.

### I-2 [design] [pre-existing]: how `--held` binds on a card other than the positional card is undecided (seat number or seed), and the r2 warning asserts the seed reading the triage does not state

**Where.** `--held` L22933-22936: "the seats whose seed the runner holds
now … (card seats of the positional card …)". AT48 L23567-23570: "the seats
in `--held` (the runner's seats, <U>; …)", applied to "each compromised
shape" of every card given. *Carriers* L23126-23129: "no seat it fills,
other than the hot seat, is in `--held`". *Seats and seeds of an ITEM*
(L22915-22932) gives the cross-card rule for ITEMs only. The r2 warning
(L22981-22985) says "`--held @<i>` names its seat @<i>'s seed, <L>".

**Failure.** Chain N → S (seat @2 F → H). Later B is stolen. Carol, who
now holds H, follows the page: S positional, `--card "<N>"`, `ms1@0 --held
@2`. N's shape 0 (2 of {B, C, F}) is compromised. Read by seat number,
<U> on N is {@2} = F: AT48 prints "you cannot sweep shape 0 of card <dN>
now with the seeds you hold. With C as well …", and its `mr member <N>
… --seeds THEIR_SEEDS` fails to sign with H. Read by seed, <U> on N is
empty: "With C and F as well …". With N positional (retired) and `--held
@2`, the number reading makes S's @2 (H) held while the warning just said
the run reads `--held @2` as F, so the triage contradicts its own warning;
and when the number reading gives <U> an opening now on S, AT48 prints no
line for that shape at all. Two Sonnet builds print different AT48 lines
and different `--keys` advice; an implementer must choose.

**Fix.** After L22948 ("… a seat the parent's seed fills."), add: "On each
card given, a `--held` seat stands for its seed (*Seats and seeds of an
ITEM*): the runner's seats on a card `c` are the seats of `c` that a held
seat's seed fills there, and `c`'s hot seat when `@<h>` is in `--held` and
`c`'s hot entry names the positional card's hot child, or a held seat's
seed is `c`'s hot parent; so a held seat number whose letter differs on
`c` holds nothing on `c` (review r3 I-2). <U> (AT48) and *Carriers*' \"a
seat it fills … in `--held`\" read `--held` this way." Add row
`fj3_held_binds_by_seed`: S positional with `--card <N's strings>`,
`ms1@0 --held @2`: exit 0; AT48 for N's shape 0 reads "you cannot sweep
shape 0 of card <dN> now with the seeds you hold. With C and F as well
(from their holders or the estate), you can sweep it now by its 2 of {B, C,
F} path."; no AT48 line for "shape 0 of card <dS>" holds "F".

### I-3 [design] [pre-existing]: the heir page prints `mr member … --for-spend`, which cannot run as printed

**Where.** Procedure 7, "An heir finds a chain in the kit", L23820-23822:
"sweep it to the live card with `mr member … --for-spend` on the card that
holds it." J3 text (`aa2e3d04`, absent at `0d0dea9b`), printed by `mr
procedure an-heir-finds-a-chain-in-the-kit`; no row runs it
(`fj3_proc_page_heir_chain` L6828 runs only the `export` command).

**Failure.** The same class as r2 I-2: "…" is read by `member` as a card
string; `--epoch`, `--slot`, `--height` and `--time` are required (measured
usage: `mr member [OPTIONS] --epoch <E> --slot <S> --height <H> --time <T>
<mr1>...`), and the page never says that E, S and the shape come from
`export`'s scan. `export` prints a ready stem only as a seating label
(SPEC L30796-30804), not for a single decided seating. The page also names
no destination; `member --for-spend`'s own output then says "DESTINATION is
the address `mr address` gave" and "migrate on spend: … send … to the
current epoch at the same slot" of the retired card (measured), the
opposite of "to the live card". A printed command that fails as printed:
Important.

**Fix.** L23820-23822, replace "sweep it to the live card with `mr member
… --for-spend` on the card that holds it." with "sweep it to the live
card: run `mr member CARD --network NET --shape K --epoch E --slot S
--for-spend --seeds \"YOUR_SEED\" --keys KIT_PLATES --height H --time T`,
CARD the strings of the card that holds it, E, S and K the epoch, slot and
shape where `export` found it (`--shape K` only on a card with two or more
shapes), and send it to an address `mr address` gives on the live card,
never to the card that held it (its \"migrate on spend\" line does not
apply)." Extend `fj3_proc_page_heir_chain`: (run what you print) the
command for Bob's kit with CARD = N's strings, NET testnet, K = 0, E = 0,
S = 0, YOUR_SEED seed C's words, KIT_PLATES the B-plate and the F-plate:
exit 0, its path list names a path with "your seeds sign it".

### I-4 [design] [pre-existing]: AT48's sweep command on a compromised shape prints `member`'s "migrate on spend" advice, which sends the funds back to the compromised shape

**Where.** AT48, L23571-23583: both forms print `mr member <c's strings> …
--for-spend …` with no `--compromised`; the older-epoch line copies it
(L23158-23162). §7 `member` L29679-29681 and §7a L32071-32082: `member
--for-spend` prints "migrate on spend" on every run of a card with an epoch
axis "except with `--compromised`, which prints the destination rule … in
its place". §7a L31932-31933 (hot loss): "pass `--compromised` to every
`mr member` … on it".

**Failure.** OD, `signer@0 --held @1` (row `fj3_od_at48_reads_e_s`): the
runner runs AT48's command at E = 0 to sweep. Its stderr (measured on OD)
says "DESTINATION is the address `mr address` gave" and "migrate on spend:
… send the change and this member's other UTXOs to the current epoch at
the same slot … in the same transaction". Both point at OD's shape 0,
whose B path the thief spends alone. Nothing in the triage names a
destination (AT41 says only "take no address from shapes <ids>"); the
destination is on a page the runner may not open. On a `hot` loss
(`fj3_at48_text`, HN shape 1) the command also contradicts §7a's own
"pass `--compromised`". Following the printed command's output literally
moves funds into a key set the thief holds: not fail-closed, Important.

**Fix.** (a) AT48 L23575 and L23581, and the older-epoch line L23159
when it follows an AT48 line: print `--for-spend --compromised` in place
of `--for-spend` (the measured run: `member --compromised --for-spend`
prints the destination rule "never a member of a compromised card; …" and
no migrate line, also on a card with no hot seat). (b) The "E and S" line,
L23615, after "when you run it": "; sweep what is in a shape of the sweep
order only to a destination `mr procedure
a-seed-plate-or-signer-is-stolen` step 3 names, never to a card this run
names in its sweep order". Extend `fj3_od_at48_reads_e_s` and
`fj3_at48_member_runs`: the printed command holds `--for-spend
--compromised`; (run what you print) it exits 0 and its stderr holds
"destination (§7a): never a member of a compromised card" and no line
starting "migrate on spend". (If the owner prefers a non-hot wording of
the destination rule for a seed theft, that is a wording follow-up; (a)
is safe as measured.)

## Minor (one line each)

- M-1 [r2-fold] L23154-23162: the older-epoch line prints once, bound to the first changed line's card and `--shape`; on a `--destroyed` run (no AT48 command) with two epoch-dependent shapes, a deposit on the second at an epoch ≠ e_s gets a command naming the first shape, and `member` prints that shape's paths. Conditions: gone seats, two or more epoch-dependent shapes, a deposit on the second away from e_s; no UTXO is found by the wrong descriptor. Fix: "print once per shape".
- M-2 [r2-fold] "E and S" L23606-23612: no fill for THEIR_SEEDS when the runner holds none (`--held none`), reached only by the older-epoch line after an AT43 line; typed empty, `--seeds` exits 2 (measured), while `member` runs with plates alone (measured exit 0). Fails closed naming `--seeds`. Conditions: `--held none`, a gone seat on an epoch-dependent shape. Fix: "leave `--seeds` out when you hold no seed".
- M-3 [r2-fold] First-steps page L23638-23640: "which `mr export` with every card names live" is completed only by refusals (measured "mr: export needs the keys: --keys MK1_PLATES or --seeds SEEDS", then the tip); no row runs it. Fails closed.
- M-4 [r2-fold] Warning L22978-22992: for a seat ITEM or `--held` seat the retired positional card lacks but the live chain has (an addendum's seat), <L> is undefined; step 7 then refuses "card <d> has no seat @<i>". Conditions: retired card positional, a seat only the live chain has. Fails closed.
- M-5 [r2-fold] Run what you print: `fj3_at48_r_empty`'s `--destroyed` case pins two warnings but runs no re-run, and no row pins a `--held` warning (a held seat whose letter differs on the live chain).
- M-6 [pre-existing] Procedure 2 step 2, L23688-23690: "`mr member … --for-spend` also prints …" is descriptive, not an instruction, but gives the runner no command form; I-3's fix text could be pointed to.

## Nit

- N-1 [pre-existing] L22845: BIP-85's BIP-39 application path is `m/83696968'/39'/{language}'/{words}'/{index}'`; "`m/83696968'/{app}'/{index}'`" compresses it. The claim it supports (every child of the seed is derivable) holds.

## Deferred minors in touched text, re-graded (fc3c0a18 changed their text)

- r2 M-3 (§7a has no `--network`): the fold rewrote the sentence (L31945-31947) and still leaves it out. Stays Minor: a non-main set on the default gets coin-type-0 paths, and the successor `create --network main` then refuses a tpub; two conditions (non-main set, §7a rather than the page).
- r1 M-2 (AT48's <chain cards> when c is not the positional card): the older-epoch line now copies "<chain cards> as in AT48", widening the reach; still fails closed or is harmless (a card given twice or the positional left out of `member`'s optional chain). Stays Minor.
- r1 M-11 (THEIR_SEEDS for a runner holding only the hot device): the "E and S" line was touched; unchanged otherwise; stays Minor (see M-2 for the empty fill).
- r2 M-7 (step 7's <item> for a `--held` seat out of range): the warning now fixes a `--held` seat's <item> as `` `--held @<i>` ``, which gives step 7 a precedent; still undecided there, fails closed. Stays Minor.
- `mr-fold-j3-at46-as-counted` and r1 N-5 (AT46 touched by I-4): stay Minor and Nit.
- `mr-fold-j3-held-merge-other-holder` (AT48 touched): stays Minor.
- None is now C or I.

## Create-input table (commands J3 prints or tells the user to run)

| command (where) | flags vs binary/spec | required inputs | result |
|---|---|---|---|
| `mr lost-or-stolen MR1_CARD ITEM --card OTHER_CARD --held SEATS --network NET --height H --time T` (page 1; pages 3, 5) | verb unbuilt; shape consistent (positional split by `mr1`, `--held` `num_args(1..)` stops at `--network`) | complete | rows `fj3_proc_page_*`; MR1_CARD the live card (r2 I-1) |
| AT57, AT66, journal page 1 (partial) | — | completed by AT33, AT34 | `fj3_at66_completed_by_refusals` |
| §7a `mr lost-or-stolen MR1_CARD hot` + `--card`, `--held`, tip | — | no `--network` (r2 M-3) | `fj3_recipe_hot_command` |
| first-steps "which `mr export` with every card names live" | `export` needs `--keys`/`--seeds` and tip | partial | refusals complete it (M-3) |
| AT48 `mr member <c> --network --shape --epoch E --slot S --for-spend --height H --time T --seeds … --keys … KIT_SEAT_CHECKS <chain cards>` | exist but `member --card` (J1, new) | complete | runs; **its output's destination advice (I-4)** |
| older-epoch line, same command | as AT48 | `--seeds` empty with `--held none` (M-2) | run by `fj3_od_at43_reads_e_s`, `fj3_od_e_s_past_slot_end` |
| r2 warning's re-run (swap the cards) | no flag change; cards before `--held` | complete | run in `fj3_at48_r_empty` (first case only, M-5) |
| AT47 `mr create --supersedes …` and root line (`--root - --root-first-card --seat-map`) | J1/J2 flags listed new; T16 satisfied (`--seat-map` printed) | "…" defined | rows `fj3_at47_*_runs` |
| heir page `mr export … --seeds --keys --height --time` | exist | complete | `fj3_proc_page_heir_chain` |
| heir page `mr member … --for-spend` | "…" is not an argument | none | **fails as printed (I-3)** |
| `member --compromised --for-spend` (destination rule) | exist | complete | measured exit 0 |
| re-runs (`--held`, `--root-letters`, without `--destroyed`, `--destroyed root`) | as r2 found | — | unchanged since r2 (r1 M-5, r2 M-5 deferred) |

No early usage check pre-empts an intended refusal: step 2 runs before
decode, AT33/AT34 after it; the warning prints at step 6, before step 7's
refusals, and changes no exit code.

## Case table (decided output per input; undecided cells in bold)

- **Retired positional card × item kind.** Seat ITEM or `--held` seat,
  letter differs on the live chain → warning, run goes on (decided). Same
  letter → no line. Seat the live chain dropped → no line. **`hot` with a
  different live child → no warning, wrong verdict (I-1).** Letter items,
  `root`, privacy items → no binding issue (letters and `--root-letters`
  are explicit). **Seat only on the live chain → <L> undefined, then
  refused (M-4).**
- **`--held` on a non-positional card.** **Seat number or seed:
  undecided (I-2).**
- **e_s.** Some valid e with every lock unreached → lowest such e; none →
  E_s; a member with no absolute lock → e = 0 (vacuous). Decided.
- **Older-epoch line.** Some valid e ≠ e_s changes the first AT43/AT48
  line → once, after it; none → no line (past-slot-end row). Decided.
  **Second shape's deposits: command names the first shape (M-1).**
- **"E and S" placement.** First command-printing line, the older-epoch
  line included; older-epoch before "E and S" when both follow one line.
  Decided.
- **AT46.** <list> × <ids> empty/non-empty: all four forms decided (I-4
  closed).
- **AT48 command's destination.** **None given; `member` prints the
  migrate advice for the compromised shape (I-4).**
- **Heir page sweep.** **Command unrunnable, no destination (I-3).**

## Advice lens

- r2 warning, followed literally: the re-run binds seat items and `--held`
  to the live chain; correct. It never reaches `hot` (I-1).
- First-steps page "the live card … which `mr export` … names live":
  correct choice of card; the `export` pointer needs refusals (M-3); the
  addendum clause gives a card that carries every seat (Q6 with the base
  given).
- Older-epoch line: runs (measured by the fold at E = 0, 1, 9493); empty
  seeds fill (M-2); one shape only (M-1).
- AT48 commands: run, but their output's "migrate on spend" and
  DESTINATION gloss send funds to the compromised shape (I-4).
- Heir page: unrunnable `mr member …` (I-3).
- AT46's I-4 forms, AT41's empty form, AT42/AT44 hot forms: correct.

## Run what you print

Run by rows (new or changed by r2): `fj3_at48_r_empty` (the seat-item
re-run), `fj3_od_at43_reads_e_s`, `fj3_od_at48_reads_e_s`,
`fj3_od_e_s_past_slot_end`, `fj3_proc_page_first_steps` (live card),
`fj3_at66_completed_by_refusals`. Text-only: the `--destroyed` warnings'
re-run and any `--held` warning (M-5), the first-steps `mr export` pointer
(M-3), the heir page's `mr member` (I-3), and the r2 list's remedies
(deferred).

## External facts checked

- BIP-379: `after(n)` needs 1 ≤ n < 2³¹ (SPEC §5 L13328-13331); height
  locks below 500,000,000: E_0 = 9,493 at 499,951,080 is consistent.
- BIP-65/113 (Core `IsFinalTx`): a height lock n is final at tip + 1 when
  n ≤ tip; a time lock needs n < MTP (deferred r2 M-2, unchanged).
- BIP-68/112: `older(52560)` < 65,536 blocks; 512 s time units. Correct.
- BIP-85: N-1.
- Core `getblockchaininfo` `blocks`, `mediantime`: exist.

## Design concerns (ungraded, one line each)

- `hot` names only the positional card's child (L23109-23110), while §7a treats every child ever on the lost device as the thief's; a device that held two children of one chain has the older card's shapes unreported.
- A rule that binds seat items and `--held` to the live chain by default (r2's design concern) would remove I-1's and I-2's class instead of warning about it.

C / I / M / N: 0 / 4 / 6 / 1
