r2: 0C/0I/0M/3N

# J3 build whole-diff review r2 (fold-only)

Reviewer: Opus, independent, fold-only. Scope: `54dcfaa7..0f0f8eea` (the
fix), `54dcfaa7` (the deferral), toolkit `a9485296`. My own binary was built
in a detached worktree at `0f0f8eea` (`/scratch/code/shibboleth/review-j3-r2`,
dev profile, 1.85, `MR_REQUIRE_TOOLS=1`). The worktree has been removed.

**Answer:** yes. The fix closes s4 I-1 and s3 I-1 correctly and completely,
and I found no new C or I. Step 3's command, as now printed, ran exit 0 on
every chain shape I could build (table below). Both new legs/rows can fail.
The erratum reads the same in the spec page, `fold_j_pages.in`, the binary's
`mr procedure` output and the toolkit manual.

## Critical / Important

None.

## Run what you print: step 3 on every chain shape

I filled the page's command literally: CARD's strings bare, each other card
of the kit as `--card "<strings>"`, `--network testnet`, `--shape 1` only on
the two-shape cards, E = 0, S = 0, seed C's words, H/T the fixtures' tip.
"Own" = the plates the kit holds for that card's seats. "All" = every mk1
plate in the kit. Fixtures: N, S, A, SA, A2 from fj1_common. I made three
more with `mr create`: SA2 (`--supersedes N --card A --card A2`), S2
(`--supersedes S --card N`, seat @2 letter I, round 2) and AS (an addendum
of S).

| Chain | CARD (state) | `--card` | Plates | Result |
|---|---|---|---|---|
| N+S | N (retired) | S | own / all | exit 0, heir path @1 |
| N+S | S (live) | N | own / all | exit 0 (all: surplus warning) |
| N+A | A (live addendum) | N | own / all | exit 0 |
| N+A | N | A | own | exit 0 |
| N+A+SA | A (retired addendum) | N, SA / SA, N | own / all | exit 0 (row's leg too) |
| N+A+SA | SA (live) | N, A | own / all | exit 0 |
| N+A+A2+SA2 | A2 (retired, n_new 0) | N, A, SA2 | A@3 only / all | exit 0, "path @1, @3: … the rest: @3" |
| N+A+A2+SA2 | A (retired) | N, A2, SA2 | own / all | exit 0 |
| N+A+A2+SA2 | N (retired) | A, A2, SA2 | own / all | exit 0 |
| N+A+A2+SA2 | SA2 (live) | N, A, A2 | all | exit 0 |
| N+S+S2 | N, S (retired) | the other two | own / all | exit 0 |
| N+S+S2 | S2 (live) | N, S | all | exit 0 |
| N+S+AS | N (retired) / S / AS | the other two | all | exit 0 |
| RV (one card) | RV | none (flag dropped) | own | exit 0 (row's leg) |

Wrong plates still fail closed and name the seat: A with N's plates only, or
A2 with N's plates only, exits 1 with "seat @3, letter G: no seed and no
plate given: …". On every row, the destination step (3) gives the form the
page's rule handles: an heir's own wallet on the base or successor cards, and
"the address `mr address` gave" on the addendum multisig. That branch is
pre-existing text, and following it sends to the live card.

## Can the new legs fail? (mutations in my worktree)

| Mutation | Result |
|---|---|
| `gone.rs` L373 `if false && x.e_s < x.last {` | 1 of 189 fj3 rows fails: `fj3_od_at43_older_epoch_above_e_s` (older-epoch line occurs 0 times). As claimed. |
| Page reverted (spec and `fold_j_pages.in` at `54dcfaa7`) | 1 of 189 fails: `fj3_proc_page_heir_chain`, the command-words assertion (fj3_pages.rs:316). As claimed. |
| `seating.rs` L2545 `(true \|\| card.chain.parent_missing) && …` | 1 of 189 fails: `fj3_proc_page_heir_chain`, but at the pre-existing RV leg (fj3_pages.rs:432), not at the A leg (see N-1). |
| Mine: `common.rs` `chain_seating_card`'s `linked` returns `false` (member ignores the other cards) | `fj3_proc_page_heir_chain` fails at the new A leg: exit 1, "seat @0's plate carries no stub of this addendum's shapes …". The A leg can fail. |

## Consistency of the erratum

- The spec page body (L24090 ff.), `fold_j_pages.in`, my binary's `mr procedure
  an-heir-finds-a-chain-in-the-kit` and the toolkit `a9485296` block
  (`45-mr.md` L6321 ff.) are identical: `diff` shows no difference against the
  binary's output.
- The erratum note sits outside the quoted body: in the heading parenthetical
  and in Build impact (6), as the fixtext decided. No other spec or manual
  site prints this command. The other "late deposit" mentions (spec L21290,
  L21758, L21843, L24144; manual L5912, L6799) are other pages with no
  `member` command. WORDING_REVIEW J3-W136's quote elides the command
  ("`mr member CARD … --for-spend`"), so it stays true.
- TRACE: the new row has the right phase, class and counts (FJ3 188 to 189,
  O 878 to 879, Total 3,518), and the column sum holds. The heir-chain row
  text names OTHER_CARD.
- FOLLOWUPS: both lines were added and closed in the fix commit, as the
  fixtext decided.

## The fixtext's "Decided:" lines

1. The wording, plus "(its strings in one quoted value)", matches step 1's
   gloss. Checked in all four copies.
2. The erratum form: the heading parenthetical and Build impact (6); the
   printed page is unchanged by the note. Checked.
3. The single-card kit drops `--card`. The RV leg does this through `drop`
   and passes. Checked.
4. A new class-O row and the TRACE counts. Checked.
5. The FOLLOWUPS lines are closed by the commit name. Checked.

## Deferral `54dcfaa7`

The deferral is faithful. Four entries: s1 M-1, M-2, M-3, N-1; s2 M1 plus its
ungraded design line; s3 N-1 plus its design concern; s4 N-1. They match the
reports' first lines (3M/1N, 1M, 0M/1N, 0M/1N). The persisted-in hashes
(`e4afc680`, `5698dc26`, `9d93731b`, `6f918510`) are each report's own
commit. Nothing was dropped. s1's "Design concern: none" correctly has no
entry.

## Nits

- N-1 [r1-fix] The fixtext's mutation table says the `seating.rs` `true ||`
  mutation fails `fj3_proc_page_heir_chain` "at its A leg". I measured
  otherwise. With the parent given, `failing` is empty, so the mutation does
  nothing on the A leg: a mutated binary runs the A-leg command to exit 0. It
  is killed by the pre-existing RV leg (L432: AT10 replaces E800). The A leg
  still can fail, as shown by the `linked` mutation above. Only the evidence
  is misattributed.
- N-2 [r1-fix] Re-grade of a deferred minor in touched text:
  `mr-fold-j3-plan-r1-tail-deferred-minors` M-6 is about the heir page's
  "(`member` refuses a plate of another card)". The erratum removes that
  text, so M-6 is now moot. It is not C or I. It stays listed as
  `deferred-minor`.
- N-3 [r1-fix] The new gloss names only "a base card's plate for an
  addendum's seat". A later addendum also takes an earlier addendum's plate:
  A2's seat @3 takes A's @3 plate. A2 mints no plates ("0 kit mk1 plates"),
  but its kit sheet lists "seat @3 (letter G): mk1 plate". The main clause
  ("the mk1 plates your kit holds for that card's seats") already leads the
  heir to the right plates (exit 0 above), so the gloss is incomplete, not
  wrong.
