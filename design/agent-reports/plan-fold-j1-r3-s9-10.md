r3-s9-10: 0C/0I/2M/3N

# J1 build plan review r3 (LAST, hybrid), slice s9-10 (steps 9 K and 10 P, plan L6788-8231)

Reviewer: Opus, independent. Plan at `c261e5a5` (branch `plan/fold-j1`). Read-only; no scratch worktree was needed (the probes below ran against the plan text and the base code, which is byte-equal to `53113fef` in `crates/`).

## Fold accounting

The r2 fold diff (`d2f92840..c261e5a5`) has three hunks in this slice. `git blame` puts all three in a3914662 [r2-fold]. None comes from 9a6b7ff3 [s2-fold] or 8197f416 [s2b-fold]: their hunks sit at L3409-3670 and L5136-5167. Results by origin:
- [r2-fold]: 0C/0I/2M/2N.
- [pre-r2]: 0C/0I/0M/1N.

The hunks:
1. **L6916-6918**, K.4 NOFP sentence (r2 s9-10 I-2 → R5).
2. **L6953-6964**, K.5 `RemintChain.hot_kept`, its `remint_chain` fill, and the kept-hot-seat item that replaces the hot item (r2 s9-10 I-1).
3. **L7000**, the kept-hot-seat leg of `fj1_kit_room_line_at53_at54`.

## (a) Fold review

**I-1 fold (hunks 2, 3): correct.** Checked against step H, the base code and the spec:
- **The hot item's source.** Step H's `Kept` sets `kc.hot = Some(KitHot{seat: Some(h), ..})` (L5061). `remint_note` prints the hot item whenever `card.hot` is `Some` (kits.rs:3813-3830). So without the fold the note would print "`--hot-child B:24`".
- **No history is lost by dropping the item.** On `Kept`, `hot_run` is `None` (H5 table). `remint_inputs` is called with `hot_run.is_some()` (create.rs:3410), so `hot_history` is empty (create.rs:4337-4351). Dropping the whole item therefore loses nothing.
- **`hot_kept` is `Some` on exactly the runs that refuse `--hot-child`.** The test is `kind == CarryOver`, `hot_seat` is `Some(h)`, and `h` is not in `--replace`:
  - `hot_seat` is `Some` on a successor only through `successor_hot`. `--hot` is a parser conflict there, and a predecessor without a hot entry gives `None`.
  - A carry-over always uses `@h` (step 0 never returns `Dropped`).
  - So the test holds exactly on `Kept`, which is exactly when AT84 refuses `--hot-child` (H item 1: `!room && !in_r && hot_child.is_some()`).
- **The `format!` and the struct field** compiled at the fold (fold report), and the braces are balanced (only `{h}`).
- **The leg's fixture and expected text are right:**
  - The (b) command is the second run of `fj1_hot_carry_over_kept_hot_key` (L5162), minus `--seeds`. That row's first run shows HN carries no key for `@2`, so the item's "give its key in `--keys` as `@2=`" is needed, not merely allowed.
  - `fj1_common::create` returns `Made` (`stdout: String`, L12777-12790), so `kit_notes(&o.stdout, "alice")` compiles when `o` is that.
  - The only `--hot-child` text in kit notes is the hot item (kits.rs:3825; line 2119 is a role error, never a note). So the negative assertion cannot be met by some other note.

**Case table, `hot_kept` / the hot item** (every cell decided):

| run | outcome | `hot_kept` | hot item printed | needed by the run |
|---|---|---|---|---|
| addendum | `kc.hot` None (L3409, L3439) | None | none | `--hot-child` refused (spec L20525) |
| carry-over, predecessor without a hot entry | no step 9 | None | today's cheap-wallet form if given | yes (today's run) |
| carry-over, `@h` ∉ `--replace` | `Kept` | Some(h) | replaced by "no `--hot-child` (seat @h …)" | `--hot-child` refused (AT84), `@h=` required (L5162) |
| carry-over, `@h` ∈ `--replace` | `NewChild` | None | `--hot-child X:len` + history | yes (AT80) |
| room, `@h` kept | `SameChild` | None | `--hot-child P:len` | yes (AT81) |
| room, `@h` dropped | `Dropped` | None (kind Room) | cheap-wallet form if given | yes |

**Advice lens on the new item** (HN, `Kept`, Alice's note, followed literally):
- The note asks for:
  - `--supersedes` with card <HN>;
  - `--replace @1`;
  - the letter of seat @1 (`--word1 @1=` …);
  - the roles;
  - the cold keys `@0` and `@1` (keys clause);
  - `@2=` the hot device's record (the new item);
  - no `--hot-child`;
  - the tip and the sibling item.
- That is the (b) remedy command, so the re-mint gives the same card. Its digest check passes.
- No wrong card, no wrong seat binding, no unrunnable command.

**I-2 fold (hunk 1): correct.** It cites FOLLOWUPS `mr-fold-j1-nofp-note-later-card` (FOLLOWUPS:3506, `open`, `v0.1-blocker`), and the §3.3 row is at L608. The brief settles the note itself.

## (b) Run what you print (whole slice)

**Create-input table.** These fold-new printed commands use flags that exist in clap today or that a plan step adds before K:
- the new item: `--keys`, `--hot-child`;
- the (b) remedy command: `--supersedes` (A), `--replace` (S), `--word1`, `--keys`, `--role`.

The slice's other printed commands are unchanged since r2, whose create-input table passed. Those are AT53 (both forms), the addendum check line, AT5, `mr procedure [name]`, P.2's generator lines, P.6/P.7 and the step 9/10 gate blocks.

**Run:**
- **Step 9's row-home script,** on a synthetic nextest log: it parses 194 homed rows over homes A, C, H, K, P, S, V, W, X. With an `fj1_kits` row failing at S=K it prints `step-FAIL`, as written.
- **P.6's nextest filter prefixes** match the binary's module names (all.rs lists `m13a_fold_r5`, `gs_items`, `pe_items`, `m11_golden`, `m12_golden` as top-level modules).
- **P.2's spec input:** the r2-fold spec hunks (L20562, L20622, L20923) do not touch the three §5d page bullets (L21741, L21773, L21783), so r2's P.2 run (`pages exit 0`, `root_procedures.in unchanged`) stands. K and P edit application and build are the pre-r3 gate's (PASS).

**Rows that only pin text:**
- the new kept-hot-seat leg (M-1);
- `fj1_kit_room_line_at53_at54`'s Q4 legs;
- `fj1_kit_cosigner_at5`;
- `fj1_kit_upgrade_room_lines`;
- the `fj1_proc_*` page and list rows;
- `fj1_room_help_text`;
- `fj1_create_slot_table_line`.

Rows that run printed commands: `fj1_kit_at53_runs`, `_addendum_check_line_names_parent`, `_at53_record_where_sheet_gives_no_value`, `_helper_at53_runs`, `_at53_sheet_values_confirm_without_fingerprints`.

## Critical

None.

## Important

None.

## Minor

- M-1 [r2-fold] L7000: the kept-hot-seat leg pins only the item's text. It does not re-mint as the note says and compare the strings. Today it is covered only because the (b) command step H runs is the same input set, so it fails closed. Fix wording if wanted: add "re-run `o.args` as the note lists them: strings equal `o.strings`".
- M-2 [r2-fold] L7000 vs L6970 and TRACE: the leg checks a plan-Q4 rule that TRACE's row text (E111) does not carry. One rule = one row is weakened: a later TRACE edit could drop it unseen.

## Nit

- N-1 [r2-fold] L7000: `o` is never bound. Say "`o = fj1_common::create(&args)` (exit 0 asserted)", so that no one copies step H's `create_output` `Output`, whose `.stdout` is `Vec<u8>`.
- N-2 [r2-fold] L6962/L6964: on `Kept` the keys clause still says "the hot seat's comes from the hot child" beside the new item's `--keys @h=`. The two are compatible (the record is the hot child's), but the wording is loose.
- N-3 [pre-r2] L6930: K.5's lead list of refused inputs does not name `--hot-child` on a kept-hot-seat carry-over, which item 3 now handles.

## Outside the slice

No Critical.

0 C / 0 I / 2 M / 3 N
