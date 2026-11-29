addendum-r1: 0C/2I/2M/2N

# J1 build addendum, review r1 (independent, adversarial)

Head `cbf8832e` (base `95ff47c6`). Scope: `git diff 95ff47c6..cbf8832e -- design/ ':!design/agent-reports'` and the record. Probed with the installed `mr` (0f651aa4, an ancestor of `53113fef` whose `common.rs` and `kits.rs` are identical to the base): the probe only checks today's `RoleGrammar` path from `build_kits` through the CLI. No worktree was made; scratch files were kept in the session scratchpad.

## Important

**I-1 [stop-fold] The STOP 2 leg's expected stderr line cannot match: the CLI never prints a `RoleGrammar` token.**
- Where: PLAN `design/PLAN_build_fold-j1.md:4608` (row `fj1_add_hot_and_bundle_flags_usage`, the `hot` leg), TRACE `design/TRACE_mr_v0_1.md:6274` (same row, STOP 2 leg), record `design/PLAN_build_fold-j1-addendum.md:150-153`.
- Failure: change (4) returns `Error::RoleGrammar` from `check_roles`, and `create.rs:3504` (`build_kits(&kc, &roles)?`) converts it through `impl From<Error> for Failure` → `common::public_text`, whose arm at `common.rs:95-97` prints `` "`--role`: {why}; write `--role NAME=ROLE[:LETTERS]`" ``. That arm drops `token`. Probe: today's run `mr create "wsh(pk(@0))" --preset none … --role alice=creator:A,hot` (no `--hot-child`) prints ``mr: `--role`: `hot` names no hot child: this run has no `--hot-child`; write `--role NAME=ROLE[:LETTERS]` ``, exit 1. So the leg's pinned line, ``mr: `--role eve=cosigner:G,hot`: `hot` names no hot child on an addendum, …``, is never printed. As written the RED row cannot go GREEN unless the implementer changes `public_text`, which the plan does not authorise. The author's probe ran at the codec level (`Error`'s `Display`, which does carry the token, as `m10a_kits.rs:383` shows), not through the CLI. Second effect: with no role named, the line's "leave `hot` out of this role" has no referent. On HNE's roles (`erin=cosigner:D,hot`, `eve=cosigner:hot`) the holder cannot tell which role is meant. It fails closed, one role per run.
- Fix (the owner picks (a) or (b); both keep "leave `hot` out of this role"):
  (a) Keep change (4). Replace the expected line in the PLAN cell, the TRACE row and the record with: "mr: `--role`: `hot` names no hot child on an addendum, which cannot change the hot seat: leave `hot` out of this role; write `--role NAME=ROLE[:LETTERS]`" (as `public_text` prints every `RoleGrammar`, `common.rs:95-97`).
  (b) Name the role in `why`: `let why = format!("role {} lists `hot`, which names no hot child on an addendum, which cannot change the hot seat: leave `hot` out of this role", r.name);`. The line then reads "mr: `--role`: role eve lists `hot`, which names no hot child on an addendum, which cannot change the hot seat: leave `hot` out of this role; write `--role NAME=ROLE[:LETTERS]`". Pin that line in the PLAN cell, the TRACE row and the record.

**I-2 [addendum + stop-fold] The U7 and STOP 2 remedies are unrunnable when the named item is all the role lists.**
- Where: PLAN `:3458-3475` (change (4)), `:4306` (edit A19 text), `:4608`; TRACE `:6274`; record `:95-98`, `:148-153`.
- Failure (advice lens, followed literally): HNE's roles hold `eve=cosigner:hot`, and every fixture addendum copies its parent's roles (A_ROLES ⊇ N_ROLES, AH ⊇ HN_ROLES). AH's command with `--role eve=cosigner:hot` gets STOP 2's "leave `hot` out of this role". As written, that gives `--role eve=cosigner`, which `parse_role` refuses: "mr: role eve=cosigner lists no seed: its letters are mandatory (`eve=cosigner:LETTERS`)", exit 1. That remedy then asks for a letter eve does not hold. Writing one (for example the parent B) binds eve to seed B on the addendum's kit sheets: a wrong seat binding. The right outcome is to drop the role. U7 has the same gap: `eve=cosigner:J` gives "leave J out of this role", then the same refusal. Likelihood test: the run fails closed, but a hot-seated base card plus a hot-only role is HNE's modelled holder, not two unusual choices, so the grade stays Important. This adds a missing case to the STOP 2 and U7 rulings; it does not re-argue them, and the wording needs the owner's word.
- Fix: end both texts with ", or the role out when it is all the role lists". Change (4)'s `why`: "… cannot change the hot seat: leave `hot` out of this role, or the role out when `hot` is all it lists" (with I-1 (b), the role-named form plus the same clause). Edit A19: "…, so leave {letter} out of this role, or the role out when {letter} is all it lists". Change A20 only if the m9 guard needs it. Add a leg to the row and TRACE: AH's command with `--role eve=cosigner:hot` added gives exit 1 and that line; run as printed (the command without eve's role, `fj1_common::ah`'s vector) gives exit 0 and AH's strings.

## Checked, no finding
- Create-input table: `--horizon` has no clap conflict with `--supersedes` or `--shapes` (`create.rs` `shapes` `conflicts_with_all`: template, template_preset, slots, preset, epochs, delta_*, anchor_*, own_wallet), so the room remedies `--horizon 20 --room 16 --shapes <file>` parse. The three-flag vector `--slots f --delta-blocks 52560 --horizon 20` has no mutual clap conflict, and step 7b names `--slots` first by clap index.
- Refusal order (S-2 item 4: a no-convention, b flags, e `NO_REPLACE`): flags given without `--replace` hit `carry_over_flag` before `NO_REPLACE`, so `NO_REPLACE`'s room form never meets a `--shapes` clash. The STOP 1 leg's exit 1 (a before b) holds for any completion of the row's "…".
- `--horizon 20` on a room successor: S-3 item 8's `&& chain.is_none()` guard takes it on N's no-axis shapes. On U's shape (template `after()`, one slot), `set_end`, `anchor_range` and `min_delta` do not refuse at horizon 20.
- U1: the room remedy vector equals `r_args(&n)`'s inputs. U5: the order matches the `fills` indexing. U6: `verify.rs:625` prints "set id: ", `:705` prints "seat @1 (keyed by the card): sc:…", and UK is fully keyed (TRACE `fj1_later_card_pubkeys`). U7: X0 = B's 24/0, so "child 24/0 of seed B" is right, `Seed::letter()` is `u8`, `quiet_chars` leaves the line unchanged, and change (1) fires before every other role test. U8: consistent with step 3 item 0's `dup_of`. The texts of SPEC §5d, R41 and TRACE agree word for word. No stale copy of an old text remains.

## Minor
- M-1 [addendum] `no_path_convention`'s "keys at the new round's paths" means round 0 on U (no rounds), beside "every seat at a new round". A holder who reads it as round 1 gets AT76, which names `m/270028'/1'/0'`. Fails closed. Conditions: a no-convention card, and reading "new" as 1.
- M-2 [addendum] `carry_over_flag`'s "a room successor takes `--horizon`" also reaches `--horizon 10`, `--horizon 32` and below 11, which the room run refuses with today's horizon texts. Fails closed. Conditions: a carry-over with flags, and an out-of-range horizon.
- Re-graded deferred minors in touched text: s4-6 M-3 stays Minor (the new horizon leg asserts horizon 20; the R4 leg still asserts nothing). s7-8 M-3 stays Minor. s7-8 N-3 and edits-r N-2 stay Nits. None became C or I.

## Nit
- N-1 [stop-fold] PLAN `:3409`: A-4 item 6's lead "today's refusals … in exactly three tests" now sits over "four changes", two of which print new texts.
- N-2 [addendum] FOLLOWUPS closes `mr-fold-j1-plan-r3-build-stop-and-ask` before any GREEN commit. The plan rows now carry the items, but the entry no longer tracks the build.

Origin: I-1 is from 1881b84d (stop-fold, Opus high). I-2's STOP 2 half is from 1881b84d and its U7 half from dc2535c5 (addendum, Opus high).

0 C / 2 I / 2 M / 2 N
