# Fold J3 spec: J3-OPEN-R3 Q1 merge fold (B, both architects)

Branch `spec/fold-j3`, from head `fe6b618b`. Inputs:
`fold-j3-r3-open-architect-opus.md` and
`fold-j3-r3-open-architect-fable.md`. Both pick B. Binary
`target/debug/mr` (`cargo build --locked`, exit 0), `mk 0.13.0`.

## Commits

- (a) `9f281191`: SPEC + TRACE + WORDING_REVIEW.
- (b) `d981c873`: FOLLOWUPS.
- (c) this report.

## R3b stops: 0

The two texts print the same command and the same advice in every case
(case tables in both reports agree row by row). They differ only in
words and in which fixture pins the compromised case.

## The term

The Opus text says "in the sweep order" and "uses a seat of its card's
`T_c`". The Fable text says "a compromised shape" and "in the sweep
order". §5f *What it computes* defines **The compromised shapes**:
"each shape of `c` that uses a seat of `T_c`". The sweep order is
defined as "the compromised shapes of every card given", so all three
phrases name the same set. The merged text uses ONE defined term,
**compromised shape** (*What it computes*), and states the AT43 test
with that definition's own words ("uses a seat of its card's `T_c`").
It no longer says "in the sweep order" for this rule.

## What merged from which architect

SPEC §5f *Paths* (the marked spot, now L23194-23203):
- From Fable: the trigger "when the shape of the line it follows is a
  compromised shape (every AT48 line's is; an AT43 line's is when …)"
  and the purpose clause "so that `member` prints the destination rule
  and not the "migrate on spend" line, which names that shape's current
  epoch".
- From Opus: the explicit negative case, "after an AT43 line of a shape
  that is not compromised, `--for-spend` alone, also on a card that has
  a compromised shape", with its reason (that shape uses no seat of
  `T_c`, so its "migrate on spend" line sends nothing where the thief's
  keys reach).
- The marker `<!-- J3-OPEN-R3: Q1 -->` is removed.

SPEC Build impact (5): Fable's structure ("its command with
`--for-spend --compromised`, the older-epoch line's with it when …"),
plus Opus's row list addition (rows changed to the two kept rows).

SPEC "J3-OPEN-R3 questions": both texts agree on the form (A loses
"(written)"; B gets "**B (decided 2026-10-14 by Opus+Fable agreement
(fold-j3-r3-open-architect-{opus,fable}.md); written)**", the R1
paragraph's style). The lead's "the spot is marked … nothing beyond
review r3's fix text is applied" becomes "the pick is written at its
spot, §5f *What it computes*, *Paths*" (Fable says the clause goes; the
R1 paragraph's lead is the model). B's "(no row runs it yet …)" becomes
the two kept rows.

TRACE:
- `fj3_od_at43_reads_e_s` parenthetical: Fable's wording ("no plain
  item is given, so shape 0 is not compromised") plus Opus's "review r3
  I-4" citation.
- New row `fj3_od_at43_compromised_older_epoch` (Fable's, on OD; pins B
  vs A). Kept over Opus's `fj3_oq_at43_compromised_older_epoch` because
  the brief prefers an existing fixture where the case is reachable, and
  OD reaches it (derivation checked against §5f steps 4-5 and AT48: `T_c`
  = {@1}; @0 gone; e_0 = 1; AT43 "frozen until height 1,051,560, then
  spendable by C" at (1, 0), "still spendable now" at (0, 0), so the
  older-epoch line prints after it; AT48's second form with "Its C path
  opens to you"; no "With" clause). Fixture OQ is therefore NOT added.
  Added to Fable's row from Opus's analogous OQ row: "sweep order: shape
  0" and "exactly one line starts "E and S: "".
- New fixture OM and row `fj3_om_at43_not_compromised_older_epoch`
  (Opus's; pins B vs C). No existing fixture reaches this case: N, HN
  and RN shapes have relative locks only (no epoch dependence), NA's two
  shapes both use @0 and @1 (any `T_c` compromises both), OD has one
  shape. OM is written standalone (Opus defined it as "OQ's command
  with …"; with OQ dropped, OM's `create` command is spelled out).
  The row's term changed from "not in the sweep order" to "not
  compromised"; its quote is the merged SPEC text.

WORDING_REVIEW: J3-W126, Opus's entry with its trigger reworded to the
one term ("a compromised shape"; "of a shape that is not compromised"),
SPEC lines updated to L23185-23205.

FOLLOWUPS: `mr-fold-j3-r3-open-questions` disposition B, status
`resolved 9f281191`; `mr-fold-j3-build` (5) synced (trigger and the two
rows, `owed-to-build`).

## Word-only choices

1. One term, "compromised shape" (above).
2. SPEC trigger sentence: Fable's form (shorter, states the purpose).
3. Negative case: Opus's (Fable states it only in the options
   paragraph; the Paths rule needs it to pin B vs C).
4. OD row's "no "as well"" reason: Fable wrote "(C is in `T_c`)"; the
   AT48 "With" clause excludes seats in <U>, in `T_c` or gone, and the
   only such candidate on OD is @0, which is gone; C is the runner's
   seat (<U>). Written "(B is gone)".
5. `fj3_od_at43_reads_e_s` parenthetical: Fable's, with Opus's citation.
6. Build impact (5): Fable's sentence shape; semicolons inside the
   parenthesis so the J3-OPEN-R3 citation does not read as part of
   "review r3 I-4".

## Commands run (worktree binary; tip `--height 1000000 --time 1900000000`)

Seeds and records from `mr-check-scratch/fx/N.sh` (B0r0, C1r0, F2r0).

| command | exit | key output |
|---|---|---|
| `cargo build --locked` | 0 | `Finished dev profile` |
| `mr create --network testnet --shapes OD.shapes --seat-map B,C --keys @0=B0r0 @1=C1r0 --role alice=creator:B --role bob=heir:C --no-other-cards-on-these-paths <tip>` | 0 | string `mr1q2qyyter2scsqzyh40veqyppqqxpxpgnxjakqq08evqhsjxce4v2m2ysrxu46sepra64mgty` (as Fable's); "slot 0: the @1 path opens at height 1,051,560 (≈ 2031-02-02)"; digest 17d06a3400e61ced |
| OM's `create` without `--hot-cold-seed` | 1 | "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept" |
| OM's `create` (TRACE's command) | 0 | digest d4ff6b642bfa81c1 (as Opus's); two strings; under "shape 0 (id 97b6112b)": "slot 0: the @1 path opens at height 1,051,560 (≈ 2031-02-02)"; under "shape 1 (id 9eefe3d4)": "slot 0: the @2 path opens at height 1,051,560 (≈ 2031-02-02)" |
| `mk encode` of OD's "kit mk1 plate for seat @0" line; OM's @0 and @2 lines | produced plates | OD @0: 2 strings; OM @0: 3 strings; OM @2: 2 strings |
| `mr member <OD> --network testnet --epoch 0 --slot 0 --for-spend --compromised <tip> --seeds "<C>" --keys "<OD @0 plate>"` (`fj3_od_at43_compromised_older_epoch`, E = 0) | 0 | "path @1: your seeds sign it; open now"; 1 line holding "destination (§7a): never a member of a compromised card"; 0 lines starting "migrate on spend"; "warning: key @1 alone spends now" |
| same, `--epoch 1` | 0 | "path @1: your seeds sign it; opens 2031-02-02 (322 days)"; destination 1; migrate 0 |
| `mr member <OM> --network testnet --shape 0 --epoch 0 --slot 0 --for-spend <tip> --seeds "<C>" --keys "<OM @0 plate>" "<OM @2 plate>"` (`fj3_om_at43_not_compromised_older_epoch`, E = 0) | 0 | "path @1: your seeds sign it; open now"; 1 line starting "migrate on spend"; 0 lines holding "destination (§7a)" |
| same, `--epoch 1` | 0 | "path @1: your seeds sign it; opens 2031-02-02 (322 days)"; migrate 1; "destination (§7a)" 0 |
| OD plain `--for-spend`, E = 0 (`fj3_od_at43_reads_e_s`, re-measured) | 0 | migrate 1; destination 0 |
| OM `--shape 0 --for-spend --compromised`, E = 0 (option C's form, for contrast) | 0 | migrate 0; destination 1 |
| `python3 scripts/trace-quote-check.py` | 0 | "4042 rows with a Quote column: 3421 quote spec text, 621 cite none; 197 rows with a quote the spec does not hold (199 pieces: 0 new, 199 allowlisted); 0 stale allowlist entries; 0 unparsed" |

Clap and early checks: `--compromised` is a bare `#[arg(long)]` bool
(`crates/mr-cli/src/member.rs` L78-79) with no `conflicts_with`; its
one early check (L106) refuses it without `--for-spend`, and every
printed form carries `--for-spend`. Not runnable at this head: `mr
lost-or-stolen` (not built), so both rows' triage lines are derived
from §5f, as `fj3_od_at43_reads_e_s`'s are. Only the older-epoch line
and AT48's two forms print `mr member` in §5f's triage (grep of
L23134-23662), so the OD row's "every `mr member` command the run
prints holds `--for-spend --compromised`" holds by the spec.

Gate before (a): quote check above; no allowlist entries; fj3 row names
unique (`uniq -d` empty); 0 `<!-- J3-OPEN-R3` markers in SPEC, TRACE
and WORDING_REVIEW (the FOLLOWUPS "Surfaced" line keeps the historical
mention); only `design/` changed; no "…" in either new row's `mr
member` commands.

## Held for r4 (not folded), verbatim

### From `fold-j3-r3-open-architect-opus.md`, "Out of scope (held for r4)"

- **`member --for-spend` on a renumbered shape gives wrong information.**
  - Measured on a scratch card: shapes `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(999000))))`
    and `wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),after(999000))))`,
    `--hot-cold-seed`. The second shape prints "member @1 = card @2" and
    "member @2 = card @1".
  - `member --shape 1 --for-spend --seeds <C>` exits 0 and prints "path @0,
    @1: your seeds give 1 of the 2 signatures it needs; the rest: @0" and
    "path @2: nothing you gave signs it: it needs @2". It does this under
    "seats in the card's numbering".
  - Card seat C is in the pkh path and not the multi, so the seed looks
    bound by card number where member numbering is used.
  - Pre-existing (not J3 text). It affects every AT48 and older-epoch
    command run on such a shape.
- **On a `--destroyed`-only run, the AT43 older-epoch command's "migrate on
  spend" sends change to the current epoch of a shape that uses a gone
  seat.** The successor replaces that shape. This is the same under A, B
  and C, and is an AT43 destination question.
- **(Already filed, not new)** `member --compromised`'s destination rule and
  its cheap-hot-wallet line use hot-loss words on a seed-theft run. This is
  r3 I-4's wording follow-up, and B adds no new instance class beyond
  AT48's.


### From `fold-j3-r3-open-architect-fable.md`, "Out of scope (held for r4)"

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

author: Opus, high (fold author)
