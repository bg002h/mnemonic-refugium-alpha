# Whole-diff adversarial review — spec PR 45/47 build, r2

Scope: `387c6a4..fd7128b` on `claude/project-thread-o0042a`. That is r1's
range (`387c6a4..8ba1407`) plus `ec47dd7` (the r1 report) and `fd7128b`
(the I-1 fold). Spec: `design/SPEC_refugium_mr1.md` status entries L4320
(Build impact L4389) and L4482 (Build impact L4534), §5c *Minting from the
hot child's public record* L10485-10910 (*Online checks* L10532, *The
parent's fingerprint* L10638-10712), *Cold seed* L10311-10335, §7 `create`
L13380-13395 and the closing checklist L13877-13900, §7 `verify` parentage
form L14601-14715, and §9 Q43. r1's Minors and Nits (M-1..M-4, N-1..N-5)
are not re-reported. I do not think any of them is Important.

## What was run

- `cargo test --locked` (whole workspace at `fd7128b`, captured once to a
  file): **2,696 passed, 0 failed, 31 ignored**. That is r1's 2,693 plus
  the 3 new rows, and all three ran by name and passed.
- `cargo fmt --check`: clean. `cargo clippy --locked --all-targets -- -D
  warnings`: clean.
- **The rows fail without the fix.** I used a scratch worktree at
  `fd7128b` with `crates/mr-cli/src/create.rs` taken back to `ec47dd7`
  and ran the 3 rows in their own target directory. The worktree and
  target were removed afterwards, and `git worktree list` shows only the
  main tree. All 3 rows **FAILED**:
  - `pr45_record_run_accepts_typed_letter_create` and `…_upgrade`: exit 1,
    "seats @0 (letter A) and @1 (letter B): letters typed, not checked
    against a seed: … or pass `--accept-typed-letter @0
    --accept-typed-letter @1`". This is r1's I-1 refusal.
  - `pr45_record_run_upgrade_md1_key_other_path_text`: `create`'s text,
    "seed 1 (letter B, fp bb5fc9ca) has seat @1's fingerprint, but its key
    at m/48'/1'/1'/2' is not the one given for that seat: … give it with
    `--keys @1=`". That is the `md1_key: false` branch, reached by the
    pre-pass.
  - With the fix, all 3 pass.
- **TRACE.** I re-added the counts table by script, using columns D … A
  (the "of which new" column left out). Every phase row's columns sum to
  its Rows. Each column sums to the Total row (D 99, P 517, W 103, O 484,
  F 221, V 207, A 411), and the phase Rows sum to **2,042**. The fold's
  deltas match the kinds of the 3 rows: M13a A+1 (create row, A), M13b
  P+1 (the md1 row, P) and A+1 (upgrade row, A). Each row name is exactly
  one `fn` in the tree and one TRACE row. The cited lines hold their
  quotes: L10648 "among seats that are not a hot seat, its other seat-map
  refusals" (§5c) and L7991 "seed and no `--word1` confirms, unless
  `--accept-typed-letter @j` is" (§5c, *Seat map, seed letters and kits by
  role*). L14131 is §7 `upgrade`'s "key at <path> is not the md1's key for
  that seat" text.

## I-1 fold: verdict

**Correct.** In `crates/mr-cli/src/create.rs:1887-1922`, `accept_typed`,
`md1_keyed` and `seat_line_letters` are now computed once, after
`hotrun::history` and before the hot plan. The same values reach the
pre-pass's `LetterInputs` (`:1976-1988`) and the main pass's (`:2107-2122`).
The two calls now differ only in `record_letters` (empty in the pre-pass)
and `skip_seat` (`hot_seat` in the pre-pass, `None` in the main pass), as
the spec requires (§5c L10645-10656: the run's seat-map refusals among
non-hot seats, not stricter ones).

**Complete.** `create.rs` has only these two `LetterInputs` constructions.
The third is the codec's corpus at `corpus_m10a.rs:1857`, which is not a
record run. `create` and `upgrade` share `run_numbered`, so both verbs are
covered. `md1_keyed` now ranges over `0..n`, where `n =
cold_inputs.len()`. That equals the old `0..inputs.len()`, since `inputs`
gets one entry per `cold_inputs` entry (`:2039-2046`). The other inputs
(`seeds`, `seat_map`, `word1`, `fingerprints`, `upgrade`, `network`) and
the seats' fingerprints were already built the main pass's way.
`create_letters` keeps each seat's record or plate fingerprint in `fps`
whatever `fingerprints` says (`seating.rs:3846`). So the newly allowed
`--no-fingerprints` record mint still gets the parent's-fingerprint
check (2), which compares every seat of letter L with `--hot-parent-fp`.
Admitting those mints therefore weakens no funds check.

The fold note says `seat_line_letters` changes only prints. That is
correct: in `create_letters`, `seat_line_letters` shapes only the
"not checked" print line (`seating.rs:4108-4135`). The typed-letter
refusals (`LetterTypedUnconfirmed`, `LettersTypedUnconfirmed`) do not read
it.

**The ordering change is consistent with the spec.** An
`--accept-typed-letter @j` naming no placeholder (`nb.stored`,
`create.rs:515-523`, exit 1) used to be refused after the hot plan and is
now refused before it:

- `--word1`'s identical seat check already runs earlier (`:1731-1743`), so
  the two letter-consent flags are now checked in the same place.
- The hot plan holds the own-card questions on stdin. §7's convention is
  that input refusals that depend on no answer come "before any question
  on stdin" (L12771, L13211; build review M13a r2 r2-n-3, `create.rs:1745`).
  Moving the check ahead of the questions follows that convention.
- §5c's online order (a)-(i) (L10532-10611) and spec PR 47's step order
  (L10656) do not list this refusal. The pre-pass at check (e) now
  succeeds where it used to refuse wrongly, so the (e) → (f) → (g) → (h) →
  (i) order is unchanged.
- The exit code is unchanged (1).

No row pins the new position (see N-1). That is acceptable for an exit-1
input error with no funds effect.

## Re-scan of `387c6a4..fd7128b`

I re-read the following against the spec:

- `hotrecord.rs` (whole).
- `create/hotrun.rs`: `parent_checks`, `plan_from_record`, the pre-pass
  and `given_seats`.
- The `history.rs` diff: `HotKeys`, `confirm_record`, `floors_record`,
  `plan_record`, the sharing form in `hot_on_plan`, `seat_holds`,
  `filled_forward` and `md1_forward` with `key_unknown`.
- `verify/parentage.rs` (whole).

Specific checks:

- **PR 47 step order at (e).** `one_fingerprint`, then the pre-pass
  (non-hot seat-map refusals), then `parent_fp_check`, whose steps run
  (1) `00000000`, (2) field required and each seat of letter L compared,
  with unknown fingerprints warned, (4) other-letter seats, this card's
  and given cards', a given card's seat of letter L not compared. Then (f)
  compares the field with the record's fingerprint, last. This matches
  L10656-10712. `upgrade`'s shared-parent-letter refusal
  (`hot_parent_letter_check` in `parent_checks`, `hotrun.rs:359`) runs
  before (b), so it precedes the steps as L10650-10652 requires. The
  seat-map refusals that involve the hot seat's letter run in the main
  pass after (h), via `record_letters` (`seating.rs:3929-3940`), as
  L10653-10655 requires.
- **Cross-card guard without a parent seed.** A record with no key at a
  path leaves the seat undecided (`key_unknown`, `seat_holds` → `None`,
  `among_candidates` → `None`) and never marks it "not held". The guard
  is not weakened beyond §5c risk (7), and the sitting's step (5) reruns
  it with `HotKeys::Seed(&child)` (`parentage.rs:479-487`).
- **Sharing form.**
  - A named card with no hot seat is admitted only by its entry: seed L's
    derived child letter, or the record's child and letter.
  - It is refused unless `owner_own`, with the fixed text.
  - Its unconfirmed print carries the sitting tail for a record.
  - `--hot-on` with `--hot` still needs a hot seat (`HotOnNoHotSeat`).
  - The missing-history refusal is suppressed only while the sharing
    card's own refusal is pending (`sharing_pending`), and that refusal
    then fires in `hot_on_plan`.
- **Parentage form.**
  - Step (1): seat fingerprints from the TLV or `--keys`, then the
    field's two texts, then the key check of unknown-fingerprint seats,
    refused when no key is given.
  - Step (2): the parts are checked in the spec's order (letter, master
    fingerprint, hot-seat key, BIP 86/84/49/44), with seed L's own keys
    named.
  - Steps (3)-(5) as in the spec.
  - The `fills_seat` expression (`parentage.rs:502-510`) parses as
    intended, since `&&` binds before `||`.
  - The record's hot-seat path is always among the required paths, so a
    `--no-fingerprints` card's hot seat is still checked by key.
- **Secrets.** The fold adds no text built from secret input. The new rows
  use public values only.

I found nothing Critical or Important that r1 missed.

## Critical

None.

## Important

None.

## Minor

None.

## Nit

### N-1. The fold's ordering change is not pinned by a row

- **Where:** `crates/mr-cli/src/create.rs:1890-1901`. The TRACE fold note
  says: "One ordering change: `--accept-typed-letter`'s seat check … now
  runs before the hot plan".
- **Spec:** none specific. It follows the "before any question on stdin"
  convention (§7 L12771, L13211).
- **Scenario:** a later refactor moves the check back after the hot plan.
  A record run with an own-card question would then ask on stdin before
  refusing `--accept-typed-letter @9`. Nothing would fail.
- **Fix (optional):** a record-run row with an own-card question
  pending and `--accept-typed-letter` naming no placeholder, asserting
  exit 1 with the "has no placeholder" text and no question on stderr.

C / I / M / N: 0 / 0 / 0 / 1

**GREEN**
