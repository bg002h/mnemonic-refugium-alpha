r2-s1-3: 0C/1I/2M/3N

# J1 build plan review r2, slice s1-3 (Steps 1-3, L1206-3306; §8.1 and §8.2, L9391-12238)

Reviewer: Opus (high), independent. Plan `design/PLAN_build_fold-j1.md` at
`0cd8c953` (branch `plan/fold-j1`), spec `design/SPEC_refugium_mr1.md` at the
same head. Read in full: my two ranges, §1, §3.1, Q10-Q12, §4.2/§4.3 (the
codec rows), spec §3 *Shapes* (grammar, decode texts, canonical form,
Identity) and §5d (*The addendum*, *Reading a chain*, the room signal,
contiguity, chain-wide checks, *Reports*, AT10), the r1 s1-3 report and the
84 deferred lines of `aea9c1f7`.

## What I ran

Scratch worktree `/scratch/code/shibboleth/scratch-j1-r2-s1-3` off
`0cd8c953`, toolchain 1.85.0, removed at the end (`git worktree remove
--force`).

| Command (as printed) | Plan's expected | Measured |
|---|---|---|
| step 1.1 `touch`/`mkdir`, `plan-edits --step L` | 1 edit | 1 edit, 1 file |
| step 1.2 Header-literal script | `total 20` | `total 20` |
| `plan-edits --step D`, `R`, `E`, `U` | 31 / 44 / 8 / 1 | 31 / 44 / 8 / 1 |
| `python3 scripts/fold-j1-identity.py` | wrote … (6 cards) | same |
| `--step W`, `--step C` | 31 / 10 | 31 / 10 |
| `fold-j1-identity.py --check` | matches (6 cards) | same |
| `cargo test -p mr-codec --test codec_tests -- fj1_ m4_hdr_ fi_card_canon_1` at C | the codec J1 rows and the four rewritten tests pass | 85 passed, 0 failed |
| probe: `Chain::read` on the identity cards with one card given twice | (not in the plan) | see I-1 |

## Critical

None.

## Important

### I-1 [author] A card given twice in a chain run is read as two cards: false refusals whose remedies point at a room successor or the creator

**Where.** `PLAN_build_fold-j1.md` L2572-2673 (edit C5, `Chain::read_all`),
L2948-3005 (C10 `findings`), L3009-3049 (C10 `layout`); algorithm prose
L2258-2324. Deferred minor `s7-8 M-7` (FOLLOWUPS L3371) saw only the
not-linked case and graded it Minor. The cases below are new, and they are
worse.

**Failure (measured at C, probe on the identity cards; N = f795…, A =
dfb5…).**
- `[N, N]` and `[N, N, A]` (`mr verify N --card N [--card A]`): Err "card
  f79525197a3787c2 names no card given: it is not a later card of this set;
  ask the sender". That is wrong about the holder's own base card.
- `[A, N, A]` and `[N, A, A]` (`mr verify A --card N --card A`): one group,
  and `warnings()[0]` is AT74's overlap: "σ_base 2 of card dfb52d995e817f1e is
  not the chain's next slot 3: its slots overlap card dfb52d995e817f1e's: two
  addenda were each made without the other; keep both cards, since either
  may hold funds; a room successor (`--supersedes … --room`) given every card
  moves both". Check 3 follows ("new seats start at @3, but this chain's
  next seat is @4"), then check 5 ("shape 0 of card dfb5… and shape 0 of card
  dfb5… are the same shape"). `next_free_slot()` is 4, not 3.
- `[S, N, S]`: AT7 "two successors of card f795…: 82436f12287f5fb4 and
  82436f12287f5fb4; … ask the creator which successor is live". Both copies
  are live bases.

`verify`, `child --check`, `member`/`address` (hand-out) and `create` refuse
with these texts. `export`, `decode`, `current` and `member --for-spend`
print them as warnings.

**Advice lens.** AT1/AT2 (D116) end "keep every card of this set together
in every kit and give each to `mr` with `--card`". Followed literally, "each"
includes the positional card, and that alone reaches the cases above. The
AT74 overlap remedy, followed literally, is a room successor: §5d has that
run warn on x < y and go on. So a pasted duplicate can lead a holder to a
full move: every seat at a new round, every funded member swept. Nothing is
lost, but the tool states a false set state, and its remedy is a costly
action. That is worse than saying nothing. The likelihood test does not make
this Minor, for two reasons: the output names a problem that does not exist,
and the path needs only one condition (one card given twice, which AT1/AT2
invite).

**Spec.** The spec does not decide a card given twice. Its pattern
elsewhere is "an item given twice counts once" (L22978, L23028), and
`export` already does it ("card <n> is card <m> (the same digest): scanned
once", `export.rs:766-772`).

**Fix (plan text).** Add to C5, before the links:

> A card whose digest equals an earlier card's is that card given again
> (`dup[i] = (0..i).find(|&j| cards[j].digest() == cards[i].digest())`). It
> has no link, and no link targets it (every `find` over `j` skips `dup[j]
> .is_some()`). Its `group`, `base`, `retired` and `live_of` are its
> original's. AT7, `addenda_of`, `live_bases`, the chain-wide checks,
> `layout` and `report`'s chain shapes skip it.

Add to `fj1_chain_links_and_groups`: [A, N, A] and [N, N] each form one
group with `warnings()` empty, and [A, N, A] has `room()` 15 and
`next_free_slot()` 3. Then close FOLLOWUPS `s7-8 M-7` by this fix, and file
a spec note `mr-fold-j1-card-given-twice` saying the rule ("a card given
twice is read once") is a plan decision. If the owner wants a printed note
like `export`'s instead, that note is a new text: stop and ask.

## Minor

- M-1 [author] L11885, L11904 (D121 `chains`) against TRACE
  `fj1_hdr_identity_matches_independent_script` ("the chain indexes of (0, 0)
  and (1, 0) per shape"): SA's shapes 0 and 1 and both of R's shapes list
  only (0, 0), so the row pins checks its test does not make. Fix: add
  `(k, 1, 0)` for those shapes in `CARDS`, or reword the row as "of the
  (shape, epoch, slot) the script lists".
- M-2 [author] L1569-1579 (W hand-off): the routed grep misses
  `verify.rs:269-294` (`against_mixed`). There, `for i in 0..d.n` indexes
  `seated` (keyed by card seat) with shape 0's local `@i`. On an addendum
  whose shape 0 maps `[0, 3]`, `verify A --against <md1>` compares the md1's
  local `@1` xpub with the key at card seat 1. It fails closed (a false
  refusal, "the key this run seats there is not the md1 card's xpub"), and
  it needs two conditions: an addendum positional, and `--against` with an
  md1 xpub where the card has none. Route it to step V, or name it in
  "Not covered". Deferred `s1-3 N-4` names the harmless L167, not this site.

## Nits

- N-1 [author; lines moved by the spec edits of eba86fb9, ef86f8ab and
  587108a9] D116 L10199-10337: the `///` spec citations (L20966, L20997,
  L21037-21043, L21067-21096, L20928-20933, L21115, L21130-21135) are 35-37
  lines stale at the head (not linked is L21003, AT7 L21033, AT1 L20963),
  against L2371's "the line cited in its `///` at the `plan/fold-j1` head".
- N-2 [author] D123 L12176: the row text of `m4_hdr_reserved_successor_flag`
  adds "the corpus vector … refuses with the successor's text". That test
  (D107-D110) does not check it; `m4_hdr_corpus_family` (D111) does.
- N-3 [author] L2389-2407: step 3's "Rows homed here" lists the 17 rows
  §4.3 homes at W. §4.3 binds, and the step-ok script reads it.

## Mandatory checks

1. **Create-input table.** Every command of steps 1-3:
   `plan-edits.py --step L|D|R|E|U|W|C [--check]`, the literal and
   count scripts, `fold-j1-identity.py [--check]`, `trace-quote-check.py`,
   `cargo run -p mr-cli -- vectors --out <dir>` (hidden verb, `--out`
   required, `main.rs:136-140`), `cargo nextest run --locked
   [--run-ignored only] [-E …] [--no-fail-fast]`, `cargo doc … --all-features`,
   the step-ok script and the git lines. Every flag exists and every
   required input is given. One exception: `--step "$Q1"` (deferred
   `s1-3 N-1`, still printed so). The step-ok script's FAIL parse matches
   nextest's line format (`FAIL [ t] (k/n) crate::bin test`, checked on a
   batch-1 gate log). I re-ran the edit applications (table above); r1
   ran the rest on this text.
2. **Case table.** Decode (canonical rules 1, 2, 5; rules 4 and 9 on shape
   0): every cell is decided in W8-W24 and pinned, as r1's table gives it.
   I re-derived it against spec L11056-11153 and found no difference. Chain
   (§5d): links, groups, not-linked naming, live and retired, AT7, AT74
   (per base given, both forms), checks 1-7 (first failure each), room, next
   slot and seat, AT1/AT2, kind, AT8/AT9/dropped/new/not-given and AT10's
   trigger each match the spec bullet by bullet. The one undecided input
   is a card given twice (I-1).
3. **Advice lens.** Every `chain_text` format string matches the spec
   verbatim. AT1/AT2's "give each to `mr` with `--card`" fails as I-1
   describes. AT74's remedy template is deferred M-9. AT2 on a retired
   addendum is deferred r1 M-3.
4. **Run what you print.** No row of steps W or C pins a printed CLI command.
   `fj1_chain_wide_checks_texts`'s purpose-number form pins text only (Q12).
5. **Deferred minors in touched text** (r1 folds touched 1.3, 1.6, 1.7, the
   step 2/3 command blocks, the step 3 guard-row text):
   - `s1-3 M-1` (no `MR_REQUIRE_TOOLS=1` at W and C) stays Minor: no W- or
     C-homed row has an `mk` leg.
   - `front M-9` (1.6 not idempotent) stays Minor.
   - `front N-3` (RED message "E101-E112") stays Nit.
   - `s1-3 N-1` (`$Q1`) stays Nit.
   - `s7-8 M-7` is raised to Important by I-1 (new evidence; its text is
     not in a touched range).
   - None is now C or I on its own text.
6. **External facts.** None in this slice beyond project-defined grammar.
   The link widths (64/64; 64/8/5), their position (after the horizon and
   floor flag, in both encode forms) and the identity preimages match spec
   §3 *Shapes* and *Identity*.

**Fold accounting.** No finding of this report came from the r1 fold
commits (587108a9, 6369afdb; Opus high). All five are [author]. N-1's
staleness was caused by spec edits in eba86fb9, ef86f8ab and 587108a9.

## Outside the slice (Critical only)

None found.

## Design concern (ungraded)

- Check 3 fires only for n_new ≥ 1. An addendum with n_new = 0 whose m
  exceeds the chain's next seat maps a seat that is neither a parent seat
  nor declared new, and check 7 skips that seat (no setter). It is not
  reachable from `create`.

C / I / M / N: 0 / 1 / 2 / 3
