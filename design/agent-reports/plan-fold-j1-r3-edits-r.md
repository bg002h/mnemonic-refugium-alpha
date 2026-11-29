r3-edits-r: 0C/2I/2M/2N

# J1 build plan, review r3 (LAST, hybrid), slice `edits-r` (§8, plan L9581-16311)

Reviewer: Opus, high effort. Read-only on `plan/fold-j1` @ `c261e5a5`. No scratch worktree: the probes used
`mr` on PATH (`0f651aa4`, `crates/` as at `53113fef`), `mk 0.13.0`, and the script E106 extracted to the
scratchpad. Fold hunks in this slice (all from a3914662): D115 `Chain.dup`/`live_bases`/`dup_of`; D120
`fj1_chain_links_and_groups` legs; R51 (AT84 row); R41/R42 `no_path_convention`, `carry_over_flag`, `at84`.
S2 (9a6b7ff3) and S2b (8197f416) touch nothing in L9581-16311.

## Important

### I-1 [pre-r2; missed by r2-fold a3914662's R4 sweep] `NO_REPLACE` still prints a valueless `--room`
- **Where:** PLAN:14310 `chain_text::NO_REPLACE`; SPEC:20600-20602; TRACE:6316 `fj1_succ_no_replace_refused`;
  FOLLOWUPS:3220 (r2 M-9).
- **Failure:** the text is "… give `--replace @<i>` for each seat to replace, or `--room` and `--shapes <file>`
  for a room successor (a full move)". Followed literally, `--room --shapes f` gets clap's "error: a value is
  required for '--room <n>' but none was supplied", exit 2 (probed). If the value is supplied, the kept seats'
  round-0 keys then hit ROOM_LINE + AT76, exit 1. This is the same chain that made r1 front I-3 and r2 front
  I-1 Important, and R4 ("the `--room` texts are fixed like AT84") covers it.
  - FOLLOWUPS r2 M-9 lists four texts: "Q6's remedy, the carry-over flags remedy, AT84 and AT74's".
  - a3914662's annotation closes AT84 and the two R4 texts, and keeps AT74 Minor. Q6's remedy is neither
    fixed nor graded. §3.3's row (PLAN:607) omits it too.
  - TRACE:6316 runs "R's command" (`--room 16 --shapes N.shapes`, round-1 keys), never the printed text.
- **Likelihood:** fails closed, but a printed remedy fails as printed. It needs one condition: a carry-over
  `--supersedes` with no `--replace`, a plausible first try. So it stays I.
- **Fix (build stop-and-ask; plan-owned spec edit as R4):**
  - SPEC:20601-20602 and `NO_REPLACE`: "… or `--room 16 --shapes <file>` for a room successor (a full move;
    <file> every shape you keep, in card seats, keys at the new round's paths)".
  - TRACE:6316: the new text, and "each remedy run as printed (the second with <file> N's shapes file and every
    seat's key at round 1's path)".
  - §3.3 row and FOLLOWUPS:3220: name Q6's remedy as fixed.

### I-2 [r2-fold a3914662] The R4 texts are not "like AT84": followed literally, they still exit non-zero
- **Where:** PLAN:14277-14280 `no_path_convention`, PLAN:14286-14291 `carry_over_flag`, SPEC:20565-20567 and
  20626-20628; TRACE:6317 and 6319.
- **Failure:**
  1. *No keys clause.* AT84 says "keys at the new round's paths"; these two texts do not.
     - S's command with `--slots f`, followed as printed (`--room 16 --shapes N.shapes` in place of
       `--slots f`), keeps `@0=B0r0 @1=…r0`. It gets ROOM_LINE, "seat @0 (letter B): export its key at
       m/270028'/1'/32'" and the path refusal, exit 1 (TRACE `fj1_succ_room_line_before_at76`'s path).
     - U's run behaves the same: its keys are at BIP-48 paths.
     - TRACE:6319 says "each remedy run as printed" but adds "and its keys at round 1's paths". TRACE:6317 says
       "run as printed" but swaps U's keys for m/270028'/1'/0' and /1'. This is r2 front I-2's pattern: a row
       labelled "as printed" that adapts the remedy.
  2. *"in its place" replaces one flag.* `carry_over_flag` names only the first shape or field flag. A
     carry-over that repeats a first card's table flags (for example `--slots f --delta-blocks 52560`)
     follows the remedy and gets clap's "the argument '--shapes <file>' cannot be used with '--delta-blocks
     <N>'", exit 2 (probed). No row has two flags.
- **Likelihood:** fails closed, but the printed remedies fail as printed. Each case needs one condition: a
  carry-over of a non-convention card, or a reused first-card command. So it stays I by the r1 I-3 precedent.
- **Fix (build stop-and-ask; owner picks):**
  - (A) Plan-owned spec edit, as R4 intended:
    - `no_path_convention`: "… give `--room 16 --shapes <file>` (<file> every shape you keep, in card seats,
      keys at the new round's paths; 16 keeps the default room)".
    - `carry_over_flag`: "… drop it, or give `--room 16 --shapes <file>` in place of it and of every other
      shape or field flag given, for a room successor (a full move; <file> every shape you keep, in card
      seats, keys at the new round's paths)".
    - TRACE:6319 gains a two-flag leg.
  - (B) Keep the text. TRACE:6317 and 6319 then read "run as printed: exit 1, ROOM_LINE then AT76; with the
    keys at the new round's paths: exit 0", and FOLLOWUPS files the two-flag case as a spec must-decide.

## Minor
- M-1 [r2-fold] R51 (PLAN:13840) names the adaptations of legs (a) and (c). Step H's leg (b) (PLAN:5157) also
  drops `--seeds "<B words>"`, which AT84's "or drop `--hot-child`" does not say, so (b) as printed is never
  run. Conditions: it probably passes (B fills @0), and no wrong output.
- M-2 [r2-fold] The D115 `dup_of` doc (PLAN:10266-10272) lists "group, retired state and live base cards".
  Step C item 0 and FOLLOWUPS `mr-fold-j1-card-given-twice` add "base" and "`report`'s chain shapes". The code
  is right (C8 dedups the addenda); only the doc is short.

## Nits
- N-1 [pre-r2] R51's command reads "`--word1 @1=K1 @1=K1r1`", with `--keys` missing before `@1=K1r1`.
- N-2 [pre-r2] `no_path_convention`'s doc (PLAN:14275) cites "L20544-20546"; the text is now at SPEC:20564-20567.

## Case tables (rules an r2 fold changed in this slice)
| Rule / input | Decided output | Cell |
|---|---|---|
| R6, `[A,N,A]` | one group; `dup_of(2)=0`; copy unlinked; live base N; room 15; next slot 3; no AT74 | decided, run by the pre-gate (3/3 `fj1_chain`) |
| R6, `[N,N]` / `[S,N,S]` | one group, no finding; live base first N / first S; N retired, copy not | decided, run |
| R6, a copy as link target | `find` skips `dup[j]`, so it links to the first copy | decided (C5) |
| R6, `export` (`read_all`) | the same `dup` (`read` wraps `read_all`, C4) | decided |
| AT84 (a) with `@2=` | refused by create.rs:2671-2690 "… drop its `--keys`"; the text now says to drop it | decided |
| AT84 (c) `@2=` X0 at m/270028'/1'/34' | equals the derived child key at round 1 (`hot::derivation_path` is the plain path) | decided, consistent |
| carry-over flag, one flag | "in its place" removes the clap conflict | decided |
| carry-over flag, two or more flags | clap conflict | **undecided (I-2.2)** |
| room remedies' keys | ROOM_LINE + AT76, exit 1 | **text silent (I-1, I-2.1)** |

## Create-input table (commands this slice prints; flags added by a step count once added)
| Command (source) | Check | Result |
|---|---|---|
| AT4 `mr address … --epoch E --slot S --index I --seeds --keys --seat-check --kits-updated --height --time --card` | address `--help`; `--kits-updated`/`--card` added by V | OK |
| AT5 `mr member … --for-spend --as policy …` (no `--kits-updated`) | member `--help`; V's `conflicts_with = "for_spend"` | OK |
| AT53, check line `mr verify NEW_CARD --card … --seeds --keys …` | verify `--help` + V's `--card` | OK |
| `mk encode --xpub … --origin-fingerprint`/`--privacy-preserving --origin-path --policy-id-stub` | `mk encode --help` (0.13.0) | OK |
| `mr current … --lead 30y --card AQ` (R57) | `--lead` exists; `--card` added by V | OK |
| `NO_REPLACE`'s `--room` | clap needs a value | **FAIL (I-1)** |
| `no_path_convention` / `carry_over_flag` `--room 16 --shapes <file>` | values present; keys and further flags | **FAIL as printed (I-2)** |
| AT84 (a)/(b)/(c) | traced through create.rs:2655-2690 | OK (M-1) |
| E106 `python3 scripts/fold-j1-repin-check.py BASE` | run read-only with BASE=HEAD and BASE=53113fef: "repin-check: OK", exit 0 | OK |

**Run what you print:**
- Ran: E106 (above), and the four clap probes in I-1 and I-2.
- Machine-checked by the pre-gate: D120 (`fj1_chain` 3/3), D121.
- Rows with derived values only (`--supersedes`/`--addendum-to` unbuilt): R51, R50, R52, R55-R58, E111,
  E112, U1. Their derivations checked: R51 (above), E112's command against the AT53 template, U1's flags.
- Rows that pin text only: D122-D126 (codec bits), R21-R25.

**Advice lens:**
- AT84 (a) is runnable as now worded.
- `no_path_convention`, `carry_over_flag` and `NO_REPLACE` fail closed but do not run as printed (I-1, I-2).
- None gives a wrong card, a wrong seat binding or wrong data.

## Fold accounting
- 0C/1I/2M/0N came from r2-fold a3914662 (Opus high): I-2, M-1, M-2.
- Pre-r2: I-1 (text that the a3914662 R4 sweep left open), N-1 and N-2.
- 0 from s2-fold 9a6b7ff3 or s2b-fold 8197f416.
- Outside the slice: no Critical.

0 / 2 / 2 / 2
