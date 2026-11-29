**⚠ STOPPED before authoring: 1 Critical (item 1 cannot be specified without architect rulings Q1-Q6). No FIX document and no gate script are committed.**

# W14S2 S2b FIX author report

Branch `fix/w14s2-s2b` from `origin/master` 750d8a97 (worktree
`/scratch/code/shibboleth/mr-w14s2-s2b`). Brief: coordinator
`briefs/s2b-fix-author.md`. Inputs read: coordinator
`status/design-q-heir-deadline-choice.md` "Brainstorm 2026-11-05" (L23-41);
`handoffs/w14s2-gui-walk.md` W95-W103 (L817-824); refugium-wallet
`origin/design/w14s2-staging:design/W14S2_STAGING.md` S2 (L48-86);
`design/SPEC_refugium_mr1.md` §16 (L37002-37700) and §7 `current`'s
relative-lock lines (L31841-31862); code cited below by file and line.

Report location: the brief names
`/scratch/code/shibboleth/mnemonic-refugium/design/agent-reports/`; that
checkout sits on another branch (`design/w14-roles-seeds`), so this report is
at the same repo path in this branch's worktree and committed here.

## Item 2: block time throughout (no mr change; one-line note)

**Note for the FIX doc: mr's every default lock is already height-based and
every calendar date it prints for a height is already an estimate; S2b
changes nothing in mr for this ruling.** Evidence (code read, not doc
comments):

- `mr` has no default lock of its own: §16 item 1 (L37074-37077) "it gains
  no default lock, preset or flag for them". The only locks it supplies are
  the six `--template-preset` templates,
  `crates/mr-codec/src/app/create.rs:83-114`: every `after()` is
  `after(1260000)` (a height, < 500,000,000) and the only `older()` is
  `older(65535)` (block; no `1 << 22` type flag).
- The only defaulted Δ is the height Δ: `create.rs:2223`
  `delta_height: db.or(preset.map(|_| guard::SUGGESTED_DELTA_BLOCKS))`
  (52,560, `guard.rs:67`), `delta_time: ds` (no default); same in
  `app/create/chainrun.rs:465` and `plan_analysis/normalize.rs:536`.
- Height dates print as ranges or with "≈": "estimated to open between
  <d1> and <d2> (block <H>)" (§16 item 1, L37086-37087) and "(≈ <date>,
  reached by this run's tip)" (item 4, L37267).
- Not a default, left as is: `policy::suggested_delta()` still suggests
  "52,560 blocks (or 31,536,000 s)" when a run's Δ is off the suggestion
  (`create.rs:4048-4056`, text built at `guard.rs:3616-3617`). It is advice
  to a holder who already chose a time Δ, not a default; if the architect
  reads "block time throughout" as dropping the time alternative there,
  that is a printed-text change (manual lockstep) and should be said.
- `--lead`/`--min-lead`/`--horizon` are durations converted to blocks
  (§7 L31822-31824), not locks.

Not covered: I did not audit every printed date in mr for an "estimate"
wording; I checked the S2 lines and the hand-out lines named above.

## Item 1: the 50% reminder (STOPPED)

### What S2 actually ships (as built at 750d8a97)

S2's "month-11 boundary" is **not a per-UTXO clock**. It is a per-epoch
*deposit height*: §16 item 4 (L37213-37229) B_s(e) = least A_j(e) − O_i over
pairs (i an `older()` path, j an heir path with a height `after()`); "A coin
of epoch e deposited at the boundary or later opens path i no earlier than
path j's `after()`". On V: B(0) = 428,120 − 56,940 = 371,180 (48,180 blocks
past the fixtures' tip 323,000). It is reported in three places:

1. `create`/`upgrade` kit-notes line "      epoch move: from block <B> (…),
   a coin deposited in epoch <e> opens spending path <i> no earlier than
   spending path <j>'s after() date<ending>" (L37240-37276; rows
   `w14s2s2_boundary_*`).
2. `current`'s warning "warning: if path <keys_j> is an heir's: at slot
   <s>, epoch <e> passed its boundary at block <B>: …; to keep path
   <keys_i> first, pass `--epoch <e'>` to `mr address`" (item 5,
   L37295-37320) — this warning *is* W100's next-epoch receive/change
   default as shipped (W103: `current` never moves its answer; it warns and
   names `mr address --epoch`).
3. Typed: `mr_codec::current::Answer.boundary: Option<Boundary { height,
   path_i, path_j }>` (item 4 *Typed*, L37277-37286; `SPEC_mr_codec_api.md`
   §3.9).

The per-UTXO clock mr already has is §7 `current`'s relative-lock line
"path <keys> opens about N days after each deposit confirms: spend or
refresh each UTXO before then (§7a)" (spec L31841-31847;
`crates/mr-codec/src/current.rs:521-547`), N = the full `older()` wait.

So "the boundary mr reports fires at 50% of the time until the next spend
path opens … per UTXO, measured from its confirmation" does not replace B
like-for-like: B is a deposit height per epoch, the ruling is a duration per
coin. Every way of writing it decides a product point the brief forbids me
to choose.

### Values under the candidate readings (computed, V at deposit c = 323,000)

Paths of V: 1 `pk(@0)` (no lock); 2 emergency `older(26280)` (alice,
creator); 3 bob `older(56940)`; 4 carol `after(428120)` AND `older(65535)`,
opens max(428,120, c + 65,535) = 428,120.

| reading of "next spend path" | next opens at | 50% point (blocks after confirm) |
|---|---|---|
| any locked path | c + 26,280 (path 2) | 13,140 (91 d at 600 s, 82 d at 540 s) |
| heir paths, item 3's definition read as written (bob path 3 and carol path 4 are each one heir alone) | c + 56,940 (path 3) | 28,470 (197 d at 600 s, 177 d at 540 s) |
| heir paths per the sentence at L37174-37176 ("On V only path 4 (carol) is an heir path") | 428,120 (path 4) | 52,560 for c = 323,000 (365 d at 600 s), shrinking as c grows |
| VA (alice's own `older(13140)`) | c + 13,140 (path 1) | 6,570 (45 d at 600 s, 41 d at 540 s) |

Present month-11 value for comparison: 48,180 blocks past Finish, for every
coin of epoch 0 (not per coin).

### Questions for the architect (Critical C1: blocks the FIX doc)

- **Q1 (brief's must-decide).** Does W100's next-epoch receive/change
  default (`current`'s item 5 warning, and the `create`/`upgrade` "epoch
  move" line's `--epoch <e'>` advice) keep its own boundary B = A_j − O_i,
  or move to the 50% point? S2 tied them ("one reminder covers liveness and
  the epoch move", W97). If it keeps B, the 50% reminder is a *new*
  liveness text beside it and the "epoch move" line stays word for word;
  if it moves, B's definition, every `w14s2s2_boundary_*` and
  `w14s2s2_current_*` row and §16 items 4-5 are rewritten.
- **Q2. Which paths count as "the next spend path".** Any locked path
  (V: the creator's own emergency key, 13,140), only item 3's heir paths
  (V: carol only), or every path that is not all the creator's? Note mr's
  `current` cannot tell (the card records no roles, L31854-31856 "marked
  'if this is an heir's path'"; W103 dropped `--heir-seats`), so any
  role-based reading works only in `create`/`upgrade`.
- **Q3. "Next" over a coin's life.** One reminder at 50% of the first path
  to open, or a reminder at 50% of each later path's opening too (after the
  emergency path opens, the next is bob's)?
- **Q4. Arithmetic and units.** 50% of a block count: floor or ceil (odd
  waits, e.g. 26,281)? Printed as blocks, as days (at 540 s, as §7
  `current` converts, or 600 s, as `create` does), or both? For an
  `after()` path the time to open depends on the coin's confirmation
  height (A − c), so no single duration exists: is the reminder for such a
  path printed as a rule ("half-way between the coin's confirmation and
  block <A>"), or omitted? (A numeric per-coin value would need the
  confirmation height as an input, i.e. a new flag: see Q6.) Time
  `older()` (512 s units): 50% in seconds, or not read, as item 2 does not
  read time locks?
- **Q5. Where and in what words.** Which verbs print it (`create`/
  `upgrade` kit notes, `current`, both), on stdout or stderr, and the exact
  text. Candidate (not chosen): change §7 `current`'s "spend or refresh
  each UTXO before then" to name the 50% point. Does the Δ/epoch-move
  `<ending>` clause survive?
- **Q6 (brief's second must-decide).** If the answer to Q1/Q4/Q5 puts the
  reminder in `Answer` (a new or changed typed field, e.g. `Boundary`
  gaining a reminder height or changing meaning) or needs a coin-height
  input flag, S2b leaves the small-fix track. A text-only change to
  existing lines stays on it.

### Minor M1: spec L37174-37176 vs its own heir-path definition

§16 item 3 defines an heir path as one "that one person holding an `heir`
role can spend alone" (L37169-37173), and V's SEATS give bob `heir:I` at
@2, so V's path 3 (`and_v(v:pkh(@2),older(56940))`) reads as an heir path;
the next sentence says "On V only path 4 (carol) is an heir path". Item 3's
conditions only read paths with an `after()`, so the outcome there is the
same, but Q2's "heir paths only" reading depends on which is meant.

### Spec contradictions found (errata needed once Q1-Q5 are ruled)

- §16 item 1 L37089-37091 "The reminder boundary of these values is
  105,120 − 56,940 = 48,180 blocks past the tip, at height 371,180 (U11 …)"
  and item 4's heading "The reminder boundary (… W95, W96, W97 …)" —
  contradict the 50% rule whatever Q1 says (at least the word "reminder"
  must move off B if B stays as the epoch-move boundary).
- Staging note S2 L69-71 "The reminder boundary: Carol's date minus Bob's
  wait, which is month 11" (refugium-wallet, not mr; for the coordinator).
- Exact erratum text cannot be written until Q1-Q5 are ruled.

### Manual lines that would change (toolkit `origin/master` 5ec2ba2a, `docs/manual/src/40-cli-reference/45-mr.md`)

Depending on Q1/Q5: L2570 (`current`'s "opens about N days after each
deposit confirms" line), L2649 (`current`'s boundary warning), L3657-3702
(*The unlock order, the heir's 455 days and the epoch move*, the "epoch
move" line at L3702), L4465 (`upgrade` cross-reference). Exact new lines
wait on Q5.

## Not done (by the STOP)

- `design/FIX_w14s2_s2b.md`, RED rows, `scripts/s2b-fix-gate.sh`, the gate
  run and its RED demonstration: all depend on the texts Q1-Q5 decide.
  No cargo run was made, so `cargo --version` against the pin was not
  checked.

Counts: 1 Critical, 0 Important, 1 Minor, 1 Nit (suggested-Δ time alternative, item 2).
