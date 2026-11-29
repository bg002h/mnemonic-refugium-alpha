r1 s1: 0C/0I/3M/1N

# Whole-diff review, fold J slice J3 build, r1, slice s1 (card seats and the codec)

Reviewer: independent, Opus, effort medium. Scope: RED's codec parts
(9f1fdba0: `lost.rs`, `lost_text.rs`, `paths.rs`, `card.rs`), GREEN M
(7133e5ce), GREEN L (19b15759), and their rows (`fj3_member.rs`,
`fj3_lost.rs`, and the `fj3_los.rs`/`fj3_at47.rs` rows that read
`lost.rs`: `fj3_compute_*`, `fj3_carriers_*`, `fj3_addendum_alone_gone_seat`).
Head 93c3003e (code ca507a41). Nothing edited in either build worktree but
this file. Mutations ran in a detached worktree
`/scratch/code/shibboleth/review-j3-s1` (removed afterwards).

## Verdict

The slice implements the spec faithfully. No run in this slice prints a
wrong card, a wrong seat number or seat binding, a wrong address or an
unrunnable command, and master behaviour on a base card's shape 0 is kept
(identity map). The open points are three Minor test gaps on correct code,
plus one Nit.

## 1. Create-input table

s1 adds no printed command. The one command shape s1's mapping passes
through is `handout::current_command` (`mr current <strings> [--shape k]
--network N --height H --time T --lead L --slot r [--min-lead d]
[--accept-tip]`), in `migrating_lines`, which `address` and `current` now
send through `CardShape::in_card_seats`. `in_card_seats` rewrites only
`@<digits>`. Card strings are bech32 (they have no `@`), and the command
has no `@`, so the command comes out byte-identical. Its flags are as on
master and unchanged by J3. The other mapped texts (guard refusals,
warnings, `drops:`, `script:`, deadline, far-lock, unlocked-here and cost
lines) are prose. The `tr()` single-key note's "`mr member --as policy`" /
"this run with `--as policy`" is unchanged, and its `@x` is now the card
seat, which is what "seat @x of the card" says.

## 2. Case tables

**M: compare in card seats, evaluate in own seats, print card seats**
(Build impact (13), (14)). I checked each changed reader against plan step
2's rule:

| Reader | Compared in | Evaluator called in | Printed |
|---|---|---|---|
| `single_key_lines_of` | `only` vs `x = to_card(j)` | `slow/fast.value({j})` | `@x` |
| `path_verdict` Sets | card `q` vs card `signers` | n/a | card |
| `path_verdict` tree | n/a | `min_signers_within(s, local, set_to_local(signers))` | card `p` |
| `spend_path_lines`, `spend_recipe` | card `p`, `q` | `local` | card |
| `heir_shape(_hot)` | `key_sets_to_card` vs card `seeds`, card `hot_own` | n/a | n/a |
| `export::member_unlocks` | n/a | n/a | `key_sets_to_card` |
| finished-line printers (member, address, current, decode, create shape 0) | n/a | own | `in_card_seats` once |

No double mapping: none of the mapped producers (`handout::checks`/`take`,
`migrating_lines`, `path_opens_lines`, `unlocked_here_lines`,
`describe::member_lines`/`slot_lines`/`deadline_lines`) puts a card seat
into a line. The seated `"@{…}"` formatters in `describe.rs` (:363, :416,
:424) and `guard.rs` (:2964, :3164-3198, :3997) are not on any mapped path.
`member`'s deadline de-dupe keys on "height N"/"time N", so it has no seat
and is not hurt by mapping only `said`. `min_signers_within` reads leaves,
locks and `key_path`, never `keys` (`paths.rs` :1287, :1313), so handing it
a card-mapped `Path` (lost.rs `signs_by_tree`) is sound. Measured on RVR
(off keep, shape 1, (1,1), consented): "drops: @0, @2", "member @0 = card
@1" (unchanged), the warnings "the @1 path opens before the @0, @2 path",
and "the @0, @2 path does not open --min-lead before the @1 path". All of
these are card seats, which matches the `seats()` [0, 2, 1] mapping.

**L: §5f *What it computes*.** I checked each item against the spec text
(L23018-23447):

| Input | Spec | Code |
|---|---|---|
| plain `@i`/`ms1@i`/`signer@i`/`@L` | `T_c` += seats the seed fills on c, + c's hot seat if it is the hot parent | `seed_key(pos,r).fills(c, hot[c])` |
| plain `hot` | c's hot seat iff same parent/len/index; never the parent | `same_child` gate; parent untouched |
| plain `root` | root-made seats of c, hot seat when its parent is root-made | `root_made[c]` (cold by letter, hot by parent letter) |
| privacy items | nothing | nothing |
| plates | root-made: root + ms1 only if `ms1@` names it; else ms1 | `root_plate`, `ms1_plate` |
| no carrier left | no plate left ∧ `--destroyed signer@` ∧ not held (other than hot seat) | as spec |
| hot seat gone | parent has no carrier ∧ `--destroyed hot` ∧ `@h` not among the runner's seats on c | plus `same_child` (plan L decision; killed by `fj3_hot_gone_three_conditions`) |
| runner on c | held seed's fills on c; c's hot seat when `@h` is held and same child, or when a held seed is c's hot parent | as spec |
| e_s | lowest valid e with all abs locks unreached, else E_s; equal means reached | bisection, `>` tip; monotone by §5 |
| opening tie | wait, no-relative first, slot, path order | `Opening::order` |
| sweep order | wait; at 0, now before now-to-old; card; shape; none last | as spec |
| live chain alone (addendum without base) | new seats only | `retain(new_seats)` |
| AT43 list | `live_gone` ∪ `@h` when the parent has no carrier | as spec |

Refusal order does not apply here: `analyse` never refuses (step V
refuses before calling it).

## 3. Advice lens

s1 adds no new advice text. The texts it changes are the existing advice
lines with remapped seats. I followed those through:
- the migrating lines ("…to a card on which none of @0, @2 fills a seat"),
- the reorder/lock-up refusals,
- the heir test's DESTINATION line (an RV seed C run now gets "an address
  of a wallet of your own, never this card's" and the heir line; a seed F
  run gets `mr address`'s destination),
- the recipe's "skip it, or add the keys it needs".

Each one now names the seats the card's holders actually sit in. On
master, the same texts named the shape's own seats, which was the defect
Build impact (13)/(14) fixed. None of them can now give a wrong seat or an
unrunnable command.

## 4. False-PASS hunt (mutations, own worktree)

Killed (each by the rows named):
- e_s := E_s always: 8 rows. e_s := 0: 6 rows.
- `openings` without `key_sets_to_card`: `fj3_compute_renumbered_shape`,
  `fj3_addendum_alone_gone_seat`.
- sweep tie key dropped: `fj3_verdict_sweep_order_now_first`.
- `hot_of` without `own_base_of`: `fj3_retired_hot_warning`.
- gone hot without `same_child`: `fj3_hot_gone_three_conditions`.
- seed `held` counting the hot seat: `fj3_held_hot_seat_not_parent`.
- AT43 hot add removed: 2 rows.
- `fewest_with` not keeping only the minimum: `fj3_at48_no_path`.
- runner without `same_child`: `fj3_held_hot_seat`.
- `hot_parent_compromised` without the root arm: `fj3_verdict_at40_forms`.
- plain `hot` without `same_child`: 2 rows.
- `heir_shape` unmapped, `single_key_lines_of` reading `{x}`, the recipe's
  quorum left own, `current` warnings unmapped: the M rows.

Survived against the WHOLE suite (4202 passed, each run once):
`F_time_ceil`, `F_rel_days`, `F_tree_local`, `F_pv_tree`,
`F_member_lines`, `F_addr_lines`, `F_create_fail`. See M-1 to M-3.
`alone_retain` survived the fj filter. It is unreachable: step 7 lets an
addendum given alone name only its new seats (plus privacy items and
`hot`/`root`, both refused), and new seats carry fresh letters, so `T_c`
and gone are already within them. That is the Nit.

## 5. External protocol facts

None in the slice's code: `lost.rs` and the M edits cite no BIP-32/388,
miniscript, codex32 or Core RPC fact. The relative-time rounding (512 s
units, ⌊v·512/86400⌋) matches BIP-68's 512-second granularity and the
spec.

## 6. Seed theft

I checked every route by which `T_c` could under-count a stolen seed:
- the hot child of the stolen hot parent on every card (via `fills`'
  hot-entry arm),
- a seatless hot parent (letter item),
- `root` with root-made hot parent,
- `ms1@`/`signer@` plain,
- a seed's seats on a retired or other card (letter + fingerprint).

Each one reaches `T_c`. The only exclusions are the spec's own: another hot
child under plain `hot`, and a seat whose fingerprint differs on that card.
A held seed keeps a carrier only through `--held`, which the spec makes
the runner's statement. So nothing in the codec leaves the holder worse
off than saying nothing.

## Findings

**M-1 [build] (test gap, code correct): the time-lock wait's rounding up and
the relative-time days' rounding down are pinned by no row.**
`lost.rs` `form_of`: `((l.value - tip.time).max(0) + 599) / 600` →
`(…)/600`, and `l.value * 512 / 86_400` → rounding up. Both survive the
whole suite. With the floor, a time lock 1-599 s ahead of `--time` would
read wait 0 and form `Now`, printing "now" for a locked path. Fix: in a
codec row (`fj3_lost.rs`), call `openings` on a time-locked fixture with
`--time` = lock − 300 (expect `Absolute(Time)`, wait 1), and use a relative
time lock of v = 168 (expect days 0) and 169 (expect 1).

**M-2 [build] (test gap, code correct): the past-`MAX_KEY_SETS` branch is
pinned nowhere in the slice.** `handout::path_verdict`'s tree arm
(`map.set_to_local(signers)`) and `lost::signs_by_tree`
(`map.set_to_local(set)`) can both be reverted to pass card seats as local
seats, and both survive the whole suite. It is reachable only with a path
whose quorum is past the cap on a shape whose map is not the identity.
That takes two unusual conditions (a ≥ cap-sized threshold path, on shape
k ≥ 1 or an addendum's shape 0), and the code is right. Fix: one row on a
renumbered shape with a `thresh`/`multi` past `MAX_KEY_SETS`, run once via
`member --for-spend` and once via `lost::openings`.

**M-3 [build] (test gap, code correct): three M-2 mapping sites are
unpinned.** These are `member`'s `checks.lines` map, `address`'s
`checks.lines` map, and `create`'s shape-0 `policy::guards` failure-message
map (`in_card_seats(&f.message, &shape0_seats)`). Each one reverted
survives the whole suite. On the RVR fixtures the pass lines carry no
seat (the consented texts go to warnings, which are pinned), so no wrong
line is reached today. Fix: add a pinned leg each, or leave them to the
audit table's coverage note.

**N-1 [build]:** `analyse`'s `if alone { …retain(new_seats) }` cannot change
any output after step 7 (mutation survives). Either keep it as a guard and
say so in its `///`, or drop it.

Design concern (ungraded): none.
