r1 s3: 0C/1I/0M/1N

# Whole-diff review r1, slice s3: destroyed items and the successor

Reviewer: Opus, effort medium, independent. Scope: GREEN G (523c53c3:
`gone.rs`, `lost.rs` `path_key_words`, `lost_text.rs` step G) and GREEN S
(b7dcf36d: `succ.rs`, `chain_text.rs` AT47 parts, `lost_text.rs` step S),
and their rows (`fj3_at47.rs`, the G legs in `fj3_los.rs`). Read in full:
both diffs, spec §5f *Carriers*, *Paths*, triage items 5, 9 and 12, *AT47*,
§5d *The successor command*. Probes and mutations ran in a detached worktree
`/scratch/code/shibboleth/review-j3-s3` at 93c3003e. It has been removed, and
the build worktree is untouched apart from this file.

## Important

### I-1 [build] Nothing pins the older-epoch line after an AT43 line for a member above e_s, which is the common case where the tip is below every lock

`crates/mr-cli/src/lost_or_stolen/gone.rs` `could_change`, L373:
`if x.e_s < x.last { ranges.push((x.e_s + 1, x.last, x.last)); }`.
This branch handles the upper range (e > e_s). When the tip is below a
shape's first absolute lock, e_s = 0, the lower range is empty, and only this
branch can print the spec's line: "a deposit at another epoch may open
sooner or later: …" (§5f *Paths*: "after the first AT43 or AT48 line that a
valid member (e, s), e ≠ e_s, could change, print once").

How I measured it: I applied the mutation `if false && x.e_s < x.last {` and
ran every `fj1_|fj2_|fj3_` row (439 tests). All 439 passed. The OD rows
(`fj3_od_at43_reads_e_s`, `fj3_od_at43_compromised_older_epoch`,
`fj3_om_at43_not_compromised_older_epoch`) use tip H = 1,000,000. At that
tip, OD's epoch 0 lock (999,000) is already reached, so e_s = 1 and the
lower range fires the line.

Reproduction: OD, `--destroyed ms1@0 --destroyed signer@0 --held @1
--network testnet --height 990000 --time 1900000000`.
- Unmutated build: "shape 0: frozen until height 999,000, then spendable by
  C (its C path)" is followed by the older-epoch line and "E and S". This is
  correct.
- Mutated build: the older-epoch line and "E and S" are both missing, and
  every row still passes.

The code is right today. The gap is a test that cannot fail for the most
common tip, where a fresh card has no lock reached yet. A regression there
would drop the only line telling the holder that deposits at later epochs
stay frozen past 999,000.

Fix: add a leg to `fj3_od_at43_reads_e_s`, or a new row
`fj3_od_at43_older_epoch_above_e_s`. It runs the reproduction above through
`los_raw` with `--height 990000` and asserts these lines in this order: the
frozen line at 999,000, then the older-epoch line (exact text as in the row's
`older_line`), then "E and S: ". It also asserts that the older-epoch line
appears once. Then confirm that the mutation above fails it.

## Nit

- N-1 [build] I applied `succ.rs` `letters_named` with `out.insert(c.child_letter)`
  removed: no row fails. On every fixture the child letter is also the hot
  seat's `seat_letters` entry, so this mutation is probably equivalent. No
  fix is needed unless a card can list a child in its bundle that is not its
  hot seat's.

## Checks

**Create-input table.** Every command my slice prints, checked against
`target/debug/mr create --help` and `lost-or-stolen --help`. All flags
exist.
- AT47 command: `--supersedes --card --no-other-addenda --network
  --root-letters --replace --keys --word1 --hot-child --retire-child
  --first-hot-child`. Run by these rows: `fj3_at47_runs_carry_over`,
  `_hk_runs`, `_hk_runs_retire_child`, `_hs_runs`, `_hn_runs`,
  `_root_line_runs`, `_room_successor`, `_sibling_letter` (`--sibling`
  in "…"), `fj3_recipe_hot_command`.
- Root line: `--root - --root-first-card --seat-map`. Run by
  `fj3_at47_root_line_runs` and `_root_line_hot_parent`.
- Counted-as-gone re-runs: `--held @i` added, or in place of `none`, and
  `--root-letters`. Run by `fj3_destroyed_rerun_adding_held`,
  `fj3_carriers_held_signer` and `fj3_destroyed_root_letters_rerun`.
- `mr procedure` pages: `restoring-from-the-root-plate`,
  `a-new-set-when-letters-run-out` and `the-root-plate-is-stolen` each exit
  0.

**Case table.** I ran 16 probes on N, HN, HS, RN and OD. Each output matches
§5f:
- (a) The <R> triggers: a gone seat, a gone parent with and without
  `--destroyed hot`, `@<h>` held, `hot` plain together with a destroyed
  parent, and `root` plain with a root-made hot parent. The fate is H-S, H-N
  or H-K as the spec says.
- (b) A seatless parent with both carriers destroyed and the hot device
  intact. The output is "no seat is left …" then AT47 H-N. AT50 prints no
  hot line, which matches item 12's "no carrier left: no line".
- (c) AT50 forms: root-made held, root-made not held, and a signer gone with
  each <source>.
- (d) AT46's destroyed form, with its list and its gone clause.
- (e) The A skip and the root line's <map> `C,D,hot` with the hot-parent
  tail.
- (f) `--root-letters E` for HS's seatless parent is refused by AT87, which
  is correct (T11m). So the parent-fate case "seatless and root-made" cannot
  occur.

**Advice lens.** I followed AT44 (`hot` same child, or the successor's new
child), the counted-as-gone re-runs, AT50, line 2a, H-K/H-S/H-N and the root
line in every case above. None gives a wrong card, a wrong seat binding or an
unrunnable command.

**False-PASS hunt.** Each mutation's result:
- Killed:
  - D (AT44 `replaced` → `live_compromised`): killed by
    `fj3_destroyed_lines_order`.
  - E (H-N without `no_carrier_left`): killed by `fj3_at47_fate_triggers`.
  - B (`need` without the hot child): killed by
    `fj3_at47_letters_short_hot_child`.
  - C (`could_change` always false): killed by 3 OD/OM rows.
  - A (condition (iii) counting A): killed by
    `fj3_at47_root_line_conditions`.
  - H (the `--root-letters` clause unconditional): killed by 2 rows.
  - I (copies not deduplicated in <chain flags>): killed by
    `fj3_at47_chain_flags`.
- Survived:
  - G: this is I-1.
  - J: this is N-1.

**Seed theft.** AT44's `hot` line offers the same child only when `@<h>` is
not in <R>, that is, when the parent is not compromised and has a carrier.
For plain `hot`, H-K retires the stolen child and its synced siblings. For a
compromised or gone parent, H-S or H-N never reuses <P>. AT44 tells the
holder to re-run without `--destroyed` if anyone could have reached the item.

**External facts.** There are none beyond §5d's flags. `--hot-child <P>:24`
is the BIP-85 word length that `create` already accepts. The runs exit 0.

Design concern (ungraded, spec-level): AT43's "surviving seats" are the seats
not gone, so they include compromised seats. With `hot` plain and the hot
parent's plates and signer destroyed (HN), AT43 prints "shape 1: still
spendable now by J (its J path)" and "sweep shape 1 now by its J path", where
J is the stolen hot child that no one but the thief can now derive. AT38 and
AT48 then correct this. A spec fold could leave `T_c` out of the surviving
seats for AT43's sweep line.
