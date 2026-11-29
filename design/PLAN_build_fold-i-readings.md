# Build addendum: spec PR 76, build readings of fold I

**What this is.** The plan for building spec PR 76 ("spec: build readings
of fold I", merge `b999eff6`). `design/IMPLEMENTATION_PLAN_mr_v0_1.md` is
frozen at M15; by Brian's ruling of 2026-10-11 every later build gets its
own addendum, authored and reviewed on Opus, which the implementer (Sonnet,
high effort) follows with no independent judgement. This file is that
addendum. The spec, `design/SPEC_refugium_mr1.md`, is normative: where this
plan and the spec disagree, this plan is wrong, and the implementer stops
and asks.

**Status.** Draft for an Opus review. The build starts only after this plan
has passed its review at 0 Critical / 0 Important and its PR has merged.

**How to read it.** §1 is the scope, §2 says what each owed item changes,
§3 lists the decisions this plan made, §4 is the step order with every
command and its expected output, §5 holds every file change as an edit
block, §6 is "Stop and ask", §7 the gate coverage. The implementer runs §4
top to bottom and never edits a tracked file by hand: every change is an
edit block of §5, applied by `scripts/plan-edits.py`. The only files it
writes itself are the three commit-message files of steps 1-3 and the PR
bodies' attribution lines of step 5, each where the step says.

## 1. Scope, base and inputs

- **Owed items:** (4), (6), (8), (9) and (11) of the spec §4 entry "Build
  readings of fold I (spec PR 74)", **Build impact** (spec lines
  L9365-L9422 at `3e8edd0a`); FOLLOWUPS `mr-fold-i-readings`, one
  `owed-to-build` line each, and `mr-root-mask-letter-on-no-role-text`
  (closed with item (6)). Every other item of that entry "asks nothing of
  the build" (the entry's words).
- **Inputs, all read at `3e8edd0a`:** the spec; the build-impact note
  `handoffs/fold-i-readings/spec-pr76-build-impact.md` in the coordinator
  worktree (`/scratch/code/shibboleth/refugium-coordinator/coordinator/`);
  the draft brief `briefs/mr-fold-i-readings-build.md` there (superseded
  by this plan: where they differ, this plan holds).
- **Base commit:** `origin/master` at the merge of this plan's PR. This plan
  was last checked against `69014623` (`3e8edd0a` plus PR 78, which changed
  only `design/FOLLOWUPS.md`; the edits B1-B11 are written against
  `69014623`'s FOLLOWUPS). Its code must be `69014623`'s: the check in step
  0 fails otherwise, and the implementer stops and asks.
- **A/B arms** (Brian, 2026-10-11, "let's run the test"): two
  implementers build this plan from the same base, each in its own arm.
  The coordinator tells each which arm it is. An arm runs only the blocks
  marked with its arm (every shell block of steps 0-5 is written out once
  per arm, with that arm's paths in full) and never rewrites a path by
  hand. Both arms run steps 0-3 and stop after step 3's commit (see
  there): no push, no PR, no status-file write. Only the arm the
  coordinator names the winner, and only when told, runs steps 4 and 5.
  Its PR branch keeps the arm's name.

  | | Arm S (sonnet) | Arm O (opus) |
  |---|---|---|
  | build branch | `build/fold-i-readings-sonnet` | `build/fold-i-readings-opus` |
  | build worktree | `/scratch/code/shibboleth/mr-fold-i-readings-sonnet` | `/scratch/code/shibboleth/mr-fold-i-readings-opus` |
  | toolkit branch | `build/mr-fold-i-readings-manual-sonnet` | `build/mr-fold-i-readings-manual-opus` |
  | toolkit worktree | `/scratch/code/shibboleth/mt-mr-fold-i-readings-manual-sonnet` | `/scratch/code/shibboleth/mt-mr-fold-i-readings-manual-opus` |
  | `--subst ARM=` (steps 0, 3) | `sonnet` | `opus` |

  Never under `/tmp`. The toolkit worktrees branch from that repo's
  `origin/master` (`4d703bb4` when this plan was written).
- **Not in scope:** no wire or card-format change, no dependency change
  (so no `cargo vendor`), no new test file (so `tests/all.rs` is
  unchanged), no insta snapshot, no `.github/` change, no flag change (so
  the manual's flag tables are unchanged), no spec text change.
- **Row names approved by Brian:** `fi_create_root_t6_no_role_form`
  (item (6)) and `fi_root_hot_parent_root_plate_note` (item (9)). The
  five item (8) names are the spec's.
- **Toolchain (papercut, `/scratch/code/papercuts.md` 2026-10-01,
  2026-10-08):** on 13764k `/usr/bin/cargo` (Arch, 1.98) precedes rustup
  and ignores `rust-toolchain.toml` (1.85.0); its clippy reports 9 errors
  in untouched code. A Bash call keeps neither `PATH` nor the working
  directory from an earlier call, so every shell block of steps 0 to 3
  starts with its own setup line,

  Arm S (sonnet):

  ```sh
  cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
  ```

  Arm O (opus):

  ```sh
  cd /scratch/code/shibboleth/mr-fold-i-readings-opus && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
  ```

  and its `cargo clippy --version` must print `clippy 0.1.85 (4d91de4e48
  2025-02-17)`; any other version: stop and ask.

## 2. The owed items

### Item (4): no weaker-shape line

**Spec, Build impact (4):** "(4) the TRACE row `fi_shapes_address_weaker_shape_line` re-quoted to "prints no weaker-shape line", its `#[ignore]`d test in mr-cli `fi4_shapes.rs` un-ignored and turned to assert that on journey J3's three-shape card (the test's `j3_card()`), for each k of 0, 1 and 2, `address --shape k --epoch 0 --slot 0 --index 0` with the test's tip and, in place of the `@i=<record>` `--keys`, which `address` refuses, `--seeds` with FX2's children of the seat letters in card-seat order (B, C, E, D, F, H, G; testnet, no passphrase) exits 0, prints on stdout its "address (receive, index 0, shape <k> (id <x_k>)): " line, <x_k> being shape k's display id, and prints no line, on stdout or stderr, holding "(id <x_j>)" for any j ≠ k (all three runs exit 0 at `0cd11ab7`); and its allowlist entry dropped;"

**Spec, §3 (L10188-L10191):** "`address --shape k` prints no weaker-shape
line (ruled, owner, 2026-10-08 05:00 UTC, "Drop it for now"; FOLLOWUPS
`mr-address-weaker-shape-warning-undefined`; build readings of fold I,
item (4))."

- **Code:** none. `mr address` prints no such line today (the row passes
  at RED: measured, §7).
- **Test:** `crates/mr-cli/tests/fi4_shapes.rs`,
  `fi_shapes_address_weaker_shape_line`: its `#[ignore]` and the comment
  above it go; its body is replaced (edit R1). It uses the file's own
  `j3_card()`, `x()`, `verb()`, `tip()` and `s()`, and
  `root_fixtures::child_seed(&root_fixtures::FX2, l, N, "", "")` for each
  seat letter in card-seat order B, C, E, D, F, H, G.
- **Output asserted:** for k = 0, 1, 2: exit 0; a stdout line starting
  `address (receive, index 0, shape <k> (id <x_k>)): `; no stdout or
  stderr line holding `(id <x_j>)` for j ≠ k.
- **TRACE:** the FI-4 row re-quoted to "prints no weaker-shape line", its
  Line L10188, its Rule rewritten, its Kind W to O, its Gate emptied (edit
  R9); FI-4's counts move (edits R8, R13, R14).
- **Allowlist:** its entry dropped (edit R15).
- **FOLLOWUPS closed:** `mr-fold-i-readings` (4), `resolved <RED>` (edit
  B1; no code, so the RED commit is the one that builds it).

### Item (6): T6's no-role form

**Spec, Build impact (6):** "(6) T6's no-role form and its row, wherever T6 fires, with the root-refusal tail; T6 fires before the later `SeatUnlisted` refusal of `build_kits`, and the row asserts T6's text;"

**Spec, §5c *Root mode* (L14098-L14108):** "Its letter must be in the creator's or an heir's role; a mask letter on a co-signer's seat or on no role is refused (**T6**: "seat @<i> (letter <L>) is co-signer <name>'s, and root <n>'s mask lists <L>: a root makes no co-signer's seed. <the root-refusal tail>", P; when <L> is root <n>'s only mask letter, the same text with "<L> is root <n>'s only letter." before the tail; on a seat whose letter no role lists, T6's **no-role form**: "seat @<i> (letter <L>) is in no role, and root <n>'s mask lists <L>: a root makes only the creator's and the heirs' seeds. <the root-refusal tail>", with the same only-letter sentence; build readings of fold I, item (6))."

**Spec, §7 `create` *Root mode: order of the run* (L22032-L22033):** "the mask
checks (disjoint masks, T11m, T6, a `--seeds` letter in a mask); the
chain;"

- **Code:**
  - mr-codec `crates/mr-codec/src/error.rs`: new
    `pub fn t6_no_role_seat(seat: u8, letter: char, root: usize, only: bool) -> String`,
    beside `t6_cosigner_seat`, built the same way on `root_refusal_tail()`
    (edit G1).
  - mr-cli `crates/mr-cli/src/create/rootrun.rs`, `mask_checks`: after the
    loop commented `// T6: a mask letter on a co-signer's seat.` and before
    `// The chain: each root's children.`, a loop over each root and each
    of its mask letters that no `RoleDecl` lists (`lists_letter`); the
    seat named is the last non-hot seat of that letter, as the co-signer
    loop finds it; `only` is `r.letters().len() == 1` (edits G2, G3).
    `mask_checks` runs before `build_kits` (its `check_roles` raises
    `Error::SeatUnlisted`), so T6 fires first.
- **Output:** stderr, `mr: ` then the text, exit 1 (`Failure::fail`), no
  card. Text, filled (one line):

  ```text
  seat @<i> (letter <L>) is in no role, and root <n>'s mask lists <L>: a root makes only the creator's and the heirs' seeds. <only>nothing is minted: keep this root's paper, destroy nothing, and never wipe a signer that holds someone else's seed; see "When create refuses a root" in `mr --help`
  ```

  where `<only>` is `<L> is root <n>'s only letter. ` (with its trailing
  space) when <L> is root <n>'s only mask letter, else empty.
- **Test:** `crates/mr-cli/tests/fi6_create_root.rs`,
  `fi_create_root_t6_no_role_form`, placed right before
  `fi_create_root_t11m_general_and_no_seat_forms` (edit R5). Three runs
  (mainnet, `--root -` with no passphrase, keys from
  `keys_from_children`), each exit 1, stderr holding the whole text above,
  stderr ending with the tail, no "no kit holds seed", no "card:" on
  stdout, none of the remedy words the T6 co-signer row bans:
  1. J1 (FX1 {B, D}), `--role alice=creator:B`, `--seat-map B,D`: seat @1,
     letter D, no only-letter sentence.
  2. FX5 {B}, `--role alice=creator:C`, `--seat-map C,B`: seat @1, letter
     B, with "B is root 1's only letter. ".
  3. J2's template with FX7 {B, D}, `--role alice=creator:B`,
     `--role eve=cosigner:E`, `--seat-map B,D,E,D`: seat @3 (the last of
     D's two seats), letter D.
- **At RED (measured):** run 1 exits 1 with `SeatUnlisted`'s text on
  stderr, `mr: no kit holds seed D: add it to the role that keeps it, …`,
  so the row fails on its whole-text assertion.
- **TRACE:** a new row in a new section "Spec PR 76 build", phase FIR
  (edits R12, R14).
- **FOLLOWUPS closed:** `mr-fold-i-readings` (6) and
  `mr-root-mask-letter-on-no-role-text`, both `resolved <GREEN>` (edits B2,
  B8).

### Item (8): the report's seats lines

**Spec, Build impact (8):** "(8) the report's seats lines, with five rows in mr-cli `fi10_pointer.rs`, named `fi_root_report_seats_lines_` and then `j1`, `mask_b`, `k1_two_roots`, `j3b` and `j3b_no_seat_shape` for (a) to (e), each run as that file's `run_main` runs a journey (mainnet, every key as `keys_from_children` makes it: a root's child for a mask letter, else the owner's own seed; no passphrase; exit 0) and asserting that stdout holds exactly the lines given, in that order, as one block whose next line is "root 1 is on no signer: …", and that no other stdout line holds " makes seat": (a) J1 (root FX1): "root 1 makes seats @0 and @1"; (b) J1 with root FX5 and the roles `alice=creator:B` and `bob=heir:D` (Bob's D his own seed): "root 1 makes seat @0"; (c) J3b's roots (FX3, FX4) and roles on the one template `wsh(or_d(multi(3,@0,@1,@2,@3,@4),or_i(and_v(v:pkh(@5),older(52560)),` then, with no space, `and_v(v:pkh(@6),older(52560)))))` and the seat map `B,C,E,F,H,D,G`: "root 1 makes seats @0, @1, @4, @5 and @6", "root 2 makes seats @2 and @3"; (d) J3b (K = 3): "shape 0: root 1 makes seats @0, @1 and @3", "shape 1: root 1 makes seats @0, @1, @5 and @6", "shape 2: root 1 makes seats @3 and @5", "shape 0: root 2 makes seat @2", "shape 1: root 2 makes seats @2 and @4", "shape 2: root 2 makes seat @4"; (e) J3b with the seat map `B,C,H,D,E,F,G`, in which root 2 makes no seat of shape 0: "shape 0: root 1 makes seats @0, @1, @2 and @3", "shape 1: root 1 makes seats @0, @1, @2 and @6", "shape 2: root 1 makes seat @3", "shape 1: root 2 makes seats @4 and @5", "shape 2: root 2 makes seats @4 and @5" (every fixture mints at `0cd11ab7`; the lines follow from the templates and seat maps);"

**Spec, §7 `create` *Root mode: report* (L21770-L21785):** "**Root mode: report** (*default*): per shape, which seats each root makes, in the **seats lines** (build readings of fold I, item (8); their place is below): for each root <n> in order, and on a K ≥ 2 card for each shape <k> in order in which root <n> makes at least one seat, one line naming the card seats it makes in ascending order: "root <n> makes seat @<i>" for one seat, "root <n> makes seats @<i> and @<j>" for two, "root <n> makes seats @<i>, @<j> and @<m>" for three or more (commas, " and " before the last); on a K ≥ 2 card each line starts "shape <k>: ", and a shape in which root <n> makes no seat gets no line; root 1's lines come first, each root's lines in shape order, and they print together, as one block, immediately before the first "root <n> is on no signer" line (§5c *Root mode*), on the same stream as that line (stdout; the lines `create` prints before that line today, such as "root mode: run this only on the offline computer, …" and the bundle and hot-child lines, stay before the block);"

- **Code:** mr-cli `crates/mr-cli/src/create/rootrun.rs`: a new private
  `fn seats_lines(roots: &[RootRun], map: &[u8], hot_seat: Option<u8>, shapes: &[ShapeView]) -> Vec<String>`,
  placed right before `report_lines`; `report_lines` starts its output
  with it, so the block comes immediately before the first
  `text::root_on_no_signer` line (edits G4, G5). A root makes a seat when
  the seat is not the hot seat and its letter is in the root's mask
  (`RootRun::lists`), as `seat_children` reads it. On a K ≥ 2 card
  (`shapes.len() > 1`) a shape's seats are the card seats of its
  `ShapeView::mapping`; on a K = 1 card the one shape's mapping is every
  seat and the line has no prefix. The list is `mr_codec::seeds::and_list`
  of `@<i>` in ascending order.
- **Output:** stdout (`Report::lines`), one block, right before `root 1 is
  on no signer: if you made it on one, wipe it there before you deposit`.
- **Tests:** `crates/mr-cli/tests/fi10_pointer.rs`, appended (edit R7): a
  const `ROOT_1_ON_NO_SIGNER`, a helper `assert_seats_lines(o, want)` and
  the five rows `fi_root_report_seats_lines_j1`, `_mask_b`,
  `_k1_two_roots`, `_j3b`, `_j3b_no_seat_shape`, each through the file's
  `run_main` (it asserts exit 0) with the fixtures and lines of Build
  impact (8) above. Row (b) uses the file's `variant`; rows (c) and (e)
  are `Journey { …, ..root_fixtures::j3b() }`; (c) sets `shapes_file:
  None` and the one template.
- **At RED (measured):** all five runs exit 0 and print no seats line, so
  each row fails on `no line "<first wanted line>" in:`.
- **TRACE:** five new rows, phase FIR (edit R12).
- **FOLLOWUPS closed:** `mr-fold-i-readings` (8), `resolved <GREEN>` (edit
  B3).

### Item (9): the hot-path note's root-plate form

**Spec, Build impact (9):** "(9) the root-plate form of the hot-path kit note (mr-codec `kits.rs`, the hot parent note), with a row on a `--root` card whose hot parent is root-made (journey J4, root FX1, hot child `B:24`);"

**Spec, §7 `create`'s kit notes (L22994-L23004):** ""seed <L>'s plate alone spends the hot path (child <len>/<i>): store it at least as safely as the hot device, and treat every member whose hot path is open, at once or once its lock expires, as open to a thief of that plate" (stress-2 FUNDS M3, r38 N-7; in a kit whose role lists <L> and that holds no ms1 plate of <L> because root <n> made <L> (*Root mode: kits*), the note reads instead "root <n>'s plate (seed <L> is its child) alone spends the hot path (child <len>/<i>): store it at least as safely as the hot device, and treat every member whose hot path is open, at once or once its lock expires, as open to a thief of that plate", build readings of fold I, item (9);"

- **Code:** mr-codec `crates/mr-codec/src/kits.rs`, `kit_notes`, the block
  `if let (Some(h), Some(_)) = (card.hot, card.hot_seat())` whose note is
  "seed <L>'s plate alone spends the hot path …" (edit G6). The kit holds
  an ms1 plate of the parent when its `ms1: &[Ms1Plate]` holds
  `Ms1Plate::Seed(s)` with `s.letter == h.parent`; when it holds none and
  `card.root_made` contains the parent, the root is the `card.roots` entry
  (`KitRoot`) whose `letters` list the parent, and the note names
  `root <n>'s plate (seed <L> is its child)` in place of `seed <L>'s
  plate`. The rest of the line is unchanged.
- **Output:** stdout, in the kit's notes block (four-space indent under
  `  notes:`), e.g. J4 with `--root`, Alice's kit:
  `root 1's plate (seed B is its child) alone spends the hot path (child 24/0): store it at least as safely as the hot device, and treat every member whose hot path is open, at once or once its lock expires, as open to a thief of that plate`.
- **Test:** `crates/mr-cli/tests/fi7_kits.rs` (the kit-notes file: its
  `notes`, `run_after`, `has_note`, `lacks_note` and `run_j4_without_root`
  serve), `fi_root_hot_parent_root_plate_note`, appended (edit R6). J4
  (FX1, `--hot-child B:24`, first child 24/0) with `--root`: Alice's notes
  hold the root form exactly as above and no "seed B's plate alone spends
  the hot path"; Bob's notes hold no "alone spends the hot path"; J4
  without `--root` (B given in `--seeds`): Alice's notes hold the seed
  form "seed B's plate alone spends the hot path (child 24/0): …" and no
  "root 1's plate (seed B is its child)".
- **At RED (measured):** Alice's `--root` notes hold the seed form, so the
  row fails on `no note equals:`.
- **TRACE:** a new row, phase FIR (edit R12).
- **FOLLOWUPS closed:** `mr-fold-i-readings` (9), `resolved <GREEN>` (edit
  B4).

### Item (11): `upgrade --room`'s rows

**Spec, Build impact (11):** "(11) the row `fi_shapes_upgrade_room_non_convention_md1_refused` re-quoted to "`--room` on an md1 card without the path convention is refused", and the row `fi_shapes_upgrade_room_with_shapes_non_convention_refused` retired with its test (it passes `upgrade` a `--shapes` flag that `upgrade` does not take, so its exit 2 is the argument parser's, not the `--room` rule's), both allowlist entries dropped (the refusal is as built);"

**Spec, §3 *Verbs* (L10310-L10315):** "`upgrade` reserves no room unless
given `--room <n>` (`upgrade` takes no `--shapes`); `--room` on an md1 card
without the path convention is refused, usage: "`--room` needs the path
convention: this md1 card's origin paths are not the Refugium path
convention, so `upgrade` cannot reserve room for later shapes on it"
(build readings of fold I, item (11))."

- **Code:** none (the refusal is as built; the row passes at RED).
- **Tests:** `crates/mr-cli/tests/fi4_shapes.rs`:
  `fi_shapes_upgrade_room_with_shapes_non_convention_refused` deleted
  (edit R2), and with it the helper `shapes_file`, which only it called
  (edit R3; without this, clippy's `dead_code` fails the gate);
  `fi_shapes_upgrade_room_non_convention_md1_refused` keeps its body, its
  comment re-cited (edit R4).
- **TRACE:** the kept row re-quoted to "`--room` on an md1 card without the
  path convention is refused", §3 *Verbs*, L10311-10312 (edit R11); the
  retired row marked "**RETIRED at `b999eff6`**", Line and Quote "—"
  (edit R10; TRACE's retirement rule: no line, not counted); FI-4's prose
  that named it as a guard, and its counts (edits R8, R13, R14).
- **Allowlist:** both entries dropped (edit R15).
- **FOLLOWUPS closed:** `mr-fold-i-readings` (11), `resolved <RED>` (edit
  B5).

### Bookkeeping that closes the build

- FOLLOWUPS `mr-fold-i-readings` Status `open` to `resolved` and its
  Companion line (edits B6, B7); `mr-fold-i-root-mode` Status's clause on
  the three new texts (edit B9).
- TRACE: the build's count paragraph after the FI-final one (edit B10).
- `design/SPEC_ERRATA_mr_v0_1.md`: a section "Build readings of fold I
  (spec PR 76, build)" (edit B11), as each earlier build recorded its spec
  PR there.

## 3. Decisions this plan made (implementation only)

1. **One RED commit holds items (4) and (11) too.** Their rows pass at
   RED; their FOLLOWUPS lines resolve to the RED commit.
2. **The allowlist entries drop in the RED commit**, with the TRACE rows
   that stop quoting them: the quote check then passes at every commit
   (an entry left after its row changes is "stale" and fails it).
3. **TRACE phase "FIR"**, a new section and Counts row for the seven new
   rows; items (4) and (11) change FI-4's rows in place. The retired row
   keeps its place with "**RETIRED at `b999eff6`**" (the spec merge that
   retired it, as TRACE retires rows "at" a spec commit), Line and Quote
   "—" (a Quote of "—" cites no spec text, so the quote check passes).
4. **Kinds:** item (4)'s row becomes O (it pins printed output, a line's
   absence; W is a warning the build prints); (6) P; (8) and (9) O.
5. **T6's order:** the no-role loop runs after the co-signer loop, so when
   one run has both, the co-signer form prints. Both refuse with the same
   tail; the order changes no outcome.
6. **T6's seat:** the last non-hot seat of the letter, as the co-signer
   form already does (spec item (11) adopted "T6's seat as the last when a
   letter sits on several").
7. **Item (9)'s condition** is the spec's literally (the kit lists the
   parent, holds no ms1 plate of it, and a root made it), not "the
   creator's kit"; it is the creator's kit alone in practice.
8. **Item (9)'s row lives in `fi7_kits.rs`**, not `fi6_create_root.rs` as
   the draft brief guessed: J4's `--root` runs and the kit-notes readers
   are there.
9. **No `POINTER_ROWS` entry for the T6 row.** Its text ends with the
   pointer and the row asserts it whole with `ptr(` and `assert_text(`,
   but `POINTER_ROWS` is fold I plan D2's list, pinned at 38 by
   `fi_pointer_rows_all_assert_the_full_pointer`; adding to it would
   rewrite an FI-10 row.
10. **`fi10_pointer.rs`'s `tail_refusals` is unchanged** (it lists the
    texts of fold I's build; the T6 row checks the tail and the remedy
    words itself).
11. **The edits are applied by a script**, `scripts/plan-edits.py`
    (stdlib only, added by this plan's PR), so the implementer copies
    nothing by hand. It refuses an edit whose find or anchor text is not
    in the file exactly once and then writes nothing.

## 4. Steps

Every command runs in the build worktree unless it says otherwise, in a
POSIX shell (bash or zsh, as Claude Code's Bash tool runs it; not fish,
where `$?` is `$status`) with the toolchain `PATH` of §1. Run each fenced
block as one Bash call; never split a block across calls. Every block of
steps 1 to 3, and step 0's second, starts with its arm's setup line (§1), whose first
output line must be `clippy 0.1.85 (4d91de4e48 2025-02-17)`; any other:
stop and ask. Capture each gate run once to a file
under `target/gate/` and grep that file; never run a suite twice for its
counts. "Stop and ask" means: stop, report what you saw to the
coordinator (an arm never writes the status file), and wait; do not
choose.

### Step 0: worktree, base, baseline

Arm S (sonnet):

```sh
cd /scratch/code/shibboleth/mnemonic-refugium && git fetch origin &&
git worktree add -b build/fold-i-readings-sonnet ../mr-fold-i-readings-sonnet origin/master &&
cd ../mr-fold-i-readings-sonnet &&
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH &&
cargo clippy --version &&
test -z "$(git diff --stat 69014623 HEAD -- crates Cargo.toml Cargo.lock vendor design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md scripts/trace-quote-allowlist.txt scripts/trace-quote-check.py)" &&
test -f design/PLAN_build_fold-i-readings.md && test -f scripts/plan-edits.py && echo plan-present &&
mkdir -p target/gate &&
python3 scripts/trace-quote-check.py
```

Arm O (opus):

```sh
cd /scratch/code/shibboleth/mnemonic-refugium && git fetch origin &&
git worktree add -b build/fold-i-readings-opus ../mr-fold-i-readings-opus origin/master &&
cd ../mr-fold-i-readings-opus &&
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH &&
cargo clippy --version &&
test -z "$(git diff --stat 69014623 HEAD -- crates Cargo.toml Cargo.lock vendor design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md scripts/trace-quote-allowlist.txt scripts/trace-quote-check.py)" &&
test -f design/PLAN_build_fold-i-readings.md && test -f scripts/plan-edits.py && echo plan-present &&
mkdir -p target/gate &&
python3 scripts/trace-quote-check.py
```

The block is one `&&` chain: a failed step (a `worktree add` whose branch
or path already exists, a moved base) stops it before the next line, and
it prints no `plan-present`. Expected: `clippy 0.1.85 (4d91de4e48
2025-02-17)`; `plan-present`; the quote check prints `3649 rows with a
Quote column: 3029 quote spec text, 620 cite none; 190 rows with a quote
the spec does not hold (192 pieces: 0 new, 192 allowlisted); 0 stale
allowlist entries; 0 unparsed` and exits 0. Anything else: stop and ask.

Then check that every edit applies, writing nothing:

Arm S (sonnet):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version &&
python3 scripts/plan-edits.py design/PLAN_build_fold-i-readings.md --step R --check &&
python3 scripts/plan-edits.py design/PLAN_build_fold-i-readings.md --step G --check &&
python3 scripts/plan-edits.py design/PLAN_build_fold-i-readings.md --step B --subst RED=00000000 --subst GREEN=00000000 --subst ARM=sonnet --check
```

Arm O (opus):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-opus && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version &&
python3 scripts/plan-edits.py design/PLAN_build_fold-i-readings.md --step R --check &&
python3 scripts/plan-edits.py design/PLAN_build_fold-i-readings.md --step G --check &&
python3 scripts/plan-edits.py design/PLAN_build_fold-i-readings.md --step B --subst RED=00000000 --subst GREEN=00000000 --subst ARM=opus --check
```

Expected: first the clippy line; then the last lines `plan-edits: all 15 edit(s) of step R apply (--check:
nothing written)`, `… all 6 edit(s) of step G apply …`, `… all 11 edit(s)
of step B apply …`. Any `FAIL`: stop and ask.

### Step 1: RED (tests, TRACE, allowlist)

Arm S (sonnet):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
python3 scripts/plan-edits.py design/PLAN_build_fold-i-readings.md --step R
cargo fmt --check
python3 scripts/trace-quote-check.py
cargo nextest run --locked --no-fail-fast -E 'test(/(^|::)(fi_shapes_address_weaker_shape_line|fi_shapes_upgrade_room_non_convention_md1_refused|fi_create_root_t6_no_role_form|fi_root_report_seats_lines_j1|fi_root_report_seats_lines_mask_b|fi_root_report_seats_lines_k1_two_roots|fi_root_report_seats_lines_j3b|fi_root_report_seats_lines_j3b_no_seat_shape|fi_root_hot_parent_root_plate_note)$/)' > target/gate/red-rows.log 2>&1; echo "exit $?"
grep -E 'Starting|Summary|^ +(PASS|FAIL) ' target/gate/red-rows.log | sort -u
grep -nE '^warning' target/gate/red-rows.log
```

Arm O (opus):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-opus && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
python3 scripts/plan-edits.py design/PLAN_build_fold-i-readings.md --step R
cargo fmt --check
python3 scripts/trace-quote-check.py
cargo nextest run --locked --no-fail-fast -E 'test(/(^|::)(fi_shapes_address_weaker_shape_line|fi_shapes_upgrade_room_non_convention_md1_refused|fi_create_root_t6_no_role_form|fi_root_report_seats_lines_j1|fi_root_report_seats_lines_mask_b|fi_root_report_seats_lines_k1_two_roots|fi_root_report_seats_lines_j3b|fi_root_report_seats_lines_j3b_no_seat_shape|fi_root_hot_parent_root_plate_note)$/)' > target/gate/red-rows.log 2>&1; echo "exit $?"
grep -E 'Starting|Summary|^ +(PASS|FAIL) ' target/gate/red-rows.log | sort -u
grep -nE '^warning' target/gate/red-rows.log
```

Expected: the clippy line; `plan-edits: applied 15 edit(s) of step R to 6 file(s)`; `cargo
fmt --check` silent; the quote check `3656 rows with a Quote column: 3035
quote spec text, 621 cite none; 187 rows with a quote the spec does not
hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0
unparsed`, exit 0; nextest `exit 100`, `Starting 9 tests`, `Summary … 9
tests run: 2 passed, 7 failed`, the two PASS rows
`fi_shapes_address_weaker_shape_line` and
`fi_shapes_upgrade_room_non_convention_md1_refused`, the seven FAIL rows
the five `fi_root_report_seats_lines_*`, `fi_create_root_t6_no_role_form`
and `fi_root_hot_parent_root_plate_note`; no `warning` line. Then check
each failure's reason in the log: each seats row panics with `no line
"root 1 makes …` (or `"shape 0: root 1 makes …`) `in:`; the T6 row with
`the output does not hold the whole text` and its output holding `mr: no
kit holds seed D`; the hot-path row with `no note equals:`. Any other
count or reason: stop and ask.

Before the commit block, write the message file with your file-editing
tool: arm S writes
`/scratch/code/shibboleth/mr-fold-i-readings-sonnet/target/gate/red-msg.txt`,
arm O `/scratch/code/shibboleth/mr-fold-i-readings-opus/target/gate/red-msg.txt`.
Its text is the template below, with `<Starting line>` and `<Summary
line>` replaced by the `Starting` and `Summary` lines that the block's
`grep … target/gate/red-rows.log` printed (each without its leading
spaces), `<its one line>` by the line the block's `python3
scripts/trace-quote-check.py` printed, then a blank line
and the commit trailers your system reminder gives ("End git commit
messages with:"). Nothing else in the template changes.

```text
RED: build readings of fold I, items (4), (6), (8), (9), (11) (spec PR 76)

Plan design/PLAN_build_fold-i-readings.md, edits R1-R15. Rows: (6)
fi_create_root_t6_no_role_form; (8) fi_root_report_seats_lines_{j1,
mask_b,k1_two_roots,j3b,j3b_no_seat_shape}; (9)
fi_root_hot_parent_root_plate_note; (4) fi_shapes_address_weaker_shape_line
un-ignored (passes: no line is printed); (11)
fi_shapes_upgrade_room_non_convention_md1_refused re-quoted (passes),
fi_shapes_upgrade_room_with_shapes_non_convention_refused retired with
its test and the helper only it used. TRACE: section "Spec PR 76 build"
(FIR, 7 rows), FI-4 rows changed in place, counts; three allowlist
entries dropped.

<Starting line>
<Summary line>
trace-quote-check: <its one line>
```

Arm S (sonnet):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
git add crates/mr-cli/tests/fi4_shapes.rs crates/mr-cli/tests/fi6_create_root.rs crates/mr-cli/tests/fi7_kits.rs crates/mr-cli/tests/fi10_pointer.rs design/TRACE_mr_v0_1.md scripts/trace-quote-allowlist.txt
git status --short
test -s target/gate/red-msg.txt && git commit -F target/gate/red-msg.txt
```

Arm O (opus):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-opus && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
git add crates/mr-cli/tests/fi4_shapes.rs crates/mr-cli/tests/fi6_create_root.rs crates/mr-cli/tests/fi7_kits.rs crates/mr-cli/tests/fi10_pointer.rs design/TRACE_mr_v0_1.md scripts/trace-quote-allowlist.txt
git status --short
test -s target/gate/red-msg.txt && git commit -F target/gate/red-msg.txt
```

`git status --short` must list exactly those six files as `M` and
nothing else staged; then `git commit` prints its line
`[build/fold-i-readings-<arm> <hash>] RED: build readings of fold I, …`
and the files changed. No such line (`test -s` stops the commit when the
message file is missing or empty): stop and ask.

### Step 2: GREEN (code)

Arm S (sonnet):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
python3 scripts/plan-edits.py design/PLAN_build_fold-i-readings.md --step G
cargo fmt --check
cargo nextest run --locked -E 'test(/(^|::)(fi_shapes_address_weaker_shape_line|fi_shapes_upgrade_room_non_convention_md1_refused|fi_create_root_t6_no_role_form|fi_root_report_seats_lines_j1|fi_root_report_seats_lines_mask_b|fi_root_report_seats_lines_k1_two_roots|fi_root_report_seats_lines_j3b|fi_root_report_seats_lines_j3b_no_seat_shape|fi_root_hot_parent_root_plate_note)$/)' > target/gate/green-rows.log 2>&1; echo "exit $?"
grep -E 'Starting|Summary' target/gate/green-rows.log
```

Arm O (opus):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-opus && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
python3 scripts/plan-edits.py design/PLAN_build_fold-i-readings.md --step G
cargo fmt --check
cargo nextest run --locked -E 'test(/(^|::)(fi_shapes_address_weaker_shape_line|fi_shapes_upgrade_room_non_convention_md1_refused|fi_create_root_t6_no_role_form|fi_root_report_seats_lines_j1|fi_root_report_seats_lines_mask_b|fi_root_report_seats_lines_k1_two_roots|fi_root_report_seats_lines_j3b|fi_root_report_seats_lines_j3b_no_seat_shape|fi_root_hot_parent_root_plate_note)$/)' > target/gate/green-rows.log 2>&1; echo "exit $?"
grep -E 'Starting|Summary' target/gate/green-rows.log
```

Expected: the clippy line; `plan-edits: applied 6 edit(s) of step G to 3 file(s)`; fmt
silent; `exit 0`, `Starting 9 tests`, `9 tests run: 9 passed`.

Before the commit block, write the message file with your file-editing
tool: arm S writes
`/scratch/code/shibboleth/mr-fold-i-readings-sonnet/target/gate/green-msg.txt`,
arm O `/scratch/code/shibboleth/mr-fold-i-readings-opus/target/gate/green-msg.txt`.
Its text is the template below, with `<Starting line>` and `<Summary
line>` replaced by the `Starting` and `Summary` lines that the block's
`grep … target/gate/green-rows.log` printed (each without its leading
spaces), then a blank line
and the commit trailers your system reminder gives ("End git commit
messages with:"). Nothing else in the template changes. (`root <n>'s plate` in the
template is literal text, not a placeholder.)

```text
GREEN: build readings of fold I, items (6), (8), (9) (spec PR 76)

Plan design/PLAN_build_fold-i-readings.md, edits G1-G6.
(6) error::t6_no_role_seat; rootrun::mask_checks refuses a mask letter
on a seat no role lists (T6's no-role form), after the co-signer form
and before the chain, so before build_kits' SeatUnlisted.
(8) rootrun::seats_lines, the first lines of report_lines.
(9) kits::kit_notes: the hot-path note names root <n>'s plate in a kit
that lists the parent, holds no ms1 plate of it, and whose parent a
root made.

<Starting line>
<Summary line>
```

Then:

Arm S (sonnet):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
git add crates/mr-codec/src/error.rs crates/mr-codec/src/kits.rs crates/mr-cli/src/create/rootrun.rs
git status --short
test -s target/gate/green-msg.txt && git commit -F target/gate/green-msg.txt
```

Arm O (opus):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-opus && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
git add crates/mr-codec/src/error.rs crates/mr-codec/src/kits.rs crates/mr-cli/src/create/rootrun.rs
git status --short
test -s target/gate/green-msg.txt && git commit -F target/gate/green-msg.txt
```

Exactly those three files staged; then `git commit` prints its line
`[build/fold-i-readings-<arm> <hash>] GREEN: build readings of fold I, …`
and the files changed. No such line: stop and ask.

### Step 3: bookkeeping and the phase-close gate

Fill the two hashes (8 hex digits) and apply:

Arm S (sonnet):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
RED=$(git rev-parse --short=8 HEAD~1); GREEN=$(git rev-parse --short=8 HEAD)
git log --oneline -2
echo "RED=$RED GREEN=$GREEN"
test ${#RED} -eq 8 && test ${#GREEN} -eq 8 && echo hashes-ok && python3 scripts/plan-edits.py design/PLAN_build_fold-i-readings.md --step B --subst RED=$RED --subst GREEN=$GREEN --subst ARM=sonnet
grep -n -e '<RED>' -e '<GREEN>' -e '<ARM>' design/FOLLOWUPS.md design/TRACE_mr_v0_1.md design/SPEC_ERRATA_mr_v0_1.md
grep -c "resolved $RED" design/FOLLOWUPS.md
grep -c "resolved $GREEN" design/FOLLOWUPS.md
grep -c "RED \`$RED\`, GREEN \`$GREEN\`" design/TRACE_mr_v0_1.md
```

Arm O (opus):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-opus && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
RED=$(git rev-parse --short=8 HEAD~1); GREEN=$(git rev-parse --short=8 HEAD)
git log --oneline -2
echo "RED=$RED GREEN=$GREEN"
test ${#RED} -eq 8 && test ${#GREEN} -eq 8 && echo hashes-ok && python3 scripts/plan-edits.py design/PLAN_build_fold-i-readings.md --step B --subst RED=$RED --subst GREEN=$GREEN --subst ARM=opus
grep -n -e '<RED>' -e '<GREEN>' -e '<ARM>' design/FOLLOWUPS.md design/TRACE_mr_v0_1.md design/SPEC_ERRATA_mr_v0_1.md
grep -c "resolved $RED" design/FOLLOWUPS.md
grep -c "resolved $GREEN" design/FOLLOWUPS.md
grep -c "RED \`$RED\`, GREEN \`$GREEN\`" design/TRACE_mr_v0_1.md
```

After the clippy line, `git log --oneline -2` must show the GREEN
commit, then the RED one, and the next line reads `RED=` and `GREEN=`, each with 8 hex digits (the
close message uses them).
Expected: `hashes-ok`, then `plan-edits: applied 11 edit(s) of step B to 3
file(s)` (with no `hashes-ok` the apply does not run: stop and ask); the
first `grep` prints nothing (a run without `--subst` would leave them);
then the counts `2` (edits B1, B5), `4` (B2, B3, B4, B8) and `1` (B10).
Any other output: stop and ask.

The phase-close gate (the repo `CLAUDE.md` "Process gates" list), each run
once, captured:

Arm S (sonnet):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
cargo clippy --version > target/gate/clippy-version.txt
cargo nextest run --locked > target/gate/nextest.log 2>&1; echo "nextest exit $?"
cargo test --locked --doc > target/gate/doc.log 2>&1; echo "doc exit $?"
cargo fmt --check > target/gate/fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/clippy.log 2>&1; echo "clippy exit $?"
bash ci/repro/vendor-freshness.sh > target/gate/vendor.log 2>&1; echo "vendor exit $?"
python3 scripts/trace-quote-check.py > target/gate/trace.log 2>&1; echo "trace exit $?"
python3 scripts/test_trace_quote_check.py > target/gate/trace-tests.log 2>&1; echo "trace-tests exit $?"
cargo nextest run --locked -E 'test(/(^|::)(fi_shapes_address_weaker_shape_line|fi_shapes_upgrade_room_non_convention_md1_refused|fi_create_root_t6_no_role_form|fi_root_report_seats_lines_j1|fi_root_report_seats_lines_mask_b|fi_root_report_seats_lines_k1_two_roots|fi_root_report_seats_lines_j3b|fi_root_report_seats_lines_j3b_no_seat_shape|fi_root_hot_parent_root_plate_note)$/)' > target/gate/rows.log 2>&1; echo "rows exit $?"
cargo nextest run --locked -E 'test(/(^|::)fi_shapes_upgrade_room_with_shapes_non_convention_refused$/)' > target/gate/retired.log 2>&1; echo "retired exit $?"
bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin > target/gate/regtest.log 2>&1; echo "regtest exit $?"
grep -E 'Summary' target/gate/nextest.log target/gate/rows.log target/gate/retired.log target/gate/regtest.log
grep -E '^test result' target/gate/doc.log
tail -1 target/gate/vendor.log; cat target/gate/trace.log; tail -1 target/gate/trace-tests.log
cat target/gate/clippy-version.txt
```

Arm O (opus):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-opus && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
cargo clippy --version > target/gate/clippy-version.txt
cargo nextest run --locked > target/gate/nextest.log 2>&1; echo "nextest exit $?"
cargo test --locked --doc > target/gate/doc.log 2>&1; echo "doc exit $?"
cargo fmt --check > target/gate/fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/clippy.log 2>&1; echo "clippy exit $?"
bash ci/repro/vendor-freshness.sh > target/gate/vendor.log 2>&1; echo "vendor exit $?"
python3 scripts/trace-quote-check.py > target/gate/trace.log 2>&1; echo "trace exit $?"
python3 scripts/test_trace_quote_check.py > target/gate/trace-tests.log 2>&1; echo "trace-tests exit $?"
cargo nextest run --locked -E 'test(/(^|::)(fi_shapes_address_weaker_shape_line|fi_shapes_upgrade_room_non_convention_md1_refused|fi_create_root_t6_no_role_form|fi_root_report_seats_lines_j1|fi_root_report_seats_lines_mask_b|fi_root_report_seats_lines_k1_two_roots|fi_root_report_seats_lines_j3b|fi_root_report_seats_lines_j3b_no_seat_shape|fi_root_hot_parent_root_plate_note)$/)' > target/gate/rows.log 2>&1; echo "rows exit $?"
cargo nextest run --locked -E 'test(/(^|::)fi_shapes_upgrade_room_with_shapes_non_convention_refused$/)' > target/gate/retired.log 2>&1; echo "retired exit $?"
bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin > target/gate/regtest.log 2>&1; echo "regtest exit $?"
grep -E 'Summary' target/gate/nextest.log target/gate/rows.log target/gate/retired.log target/gate/regtest.log
grep -E '^test result' target/gate/doc.log
tail -1 target/gate/vendor.log; cat target/gate/trace.log; tail -1 target/gate/trace-tests.log
cat target/gate/clippy-version.txt
```

Expected (all measured on this plan's edits, §7):

| Run | Expected |
|---|---|
| setup line, and `clippy-version.txt` | `clippy 0.1.85 (4d91de4e48 2025-02-17)` |
| nextest | exit 0, `3717 tests run: 3717 passed, 31 skipped` |
| doc | exit 0, `test result: ok. 1 passed; 0 failed` |
| fmt | exit 0, empty |
| clippy | exit 0 |
| vendor-freshness | exit 0, `vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.` |
| trace quote check | exit 0, the step 1 line (`189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed`) |
| its tests | exit 0, `OK` |
| the rows by exact name | exit 0, `9 tests run: 9 passed`: TRACE holds 9 rows for this build (FIR's 7, FI-4's 2 changed), a match |
| the retired row | exit 4, `0 tests run`, `error: no tests to run` |
| regtest (Core rows) | exit 0, `31 tests run: 31 passed, 0 skipped`, its first line `== Bitcoin Core daemon version v31.1.0` |

The regtest step needs a Core of v26 or later: `/usr/local/bin/bitcoind`
on 13764k is Bitcoin Satellite v0.2.4 (Core 25), on which 29 of 31 rows
fail on the version (papercut 2026-10-07); use the nix path above. If it
is gone: do not claim the step, say so in the PR, and stop and ask. A
count or exit other than the table's: stop and ask.

Before the commit block, write the message file with your file-editing
tool: arm S writes
`/scratch/code/shibboleth/mr-fold-i-readings-sonnet/target/gate/close-msg.txt`,
arm O `/scratch/code/shibboleth/mr-fold-i-readings-opus/target/gate/close-msg.txt`.
Its text is the template below, with each `<…>` replaced as this table
says, then a blank line
and the commit trailers your system reminder gives ("End git commit
messages with:"). Nothing else in the template changes. Each
replacement other than the hashes is a line as the gate block printed
it, without the
`target/gate/<file>:` prefix that `grep` puts before it and without
leading spaces. Step 5.1 copies the lines from `Phase-close gate` to
`regtest` into the PR body, so keep them as the template has them.

| In the template | Replace with |
|---|---|
| `<RED>`, `<GREEN>` | the two hashes of the `RED=… GREEN=…` line the bookkeeping block printed |
| `<the line of target/gate/clippy-version.txt>` | the gate block's last line (`cat target/gate/clippy-version.txt`) |
| `nextest: <Summary line>` | the `Summary` line of `target/gate/nextest.log` |
| `doc: <test result line>` | the `test result` line of `target/gate/doc.log` |
| `vendor-freshness: <its last line>` | the last line of `target/gate/vendor.log` |
| `trace-quote-check: <its line>` | the line of `target/gate/trace.log` |
| `rows by exact name: <Summary line>` | the `Summary` line of `target/gate/rows.log` |
| `regtest (Core v31.1.0): <Summary line>` | the `Summary` line of `target/gate/regtest.log` |

```text
build readings of fold I: bookkeeping and phase-close gate (spec PR 76)

Plan design/PLAN_build_fold-i-readings.md, edits B1-B11. FOLLOWUPS
mr-fold-i-readings resolved (4) and (11) by RED <RED>, (6), (8), (9) by
GREEN <GREEN>; mr-root-mask-letter-on-no-role-text resolved <GREEN>;
TRACE count paragraph; errata "Build readings of fold I (spec PR 76,
build)".

Phase-close gate (toolchain 1.85.0; <the line of target/gate/clippy-version.txt>):
nextest: <Summary line>
doc: <test result line>
fmt: clean; clippy -D warnings: clean
vendor-freshness: <its last line>
trace-quote-check: <its line>; its tests: OK
rows by exact name: <Summary line> (TRACE: 9 rows, FIR 7 + FI-4 2)
retired row: 0 tests run
regtest (Core v31.1.0): <Summary line>
```

Arm S (sonnet):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
git add design/FOLLOWUPS.md design/TRACE_mr_v0_1.md design/SPEC_ERRATA_mr_v0_1.md
git status --short
test -s target/gate/close-msg.txt && git commit -F target/gate/close-msg.txt
test -z "$(git status --porcelain)" && git log -1 --format=%s && echo arm-done
```

Arm O (opus):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-opus && export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH && cargo clippy --version
git add design/FOLLOWUPS.md design/TRACE_mr_v0_1.md design/SPEC_ERRATA_mr_v0_1.md
git status --short
test -s target/gate/close-msg.txt && git commit -F target/gate/close-msg.txt
test -z "$(git status --porcelain)" && git log -1 --format=%s && echo arm-done
```

Exactly those three files staged. Expected last lines: the close
commit's subject, then `arm-done` (no `arm-done`: stop and ask). **The
arm stops here**: nothing is pushed, no PR is opened and the status file
is not written. It reports
to the coordinator the three commit hashes (`git log --oneline -3`) and
`arm-done`, then waits. The coordinator reviews each arm's local diff
blind.

### Step 4: the toolkit manual (its own branch)

**Only the winning arm runs steps 4 and 5, and only when the coordinator
tells it to.** First push the build branch (its PR branch keeps the arm's
name):

Arm S (sonnet):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && test -z "$(git status --porcelain)" && git push -u origin build/fold-i-readings-sonnet && test "$(git rev-parse HEAD)" = "$(git rev-parse origin/build/fold-i-readings-sonnet)" && echo build-pushed
```

Arm O (opus):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-opus && test -z "$(git status --porcelain)" && git push -u origin build/fold-i-readings-opus && test "$(git rev-parse HEAD)" = "$(git rev-parse origin/build/fold-i-readings-opus)" && echo build-pushed
```

Expected last line: `build-pushed`.

Like step 5, this step runs every command as one `&&` chain per block,
from an explicit `cd`, as one Bash call; a block that stops before its
last line has failed: stop and ask. First write the commit message (it
takes the GREEN hash from the build branch, not by hand):

Arm S (sonnet):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && GREEN=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^GREEN: build readings of fold I')") && test ${#GREEN} -eq 8 && printf '%s\n' "manual: mr chapter, build readings of fold I (refugium spec PR 76)" "" "In lockstep with bg002h/mnemonic-refugium build/fold-i-readings-sonnet: T6's" "no-role form, the report's seats lines, the hot-path note's root-plate" "form; the texts as built (refugium GREEN $GREEN)." > target/gate/manual-msg.txt && cat target/gate/manual-msg.txt
```

Arm O (opus):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-opus && GREEN=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^GREEN: build readings of fold I')") && test ${#GREEN} -eq 8 && printf '%s\n' "manual: mr chapter, build readings of fold I (refugium spec PR 76)" "" "In lockstep with bg002h/mnemonic-refugium build/fold-i-readings-opus: T6's" "no-role form, the report's seats lines, the hot-path note's root-plate" "form; the texts as built (refugium GREEN $GREEN)." > target/gate/manual-msg.txt && cat target/gate/manual-msg.txt
```

Expected: the five lines, the last ending `(refugium GREEN ` and the
GREEN commit's 8-digit hash `)`. Then apply, lint and push:

Arm S (sonnet):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && test -s target/gate/manual-msg.txt && git -C /scratch/code/shibboleth/mnemonic-toolkit fetch origin && git -C /scratch/code/shibboleth/mnemonic-toolkit worktree add -b build/mr-fold-i-readings-manual-sonnet /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-sonnet origin/master && cd /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-sonnet && P=/scratch/code/shibboleth/mr-fold-i-readings-sonnet && python3 $P/scripts/plan-edits.py $P/design/PLAN_build_fold-i-readings.md --step T --root . && cd docs/manual && markdownlint-cli2 src/40-cli-reference/45-mr.md && cspell --no-progress src/40-cli-reference/45-mr.md && lychee --offline --no-progress src/40-cli-reference/45-mr.md && test -x $P/target/debug/mr && cd ../.. && make -C docs/manual lint MD_BIN=/scratch/cache/ci-tools/bin/md MK_BIN=/scratch/cache/ci-tools/bin/mk MS_BIN=/scratch/cache/ci-tools/bin/ms MR_BIN=$P/target/debug/mr > $P/target/gate/manual-lint.log 2>&1 && git add docs/manual/src/40-cli-reference/45-mr.md && git commit -F $P/target/gate/manual-msg.txt && git push -u origin build/mr-fold-i-readings-manual-sonnet && echo manual-pushed
```

Arm O (opus):

```sh
cd /scratch/code/shibboleth/mr-fold-i-readings-opus && test -s target/gate/manual-msg.txt && git -C /scratch/code/shibboleth/mnemonic-toolkit fetch origin && git -C /scratch/code/shibboleth/mnemonic-toolkit worktree add -b build/mr-fold-i-readings-manual-opus /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-opus origin/master && cd /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-opus && P=/scratch/code/shibboleth/mr-fold-i-readings-opus && python3 $P/scripts/plan-edits.py $P/design/PLAN_build_fold-i-readings.md --step T --root . && cd docs/manual && markdownlint-cli2 src/40-cli-reference/45-mr.md && cspell --no-progress src/40-cli-reference/45-mr.md && lychee --offline --no-progress src/40-cli-reference/45-mr.md && test -x $P/target/debug/mr && cd ../.. && make -C docs/manual lint MD_BIN=/scratch/cache/ci-tools/bin/md MK_BIN=/scratch/cache/ci-tools/bin/mk MS_BIN=/scratch/cache/ci-tools/bin/ms MR_BIN=$P/target/debug/mr > $P/target/gate/manual-lint.log 2>&1 && git add docs/manual/src/40-cli-reference/45-mr.md && git commit -F $P/target/gate/manual-msg.txt && git push -u origin build/mr-fold-i-readings-manual-opus && echo manual-pushed
```

Expected: `plan-edits: applied 5 edit(s) of step T to 1 file(s)`; the three
linters exit 0 (measured, §7); the toolkit's full `make -C docs/manual
lint` exits 0 (its output in `target/gate/manual-lint.log`; it runs with
the CI tag builds of md, mk and ms in `/scratch/cache/ci-tools/bin/` and
the build's own `mr`; never `~/.cargo/bin/mk`, a dev build whose version
marker fails the lint); the last line `manual-pushed`. If the toolkit's
`origin/master` has moved from `4d703bb4` and an edit FAILs: stop and
ask. Its PR is opened in step 5.2, after the mr PR exists.

### Step 5: the draft PRs and the hand-off

**How every block of this step runs.** One fenced block is one Bash call;
it is one `&&` chain that starts with an explicit `cd`, so a failure
stops it; a block whose last expected line does not print has failed:
stop and ask. Hashes and URLs are read by the blocks from git or from
files under the arm worktree's `target/gate/`, never copied by hand. The two PR bodies'
fixed texts sit between marker lines in this file and the blocks extract
them.

1. **The mr PR.** Write its body (the fixed text below, the three
   hashes, the close commit's gate lines, and a placeholder line that 5.2
   replaces):

   Arm S (sonnet):

   ```sh
   cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: build readings of fold I')") && GREEN=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^GREEN: build readings of fold I')") && CLOSE=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^build readings of fold I: bookkeeping and phase-close gate')") && test ${#RED} -eq 8 && test ${#GREEN} -eq 8 && test ${#CLOSE} -eq 8 && { awk '/^<!-- mr-pr-body -->$/{f=!f;next} f' design/PLAN_build_fold-i-readings.md && printf '\n**How:** RED `%s`, GREEN `%s`, close `%s` (plan `design/PLAN_build_fold-i-readings.md`). The phase-close gate, from the close commit:\n\n' "$RED" "$GREEN" "$CLOSE" && git log -1 --format=%B "$CLOSE" | sed -n '/^Phase-close gate/,/^regtest/p' | sed 's/^/    /' && printf '\n%s\n' 'Toolkit manual PR: (added in step 5.2)'; } > target/gate/pr-body.md && cat target/gate/pr-body.md
   ```

   Arm O (opus):

   ```sh
   cd /scratch/code/shibboleth/mr-fold-i-readings-opus && RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: build readings of fold I')") && GREEN=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^GREEN: build readings of fold I')") && CLOSE=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^build readings of fold I: bookkeeping and phase-close gate')") && test ${#RED} -eq 8 && test ${#GREEN} -eq 8 && test ${#CLOSE} -eq 8 && { awk '/^<!-- mr-pr-body -->$/{f=!f;next} f' design/PLAN_build_fold-i-readings.md && printf '\n**How:** RED `%s`, GREEN `%s`, close `%s` (plan `design/PLAN_build_fold-i-readings.md`). The phase-close gate, from the close commit:\n\n' "$RED" "$GREEN" "$CLOSE" && git log -1 --format=%B "$CLOSE" | sed -n '/^Phase-close gate/,/^regtest/p' | sed 's/^/    /' && printf '\n%s\n' 'Toolkit manual PR: (added in step 5.2)'; } > target/gate/pr-body.md && cat target/gate/pr-body.md
   ```

   Expected: the fixed text, the **How** line with three 8-digit hashes,
   the gate lines from `Phase-close gate` to `regtest`, then the
   placeholder line. Then, with your file-editing tool, append to
   `target/gate/pr-body.md` a blank line and the PR attribution lines
   your system reminder gives ("End pull request descriptions with:").
   Then open the PR:

   Arm S (sonnet):

   ```sh
   cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && grep -q '^Toolkit manual PR: (added in step 5.2)$' target/gate/pr-body.md && gh pr create --repo bg002h/mnemonic-refugium --draft --base master --head build/fold-i-readings-sonnet --assignee bg002h --title "build: spec PR 76, build readings of fold I" --body-file target/gate/pr-body.md > target/gate/mr-pr-url.txt && cat target/gate/mr-pr-url.txt
   ```

   Arm O (opus):

   ```sh
   cd /scratch/code/shibboleth/mr-fold-i-readings-opus && grep -q '^Toolkit manual PR: (added in step 5.2)$' target/gate/pr-body.md && gh pr create --repo bg002h/mnemonic-refugium --draft --base master --head build/fold-i-readings-opus --assignee bg002h --title "build: spec PR 76, build readings of fold I" --body-file target/gate/pr-body.md > target/gate/mr-pr-url.txt && cat target/gate/mr-pr-url.txt
   ```

   Expected: one line, the new PR's URL.

2. **The toolkit PR, then its link in the mr PR.** Write its body:

   Arm S (sonnet):

   ```sh
   cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && test -s target/gate/mr-pr-url.txt && { awk '/^<!-- manual-pr-body -->$/{f=!f;next} f' design/PLAN_build_fold-i-readings.md && printf '\nmr PR: %s\n' "$(cat target/gate/mr-pr-url.txt)"; } > target/gate/manual-pr-body.md && cat target/gate/manual-pr-body.md
   ```

   Arm O (opus):

   ```sh
   cd /scratch/code/shibboleth/mr-fold-i-readings-opus && test -s target/gate/mr-pr-url.txt && { awk '/^<!-- manual-pr-body -->$/{f=!f;next} f' design/PLAN_build_fold-i-readings.md && printf '\nmr PR: %s\n' "$(cat target/gate/mr-pr-url.txt)"; } > target/gate/manual-pr-body.md && cat target/gate/manual-pr-body.md
   ```

   Expected: the fixed text, then `mr PR: ` and the URL of 5.1. Append
   the attribution lines to `target/gate/manual-pr-body.md` as in 5.1.
   Then open it and put its link in the mr PR's body:

   Arm S (sonnet):

   ```sh
   cd /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-sonnet && W=/scratch/code/shibboleth/mr-fold-i-readings-sonnet && grep -q '^mr PR: https://' $W/target/gate/manual-pr-body.md && gh pr create --repo bg002h/mnemonic-toolkit --draft --base master --head build/mr-fold-i-readings-manual-sonnet --assignee bg002h --title "manual: mr chapter, build readings of fold I (refugium spec PR 76)" --body-file $W/target/gate/manual-pr-body.md > $W/target/gate/manual-pr-url.txt && cd $W && sed -i "s|^Toolkit manual PR: (added in step 5.2)\$|Toolkit manual PR: $(cat target/gate/manual-pr-url.txt)|" target/gate/pr-body.md && grep -q '^Toolkit manual PR: https://' target/gate/pr-body.md && gh pr edit "$(cat target/gate/mr-pr-url.txt)" --repo bg002h/mnemonic-refugium --body-file target/gate/pr-body.md
   ```

   Arm O (opus):

   ```sh
   cd /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-opus && W=/scratch/code/shibboleth/mr-fold-i-readings-opus && grep -q '^mr PR: https://' $W/target/gate/manual-pr-body.md && gh pr create --repo bg002h/mnemonic-toolkit --draft --base master --head build/mr-fold-i-readings-manual-opus --assignee bg002h --title "manual: mr chapter, build readings of fold I (refugium spec PR 76)" --body-file $W/target/gate/manual-pr-body.md > $W/target/gate/manual-pr-url.txt && cd $W && sed -i "s|^Toolkit manual PR: (added in step 5.2)\$|Toolkit manual PR: $(cat target/gate/manual-pr-url.txt)|" target/gate/pr-body.md && grep -q '^Toolkit manual PR: https://' target/gate/pr-body.md && gh pr edit "$(cat target/gate/mr-pr-url.txt)" --repo bg002h/mnemonic-refugium --body-file target/gate/pr-body.md
   ```

   Expected: the last line is the mr PR's URL (what `gh pr edit` prints).

3. **Final check: both branches clean, pushed and in draft PRs.**

   Arm S (sonnet):

   ```sh
   cd /scratch/code/shibboleth/mr-fold-i-readings-sonnet && git fetch -q origin && git -C /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-sonnet fetch -q origin && test -z "$(git status --porcelain)" && test -z "$(git -C /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-sonnet status --porcelain)" && test "$(git rev-parse HEAD)" = "$(git rev-parse origin/build/fold-i-readings-sonnet)" && test "$(git -C /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-sonnet rev-parse HEAD)" = "$(git -C /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-sonnet rev-parse origin/build/mr-fold-i-readings-manual-sonnet)" && test "$(gh pr view "$(cat target/gate/mr-pr-url.txt)" --repo bg002h/mnemonic-refugium --json isDraft,headRefOid --jq '"\(.isDraft) \(.headRefOid)"')" = "true $(git rev-parse HEAD)" && test "$(gh pr view "$(cat target/gate/manual-pr-url.txt)" --repo bg002h/mnemonic-toolkit --json isDraft,headRefOid --jq '"\(.isDraft) \(.headRefOid)"')" = "true $(git -C /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-sonnet rev-parse HEAD)" && echo branches-clean-and-pushed && cat target/gate/mr-pr-url.txt target/gate/manual-pr-url.txt
   ```

   Arm O (opus):

   ```sh
   cd /scratch/code/shibboleth/mr-fold-i-readings-opus && git fetch -q origin && git -C /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-opus fetch -q origin && test -z "$(git status --porcelain)" && test -z "$(git -C /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-opus status --porcelain)" && test "$(git rev-parse HEAD)" = "$(git rev-parse origin/build/fold-i-readings-opus)" && test "$(git -C /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-opus rev-parse HEAD)" = "$(git -C /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-opus rev-parse origin/build/mr-fold-i-readings-manual-opus)" && test "$(gh pr view "$(cat target/gate/mr-pr-url.txt)" --repo bg002h/mnemonic-refugium --json isDraft,headRefOid --jq '"\(.isDraft) \(.headRefOid)"')" = "true $(git rev-parse HEAD)" && test "$(gh pr view "$(cat target/gate/manual-pr-url.txt)" --repo bg002h/mnemonic-toolkit --json isDraft,headRefOid --jq '"\(.isDraft) \(.headRefOid)"')" = "true $(git -C /scratch/code/shibboleth/mt-mr-fold-i-readings-manual-opus rev-parse HEAD)" && echo branches-clean-and-pushed && cat target/gate/mr-pr-url.txt target/gate/manual-pr-url.txt
   ```

   Expected: `branches-clean-and-pushed`, then the two URLs. Any file
   left modified or untracked in either worktree, or a commit not
   pushed: the block stops; stop and ask.

4. **Hand-off.** Mark the build ready for review in the coordinator's
   status file (it changes only the six header lines and commits only
   that file):

   Arm S (sonnet):

   ```sh
   cd /scratch/code/shibboleth/refugium-coordinator/coordinator && W=/scratch/code/shibboleth/mr-fold-i-readings-sonnet && F=status/mr-fold-i-readings-build.md && test -f $F && grep -q '^State: ' $F && sed -i -e "s|^Repo / branch / head: .*|Repo / branch / head: mnemonic-refugium / build/fold-i-readings-sonnet / $(git -C $W rev-parse --short=8 HEAD)|" -e "s|^PR: .*|PR: $(cat $W/target/gate/mr-pr-url.txt) (draft); toolkit manual: $(cat $W/target/gate/manual-pr-url.txt) (draft)|" -e 's|^State: .*|State: ready for review|' -e 's|^Next step: .*|Next step: the coordinator runs the whole-diff review (Opus), the folds and the offer|' -e 's|^Waiting on: .*|Waiting on: the coordinator|' -e "s|^Updated: .*|Updated: $(date -u '+%Y-%m-%d %H:%M UTC')|" $F && grep -q '^State: ready for review$' $F && git commit -m "status: mr-fold-i-readings-build ready for review" -- $F && git push origin coordinator && echo status-pushed
   ```

   Arm O (opus):

   ```sh
   cd /scratch/code/shibboleth/refugium-coordinator/coordinator && W=/scratch/code/shibboleth/mr-fold-i-readings-opus && F=status/mr-fold-i-readings-build.md && test -f $F && grep -q '^State: ' $F && sed -i -e "s|^Repo / branch / head: .*|Repo / branch / head: mnemonic-refugium / build/fold-i-readings-opus / $(git -C $W rev-parse --short=8 HEAD)|" -e "s|^PR: .*|PR: $(cat $W/target/gate/mr-pr-url.txt) (draft); toolkit manual: $(cat $W/target/gate/manual-pr-url.txt) (draft)|" -e 's|^State: .*|State: ready for review|' -e 's|^Next step: .*|Next step: the coordinator runs the whole-diff review (Opus), the folds and the offer|' -e 's|^Waiting on: .*|Waiting on: the coordinator|' -e "s|^Updated: .*|Updated: $(date -u '+%Y-%m-%d %H:%M UTC')|" $F && grep -q '^State: ready for review$' $F && git commit -m "status: mr-fold-i-readings-build ready for review" -- $F && git push origin coordinator && echo status-pushed
   ```

   Expected last line: `status-pushed`.

The coordinator runs the whole-diff review on Opus, the folds and the
offer; the implementer stops after step 5.4 and waits.

#### The fixed texts of step 5

The mr PR's body (5.1 extracts the lines between the markers):

<!-- mr-pr-body -->
**Before:** `create --root` refused a mask letter on a seat no role lists only at the kit check, with `SeatUnlisted`'s "no kit holds seed …" text (whose `cosigner:` route T6 then refuses); its report named no seat a root makes; the creator's kit's hot-path note named "seed <L>'s plate", which a `--root` kit does not hold; the weaker-shape row sat `#[ignore]`d and the `upgrade --room` rows quoted retired spec text.

**After:** T6's no-role form refuses first, with the root-refusal tail; the report prints the seats lines right before "root 1 is on no signer"; the note names "root <n>'s plate (seed <L> is its child)"; item (4)'s and (11)'s rows match the spec.
<!-- mr-pr-body -->

The toolkit PR's body (5.2 extracts it):

<!-- manual-pr-body -->
**Before:** the `mr` chapter had no text for T6's no-role form, the report's seats lines or the hot-path note's root-plate form.

**After:** it carries the three texts as `mr` builds them, beside their neighbours (refugium spec PR 76, build readings of fold I).

**How:** edits T1-T5 of bg002h/mnemonic-refugium `design/PLAN_build_fold-i-readings.md`, applied by its `scripts/plan-edits.py`; `markdownlint-cli2`, `cspell` and `lychee --offline` pass on `45-mr.md`.
<!-- manual-pr-body -->

## 5. The edits

Applied by `scripts/plan-edits.py` (step letter R, G, B, T). Each block
sits between lines of four backticks; its text is copied byte for byte.
`<RED>` and `<GREEN>` in the B edits are filled by `--subst` (step 3).

### 5.1 RED: tests, TRACE, allowlist

#### Edit R1: `crates/mr-cli/tests/fi4_shapes.rs` (replace)

Find (exactly once):

````rust
// Deferred: owner 2026-10-08 05:00 UTC "Drop it for now"; the spec gives no
// text and no definition of "at-once quorum" (FOLLOWUPS
// `mr-address-weaker-shape-warning-undefined`).
#[test]
#[ignore = "deferred: owner 2026-10-08 05:00 UTC 'Drop it for now'; spec gives no text and no definition of at-once quorum; FOLLOWUPS mr-address-weaker-shape-warning-undefined"]
fn fi_shapes_address_weaker_shape_line() {
    // Spec L10038–10039, §6 L18351: `address --shape k` warns when another
    // shape's at-once quorum is stronger. J3: shape 0 2-of-3, shape 1
    // 3-of-5 (stronger), shape 2 2-of-2.
    let card = j3_card();
    let x1 = x(card, 1);
    let mut j = root_fixtures::j3();
    j.keys_from_children(N, "");
    let keys: Vec<String> = j.keys.clone();
    let run = |k: usize| {
        let mut rest = s(&["--epoch", "0", "--slot", "0", "--index", "0"]);
        rest.extend(tip());
        rest.push("--keys".into());
        rest.extend(keys.iter().cloned());
        verb("address", Some(k), card, &rest)
    };
    let o = run(0);
    code(&o, 0);
    let warned: Vec<String> = err(&o)
        .lines()
        .filter(|l| l.starts_with("warning: ") && l.contains(&format!("shape 1 (id {x1})")))
        .map(str::to_owned)
        .collect();
    assert_eq!(warned.len(), 1, "{}", err(&o));
    // Shape 1's own run: no shape is stronger.
    let o = run(1);
    code(&o, 0);
    assert!(
        !err(&o)
            .lines()
            .any(|l| l.starts_with("warning: ") && l.contains(" (id ")),
        "{}",
        err(&o)
    );
}
````

Replace with:

````rust
#[test]
fn fi_shapes_address_weaker_shape_line() {
    // Spec §3 *Shapes* (build readings of fold I, item (4); owner
    // 2026-10-08 05:00 UTC, "Drop it for now"): `address --shape k` prints
    // no weaker-shape line. J3's three-shape card, `--seeds` with FX2's
    // children of the seat letters in card-seat order (`address` refuses
    // `--keys @i=`): for each k, exit 0, its own address line on stdout,
    // and no line on stdout or stderr holding another shape's "(id x_j)".
    let card = j3_card();
    let ids: Vec<String> = (0..3).map(|k| x(card, k)).collect();
    let seeds: Vec<String> = ['B', 'C', 'E', 'D', 'F', 'H', 'G']
        .iter()
        .map(|&l| {
            root_fixtures::child_seed(&root_fixtures::FX2, l, N, "", "")
                .words_text()
                .to_string()
        })
        .collect();
    for k in 0..3 {
        let mut rest = s(&["--epoch", "0", "--slot", "0", "--index", "0"]);
        rest.extend(tip());
        rest.extend(["--seeds".to_owned(), seeds.join(",")]);
        let o = verb("address", Some(k), card, &rest);
        code(&o, 0);
        let line = format!("address (receive, index 0, shape {k} (id {})): ", ids[k]);
        assert!(
            out(&o).lines().any(|l| l.starts_with(&line)),
            "no {line:?} line on stdout:\n{}",
            out(&o)
        );
        for j in (0..3).filter(|&j| j != k) {
            let other = format!("(id {})", ids[j]);
            for (stream, text) in [("stdout", out(&o)), ("stderr", err(&o))] {
                assert!(
                    !text.lines().any(|l| l.contains(&other)),
                    "shape {k}: {stream} holds {other}:\n{text}"
                );
            }
        }
    }
}
````

#### Edit R2: `crates/mr-cli/tests/fi4_shapes.rs` (delete)

Delete (exactly once):

````rust
#[test]
fn fi_shapes_upgrade_room_with_shapes_non_convention_refused() {
    // Spec L10156–10157: `--room` with `--shapes` on an md1 without the
    // path convention is refused (its text: FOLLOWUPS
    // `mr-upgrade-room-text`; the exit code only, plan §4).
    let file = shapes_file(&[block(crate::m13b_common::OH, &["delta-blocks 65536"])]);
    let u = Up::new(crate::m13b_common::OH).with(&["--room", "4", "--shapes", &file]);
    let o = u.run();
    code(&o, 2);
    lacks(&o, "card digest:");
}

````

#### Edit R3: `crates/mr-cli/tests/fi4_shapes.rs` (delete)

Delete (exactly once):

````rust
/// A `--shapes` file's path for `blocks`.
fn shapes_file(blocks: &[String]) -> String {
    root_fixtures::write_shapes_file(&(blocks.join("\n\n") + "\n"))
}

````

#### Edit R4: `crates/mr-cli/tests/fi4_shapes.rs` (replace)

Find (exactly once):

````rust
    // Spec L10156–10157 and canonical rule 2 (the shape table's room needs
    // the path convention): `upgrade --room n` on an md1 without it is
    // refused before anything is encoded, a usage error (exit 2).
````

Replace with:

````rust
    // Spec §3 *Verbs* (build readings of fold I, item (11)): "`--room` on
    // an md1 card without the path convention is refused", usage (exit 2),
    // before anything is encoded; canonical rule 2 (the shape table's room
    // needs the path convention).
````

#### Edit R5: `crates/mr-cli/tests/fi6_create_root.rs` (insert-before)

Anchor (exactly once):

````rust
#[test]
fn fi_create_root_t11m_general_and_no_seat_forms() {
````

Insert right before the anchor:

````rust
#[test]
fn fi_create_root_t6_no_role_form() {
    // Spec §5c *Root mode* (T6's no-role form, P; build readings of fold I,
    // item (6)): a mask letter on a seat whose letter no role lists is
    // refused by T6 with the root-refusal tail, before `build_kits`'
    // `SeatUnlisted` ("no kit holds seed …"); the only-letter sentence
    // when the letter is the root's only one; the seat named is the last
    // that holds the letter.
    let pointer = ptr("When create refuses a root");
    let want = |i: usize, l: char, only: bool| {
        format!(
            "seat @{i} (letter {l}) is in no role, and root 1's mask lists {l}: a root makes only the creator's and the heirs' seeds. {}{}",
            if only {
                format!("{l} is root 1's only letter. ")
            } else {
                String::new()
            },
            tail_of(&pointer)
        )
    };
    let refused = |j: Journey, want: String| {
        let mut j = j;
        j.keys_from_children(Network::Main, "");
        let o = run(&j, "main", &[""]);
        code(&o, 1);
        assert_text(&err(&o), &format!("mr: {want}"));
        assert!(
            err(&o).trim_end().ends_with(&tail_of(&pointer)),
            "{}",
            err(&o)
        );
        lacks(&o, "err", "no kit holds seed");
        lacks(&o, "out", "card:");
        for bad in [
            "make a new root",
            "wipe each",
            "wipe it",
            "mr root --letters",
        ] {
            lacks(&o, "err", bad);
        }
    };
    // J1 (FX1 {B, D}) with no role listing D, seat @1's letter.
    refused(
        variant(root_fixtures::j1(), &[&FX1], &["alice=creator:B"], "B,D"),
        want(1, 'D', false),
    );
    // FX5 {B}: B, at seat @1, is the root's only letter.
    refused(
        variant(root_fixtures::j1(), &[&FX5], &["alice=creator:C"], "C,B"),
        want(1, 'B', true),
    );
    // J2's template with D at seats @1 and @3 and no role listing D: the
    // last, @3.
    refused(
        variant(
            root_fixtures::j2('C'),
            &[&FX7],
            &["alice=creator:B", "eve=cosigner:E"],
            "B,D,E,D",
        ),
        want(3, 'D', false),
    );
}

````

#### Edit R6: `crates/mr-cli/tests/fi7_kits.rs` (append)

Append at the end of the file:

````rust

#[test]
fn fi_root_hot_parent_root_plate_note() {
    // Spec §7 `create` kit notes (build readings of fold I, item (9);
    // review WA-M3): in a kit whose role lists the hot parent <L> and that
    // holds no ms1 plate of <L> because root <n> made <L>, the hot-path
    // note reads "root <n>'s plate (seed <L> is its child) alone spends the
    // hot path (child <len>/<i>): …". J4: root FX1 makes B, the hot child's
    // parent (`--hot-child B:24`, its first child, 24/0).
    let tail = "store it at least as safely as the hot device, and treat every member whose hot path is open, at once or once its lock expires, as open to a thief of that plate";
    let mut j = root_fixtures::j4();
    j.keys_from_children(Network::Main, "");
    let o = run_after(&j, "main", "", "Alice's phone\n");
    code(&o, 0);
    let n = notes(&o, "alice");
    has_note(
        &n,
        &format!(
            "root 1's plate (seed B is its child) alone spends the hot path (child 24/0): {tail}"
        ),
    );
    lacks_note(&n, "seed B's plate alone spends the hot path");
    // Bob's kit lists no B: no hot-path note.
    lacks_note(&notes(&o, "bob"), "alone spends the hot path");
    // Without `--root`, Alice's kit holds the ms1 plate of B: the seed form.
    let o = run_j4_without_root();
    code(&o, 0);
    let n = notes(&o, "alice");
    has_note(
        &n,
        &format!("seed B's plate alone spends the hot path (child 24/0): {tail}"),
    );
    lacks_note(&n, "root 1's plate (seed B is its child)");
}
````

#### Edit R7: `crates/mr-cli/tests/fi10_pointer.rs` (append)

Append at the end of the file:

````rust

// ---- the report's seats lines (build readings of fold I, item (8)) ----------------------

/// Spec §5c *Root mode*: root 1's "on no signer" line, the line after the
/// seats lines' block.
const ROOT_1_ON_NO_SIGNER: &str =
    "root 1 is on no signer: if you made it on one, wipe it there before you deposit";

/// Spec §7 `create` *Root mode: report*: stdout holds `want`, in order, as
/// one block whose next line is root 1's "on no signer" line, and no other
/// stdout line holds " makes seat".
#[track_caller]
fn assert_seats_lines(o: &Output, want: &[&str]) {
    let text = out(o);
    let ls: Vec<&str> = text.lines().collect();
    let at = ls
        .iter()
        .position(|l| *l == want[0])
        .unwrap_or_else(|| panic!("no line {:?} in:\n{text}", want[0]));
    assert_eq!(
        ls.get(at..at + want.len()),
        Some(want),
        "the seats lines, in order, as one block:\n{text}"
    );
    assert_eq!(
        ls.get(at + want.len()).copied(),
        Some(ROOT_1_ON_NO_SIGNER),
        "the block's next line:\n{text}"
    );
    let makes: Vec<&str> = ls
        .iter()
        .copied()
        .filter(|l| l.contains(" makes seat"))
        .collect();
    assert_eq!(makes, want, "no other line holds \" makes seat\":\n{text}");
}

#[test]
fn fi_root_report_seats_lines_j1() {
    // (a) J1 (root FX1 {B, D}, `--seat-map B,D`).
    let o = run_main(root_fixtures::j1(), "");
    assert_seats_lines(&o, &["root 1 makes seats @0 and @1"]);
}

#[test]
fn fi_root_report_seats_lines_mask_b() {
    // (b) J1 with root FX5 {B} and the roles `alice=creator:B`,
    // `bob=heir:D` (Bob's D his own seed).
    let j = variant(&[&FX5], &["alice=creator:B", "bob=heir:D"], "B,D");
    let o = run_main(j, "");
    assert_seats_lines(&o, &["root 1 makes seat @0"]);
}

#[test]
fn fi_root_report_seats_lines_k1_two_roots() {
    // (c) J3b's roots (FX3 {B, C, D, G, H}, FX4 {E, F}) and roles on one
    // template (K = 1), `--seat-map B,C,E,F,H,D,G`.
    let j = Journey {
        template: "wsh(or_d(multi(3,@0,@1,@2,@3,@4),or_i(and_v(v:pkh(@5),older(52560)),and_v(v:pkh(@6),older(52560)))))".into(),
        shapes_file: None,
        seat_map: "B,C,E,F,H,D,G".into(),
        ..root_fixtures::j3b()
    };
    let o = run_main(j, "");
    assert_seats_lines(
        &o,
        &[
            "root 1 makes seats @0, @1, @4, @5 and @6",
            "root 2 makes seats @2 and @3",
        ],
    );
}

#[test]
fn fi_root_report_seats_lines_j3b() {
    // (d) J3b (K = 3).
    let o = run_main(root_fixtures::j3b(), "");
    assert_seats_lines(
        &o,
        &[
            "shape 0: root 1 makes seats @0, @1 and @3",
            "shape 1: root 1 makes seats @0, @1, @5 and @6",
            "shape 2: root 1 makes seats @3 and @5",
            "shape 0: root 2 makes seat @2",
            "shape 1: root 2 makes seats @2 and @4",
            "shape 2: root 2 makes seat @4",
        ],
    );
}

#[test]
fn fi_root_report_seats_lines_j3b_no_seat_shape() {
    // (e) J3b with `--seat-map B,C,H,D,E,F,G`: root 2 makes no seat of
    // shape 0, which gets no line.
    let j = Journey {
        seat_map: "B,C,H,D,E,F,G".into(),
        ..root_fixtures::j3b()
    };
    let o = run_main(j, "");
    assert_seats_lines(
        &o,
        &[
            "shape 0: root 1 makes seats @0, @1, @2 and @3",
            "shape 1: root 1 makes seats @0, @1, @2 and @6",
            "shape 2: root 1 makes seat @3",
            "shape 1: root 2 makes seats @4 and @5",
            "shape 2: root 2 makes seats @4 and @5",
        ],
    );
}
````

#### Edit R8: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
23 rows: P 6, W 3, O 9, A 5. Guards (pass at RED by design):
`fi_verify_one_shape_card_output_byte_unchanged`, and
`fi_shapes_upgrade_room_with_shapes_non_convention_refused` (exit code
only, plan §4; `upgrade` takes no `--shapes`, plan §10 RB5-M1, so the
refusal is the parser's).
````

Replace with:

````markdown
28 rows: P 8, W 2, O 10, A 8 (29 at FI-4's close, its finishers
included; the spec PR 76 build, build readings of fold I, items (4) and
(11), turned `fi_shapes_address_weaker_shape_line` from W to O and
retired `fi_shapes_upgrade_room_with_shapes_non_convention_refused`).
Guard (passes at RED by design):
`fi_verify_one_shape_card_output_byte_unchanged`.
````

#### Edit R9: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| §3 *Shapes* | L10038-10039 | "`address --shape k` warns when another shape's at-once quorum is stronger" | J3: `address --shape 0` warns once, naming `shape 1 (id x₁)` (3-of-5 over 2-of-3); `address --shape 1` warns of no shape | W | FI-4 | fi_shapes_address_weaker_shape_line | deferred — FOLLOWUPS `mr-address-weaker-shape-warning-undefined` (owner 2026-10-08 05:00 UTC) |
````

Replace with:

````markdown
| §3 *Shapes* | L10188 | "prints no weaker-shape line" | (build readings of fold I, item (4); owner 2026-10-08 05:00 UTC "Drop it for now") J3's card, `--seeds` with FX2's children B, C, E, D, F, H, G (testnet, no passphrase): `address --shape k --epoch 0 --slot 0 --index 0` at the test's tip, for k = 0, 1 and 2, exits 0, prints on stdout a line starting `address (receive, index 0, shape k (id x_k)): `, and prints no line on stdout or stderr holding `(id x_j)` for j ≠ k | O | FI-4 | fi_shapes_address_weaker_shape_line | |
````

#### Edit R10: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| §3 *Shapes* | L10156-10157 | "`--room` with `--shapes` on an md1 without the path convention is refused" | `upgrade --room 4 --shapes FILE` of a BIP 48 md1: refused, exit 2, no card (its text: FOLLOWUPS `mr-upgrade-room-text`; exit code only, plan §4) | P | FI-4 | fi_shapes_upgrade_room_with_shapes_non_convention_refused | |
````

Replace with:

````markdown
| §3 *Shapes* | — | — | **RETIRED at `b999eff6`** (spec PR 76, build readings of fold I, item (11): `upgrade` takes no `--shapes`, so the row's exit 2 was the argument parser's, not the `--room` rule's; its test is deleted); was: `upgrade --room 4 --shapes FILE` of a BIP 48 md1: refused, exit 2, no card | P | FI-4 | fi_shapes_upgrade_room_with_shapes_non_convention_refused | |
````

#### Edit R11: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| §3 *Shapes* | L10156-10157 | "`--room` with `--shapes` on an md1 without the path convention is refused" | (FI-4 finisher, canonical rule 2; text: FOLLOWUPS `mr-upgrade-room-text`) `upgrade --room 4` of a BIP 48 md1: refused before encoding, usage exit 2, no card; without `--room` it upgrades | P | FI-4 | fi_shapes_upgrade_room_non_convention_md1_refused | |
````

Replace with:

````markdown
| §3 *Verbs* | L10311-10312 | "`--room` on an md1 card without the path convention is refused" | (FI-4 finisher, canonical rule 2; build readings of fold I, item (11)) `upgrade --room 4` of a BIP 48 md1: refused before encoding, usage exit 2, no card, its text holding "`--room` needs the path convention"; without `--room` it upgrades | P | FI-4 | fi_shapes_upgrade_room_non_convention_md1_refused | |
````

#### Edit R12: `design/TRACE_mr_v0_1.md` (insert-before)

Anchor (exactly once):

````markdown
## Counts per phase
````

Insert right before the anchor:

````markdown
### Spec PR 76 build: build readings of fold I (items (6), (8), (9))

Spec §5c *Root mode* (T6's no-role form), §7 `create` *Root mode:
report* (the seats lines) and §7 `create`'s kit notes (the hot-path
note's root-plate form), as the spec's §4 entry "Build readings of fold
I (spec PR 74)" gives them (spec PR 76, merge `b999eff6`), built by
`design/PLAN_build_fold-i-readings.md`. Its items (4) and (11) change
FI-4's rows in place. Rows in `crates/mr-cli/tests/fi6_create_root.rs`
(item (6)), `fi10_pointer.rs` (item (8)) and `fi7_kits.rs` (item (9)).

7 rows: P 1, O 6.

| Spec § | Line | Quote | Behaviour | Kind | Phase | Test | Gate |
|---|---|---|---|---|---|---|---|
| §5c *Root mode* | L14105-14107 | "is in no role, and root <n>'s mask lists <L>: a root makes only the creator's and the heirs' seeds" | T6's no-role form, ended by the root-refusal tail, before `SeatUnlisted`: J1 (FX1) with `--role alice=creator:B`, `--seat-map B,D`: seat @1, letter D; FX5 {B} with `alice=creator:C`, `--seat-map C,B`: with "B is root 1's only letter."; J2's template (FX7) with `alice=creator:B`, `eve=cosigner:E`, `--seat-map B,D,E,D`: the last seat, @3; each exit 1, no card, no "no kit holds seed" | P | FIR | fi_create_root_t6_no_role_form | |
| §7 `create` *Root mode: report* | L21779-21780 | "they print together, as one block, immediately before the first" | (a) J1 (FX1): stdout's seats lines are "root 1 makes seats @0 and @1", one block whose next line is "root 1 is on no signer: …"; no other stdout line holds " makes seat" | O | FIR | fi_root_report_seats_lines_j1 | |
| §7 `create` *Root mode: report* | L21775 | "root <n> makes seat @<i>" | (b) J1 with FX5 {B}, `alice=creator:B`, `bob=heir:D` (Bob's D his own seed): "root 1 makes seat @0" | O | FIR | fi_root_report_seats_lines_mask_b | |
| §7 `create` *Root mode: report* | L21776 | "root <n> makes seats @<i>, @<j> and @<m>" | (c) J3b's roots (FX3, FX4) and roles on one template (K = 1), `--seat-map B,C,E,F,H,D,G`: "root 1 makes seats @0, @1, @4, @5 and @6", "root 2 makes seats @2 and @3" | O | FIR | fi_root_report_seats_lines_k1_two_roots | |
| §7 `create` *Root mode: report* | L21778-21779 | "root 1's lines come first, each root's lines in shape order" | (d) J3b (K = 3): root 1's lines for shapes 0, 1, 2, then root 2's, each starting "shape <k>: " | O | FIR | fi_root_report_seats_lines_j3b | |
| §7 `create` *Root mode: report* | L21777-21778 | "a shape in which root <n> makes no seat gets no line" | (e) J3b with `--seat-map B,C,H,D,E,F,G`: five lines, none for root 2 in shape 0 | O | FIR | fi_root_report_seats_lines_j3b_no_seat_shape | |
| §7 `create` kit notes | L22999-23000 | "root <n>'s plate (seed <L> is its child) alone spends the hot path (child <len>/<i>)" | J4 with `--root` (FX1, `--hot-child B:24`): Alice's notes hold "root 1's plate (seed B is its child) alone spends the hot path (child 24/0): …" and no "seed B's plate alone spends the hot path"; Bob's notes no hot-path note; J4 without `--root` (B in `--seeds`): the seed form | O | FIR | fi_root_hot_parent_root_plate_note | |

````

#### Edit R13: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| **FI-4** | fold I phase FI-4: shapes in the guardrails and verbs (item (2)), `verify` per shape (D3a), the display id (D9) | **29** | 0 | 9 | 3 | 9 | 0 | 0 | 8 | — | 0 |
````

Replace with:

````markdown
| **FI-4** | fold I phase FI-4: shapes in the guardrails and verbs (item (2)), `verify` per shape (D3a), the display id (D9) | **28** | 0 | 8 | 2 | 10 | 0 | 0 | 8 | — | 0 |
````

#### Edit R14: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| **Total** |  | **3028** | 112 | 1245 | 135 | 623 | 226 | 225 | 462 | — | 14 |
````

Replace with:

````markdown
| **FIR** | spec PR 76 build: build readings of fold I, T6's no-role form, the report's seats lines, the hot-path note's root-plate form (items (6), (8), (9)) | **7** | 0 | 1 | 0 | 6 | 0 | 0 | 0 | — | 0 |
| **Total** |  | **3034** | 112 | 1245 | 134 | 630 | 226 | 225 | 462 | — | 14 |
````

#### Edit R15: `scripts/trace-quote-allowlist.txt` (delete)

Delete (exactly once):

````text
["fi_shapes_address_weaker_shape_line", "address --shape k warns when another shape's at-once quorum is stronger"]
["fi_shapes_upgrade_room_non_convention_md1_refused", "--room with --shapes on an md1 without the path convention is refused"]
["fi_shapes_upgrade_room_with_shapes_non_convention_refused", "--room with --shapes on an md1 without the path convention is refused"]
````

### 5.2 GREEN: code

#### Edit G1: `crates/mr-codec/src/error.rs` (insert-before)

Anchor (exactly once):

````rust
/// **T11m**, general form (spec §7 `create` *Root mode: mask checks*):
````

Insert right before the anchor:

````rust
/// **T6**'s no-role form (spec §5c *Root mode*; build readings of fold I,
/// item (6)): a mask letter on a seat whose letter no role lists; the
/// only-letter form when `only`.
pub fn t6_no_role_seat(seat: u8, letter: char, root: usize, only: bool) -> String {
    format!(
        "seat @{seat} (letter {letter}) is in no role, and root {root}'s mask lists {letter}: a root makes only the creator's and the heirs' seeds. {}{}",
        if only {
            format!("{letter} is root {root}'s only letter. ")
        } else {
            String::new()
        },
        root_refusal_tail()
    )
}

````

#### Edit G2: `crates/mr-cli/src/create/rootrun.rs` (replace)

Find (exactly once):

````rust
/// checks* and *order of the run*): disjoint masks, T11m, T6, the chain
/// (T3), a `--seeds` letter in a mask. `map` is `--seat-map` (the hot seat's
````

Replace with:

````rust
/// checks* and *order of the run*): disjoint masks, T11m, T6 (its co-signer
/// form, then its no-role form), the chain (T3), a `--seeds` letter in a mask.
/// `map` is `--seat-map` (the hot seat's
````

#### Edit G3: `crates/mr-cli/src/create/rootrun.rs` (insert-before)

Anchor (exactly once):

````rust
    // The chain: each root's children.
````

Insert right before the anchor:

````rust
    // T6's no-role form (build readings of fold I, item (6)): a mask letter
    // on a seat whose letter no role lists, before `build_kits`'
    // `SeatUnlisted`.
    for r in roots.iter() {
        for l in r.letters() {
            if roles.iter().any(|x| x.lists_letter(l)) {
                continue;
            }
            // The last seat of that letter.
            let seat = map
                .iter()
                .enumerate()
                .rev()
                .find(|(i, m)| **m == l && u8::try_from(*i).ok() != hot_seat)
                .and_then(|(i, _)| u8::try_from(i).ok());
            if let Some(seat) = seat {
                return Err(Failure::fail(text::t6_no_role_seat(
                    seat,
                    letter_char(l),
                    r.n,
                    r.letters().len() == 1,
                )));
            }
        }
    }
````

#### Edit G4: `crates/mr-cli/src/create/rootrun.rs` (replace)

Find (exactly once):

````rust
/// The report's root lines that precede the kits (spec §7 `create` *Root
/// mode: report*): the "on no signer" line, the letter-A lines, per root
/// which shapes its children spend at once and which paths it spends after a
/// delay, the one-root line and "has now made letters".
````

Replace with:

````rust
/// The report's seats lines (spec §7 `create` *Root mode: report*, build
/// readings of fold I, item (8)): for each root in order, the card seats it
/// makes, ascending; on a K ≥ 2 card one line per shape in which it makes a
/// seat, in shape order, each starting "shape <k>: ".
fn seats_lines(
    roots: &[RootRun],
    map: &[u8],
    hot_seat: Option<u8>,
    shapes: &[ShapeView],
) -> Vec<String> {
    let mut out = Vec::new();
    for r in roots {
        let made: BTreeSet<u8> = (0..map.len())
            .filter_map(|i| u8::try_from(i).ok())
            .filter(|&i| Some(i) != hot_seat && r.lists(map[usize::from(i)]))
            .collect();
        for (k, sh) in shapes.iter().enumerate() {
            let seats: BTreeSet<u8> = sh
                .mapping
                .iter()
                .copied()
                .filter(|c| made.contains(c))
                .collect();
            if seats.is_empty() {
                continue;
            }
            let prefix = if shapes.len() > 1 {
                format!("shape {k}: ")
            } else {
                String::new()
            };
            let noun = if seats.len() == 1 { "seat" } else { "seats" };
            let list: Vec<String> = seats.iter().map(|c| format!("@{c}")).collect();
            out.push(format!(
                "{prefix}root {} makes {noun} {}",
                r.n,
                and_list(&list)
            ));
        }
    }
    out
}

/// The report's root lines that precede the kits (spec §7 `create` *Root
/// mode: report*): the seats lines, the "on no signer" line, the letter-A
/// lines, per root which shapes its children spend at once and which paths
/// it spends after a delay, the one-root line and "has now made letters".
````

#### Edit G5: `crates/mr-cli/src/create/rootrun.rs` (replace)

Find (exactly once):

````rust
    let mut out = Vec::new();
    for r in roots {
        out.push(text::root_on_no_signer(r.n));
    }
````

Replace with:

````rust
    // The seats lines: one block, immediately before the first "on no
    // signer" line.
    let mut out = seats_lines(roots, map, hot_seat, shapes);
    for r in roots {
        out.push(text::root_on_no_signer(r.n));
    }
````

#### Edit G6: `crates/mr-codec/src/kits.rs` (replace)

Find (exactly once):

````rust
    if let (Some(h), Some(_)) = (card.hot, card.hot_seat()) {
        if r.lists_letter(h.parent) {
            notes.push(format!(
                "seed {}'s plate alone spends the hot path (child {}): store it at least as safely as the hot device, and treat every member whose hot path is open, at once or once its lock expires, as open to a thief of that plate",
                letter_char(h.parent),
                h.child_text()
            ));
        }
    }
````

Replace with:

````rust
    if let (Some(h), Some(_)) = (card.hot, card.hot_seat()) {
        if r.lists_letter(h.parent) {
            // Build readings of fold I, item (9): a kit that holds no ms1
            // plate of the parent because a root made it names the root's
            // plate.
            let holds_plate = ms1
                .iter()
                .any(|m| matches!(m, Ms1Plate::Seed(s) if s.letter == h.parent));
            let root = (!holds_plate && card.root_made.contains(&h.parent))
                .then(|| {
                    card.roots
                        .iter()
                        .find(|x| x.letters.iter().any(|(l, _)| *l == h.parent))
                })
                .flatten();
            let plate = match root {
                Some(x) => format!(
                    "root {}'s plate (seed {} is its child)",
                    x.n,
                    letter_char(h.parent)
                ),
                None => format!("seed {}'s plate", letter_char(h.parent)),
            };
            notes.push(format!(
                "{plate} alone spends the hot path (child {}): store it at least as safely as the hot device, and treat every member whose hot path is open, at once or once its lock expires, as open to a thief of that plate",
                h.child_text()
            ));
        }
    }
````

### 5.3 Bookkeeping

#### Edit B1: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
for any j ≠ k; its allowlist entry dropped: `owed-to-build`.
````

Replace with:

````markdown
for any j ≠ k; its allowlist entry dropped: `resolved <RED>` (no code: the row passes at RED).
````

#### Edit B2: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
its row asserts T6's text: `owed-to-build` (closes `mr-root-mask-letter-on-no-role-text`).
````

Replace with:

````markdown
its row asserts T6's text: `resolved <GREEN>` (closes `mr-root-mask-letter-on-no-role-text`).
````

#### Edit B3: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
where root 2 makes no seat of shape 0): `owed-to-build`.
````

Replace with:

````markdown
where root 2 makes no seat of shape 0): `resolved <GREEN>`.
````

#### Edit B4: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
(review WA-M3): `owed-to-build`.
````

Replace with:

````markdown
(review WA-M3): `resolved <GREEN>`.
````

#### Edit B5: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
both allowlist entries dropped (the refusal itself is as built): `owed-to-build`.
````

Replace with:

````markdown
both allowlist entries dropped (the refusal itself is as built): `resolved <RED>` (no code: the rows pass at RED).
````

#### Edit B6: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
- **Status:** `open`
- **Tier:** `v0.1-blocker` (item (6) is a spec-named refusal of the root phase; (8) and (9) ride with it)
````

Replace with:

````markdown
- **Status:** `resolved` (RED `<RED>`, GREEN `<GREEN>`; plan `design/PLAN_build_fold-i-readings.md`; errata "Build readings of fold I (spec PR 76, build)")
- **Tier:** `v0.1-blocker` (item (6) is a spec-named refusal of the root phase; (8) and (9) ride with it)
````

#### Edit B7: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
- **Companion:** the toolkit manual's `mr` chapter in lockstep, when built (bg002h/mnemonic-toolkit).
````

Replace with:

````markdown
- **Companion:** the toolkit manual's `mr` chapter in lockstep (bg002h/mnemonic-toolkit, branch `build/mr-fold-i-readings-manual-<ARM>`: T6's no-role form, the seats lines, the hot-path note's root-plate form).
````

#### Edit B8: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
- **Status:** `owed-to-build` (spec text given: T6's no-role form, §5c *Root mode*, spec "Build readings of fold I (spec PR 74)", item (6); the build adds the refusal with the root-refusal tail and its row; FOLLOWUPS `mr-fold-i-readings` (6))
````

Replace with:

````markdown
- **Status:** `resolved <GREEN>` (T6's no-role form, spec "Build readings of fold I (spec PR 74)", item (6): mr-cli `create/rootrun.rs` `mask_checks`, mr-codec `error::t6_no_role_seat`, before `build_kits`' `SeatUnlisted`; row `fi_create_root_t6_no_role_form`; FOLLOWUPS `mr-fold-i-readings` (6))
````

#### Edit B9: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
- **Status:** `open` (built: items (2) to (14) above resolved; open only for (1)'s signet re-make `owed-to-owner`; the spec wordings were adopted by the spec "Build readings of fold I (spec PR 74)", item (11), and its three new texts are owed to the build in `mr-fold-i-readings`)
````

Replace with:

````markdown
- **Status:** `open` (built: items (2) to (14) above resolved; open only for (1)'s signet re-make `owed-to-owner`; the spec wordings were adopted by the spec "Build readings of fold I (spec PR 74)", item (11), and its three new texts were built by `mr-fold-i-readings` (GREEN `<GREEN>`))
````

#### Edit B10: `design/TRACE_mr_v0_1.md` (insert-after)

Anchor (exactly once):

````markdown
**Fold I, final whole-diff review fold** (WA-C1, WA-I1 and the sibling sweep; RED `50b84502`, GREEN `bc9270b3`) adds 10 rows (P +2, W +2, O +6; 4 library, 6 CLI) in a new phase row FI-final: the Total 3,018 to **3,028**. Every row's columns sum to its Rows, and the columns sum to the Total (checked by script: 3,028 = D 112 + P 1,245 + W 135 + O 623 + F 226 + V 225 + A 462); every `fi_` and `fi1_` test fn is a TRACE row and every FI row names an existing fn (checked by script at FI-11).
````

Insert right after the anchor:

````markdown

**Spec PR 76 build** (build readings of fold I, items (4), (6), (8), (9) and (11); plan `design/PLAN_build_fold-i-readings.md`; RED `<RED>`, GREEN `<GREEN>`) adds 7 rows (P +1, O +6; all CLI) in a new phase row FIR, retires 1 FI-4 row (`fi_shapes_upgrade_room_with_shapes_non_convention_refused`, P −1) and turns 1 FI-4 row from W to O (`fi_shapes_address_weaker_shape_line`): FI-4 29 to **28**, the Total 3,028 to **3,034** (P 1,245, W 135 to 134, O 623 to 630). The columns sum to the Total: 3,034 = D 112 + P 1,245 + W 134 + O 630 + F 226 + V 225 + A 462.
````

#### Edit B11: `design/SPEC_ERRATA_mr_v0_1.md` (append)

Append at the end of the file:

````markdown

### Build readings of fold I (spec PR 76, build)

The Build impact of §4 "Build readings of fold I (spec PR 74)" (spec PR
76, merge `b999eff6`; spec text read at `3e8edd0a`), items (4), (6), (8),
(9) and (11), built by plan `design/PLAN_build_fold-i-readings.md`: RED
`<RED>`, GREEN `<GREEN>`; rows in TRACE "Spec PR 76 build: build readings
of fold I" (7) and FI-4 (two rows changed in place, one retired). The spec
gives every text; the build adds none.

| Item | Built | Where |
|---|---|---|
| (4) no weaker-shape line | `<RED>` (no code) | `fi4_shapes.rs` `fi_shapes_address_weaker_shape_line` un-ignored, asserting that no line names another shape's id; its TRACE row re-quoted, Kind W to O; its allowlist entry dropped |
| (6) T6's no-role form | `<GREEN>` | mr-codec `error.rs` `t6_no_role_seat`; mr-cli `create/rootrun.rs` `mask_checks`, after T6's co-signer form and before the chain, so before `build_kits`' `SeatUnlisted` |
| (8) the report's seats lines | `<GREEN>` | mr-cli `create/rootrun.rs` `seats_lines`, the first lines of `report_lines` |
| (9) the hot-path note's root-plate form | `<GREEN>` | mr-codec `kits.rs` `kit_notes` |
| (11) `upgrade --room`'s rows | `<RED>` (no code) | `fi_shapes_upgrade_room_non_convention_md1_refused` re-quoted; `fi_shapes_upgrade_room_with_shapes_non_convention_refused` retired, its test deleted; both allowlist entries dropped |

**Choices the spec leaves to the build** (implementation only): when one
run has a mask letter on a co-signer's seat and another on a seat no role
lists, T6's co-signer form prints (its check runs first); T6 names the
last seat that holds the letter, as its co-signer form does; the
hot-path note's root form prints in any kit that lists the parent, holds
no ms1 plate of it and whose parent a root made, which in practice is the
creator's kit alone (T6 refuses a co-signer's listing of a root-made
letter, `HotParentHeir` an heir's listing of the parent).
````

### 5.4 Toolkit manual (bg002h/mnemonic-toolkit, `origin/master` `4d703bb4`)

#### Edit T1: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

Find (exactly once):

````markdown
is in a root's mask. The root itself fills no seat (T5), no root makes a co-signer's seed (T6)
and no letter is made by two roots.
````

Replace with:

````markdown
is in a root's mask. The root itself fills no seat (T5), no root makes a co-signer's seed or the
seed of a seat whose letter no role lists (T6), and no letter is made by two roots.
````

#### Edit T2: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

Find (exactly once):

````markdown
**What `create` prints.** Per shape, which seats each root makes, ``root 1's children alone
````

Replace with:

````markdown
**What `create` prints.** Which seats each root makes, as one block right before the first
``root 1 is on no signer`` line (``root 1 makes seats @0 and @1``; on a card of several shapes
one line per shape, ``shape 0: root 1 makes seats @0, @1 and @3``); per shape, ``root 1's children alone
````

#### Edit T3: `docs/manual/src/40-cli-reference/45-mr.md` (insert-after)

Anchor (exactly once):

````markdown
> seat @\<i\> (letter \<L\>) is co-signer \<name\>'s, and root \<n\>'s mask lists \<L\>: a root makes no co-signer's seed. nothing is minted: keep this root's paper, destroy nothing, and never wipe a signer that holds someone else's seed; see "When create refuses a root" in `mr --help`
````

Insert right after the anchor:

````markdown

**T6, a mask letter on a seat no role lists** (when the letter is the root's only one, "\<L\> is root \<n\>'s only letter." is added before the tail):

> seat @\<i\> (letter \<L\>) is in no role, and root \<n\>'s mask lists \<L\>: a root makes only the creator's and the heirs' seeds. nothing is minted: keep this root's paper, destroy nothing, and never wipe a signer that holds someone else's seed; see "When create refuses a root" in `mr --help`
````

#### Edit T4: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

Find (exactly once):

````markdown
**The report: which seats a root makes** (per shape, where true):
````

Replace with:

````markdown
**The report's seats lines** (stdout, one block right before the first "root \<n\> is on no signer" line; root 1's lines first, each root's in shape order; on a card of several shapes each line starts "shape \<k\>: ", and a shape in which the root makes no seat gets no line):

> root \<n\> makes seat @\<i\>  
> root \<n\> makes seats @\<i\> and @\<j\>  
> root \<n\> makes seats @\<i\>, @\<j\> and @\<m\>

**The report: what a root's children spend** (per shape, where true):
````

#### Edit T5: `docs/manual/src/40-cli-reference/45-mr.md` (insert-before)

Anchor (exactly once):

````markdown
**The export line** (the kit notes):
````

Insert right before the anchor:

````markdown
**The hot-path note, root-plate form** (the notes of a kit whose role lists the hot child's parent \<L\> and that holds no ms1 plate of \<L\> because root \<n\> made it; any other kit that lists the parent prints "seed \<L\>'s plate" in place of the root's):

> root \<n\>'s plate (seed \<L\> is its child) alone spends the hot path (child \<len\>/\<i\>): store it at least as safely as the hot device, and treat every member whose hot path is open, at once or once its lock expires, as open to a thief of that plate

````

## 6. Stop and ask

Product questions the spec leaves open, for Brian; this plan decides none
of them, and the build does not wait on them.

1. **The procedure "When create refuses a root" has no row for T6's
   no-role form.** Its table (spec §5c L18720-L18728, printed word for word
   by `mr --help` and checked by
   `fi_help_prints_the_thirteen_procedures_word_for_word`) maps "The mask
   refusal ("is co-signer …'s, and root N's mask lists L")" to steps "3,
   then 5, 6", but lists no "is in no role" text. A literal reader of the
   new refusal finds no row; step 3 ("A typo": a `--seat-map` or `--role`
   letter mistyped against the plan) is the likely fix (the letter was
   meant for the creator's or an heir's role), and the tail itself already
   says to keep the paper and destroy nothing, so no wrong outcome
   follows. The build cannot add the row (the procedure is the spec's
   text). Does Brian want a FOLLOWUPS `owed-to-spec` line asking the spec
   thread for a row such as "The mask refusal, no role ("is in no role,
   and root N's mask lists L") | 3, then 5, 6"?

## 7. Gate coverage

**Compiled and run** (2026-10-11, on a worktree of `origin/master`
`3e8edd0a`, toolchain 1.85.0, clippy 0.1.85): every Rust block of §5 (R1-R7,
G1-G6), applied by `scripts/plan-edits.py` from this file's own text to a
clean checkout, then `cargo nextest run --locked` (RED: the nine rows, 2
passed and 7 failed for the reasons step 1 gives; GREEN: the nine rows
passed, and the whole suite `3717 tests run: 3717 passed, 31 skipped`),
`cargo test --locked --doc`, `cargo fmt --check`, `cargo clippy --locked
--all-targets -- -D warnings`, `bash ci/repro/vendor-freshness.sh`,
`scripts/regtest-spend/run.sh` with Core v31.1.0 (31 of 31), and the
retired row's filter (0 tests). The TRACE and allowlist blocks (R8-R15)
were applied the same way and `scripts/trace-quote-check.py` passed (189
allowlisted, 0 new, 0 stale), with `--write-allowlist` leaving the edited
allowlist unchanged; the FI-4 and FIR counts and the Total were recounted
by script from the rows (FI-4 28: P 8, W 2, O 10, A 8; FIR 7: P 1, O 6).
The B edits were applied with stand-in hashes and the quote check re-run.
The T edits were applied to a toolkit worktree at `4d703bb4` and
`markdownlint-cli2`, `cspell` and `lychee --offline` passed on the file.
After review r1's fold the whole run was repeated on `origin/master`
`69014623` (step 0's checks; R, G and B applied; every count above
unchanged), with `scripts/test_plan_edits.py` passing. After review r4's
fold (which cut the review loop out of the plan: the coordinator runs it)
every block of steps 4 and 5 was run as written from a fresh shell
against stand-ins: local bare remotes, and clones in place of the build
worktree, the toolkit repo and the coordinator worktree (their paths the
only substitution). `gh pr create` ran with `--dry-run` against GitHub;
`gh pr edit` and `gh pr view` were stubbed. The toolkit's full `make -C
docs/manual lint`, with the CI tag builds of md, mk and ms and the build's
`mr`, exited 0. 5.3 printed `branches-clean-and-pushed`, and 5.4
`status-pushed`, committing only the status file's six header lines. 5.3
stops on an untracked file in either worktree, a modified file and an
unpushed commit. After review r5's fold (the A/B arms) both arms' blocks
of steps 0-5 were run that way, the arms in parallel. Steps 0-3 were full
builds, each matching step 3's table and ending `arm-done` with nothing
pushed. Step 0 run again stopped at `worktree add`. Every S/O block pair
was checked by script to differ only in its arm's paths, and no
arm-specific path or branch is used by both arms. After review r6's fold
(the commit-message files), both arms' steps 0-3 were run again as written,
from a stand-in base that holds the folded plan. Each message file was
written with the file-editing tool before its commit block, as its step
says. Every commit block committed, and each arm ended `arm-done`. With
no message file, step 1's commit block committed nothing. Step 5.1's
extraction took the nine gate lines from each close commit.

**Resolved by grep against `3e8edd0a`:** every path, function, type and
field this plan names (`mask_checks`, `report_lines`, `seat_children`,
`ShapeView::mapping`, `RootRun::lists`/`letters`, `t6_cosigner_seat`,
`root_refusal_tail`, `kit_notes`, `Ms1Plate::Seed`, `KitCard::root_made`,
`KitCard::roots`, `KitRoot::letters`, `check_roles`/`build_kits`,
`Error::SeatUnlisted`, `and_list`, `run_main`, `variant`, `notes`,
`run_j4_without_root`, `j3_card`, `child_seed`, `FX2`/`FX5`/`FX7`); every
spec line cited and every quoted spec passage (extracted from the spec
file, not retyped); every expected output line (copied from the runs).

**Not covered by any tool:** whether the tests are the right tests (a
reviewer's question); the prose of §2 against the edit blocks (the blocks
are what runs); the PR bodies' prose; a moved `origin/master` (step 0's
check guards it).
