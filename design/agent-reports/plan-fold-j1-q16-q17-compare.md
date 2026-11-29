# J1 plan Q16 and Q17: comparing the Opus and Fable architect reports

Worktree `/scratch/code/shibboleth/mr-plan-fold-j1`, branch `plan/fold-j1`,
head `56085a9d` (code identical to `eb0092dc`; `target/debug/mr` reports
`mr 0.1.0-dev (eb0092dc)`). Inputs:
`plan-fold-j1-q16-q17-architect-opus.md`,
`plan-fold-j1-q16-q17-architect-fable.md`, plan §3.6, and
`plan-fold-j1-open-fold.md`. The scope is Q16, Q17 and Fable's AT81
observation only.

**A correction to the brief.** Fable does not put the Q17 refusal in check
(d). Its H11 replaces the `None` arm of `history::hot_on_plan`'s
`Parent::Record` branch (`history.rs:1356-1358`). That arm is reached only
after the holder gives a sixth `--hot-key` record at the predecessor's
hot-seat path, and Fable's R58 does give it. Only Opus puts H11 in check (d)
of `hotrun::plan_from_record`. This is the main Q17 difference (row 8).

## How I checked

Probes ran in a scratch worktree off `/tmp`, with plan steps L, 1.2, D, R,
E and U applied by the plan's own commands. They were temporary `#[test]`s
built on the plan's `fj1_common` fixtures. The worktree and its logs are
deleted, and `git status` shows only this report.

- **P1** (`HistoryCard::from_card` and `history::confirm(seed P)`):
  - HN: real FPs `[t,t,t]`, xpubs `[f,f,f]`, Confirmed.
  - HSP: real FPs `[f,f,f]`, xpubs `[f,f,f]`, **Unconfirmed**.
  - HNP (Fable's `hnp()`): real FPs `[f,f,f]`, xpubs `[f,f,f]`,
    **Unconfirmed**.
  - All three are one string, except HN (2).
- **P2** (first-card stand-ins for Fable's new-parent remedy, today's
  binary):
  - HSP's command with `--hot-child J:24 --first-hot-child J`, seed J, and
    roles unchanged (`alice=creator:B,D,E`): exit 1, "mr: no kit holds seed
    J, the hot child's parent: add it to the role that keeps it, as `--role
    NAME=creator:J`".
  - The same command with roles `B,D,J`: exit 0.
  - A second `--keys @0=…` beside the given one: exit 2, "mr: `@0=` is
    given twice: bind each seat once".
- **P3** (Q16 remedies, first cards, `--horizon 20`):
  - N's blocks with the three lines `epochs` / `delta-blocks 52560` /
    `anchor-height 1000000` added to block 1: exit 0.
  - The same values on one line (`epochs delta-blocks 52560 anchor-height
    1000000`): exit 1, "mr: `--horizon`: this card has no epoch axis, so
    no e_hi to move (§3)". The parser keeps the key `epochs` and drops its
    value (`shapes.rs:114,143`).
  - N's blocks unchanged: exit 1, the same text.
  - A new seed set (seats G, H, J, round 0) with `--sibling NT`: exit 0.
  - NT's horizon line: "horizon: 20 years: the heir's default scan covers
    epochs 0 … 23 (48 descriptors, about 68 s)".
- **Clap** (today's binary): `--hot-parent-fp 8d8cd58a` without
  `--hot-record` exits 2, and so does `--hot-parent-passphrase no` without
  it. `--hot-key`, `--hot-parent-passphrase` and `--hot-parent-fp` each
  have `requires = "hot_record"` (`create.rs:253,256,260`).
- **Code reading**:
  - `hotrun.rs:729-743`: check (d) requires the hot-seat path of every
    `--hot-on` card without a real FP.
  - `hotrecord.rs:277-280`: the PathNeed::HotOn text.
  - `hotrecord.rs:545-563`: `card_holds` reads the hot seat only.
  - `hotrecord.rs:396-401`: `--hot-parent-fp` is required only when this
    card has a seat of P.
  - `kits.rs:2239-2240`: a hot parent must be listed in a role.
- **Anchors** (Python `str.count`):
  - Opus's H11 ANCHOR in `hotrun.rs`: 1. Fable's H11 FIND in `history.rs`:
    1.
  - Fable's R58 ANCHOR in TRACE after step R: 1.
  - `^#### Edit R[0-9]+`: 43. `^#### Edit H[0-9]+`: 8.
  - FJ1 rows in TRACE after step 1.3: 193, by two different greps.
- **Not run**: every successor run, because `--supersedes` and `--replace`
  are not built. Each such row's expected value comes from a first card
  with the same blocks, keys and tip.

## Table

| # | item | Opus | Fable | evidence | verdict | label |
|---|---|---|---|---|---|---|
| 1 | Q16 (a) | A1 | A1 | spec §3 "the card's horizon field when present"; S-3 item 4 already writes the predecessor's horizon | A1 | FYI |
| 2 | Q16 (b) | B1, owner choice against B3 | B1, owner choice against B2 | one product choice with three options | **owner row O1** | NEEDS OWNER RULING |
| 3 | Where the Q16 code goes | new S-3 item 8 in step S; A-4 item 10 only gets its sentence edited | A-4 item 10's snippet in step A, replaced | the plan builds successors in step S; Fable's arm would be dead code from step A until step S | Opus | FYI |
| 4 | Kind guard on the B1 arm | none | `&& ch.kind == Kind::Room` | both reports show the arm cannot fire on a carry-over (copied shapes include the predecessor's axis) | either works; take Opus's as written | FYI |
| 5 | B1's refusal (name, text) | `successor_horizon_no_axis(d, years)`: "give a shape of the `--shapes` file an epoch axis, or start a new seed set, giving every card of this set as `--sibling`" | `room_horizon_no_axis(d, years, file)`: "give one block of {file} an epoch axis (an `epochs` line with `delta-blocks N` and `anchor-height H`, …)" | P3: both of Opus's remedies run (exit 0 and exit 0), and its second is the spec's own wording (L21074, L22590, L23625). Fable's hint followed as one line gives exit 1 with the same no-axis text: the holder loops | Opus | FYI |
| 6 | R38's test legs | four legs; pins "… covers epochs 0 … 23 (" and "… 0 … 29 (" | four legs; pins only "horizon: 20 years:" | P3 matches Opus's 20-year line exactly. Fable's carry-over expression is `s_(&nt)` written out | Opus (a stronger pin; it catches a scan that does not follow the horizon) | FYI |
| 7 | Q17 decision | C | C | | C | FYI |
| 8 | Where the Q17 refusal goes | check (d) of `plan_from_record` (hotrun.rs), before the predecessor's path is asked for | `Parent::Record` arm (history.rs), reached only after a sixth record | Today (d) refuses first, with "that card carries no fingerprint there, so its hot child is confirmed by its key". P1 shows HSP has no key at any seat, so that text is false, and following it leads to Fable's H11: two refusals, the first false. Opus gives one refusal with a true text | Opus | FYI |
| 9 | Fable's claim that the seed form is also unconfirmed | agrees (H2b refuses it) | MEASURED | P1: Unconfirmed on HSP and on HNP | both are right. Neither text offers seed P except inside the `--replace @<h>` new-child remedy, so this is no disagreement | FYI |
| 10 | Remedy forms | one: `--replace @<h>`, drop the four record flags, seed P in `--seeds` | two: the seed form, plus a new-parent form split on `p_seat` | P2: the new-parent form as printed (roles unchanged) exits 1, and the HNP form (`--keys @0=KEY` beside `@0=B0r1`) exits 2. Fable's R58 changes the roles and drops `@0=B0r1` without the text saying so, so the row does not run the text as printed. A holder without seed P already has a route: `--replace @<h>` with no source reaches AT80's seatless form, which prints H-N with "list it in your creator role" (spec L20868-20875) | Opus. Taking Fable's second form would add a printed remedy that fails as printed (Important) | FYI |
| 11 | Which flags the text drops | always the four | three when P fills no seat (no `--hot-parent-fp`) | `--hot-parent-fp` is optional when P fills no seat (`hotrecord.rs:396-401`), and left on its own it exits 2. A holder who gave it would fail Fable's three-flag form | Opus | FYI |
| 12 | Text name | `kept_child_record_unconfirmed` | `kept_child_unconfirmed_record` | follows from row 10 | Opus | FYI |
| 13 | Error type | `Failure::fail` in the CLI (exit 1) | `Error::HotOnKeptUnconfirmed`, plus a doc edit to H7 | follows from row 8 | Opus | FYI |
| 14 | Rows and counts | a leg on R53; FJ1 stays 193; H edits 8 → 9 | new row R58 and fixture HNP (R11); FJ1 194, R edits 44, H 9, homes H 23, Total 3,248 | HNP exists only for Fable's `p_seat` branch. Fable's count list also misses L1317 (`194` → `195`) and L748 ("192 rows") | Opus | FYI |
| 15 | AT81's H-R source line on a predecessor without fingerprints (Fable's observation) | not raised | raised and left unfolded | Spec L21556-21560 lists records at the four account paths and the new round's hot-seat path only. Check (d) also requires the predecessor's own hot-seat path (`m/270028'/1'/2'` on HSP). On a card `create` made with `--no-fingerprints` there is no key at any seat (P1), so both routes AT81 prints are refused: the seed route by H2b, the record route by H11 | **Important**: AT81's printed command fails as printed (likelihood test, below) | NEEDS OWNER RULING (O2) |

### AT81 under the likelihood test

1. **Fails closed?** Yes. Every refusal on the path exits 1, names the
   problem, and names a remedy that runs (H2b; H11 in Opus's placement).
2. **Does any printed command fail as printed?** **Yes.** The hot flags
   and source line AT81 prints exit 1 on such a card, whichever route the
   holder takes.
3. **How unusual is the path?** Only one condition is unusual: the
   predecessor was made with `--no-fingerprints` (and
   `--accept-typed-letter`). Keeping the hot seat on a room successor and
   leaving out `--hot-child` (the case where AT81 prints) are ordinary.

Condition 2 fails and only one condition is unusual, so this is not a
Minor. It is not Critical either, since nothing gives a wrong result.
Grade: **Important**, a defect in spec text. The spec is frozen, so it goes
to **must-decide** for the next spec round (thrash-breaker rule), not to a
plan stop-and-ask and not to deferred-minor.

## Owner rows

**O1. Q16(b): what a room successor does when its predecessor has a
horizon but none of its new shapes has an epoch axis.** (The successor
gives no `--horizon` of its own.)
- **B1 (refuse).** `create` stops before making the card and says: add an
  epoch axis to one shape, or start a new seed set. Once a set has a
  horizon, every room successor must keep at least one shape with an
  epoch axis. A holder who wants a plain policy with no time-lock moves to
  a new seed set. Needs no spec change; both remedies were measured to
  run.
- **B2 (write no horizon).** The successor is made with no horizon. A
  later addendum of that successor would then scan 10 years, not the
  set's 20, without telling anyone. It also goes against §5d ("takes …
  horizon"). Neither report wrote the code or text for it, so choosing B2
  sends Q16 back for text.
- **B3 (exempt successors, as addenda are).** The successor keeps a
  horizon with no axis. This changes spec §3 and decode
  (`check_header_flags`), and the spec is frozen, so it is a spec PR first.
- **Recommendation: B1.** It fails closed, its remedies run, and it needs
  no spec change. Both architects recommend it.

**O2. AT81 on a predecessor without fingerprints: block J1, or fix it in
the next spec round?**
- AT81 tells the holder to keep the hot child with seed P or with its
  records. On a predecessor made with `--no-fingerprints`, both routes are
  refused. Each refusal names a fix that runs, so the holder gets there in
  one or two more steps, never to a wrong card.
- Grade: Important by the likelihood test. The spec is frozen.
- **(a)** File it as a must-decide for the next spec round (AT81 should
  print only the `--replace @<h>` form on a predecessor with no fingerprint
  and no key at its hot seat). J1 builds AT81 as written.
- **(b)** Hold J1 for a spec PR first.
- **Recommendation: (a).** Q8's ruling already accepted the seed half of
  this path (H2b), and Opus's H11 makes the record half one true refusal.

## Merge instructions for the fold author

Wait for Brian's answers to O1 and O2. If O1 is B2 or B3, stop: neither
report has text for them.

**Q16 (if O1 = B1).** Take Opus's report, section "Q16", "Exact text"
blocks (1) to (8), verbatim, filling `<date>` with the ruling's date.
Then:
- Add `successor_horizon_no_axis` to step S's "Texts (for chain_text.rs)"
  list (plan ~L3988), right after `no_path_convention`.
- Take nothing from Fable's Q16 section.

**Q17.** Take Opus's report, section "Q17", "Exact text" blocks (1) to
(7), verbatim, filling `<date>`. Then:
- Add `kept_child_record_unconfirmed` to step H's "Texts (for
  chain_text.rs)" list (plan ~L4498), right after `kept_hot_child_warning`.
  (`kept_child_unconfirmed`, from Q8, is also missing from that list. Add
  it in the same place.)
- From Fable's report take nothing: no H7 doc edit, no `hnp()`/R11
  change, no R58, no §4.3 line, no step H row line, no count edits, and
  not its Q17 FOLLOWUPS line.

**AT81 (if O2 = (a)).**
- Add one FOLLOWUPS line under `mr-fold-j1-plan-decided-gaps`, after
  Opus's Q8 line:
  ```
    - AT81 (spec, frozen; graded Important, must-decide for the next spec round): on a predecessor without the Fingerprints TLV and without a key at its hot seat, both routes AT81's H-R source line prints are refused (seed P by H2b, the record by H11), and the record route on such a card also needs the predecessor's own hot-seat path, which H-R does not list; each refusal names a remedy that runs. AT81 should print only the `--replace @<h>` form there.
  ```
- Also file the item where the next spec round's must-decides are
  tracked, with status `must-decide`.

**Counts after the merge** (each checked by command above):
- FJ1 rows: **193**, unchanged. TRACE Total: **3,247**, unchanged. Kinds
  `add = [11, 65, 5, 73, 12, 2, 25]`, unchanged.
- `#### Edit R` blocks: **43**, unchanged (Opus edits R38, R41, R42 and R53
  in place).
- `#### Edit H` blocks: 8 → **9** (H11). Step H's run at L4771 becomes
  "applied 9 edit(s) of step H"; this is the only site.
- §4.2 homes: unchanged (H 22).
- Step 0's marker count: **17**, unchanged (the Q16 and Q17 markers become
  ANSWERED).
