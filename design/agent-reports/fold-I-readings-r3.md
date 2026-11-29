# Review r3 (scoped): "Build readings of fold I (spec PR 74)", r2 fold (commit 3a785e3)

Reviewer: adversarial re-review agent, 2026-10-11. Scope: the three r2
Importants (`fold-I-readings-r2.md`) as folded by `3a785e3`; any new
Critical or Important that `git diff 0b21fae 3a785e3` brings in; and
gaps in the r2-fixed text that leave the implementer a choice. Checked
against the code at `0cd11ab7` (`crates/` is unchanged on this branch).
Each finding is tagged "from the r2 fold (3a785e3)" or "pre-existing
(7176c23/0b21fae)".

## What was checked

- **Citations.** I built a difflib map of `0b21fae` onto `3a785e3`, with
  every `L####` token masked. It leaves three changed regions:
  - new `SPEC:9369-9372`, item (4)'s Build impact;
  - new `SPEC:9380-9389`, item (11)'s Build impact and the dropped
    "(none)";
  - new `SPEC:21749-21752`, the seats lines' place.

  Every other change only renumbers a citation. Of 1,705 cites on
  mapped lines, every one points at the line its old cite named.
  0 are wrong, and 0 are stale on unchanged lines. No cite targets an
  edited line.
- **Protected blocks.** `git diff 0cd11ab 3a785e3` has no hunk in
  `SPEC:18266-19234`. That span runs from fold H's "If a seat's key is
  in doubt" block to the "texts that end with <the seat-key pointer>"
  line, and it holds every §5c procedure block ("When create refuses a
  root" at 18604, "Restoring from the root plate" at 18943). The text
  pinned word for word by `fh_items.rs:520-531` and
  `fi10_pointer.rs:55-69` is byte-unchanged.
- **Quote check.** `python3 scripts/trace-quote-check.py` prints:
  "3649 rows with a Quote column: 3029 quote spec text, 620 cite none;
  190 rows with a quote the spec does not hold (192 pieces: 0 new, 192
  allowlisted); 0 stale allowlist entries; 0 unparsed". It exits 0.
- **Simulated build edits.** In a scratch copy I applied the owed TRACE
  edits:
  - re-quoted row 5768 to "prints no weaker-shape line";
  - re-quoted row 5784 to "`--room` on an md1 card without the path
    convention is refused";
  - deleted row 5775;
  - dropped the three allowlist entries.

  The checker then exits 0 with 189 allowlisted, 0 new and 0 stale. So
  both new quotes are spec text as written, and `SPEC:10281-10282` holds
  the (11) re-quote word for word.
- **Item (4)'s owed test, run.** In a scratch copy of the workspace,
  with the vendored sources, I ran `fi_shapes_address_weaker_shape_line`
  un-ignored and instrumented (see R3-I1).

## R2 items: status

- **R2-I1 (seats lines' place): rule fixed; one stale phrase left
  (R3-I2).** `SPEC:21749-21752` now says:

  > root 1's lines come first, each root's lines in shape order, and
  > they print together, as one block, immediately before the first
  > "root <n> is on no signer" line (§5c *Root mode*), on the same
  > stream as that line

  `FOLLOWUPS.md:2310` (8) says the same. This matches the code:
  - `rootrun::report_lines` (`rootrun.rs:558-570`) pushes every root's
    "on no signer" line first, so the block goes at the head of the
    vector it returns;
  - the line goes to stdout through `Report::lines` (`common.rs:667-670`,
    via `create.rs:3900`);
  - roots are numbered from 1 (`rootrun.rs:36`, "Its position on the
    command line, from 1");
  - the "on no signer" line prints for every root in every `--root` run
    (`rootrun.rs:568-570`; spec `SPEC:13782-13783`, unconditional), so
    the anchor always exists.

  The build prints no seats lines today, and §4 item (8) records them
  as owed to the build. The old anchor "before "root <n>'s children
  alone spend …"" is gone everywhere. But the same sentence still opens
  "the report's first lines" (R3-I2).
- **R2-I2 (weaker-shape test): shape fixed, but the test is vacuous
  (R3-I1).** `SPEC:9369-9372` and `FOLLOWUPS.md:2308` now name J3 and
  k = 0, 1, 2, and they assert that no other shape's display id is
  named. The two texts agree. But they give no exit status, and they
  keep the existing test's key source, which `address` refuses. So all
  three runs exit 1, and the assertion holds whatever the build prints.
- **R2-I3 (`--room` rows): fixed.** One row is re-quoted to text the
  spec holds (verified above). The other row is retired with its test,
  and the reason is given. No reference to the retired row's rule is
  left in the new text. The remaining mentions are all expected:
  - TRACE rows 5775 and 5784, and the allowlist lines 7-8, are owed to
    the build and kept until it runs, as `SPEC:9387-9389` says;
  - `IMPLEMENTATION_PLAN_mr_fold_I.md:777` is historical;
  - `FOLLOWUPS.md:2260` is the resolved entry's historical "What";
  - `SPEC:9098-9099` is R2-M4, already deferred.

  The retirement's TRACE bookkeeping is not stated (R3-M1).

## Important

### R3-I1: item (4)'s owed test passes on any build; its fixture's `address` runs are all refused (from the r2 fold, 3a785e3)

- **Where:** `SPEC_refugium_mr1.md:9369-9372`:

  > un-ignored and turned to assert that on journey J3's three-shape
  > card `address --shape k`, for each k of 0, 1 and 2, prints no line
  > that names another shape's display id ("shape <j> (id <x>)", j ≠ k)

  `FOLLOWUPS.md:2308` says the same.
- **Evidence:** "turned to assert" keeps the existing test's run
  (`fi4_shapes.rs:874-884`). That run gives `--keys` the journey's
  `@i=<record>` values (`root_fixtures/mod.rs:347`, `keys_from_children`).
  I ran the test un-ignored at `0cd11ab7`. For k = 0, 1 and 2 alike,
  `address` exits **1** on stderr with "mr: seat @0, letter B: no seed
  and no plate given (record 1 at its path confirms a seat a seed fills,
  and never supplies its key here): …". Before refusing, it prints only
  the tip, set id, card digest, member and deposit lines.
  - The test has been `#[ignore]`d since it was written, so its broken
    harness never surfaced. Its own `code(&o, 0)` would fail.
  - The new wording names no exit status (r2's fix wording had "exits
    0"). It asserts only an absence, so on this harness it passes
    vacuously: a build that printed the weaker-shape warning after the
    keys check would still pass.
  - With `--seeds` holding FX2's children B, C, E, D, F, H and G, in
    card-seat order and testnet with no passphrase, all three runs exit
    0. Each prints "address (receive, index 0, shape k (id x_k)): …" and
    no other shape's id (ids 37b62ed4, f73e2a07, 4bf89142 at
    `0cd11ab7`). So the intended assertion can be met.

  An implementer who keeps the run as written gets a green test that
  checks nothing. One who adds `code(&o, 0)` gets a red test and must
  invent a key source.
- **Fix** (`SPEC:9369-9372` and `FOLLOWUPS.md:2308` (4)): "un-ignored
  and turned to assert that on journey J3's three-shape card (the test's
  `j3_card()`), for each k of 0, 1 and 2, `address --shape k --epoch 0
  --slot 0 --index 0` with the test's tip and `--seeds` FX2's children
  of the seat letters in card-seat order (B, C, E, D, F, H, G; testnet,
  no passphrase) in place of the `@i=<record>` `--keys`, which `address`
  refuses, exits 0, prints its "address (receive, index 0, shape k (id
  x_k)): " line, and prints no line, on stdout or stderr, holding "(id
  x_j)" for any j ≠ k".

### R3-I2: "the report's first lines" contradicts the new anchor (pre-existing, 0b21fae; left by the r2 fold)

- **Where:** `SPEC_refugium_mr1.md:21740-21741`:

  > **Root mode: report** (*default*): per shape, which seats each root
  > makes, the report's first lines (the **seats lines**, …

  The same sentence then gives the anchor (`:21749-21752`).
- **Evidence:** in a `--root` run, `create`'s report prints many stdout
  lines before the root lines:
  - the bundle lines (`create.rs:3826`);
  - the hot child's prints (`:3836`);
  - the seed-count lines (`:3876`);
  - the cross-card lines (`:3881`);
  - only then `rootrun::report_lines` (`:3900`), whose first line is
    "root <n> is on no signer".

  So the seats lines cannot be both "the report's first lines" and
  "immediately before the first "root <n> is on no signer" line". An
  implementer told to decide nothing must pick one: the top of the
  `create` report, or the head of the root lines. R2-I1's fix was meant
  to remove exactly this choice. The phrase came in with the r1 fold
  (`0b21fae`; not in `7176c23`), and the r2 fold left it.
- **Fix:** replace "the report's first lines" with "the first of the
  report's root lines (their place is below)". Optionally, add after "on
  the same stream as that line": "(stdout; other `create` report lines,
  such as the bundle and hot-child lines, may come before the block)".

### R3-I3: item (8)'s rows name no fixture, no expected lines and no check of the block's place or root order (pre-existing, 7176c23/0b21fae; in the r2-rewritten (8))

- **Where:** `SPEC_refugium_mr1.md:9375-9377` ("(8) the report's seats
  lines, with rows for K = 1 (one root, one, two and three seats) and
  K = 3 (a shape where the root makes no seat prints nothing)") and
  `FOLLOWUPS.md:2310` (8), which the r2 fold rewrote.
- **Evidence:** the r2 fold decided the place and the root-major order,
  but no owed row checks either.
  - No row has two roots, so "root 1's lines come first" is never
    exercised.
  - No row asserts the block sits immediately before the first "root
    <n> is on no signer" line. A build that printed the block anywhere
    would pass. R2-I1 warned that "the (8) rows … will pin whatever the
    implementer chose".
  - No fixture is named for any of the rows. Two of the named cases
    have no existing journey:
    - K = 1, three seats: J1, J1c and J2 give root-made seats @0 and @1
      only, or @0 and @3 only;
    - K = 3 with a shape where the root makes no seat: J3's FX2 makes a
      seat in every shape. In J3b, FX4 {E, F} makes @2 and @4. @2 lies
      in shapes 0 and 1, and @4 in shapes 1 and 2, so FX4 too has a
      seat in every shape.

  The implementer must invent fixtures and derive the expected text.
  The project rule forbids leaving that choice.
- **Fix** (both places): name the rows and their full expected output,
  for example:
  - (a) J1 (K = 1, FX1, seat map B,D): the report holds "root 1 makes
    seats @0 and @1" as the line immediately before "root 1 is on no
    signer: …".
  - (b) J3b (K = 3, roots FX3 {B, C, D, G, H} and FX4 {E, F}, seat map
    B,C,E,D,F,H,G): the six lines below, in this order, as one block,
    immediately before "root 1 is on no signer: …". They are derived
    from `J3_SHAPES` and the seat map; the spec author should confirm
    them against a run.
    ```
    shape 0: root 1 makes seats @0, @1 and @3
    shape 1: root 1 makes seats @0, @1, @5 and @6
    shape 2: root 1 makes seats @3 and @5
    shape 0: root 2 makes seat @2
    shape 1: root 2 makes seats @2 and @4
    shape 2: root 2 makes seat @4
    ```
  - (c) a named fixture for the one-seat K = 1 form, for example the
    mask-{B} cases' root on J1's template, giving "root 1 makes seat
    @0".
  - (d) a named fixture for three or more seats on K = 1.
  - (e) a named fixture for the K = 3 no-seat case. One option is J3b
    with a seat map that puts E and F only at @4, @5 or @6, so FX4 makes
    no seat in shape 0, if that passes the heir rules. Otherwise drop
    (e) and say so.

## Deferred (Minor)

- R3-M1 (from the r2 fold, 3a785e3), `SPEC:9383-9387`, `FOLLOWUPS.md:2312`: "retired with its test" does not give the TRACE bookkeeping. That is TRACE's convention (the Rule reads "**RETIRED at <commit>** …; was: …", not counted, `TRACE:6580-6582`), FI-4's count "23 rows: P 6, W 3, O 9, A 5" to 22 and P 5, the Total, and the FI-4 guard prose at `TRACE:5749-5751`, which names the retired row as a guard. R2-I3's fix asked for the new count.
- R3-M2 (from the r2 fold, 3a785e3), `SPEC:9366-9372`: item (4) re-quotes the row's Quote only. Its Rule ("J3: `address --shape 0` warns once, naming `shape 1 (id x₁)` …"), Kind `W` and Gate ("deferred — FOLLOWUPS …") at `TRACE:5768` still describe the dropped warning. The text does not say what they become.

(R2-M4, the stale "refused with `--shapes`" at `SPEC:9098-9099`, is still open and is already recorded in FOLLOWUPS. It is not re-counted here.)

## Nits

- R3-N1 (pre-existing, 7176c23/0b21fae), `FOLLOWUPS.md:2260`: the resolved `mr-upgrade-room-text` "What" still says "`upgrade --room` with `--shapes`". Add "(as surfaced; the rule is `--room` alone, item (11))".

## Counts by origin

| Severity | Total | From the r2 fold (3a785e3) | Pre-existing (7176c23/0b21fae) |
|---|---|---|---|
| Critical | 0 | 0 | 0 |
| Important | 3 | 1 (R3-I1) | 2 (R3-I2, R3-I3) |
| Minor | 2 | 2 (R3-M1, R3-M2) | 0 |
| Nit | 1 | 0 | 1 (R3-N1) |

C / I / M / N: 0 / 3 / 2 / 1
