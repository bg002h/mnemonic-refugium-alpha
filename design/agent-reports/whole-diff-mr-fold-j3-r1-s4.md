r1 s4: 0C/1I/0M/1N

# Whole-diff review, fold J3 build, r1, slice s4 (AT48, kits, pages, manual)

Reviewer: Opus, independent. Scope: GREEN H 457a295d, GREEN K cbcc7388,
GREEN P ca507a41, bookkeeping 8c4b3e43 / b943d4f0, toolkit PR #110
(16ba5bbf..4c14df16). Build binary `target/debug/mr` at 93c3003e; my
runs in `target/review-s4/`; mutations in a detached worktree
`review-j3-s4` (removed).

## Important

### I-1 [build] "An heir finds a chain in the kit", step 3: the `mr member` command fails as printed when the late deposit sits on a retired addendum

Location: spec §5f *`mr procedure`: J3's pages*, page "An heir finds a
chain in the kit" (spec L24077 ff.), built into
`crates/mr-codec/src/fold_j_pages.in` and copied verbatim into the
toolkit manual (`### An heir finds a chain in the kit`). The code
implements the spec faithfully, so the defect is in the spec text the
build ships. It is new in J3: the page is not on master
(`git show c31d5862:crates/mr-codec/src/fold_j_pages.in | grep -c "An heir finds"` gives 0).

The page tells the heir to run
`mr member CARD --network NET --shape K --epoch E --slot S --for-spend --seeds "YOUR_SEED" --keys KIT_PLATES --height H --time T`,
with "KIT_PLATES here the mk1 plates your kit holds for that card
(`member` refuses a plate of another card)", and gives no `--card`. A
retired card can be an addendum: N plus addendum A, then successor SA
superseding both, leaves A retired. This is the chain fixture N/A/SA
(`fj1_common::a`, `sa`), and the page's own step 1 `export` names it
retired. Measured with the fixtures, seed C's words and the kit's plates:

- `mr member <A> --network testnet --epoch 0 --slot 0 --for-spend --seeds "<C words>" --keys <N plate @0> <N plate @2> <A plate @3> --height 1000000 --time 1900000000`
  gives exit 1, "mr: seat @0's plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`".
- The same with only A's own plate (`--keys <A plate @3>`) gives exit 1,
  "mr: seat @0, letter B: no seed and no plate given: …".
- Adding `--card <N>` (or `--card <N> --card <SA>`) gives exit 0, and
  the path list prints.

The tool fails closed and names the fix. Still, by RULES.md's likelihood
test (2), a printed command that fails as printed stays Important. The
page's gloss "(`member` refuses a plate of another card)" also points
away from the fix, because the base seats' plates are the parent card's.
TRACE row `fj3_proc_*` for this page (TRACE L7026) runs step 3 only with
CARD = N, a retired base card, which works without `--card`. No row
reaches the addendum case.

Fix (spec text, then regenerate `fold_j_pages.in` with
`scripts/fold-i-clean-procedures.py --fold-j` and recopy the manual
block): step 3's command gains the other cards, as AT48's <chain cards>:
"run `mr member CARD --card OTHER_CARD --network NET --shape K --epoch E
--slot S --for-spend --seeds "YOUR_SEED" --keys KIT_PLATES --height H
--time T`, CARD the strings of the card that holds it, each other card
in the kit with `--card OTHER_CARD`, …". Reword the gloss to "KIT_PLATES
the mk1 plates your kit holds for that card's seats (with the other
cards given, `member` takes a base card's plate for an addendum's
seat)". I measured that `member --for-spend` on a retired base card N
with `--card <A> --card <SA>` exits 0 (the AT48 command shape does
this), so the added `--card`s do not break the base-card case. Add a
run-what-you-print leg to the page's row with CARD = A.

## Nit

- N-1 [build] Toolkit manual, `### The hot device, per shape`: it says
  "`member --compromised --for-spend` prints the destination rule's (b)
  and (c) lines". Since Q9 B+, the header and (a) are reworded too, and
  the `mr member` section the manual itself adds says "header, (a), (b)
  and (c)". The sentence is incomplete but not wrong.

## Checks run

**Create-input table** (flags checked against `target/debug/mr <verb> --help`; each shape RUN):

| Printed command (source) | Flags exist | Run | Result |
|---|---|---|---|
| AT48 first form, one card, `--shape 1` (HN, N) | yes | rows + mine | exit 0, destination rule, no "migrate on spend" |
| AT48 first form, chain: N's and SA's command with `--card` (chunked, quoted) (N + A + SA) | yes | mine, E=0 S=0, C words, kit plates | both exit 0 |
| same, KIT_SEAT_CHECKS filled with 9 `--seat-check SETID:@i=sc:…` from N, A, SA kits | yes | mine | exit 0 |
| AT48 second form + older-epoch line, single-shape card (OD; no `--shape`) | yes | mine, E=0 and E=3 | exit 0 both |
| AT48 with a duplicated card (`--card N` on N; N,A,N,SA) | yes | mine | exit 0, commands run |
| destination rule lines (`member --for-spend --compromised`) | n/a | row + mine | the four lines word for word as spec L24196 ff. |
| page commands: `lost-or-stolen … ITEM --card --held --network --height --time`, `… root --root-letters …`, `… --destroyed root --root-letters …` | yes | mine (SA + N + A) | exit 0 |
| `mr export … --card … --seeds "…" --keys …` (heir page) | yes | row | exit 0 |
| `mr member CARD … --for-spend …` (heir page) | yes | mine | base card exit 0; **addendum exit 1 (I-1)** |
| `ms encode --phrase -`, `mr procedure` names, `create --word1/--supersedes/--root -/--root-first-card/--sibling` | yes | names listed by `mr procedure` | ok |

**Case table, AT48** (spec L23825 ff.) against `sweep.rs`:
- <U>'s least opening Now gives no line (skip at `o.form == Form::Now`). Ties go no-relative first, so a Now path beats a now-to-old-deposits path.
- Relative opening (wait 0) gives the first form, with the command.
- Absolute/Both opening gives "cannot" + " Its <path> path opens to you <opening>" + the command.
- No opening gives "cannot".
- Then the With clause: draws exclude <U>, T_c and gone (`at48_draw`); "all of it" on the first form, "it" on the second.
- Else, second form with no opening: AT48_NO_PATH.
- Refusal order is n/a. The older-epoch line goes right after the line it could change, before "E and S". "E and S" prints once, after the first command-printing line (older-epoch included). This ordering is correct.
- e ranges over valid members only: validity is a prefix 0..=E_s (`last_valid_epoch`), and `could_change` iterates e_s−1 down to 0, then e_s+1..E_s, as Q4 A says.
- Q8 <letters>: alternatives are taken within one path (the fewest-seat path, ties by the lower slot). That is plan-settled, not graded.

**Kits** (spec L24132 ff.):
- AT72: creator ∧ `newer_card_notes` (the AT53 condition, kits.rs:3101).
- AT52: cosigner, heirs in `--role` order joined with "or", the second sentence dropped with no heir.
- AT73: every kit.
- All three only when a creator role exists, appended after the rehearsal line, at the single `kit_notes` site (create and upgrade).

**Destination rule**: the header, (a), (b) and (c) match spec L24196-24213 byte for byte.

**Pages and root procedures**: `fold-i-clean-procedures.py --fold-j` re-run on the spec gives output identical to the committed `fold_j_pages.in`. The three RPI rewordings match spec §5c L19982, L20218-20245. `mr procedure` lists and `mr --help` prints the seven pages in spec order.

**Toolkit #110, word for word**:
- All 27 `mr procedure <name>` outputs equal their manual `text` blocks exactly, and the `mr procedure` listing block equals the output.
- All 121 added `text` blocks (367 lines): every literal fragment of 12 or more characters between placeholders is found in the build's source strings. The 17 apparent misses were each traced to `format!` assembly (prefix "warning: ", AT38's `together meet`, AT43, AT46's clauses, AT48's command builder) and match.
- The synopsis and flags table equal `mr lost-or-stolen --help`. `create --root-letters <L,…>` matches help. The "card N:" place-naming claim holds for lost-or-stolen. `cli-subcommands.list` gains `mr lost-or-stolen` before `mr procedure`, as T19 says.

**Bookkeeping**:
- The TRACE count paragraph reads "RED `9f1fdba0`, last GREEN `ca507a41`" (grep count 1; both hashes resolve to the RED/GREEN P commits).
- The "FJ3 re-pinned test files" paragraph equals the plan step 11 extractor's output, re-run: the same 15 files in the same order.
- FOLLOWUPS (11) and the Q7 manual line are closed by b943d4f0 as plan Z1/Z2 say.

**False-PASS hunt** (8 mutations, my worktree; filter: the fj3 AT48/OD/OM/kit/destination/held rows; every one killed):

| Mutation | Killed by |
|---|---|
| M1 older-epoch never from AT48 | `fj3_at48_older_epoch_once`, `_time_and_both_forms`, `fj3_od_at48_reads_e_s` |
| M2 older-epoch line not counted as printing the command | 4 rows (`older_epoch_once`, OD/OM AT43 rows) |
| M3 "all of it" leaves the first form | `fj3_at48_text` |
| M4 chain cards drop the positional card | `fj3_at48_chain_cards_order` |
| M5 skip on wait 0, not Now | 5 rows |
| M6 AT72 without the AT53 condition | `fj3_kit_at72`, `_upgrade`, the guard |
| M7 `could_change` only tries lower epochs | `fj3_at48_time_and_both_forms` |
| M8 `--shape` always printed | 3 OD rows |

**Seed theft lens**: AT48's clauses, "E and S"'s destination clause, and (a)/(b)/(c) never send to a card of the sweep order or a compromised seed's card. "With <letters>" never names a T_c or gone seat (`fj3_at48_shortfall`'s F leg). None of them leaves the holder worse off than no advice.

**External facts**: `bitcoin-cli getblockchaininfo` `blocks`/`mediantime` are correct. The BIP-85 wording in the pages is unchanged from reviewed spec text.
