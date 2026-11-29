# Fold J3 spec: review r2 fold (Opus, high)

Input: `design/agent-reports/fold-j3-spec-r2.md` (r2: 0C/4I/7M/3N, head
`2e88f1e0`). Branch `spec/fold-j3`, base of this fold `ebbf89db`.

**SHAs.** (a) SPEC + TRACE + WORDING_REVIEW `fc3c0a18`; (b) FOLLOWUPS
`c38594bb`; (c) this report (the commit that adds it).

**Outcome.** 4 Importants, all applied in full with the reviewer's fix
text (I-1, I-2, I-3, I-4). N-2 and N-3 applied (one line each, no
decision changed). M-1 to M-7 and N-1 deferred to FOLLOWUPS
`mr-fold-j3-spec-r2-deferred-minors` (`deferred-minor`, owning phase the
J3 plan). **0 STOPs**: no `J3-OPEN-R2` marker, so §5f gains no "J3-OPEN-R2
questions" paragraph. No J1/J2 text, J3-OPEN or J3-OPEN-R1 ruling is
changed.

## Per finding

Line numbers are at `fc3c0a18`.

| id | applied / STOP | where (after the fold) | note |
|---|---|---|---|
| I-1 (a) | applied | SPEC first-steps page L23638-23642 | the reviewer's parenthesis verbatim |
| I-1 (b) | applied | SPEC AT57 L23875-23877; AT66 §5f L23888-23892 and §5c L20129-20133; journal page 1 L23828-23829; §7a L31945-31947 | "(the live card as the card, each other with `--card`)"; §7a "MR1_CARD the live card, with every other card …" |
| I-1 (c) | applied | SPEC §5f *The chain*, last sentence, L22978-22992 | the reviewer's warning text verbatim; fill rules and order beyond-literal (below) |
| I-1 (d) | applied | TRACE `fj3_at48_r_empty` L6809 | the warning pinned; the printed re-run as a case (S positional, `--card <N's strings>`, `ms1@2 --held @0`: exit 0, no "is retired" line, AT41 ends "then make a successor replacing seats @2") |
| I-2 | applied | SPEC *Paths* L23154-23165; AT48's "E and S" lead L23602-23603; TRACE `fj3_od_at43_reads_e_s` L6818, `fj3_od_at48_reads_e_s` L6817 | the line prints the whole command, its parts as AT48's; "E and S" follows it when it is the first to print the command; the run below |
| I-3 | applied | SPEC *Paths* L23144-23148 (e over valid members, else E_s) and L23154-23165 ("another epoch", "sooner or later", e ≠ e_s); TRACE new row `fj3_od_e_s_past_slot_end` L6819; `fj3_od_*` pins updated | the run below |
| I-4 | applied | SPEC AT46 L23370-23377; TRACE `fj3_out_privacy_only` L6774 | the reviewer's clause verbatim |
| N-2 | applied | SPEC *Paths* L23157-23158 | "(so before AT48's "E and S" line when "E and S" has not printed yet; review r2 N-2)" replaces "(and so before AT48's "E and S" line)" |
| N-3 | applied | SPEC procedure 2 L23727 | "(`create` prints it as child LEN/I of P (letter X))", J1's line form (SPEC L20819) |
| N-1 | deferred | FOLLOWUPS `mr-fold-j3-spec-r2-deferred-minors` L3742 | not one line: it needs a new two-seat row |
| M-1 … M-7, design concern | deferred | FOLLOWUPS `mr-fold-j3-spec-r2-deferred-minors` | owning phase the J3 plan |

Factual syncs, no design choice: status block's r8 I-3 (4) quote
(L10134-10135) now reads "the live card as the card"; Build impact (2)
(L10191-10192) names the retired-card warning; FOLLOWUPS `mr-fold-j3-build`
lines (2), (3), (4), (6), (8) and (11) name what r2 changes for the build.
TRACE `fj3_proc_page_first_steps` (L6823) notes S is the live card and
pins no "is retired" line; `fj3_at66_completed_by_refusals` (L6831) takes
AT66's new text as its quote and notes AT57 and the journal's page 1 give
the same partial command. WORDING_REVIEW J3-W113 to J3-W119
(auto-approved).

## Beyond-literal

Each is a choice the fix text does not spell out, and none gives the
user a different verdict, refusal, command or exit code:

1. I-1 (c): <L> is the seat's letter on the positional card, <L′> its
   letter on the live chain "as *The live chain's seats* gives it" (so
   the hot seat's is its child letter). The fix's "its letter" already
   says this; the cross-reference only names where the rule is.
2. I-1 (c): the lines print in step 7's order (plain items as given, then
   `--destroyed` items, then `--held` seats ascending), and an item given
   twice prints once. This changes only the order of stderr lines, and it
   reuses the order step 7 and AT37 already use.
3. I-1 (c): no line prints for a seat the live chain does not have (a
   room successor can drop seats above every seat it keeps, §5d
   *Dropping a seat*). Then no live seed sits at that seat, so the item
   can only mean the retired card's seed, and a warning would steer the
   user wrong.
4. I-1 (d): the second case of `fj3_at48_r_empty` (`--destroyed ms1@2
   --destroyed signer@2`) also pins its two warnings, `ms1@2` then
   `signer@2`, as (c) and item 2 give them.
5. I-3: the trigger "a member below e_s" (the fix names only the
   definition's "a member (e, s) below e_s") also became "a valid member
   (e, s), e ≠ e_s". Otherwise the line's new text ("another epoch …
   sooner or later") would contradict its own trigger.
6. I-3's new row: its name `fj3_od_e_s_past_slot_end`, and two pins the
   spec decides: "sweep shape 0 now by its C path" (AT43's first form),
   and no "a deposit at another epoch" line, since every valid member's
   lock is reached there and none changes the line.
7. I-2: in `fj3_od_at43_reads_e_s` the "E and S" line sits between the
   older-epoch line and "then make a successor …", as "After the first
   line that printed the `mr member` command (the older-epoch line
   included), one line" places it and as the fix's "the filled line and
   then the 'E and S' line" pins it.

## STOPs

None.

## Rows run (what this fold could execute)

Binary `target/debug/mr`, `mr 0.1.0-dev (ebbf89db)` (`cargo build
--locked -p mr-cli`, target on /scratch); `mk` from `~/.cargo/bin`. Seeds
and records come from `mr-check-scratch/fx/N.sh`. `mr lost-or-stolen` is
not built at this head, so the triage pins (the I-1 warning and its
re-run, AT43's lines, AT46's form) cannot run here. They run in the J3
build.

- **Fixture OD**, built in the scratchpad with TRACE's command (`mr
  create --network testnet --height 1000000 --time 1900000000 --shapes
  OD.shapes --seat-map B,C --keys "@0=<B0r0>" "@1=<C1r0>" --role
  alice=creator:B --role bob=heir:C --no-other-cards-on-these-paths`):
  exit 0. Stderr: "warning: slot 0 ends at epoch 9,493 (height
  499,951,080, ≈ after the year 9999)". Stdout: "slot 0: the @1 path
  opens at height 1,051,560 (≈ 2031-02-02)". The string is
  `mr1q2qyyter2scsqzyh40veqyppqqxpxpgnxjakqq08evqhsjxce4v2m2ysrxu46sepra64mgty`
  (the same as the r1-open fold's). The plate from its "kit mk1 plate for
  seat @0" `mk encode` command: exit 0, two strings.
- **I-2, the older-epoch line's command** (`fj3_od_at43_reads_e_s`): `mr
  member <OD> --network testnet --epoch 0 --slot 0 --for-spend --height
  1000000 --time 1900000000 --seeds "<seed C>" --keys "<OD plate @0, both
  strings>"`. Exit 0; "slot 0 at epoch 0: deadline height 999,000
  (reached)", "path @1: your seeds sign it; open now". At `--epoch 1`:
  exit 0; "path @1: your seeds sign it; opens 2031-02-02 (322 days)".
  This is the later opening the I-3 wording now admits.
- **I-3, the past-end row** (`fj3_od_e_s_past_slot_end`): the same command
  at `--epoch 9493 --height 499951080`. Exit 0; "slot 0 at epoch 9493:
  deadline height 499,951,080 (reached)", "path @1: your seeds sign it;
  open now". At `--epoch 9494`: exit 1, "mr: epoch 9494 does not exist on
  this card: the last valid epoch is 9,493 (spec §5)". So E_0 = 9,493
  and its lock is reached at that tip, as the row states.
- **Printed commands, checked by hand against clap and the step order.**
  The older-epoch line has no "…"; its flags are AT48's, measured above.
  The I-1 warning's re-run adds `--card <strings>` and moves the cards,
  so no flag conflicts, and step 2 never refuses it: a card string goes
  before `--held`, as the first-steps page gives it. The first-steps
  page's command is unchanged.

## Gate (commit (a), captured once)

```
4038 rows with a Quote column: 3417 quote spec text, 621 cite none; 197 rows with a quote the spec does not hold (199 pieces: 0 new, 199 allowlisted); 0 stale allowlist entries; 0 unparsed
trace-quote-check exit=0
Ran 22 tests in 0.008s
OK
test_trace_quote_check exit=0
fj3 duplicate names: 0
fj3 rows: 106
J3-OPEN-R2 markers: SPEC 0, TRACE 0
```

No allowlist entry was added. Two quotes were stranded by the fold
(`fj3_od_at43_reads_e_s` and `fj3_at66_completed_by_refusals`), and both
rows were rewritten in commit (a). After commit (b) the check reads the
same.

## Fold accounting

Author of this fold: Opus, high. A re-review should read these parts
first: the retired-card warning's fill and order rules (beyond-literal
1-3), the older-epoch line's command and its place against "E and S",
the new row `fj3_od_e_s_past_slot_end`, and the N-3 page sentence.

author: Opus, high
