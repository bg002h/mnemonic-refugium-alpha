# Fold J3 spec: J3-OPEN-R3 Q1, architect answer (Fable)

Head `0aab68c8` (`mr 0.1.0-dev (0aab68c8)`), branch `spec/fold-j3`,
worktree `/scratch/code/shibboleth/mr-fold-j3`. Nothing edited but this
file; nothing committed. The other architect's report was not read.

## Pick: B

`--for-spend --compromised` whenever the shape of the line the older-epoch
line follows is a compromised shape (one in the sweep order), after an
AT43 line as after an AT48 line; plain `--for-spend` after an AT43 line of
a shape that is not compromised.

**Decisive reason.** The flag's only effect on a `--for-spend` run is
which destination advice `member` prints (measured below): without it,
"migrate on spend: … send the change and this member's other UTXOs to
the current epoch at the same slot"; with it, "destination (§7a): never a
member of a compromised card; …" (a)-(c) and no migrate line. What the
runner does next is paste the printed command and follow its stderr. So
the flag must track exactly the property that makes the migrate advice
wrong: the shape's current epoch is a key set `T_c` spends. That is "the
shape is compromised", a property of the shape, not of which triage line
(AT43 or AT48) happened to print first.

- **A prints a wrong destination.** On OD with `signer@1 --destroyed ms1@0
  --destroyed signer@0 --held @1` (the existing fixture, no new one
  needed: shape 0 has a `T_c` seat (@1), a gone seat (@0) and a surviving
  path with an absolute lock (C's `after(999000)`)), AT43 prints "shape 0:
  frozen until height 1,051,560, then spendable by C (its C path)" before
  any AT48 line; member (0, 0) changes it (open now at epoch 0), so the
  older-epoch line follows that AT43 line for shape 0, which is in the
  sweep order (AT38 names it: the thief's C spends member (0, 0) now).
  Under A its command is plain `--for-spend`, and that command's stderr
  (measured, E = 0: exit 0, 1 line starting "migrate on spend") tells the
  runner to send the change to shape 0's current epoch, which the thief
  spends. Same failure class as review r3 I-4, same fix.
- **C over-applies the flag.** A shape with no seat of `T_c` is one the
  thief has no key in; its migrate advice (same shape, current epoch) is
  the normal owner's advice and sends nothing to the thief. C would print,
  for such a shape, the destination rule "never a member of a compromised
  card", telling the holder to abandon a shape nothing in the triage
  stops (AT41 names only the compromised shapes; AT46's "shapes <ids>
  stopped" likewise), and would make the flag for shape 1 depend on
  whether shape 0 on the same card is compromised: a rule no reader can
  reconstruct from the line it is printed under. It also contradicts the
  accepted row `fj3_od_at43_reads_e_s` (a `--destroyed`-only run prints
  plain `--for-spend` and its migrate line after an AT43 line of a
  gone-seat shape), which C leaves plain only because no sweep order
  exists on that run.
- **B prints no wrong card and no failing command.** The command differs
  from AT48's by nothing but the flag AT48 already prints; `--compromised`
  is a bare `#[arg(long)]` bool on `member` (`crates/mr-cli/src/member.rs`
  L77-79) with no clap conflict, and its only early check is "refuses
  unless `--for-spend`" (L106), which the printed command satisfies; the
  keys check (L100) precedes it and is met by THEIR_SEEDS/KIT_PLATES as
  before. No `…` is in the command.
- A variant D (flag on whenever any plain item is given, run-wide) was
  considered and rejected: simpler to state, but it is C with a wider
  reach and the same false "abandon this shape" advice.

## Machine-settled (commands run: 15; `cargo build --locked` exit 0, 2.21 s)

Binary `target/debug/mr` in the worktree (`target/` stays there), `mk
0.13.0`. Seeds and records from `mr-check-scratch/fx/N.sh`; fixtures
rebuilt in the scratchpad. Tip `--height 1000000 --time 1900000000`. (Eight
further invocations were misfires of my harness, not of `mr`: four `member`
runs refused at exit 1 "string 1 of a 2-string mk1 plate, given without
the plate's other strings" until both plate strings went in one quoted
value, and four with N's strings mis-extracted; they are not counted.)

- **OD** (TRACE's command: `create --network testnet --shapes OD.shapes
  --seat-map B,C --keys @0=B0r0 @1=C1r0 --role alice=creator:B --role
  bob=heir:C --no-other-cards-on-these-paths` with the tip): exit 0,
  string `mr1q2qyyter2scsqzyh40veqyppqqxpxpgnxjakqq08evqhsjxce4v2m2ysrxu46sepra64mgty`,
  "slot 0: the @1 path opens at height 1,051,560 (≈ 2031-02-02)"; its
  "kit mk1 plate for seat @0" `mk encode` line: exit 0, a 2-string plate
  (`mk1qpw4hmpqqsq… mk1qpw4hmppgld…`), given as one quoted value.
- **`mr member <OD> --network testnet --epoch E --slot 0 --for-spend
  [--compromised] --height 1000000 --time 1900000000 --seeds "<seed C>"
  --keys "<OD plate @0>"`** (the older-epoch line's command with S = 0,
  THEIR_SEEDS C, KIT_PLATES the @0 plate, no KIT_SEAT_CHECKS):

  | E | flag | exit | path line | "migrate on spend" lines | "destination (§7a)" lines | heir line |
  |---|---|---|---|---|---|---|
  | 0 | plain | 0 | "path @1: your seeds sign it; open now" | 1 | 0 | 1 |
  | 0 | `--compromised` | 0 | "path @1: your seeds sign it; open now" | 0 | 1 | 0 |
  | 1 | plain | 0 | "path @1: your seeds sign it; opens 2031-02-02 (322 days)" | 1 | 0 | 1 |
  | 1 | `--compromised` | 0 | "path @1: your seeds sign it; opens 2031-02-02 (322 days)" | 0 | 1 | 0 |

  The plain migrate line, verbatim: "migrate on spend: when you spend from
  an older epoch anyway, send the change and this member's other UTXOs to
  the current epoch at the same slot (slot 0 when `mr address` refuses
  that slot as open, §7a) in the same transaction; migrate in a low-fee
  period after the new epoch opens, not at the deadline; a consolidating
  sweep links this member's UTXOs on chain and, in `wsh`, reveals the heir
  key and deadline". With `--compromised`: "destination (§7a): never a
  member of a compromised card; always a place where a path of your own
  cold keys is open from the moment the funds arrive and no key of the
  lost device can spend, in this order:" then (a), (b), (c), the race
  line and the "never a member whose remaining paths are only an heir's"
  line; step (3)'s gloss reads "DESTINATION is a place the destination
  rule below names, never an address of this card" (plain: "DESTINATION
  is an address of a wallet of your own, never this card's"). Both forms
  print "warning: key @1 alone spends now". No "cheap hot wallet" line
  (OD has no hot entry).
- **N** (`N.sh`'s `create` args, `--hot-cold-seed`): exit 0, the strings
  `N_CARD` gives; Bob's plates for @0 (3 strings) and @2, exit 0 each.
  `mr member <N> --network testnet --shape K --epoch 0 --slot 0
  --for-spend [--compromised] <tip> --seeds "<seed C>" "<seed F>" --keys
  "<B-plate>"`: K = 1 plain: exit 0, "path @1: your seeds sign it; opens
  328 days after each UTXO confirms", 0 migrate lines (epoch-less card),
  1 heir line; K = 1 `--compromised`: exit 0, same path line, 0 migrate,
  1 destination, 0 heir; K = 0 plain: exit 0, "path 2 of @0, @1, @2: your
  seeds sign it; open now", 0 migrate, 0 destination; K = 0
  `--compromised`: exit 0, 0 migrate, 1 destination. So on an epoch-less
  card the flag changes only the destination gloss: B is harmless there
  and A/B/C do not differ in exit code anywhere.
- Not run: `mr lost-or-stolen` (not built at this head); the AT43 and
  older-epoch lines of the row below are pinned from the spec's rules, as
  `fj3_od_at43_reads_e_s`'s are.

## Replacement text

**SPEC §5f *What it computes*, Paths bullet, L23187-23191.** Replace, from
"and `--for-spend --compromised` in place of" to the marker, with:

> and `--for-spend --compromised` in place of `--for-spend` when the
> shape of the line it follows is a compromised shape (every AT48 line's
> is; an AT43 line's is when it is in the sweep order), so that `member`
> prints the destination rule and not the migrate-on-spend advice, which
> names that shape's current epoch (review r3 I-4; J3-OPEN-R3 Q1, option
> B);

so the sentence reads "… for the shape of the line it follows (review r1
I-5; review r2 I-2, I-3), and `--for-spend --compromised` in place of
`--for-spend` when the shape of the line it follows is a compromised
shape (every AT48 line's is; an AT43 line's is when it is in the sweep
order), so that `member` prints the destination rule and not the
migrate-on-spend advice, which names that shape's current epoch (review
r3 I-4; J3-OPEN-R3 Q1, option B); a valid member (e, s), e ≠ e_s, could
change a line when …". The `<!-- J3-OPEN-R3: Q1 -->` marker goes.

**SPEC Build impact (5), L10211-10213.** "and AT48 (Q2; its command and
the older-epoch line's after an AT48 line with `--for-spend
--compromised`, and the "E and S" line's destination clause, review r3
I-4)" becomes "and AT48 (Q2; its command with `--for-spend --compromised`,
the older-epoch line's with it whenever its shape is compromised
(J3-OPEN-R3 Q1, option B), and the "E and S" line's destination clause,
review r3 I-4)".

**SPEC §5f "J3-OPEN-R3 questions" paragraph, L24072-24093.** After "A
(written), as review r3 gives it: … only when the line it follows is an
AT48 line;" the option B clause gets the decision mark in the paragraph's
own style: "**B (decided 2026-10-14 by Opus+Fable agreement
(fold-j3-r1-open-architect-{opus,fable}.md … r3-open-architect-{opus,fable}.md);
written)**" (the controller fills the agreement as it stands), and the
clause "(no row runs it yet: it needs a fixture whose shape has a seat of
`T_c`, a gone seat and a surviving path with an absolute lock, such as
…`--held @2`)" becomes "(row `fj3_od_at43_compromised_older_epoch`: OD
has such a shape when `signer@1` is named plain and `@0` is gone)". The
"nothing beyond review r3's fix text is applied for it" clause in the
paragraph's lead goes once the text above is written.

**TRACE `fj3_od_at43_reads_e_s` (L6820).** Its parenthetical "(printed
once; no `--compromised`: it follows an AT43 line, review r3 I-4)" becomes
"(printed once; no `--compromised`: no plain item is given, so shape 0 is
not compromised; J3-OPEN-R3 Q1, option B)". Nothing else in the row
changes; its "run what you print" (plain command, stderr holds a line
starting "migrate on spend") stays and is re-measured above (E = 0
plain: exit 0, 1 migrate line).

**TRACE new row**, after `fj3_od_at43_reads_e_s`:

| §5f | L23189 | "when the shape of the line it follows is a compromised shape" | (J3-OPEN-R3 Q1, option B) OD, `signer@1 --destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0; AT37 "you hold seats @1"; AT38 "EMERGENCY. Whoever holds the signer holding C can spend shape 0 now without anyone else: C alone meets its threshold. Sweep shape 0 first." (member (0, 0)'s lock, 999,000, is reached at the tip); AT43's lines, in this order: "shape 0: frozen until height 1,051,560, then spendable by C (its C path)" (read at (e_0, 0), e_0 = 1; @0 is gone, @1 is held), then, since shape 0 is in the sweep order, "a deposit at another epoch may open sooner or later: run `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths" (printed once, with `--compromised`: it follows an AT43 line of a compromised shape), then the line starting "E and S: " and ending "never to a card this run names in its sweep order" (the older-epoch line is the first to print the `mr member` command; review r2 N-2), "then make a successor replacing seats @0", the seat @0 "counted as gone" line as `fj3_od_at43_reads_e_s`'s; later AT48 "you cannot sweep shape 0 now with the seeds you hold. Its C path opens to you at height 1,051,560; then sweep it with `mr member <OD's strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`." with no second "E and S" line and no "as well" clause (C is in `T_c`); exactly one line of the run starts "a deposit at another epoch", and every `mr member` command the run prints holds `--for-spend --compromised`; no line starts "sweep shape 0"; (run what you print) the older-epoch line's command with E = 0, S = 0, THEIR_SEEDS "<seed C's words>", KIT_PLATES OD's kit plate for seat @0 (its two strings in one quoted value) and no KIT_SEAT_CHECKS: exit 0, "path @1: your seeds sign it; open now", its stderr holds "destination (§7a): never a member of a compromised card" and no line starts "migrate on spend"; the same with E = 1: exit 0, "path @1: your seeds sign it; opens 2031-02-02 (322 days)", the destination line, no migrate line | O | FJ3 | fj3_od_at43_compromised_older_epoch | |

The quote "when the shape of the line it follows is a compromised shape"
is a substring of the replacement text above, so
`scripts/trace-quote-check.py` holds it without an allowlist entry; the
row's `mr member` runs are the four OD runs measured above.

No change to AT48's two forms, the "E and S" line, `fj3_at48_text`,
`fj3_at48_member_runs`, `fj3_od_at48_reads_e_s` or
`fj3_od_e_s_past_slot_end` (every one already prints or runs
`--for-spend --compromised` after an AT48 line, or plain `--for-spend`
on a run with no plain item).

## Case table: the line the older-epoch line follows → its command under B

| the line it follows | when it arises | shape compromised? | command printed |
|---|---|---|---|
| AT43 line of a shape in the sweep order | a plain item and a `--destroyed` item; the shape uses a seat of `T_c` and a gone seat; AT43 prints at step 5, before AT48 at step 10 | yes | `… --for-spend --compromised …` (A: plain, prints "migrate on spend" into the thief's key set) |
| AT43 line of a shape not in the sweep order | no plain item (`fj3_od_at43_reads_e_s`), or a plain item whose `T_c` fills no seat of this shape; the shape uses a gone seat | no | `… --for-spend …` (C: `--compromised` when another shape of the card is in the sweep order) |
| AT48 line | a plain item; a compromised shape <U> cannot sweep in full now | yes, always (AT48 prints only for compromised shapes) | `… --for-spend --compromised …` (as review r3 I-4 folded) |
| any other line | none: the rule prints "after the first AT43 or AT48 line that a valid member (e, s), e ≠ e_s, could change"; AT38/AT39 read the least over (0, s), and the "sweep … now", "then make a successor" and "counted as gone" lines are not per-shape AT43 lines | — | no older-epoch line |

In every row the command passes clap (`--compromised` a bare flag, no
conflicts) and `member`'s early checks (`--for-spend` given; keys given),
exits 0 as measured on OD and N, names the card of the line it follows
(unchanged from review r2 I-2), and holds no `…`.

## Out of scope (held for r4)

- After an AT43 line of a non-compromised gone-seat shape (plain command,
  rows `fj3_od_at43_reads_e_s` and the second case above), `member`'s
  "migrate on spend" names that shape's current epoch on a card AT47 is
  about to retire (<R> non-empty); not wrong for the thief's reach, but
  the funds stay on a card the triage replaces. Pre-existing (review r2
  I-2 accepted it); one line.
- The destination rule's wording ("no key of the lost device") is hot-loss
  wording printed on a seed theft; review r3 I-4 already filed it as a
  wording follow-up.
- OD's "kit mk1 plate for seat @0" is a 2-string plate; TRACE's "one
  quoted value" phrasing holds, and the fold report's OD runs passed it
  that way, but a row that says "the plate" without "its two strings"
  invites a runner to paste one string (refusal "string 1 of a 2-string
  mk1 plate …", exit 1, fails closed).
