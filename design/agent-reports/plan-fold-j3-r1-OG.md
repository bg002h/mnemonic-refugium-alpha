r1-OG: 0C/1I/3M/2N

# J3 plan review r1, slice OG (Steps 5-6, §8.5-§8.6)

## Progress
- Done. Steps 5-6 (5606-8266) and §8.5-§8.6 (17207-19081) read against spec §5f items 4-12, *Carriers*, *Paths*, *The live chain's seats*; L's API (`Analysis`, `CardAnalysis`, `SeedAnalysis`, `SeedKey::fills`, `seed_key`, `hot_of`) read for the fields O and G use.
- Built the plan's code to step G in `/scratch/code/shibboleth/scratch-j3-r1-OG` (steps D, R, E, M, L, V, O, G applied by `plan-edits.py`, each `applied N edit(s)`; `cargo build --locked --all-targets` 0); this slice's 68 rows by name: `64 passed, 4 failed` (the four are homed S: `fj3_destroyed_at43`, `fj3_destroyed_root_signer_gone`, `fj3_compute_renumbered_shape`, `fj3_held_binds_by_seed`). One scratch probe test (I-1). Worktree removed.
- Row homes: all 30 §8.5 rows and 29 §8.6 rows are in §4.3's table with the homes the steps give (O: 29 O + `fj3_out_at49_at50_at51` G; G: 26 G + 3 S).

## Findings

### I-1 [author] AT50 drops a seed's line when the hot seat's number is below its parent's seat (G3 `at50` vs decision G-D7)

- **Where:** `design/PLAN_build_fold-j3.md:7696-7699` (G3 `at50`: `.filter(|s| s.fills.first().and_then(|f| f.first()) == Some(&i))`) against decision G-D7 (`:8042-8047`: "one that fills a seat prints at that seat, and the hot seat then prints no seed line"). Spec §5f item 12: "Each seed's line prints once, at the lowest seat it fills".
- **Failure:** `SeedKey::fills` includes the hot seat for the hot parent, so the lowest seat of a hot parent that also fills a cold seat is the hot seat whenever the hot seat has the lower number (a seat map such as `hot,D,B`; `create` takes it). When the hot seat is then skipped by `at50`'s second test (in `T_0` because `hot` is named plain, or gone), the parent's line prints at no seat. Measured on the plan's code at step G (worktree `scratch-j3-r1-OG`, steps D..G applied): a card made with `--seat-map hot,D,B --hot @0 --hot-child B:24 --first-hot-child B` and one shape `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))`; run `hot --destroyed ms1@2 --held @1`: exit 0, AT46 says "seats @2 left only on signers", but no line "B now exists only on its holder's signer: tell them to engrave a plate now" prints (the same card with `--destroyed ms1@2 --held @1` prints it, at the hot seat's place). The holder is never told to engrave B's plate; B lives on one signer. No refusal, so the likelihood test does not apply (a missing line the spec requires).
- **Fix (G3, `at50`):** replace the filter with the lowest seat other than the hot seat, the hot seat only for a parent that fills no other seat:
  ```rust
  .filter(|s| {
      let f = s.fills.first();
      f.and_then(|f| f.iter().copied().find(|j| Some(*j) != hot))
          .or_else(|| f.and_then(|f| f.first().copied()))
          == Some(i)
  })
  ```
  and add a leg to `fj3_at50_forms_order` (or a new row) with that fixture: `hot --destroyed ms1@2 --held @1` has the B line once, right after "seat @1 (letter D): assumed safe, since you did not name it"; the mutation (the plan's current filter) fails it.

## Minor and Nit

- M-1 [author] O-D1 / G-D2 ("a card given twice included" in `run.cards.len() > 1`) is pinned by no row: every several-card row gives two different cards, so a mutation counting distinct digests survives. Harmless either way (only the <shape> form).
- M-2 [author] O-D12 says the shared forms are O's and "the lead merges a later section's copy", but G1 still appends its own `gone_shape`, `gone_item_words`, `at43_until_height`/`_time`, `at43_after_blocks`/`_days` (copies of O's `shape_name`, `item_words`, `abs_text`, `rel_text`), and G3 has its own `shape_name`. Same texts today; two places to keep equal. Prose and block disagree.
- M-3 [author] The privacy form's `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen` is pinned as text only by O's rows (`fj3_out_privacy_only`, `fj3_out_privacy_forms`); step P's `fj3_proc_page_copy` runs the page by its name in `P_J3_PAGES`, not taken from the printed line. The names are equal today; no row ties them.
- N-1 [author] O-D6's AT41 empty-<list> form puts privacy items' words in "no seat of the live chain uses <what>" on a mixed run (e.g. "… uses the ms1 plate of F and a card copy …"). Decided; the wording review's.
- N-2 [author] FOLLOWUPS:4106 "(HS, `--destroyed ms1@E --destroyed signer@E`, with or without `--destroyed hot` and `--held @2`)": with `--destroyed hot` and without `--held @2` the hot seat is gone and AT43 prints (row `fj3_hot_counted_as_gone_line`); "with or without" reads the pair only.

## Create-input table (every command or flag this slice prints)

| Printed | Where | Run by | Result |
|---|---|---|---|
| `--destroyed root` (AT42 `root`) | O1 `AT42_ROOT` | `fj3_out_at42_root_rerun` | appended: exit 2, both-forms refusal naming the fix; in place of `root`: exit 0 |
| `mr procedure restoring-from-the-root-plate` (AT42 `signer@`) | O1 `at42_signer` | `fj3_out_at42_item_kinds` | exit 0, page prints |
| `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen` (privacy) | O1 `privacy` | text only (M-3); page by name in P | — |
| `--held @<i>` in place of `--held none` | G1 `gone_rerun` | `fj3_carriers_held_signer` | exit 0, no seat gone; appended instead: exit 2 "`--held none` names no seat …" |
| adding `--held @<i>` | G1 `gone_rerun` | `fj3_destroyed_rerun_adding_held` | exit 0, a second `--held` merged |
| hot form, `--held @<h>` | G1 `hot_counted_as_gone` | `fj3_hot_counted_as_gone_line` | exit 0, hot seat not gone |
| adding `--root-letters` (with the kit notes' letters) | G1 `gone_why_root_letters` | `fj3_destroyed_root_letters_rerun` | exit 0, D not gone |
| run again without `--destroyed` (AT44) | G1 `at44` | `fj3_destroyed_remedies_run` | exit 0, items read plain (one item; several items not run) |
| `mr procedure restoring-from-the-root-plate` (AT50 <source>) | G1 `AT50_SOURCE_ROOT` | `fj3_destroyed_remedies_run` | exit 0 |

`--held` is clap `num_args(1..)`, repeats merged (spec §5f *Invocation*), so "adding" a second `--held` is valid; `--held @<h>` is accepted (spec *`--held`*). The older-epoch line's command is step H's.

## Case tables (condensed; each cell decided by the quoted spec line or a plan decision)

- Verdict (item 4): no plain item → nothing (O2 guard); a wait-0 opening → AT38, then `at38_also` per further wait-0 shape, then `at38_opens` per wait>0 shape, sweep order; openings, none wait 0 → `at39_until` (first in sweep order); no opening → `at39`; privacy only → `at39` (O-D6). <spend> `spend_old` iff `Form::Relative` (wait 0 ⇔ `Now`/`Relative`).
- AT40: live base hot seat in `live_compromised` with parent compromised → live parent; else plain `hot` → positional's parent; both → one line (O-D3); neither → none. Addendum alone: `hot` refused (step 7); no hot seat: AT79.
- AT41/AT42: all privacy → privacy form (seats `None` → no "Optionally"); `live_compromised` empty → empty-<list> form; else AT41; AT42 per item, `hot` two forms by carrier and compromised.
- AT45/AT46 plain: one AT45 per `live_compromised` seat ascending; AT46's two clauses each dropped when empty (O-D5; seats-without-ids cannot arise).
- AT43 block: no `--destroyed` → none; no gone seat on any card → `NO_SEAT_GONE` only (G-D1); else shape lines (Es), sweep lines for `Now`, successor line iff `at43_seats` non-empty, counted-as-gone per positional gone cold seat, hot line iff positional hot seat gone. <why>: root-made and no `ms1@` → root form, else ms1 form; clause iff no `--root-letters`; <rerun> by `--held none`.
- AT44 `hot`: live hot seat (else positional's) in <R> → successor form, else same-child (G-D8).
- AT50 per positional seat: not named → safe; gone or in `T_0` → none; else each seed whose print seat is `i` — **undecided by the block for a hot seat below its parent's seat (I-1)**; no carrier → none (Q6 A); no plate → held / root-made-unnamed / other; signer destroyed → <source>.

## Deferred minors in this slice's text (re-graded)

r1 M-5 (AT42 `root` re-run: fails closed, row runs both readings), M-14 (AT45 per-shape label vs §7a), N-5 and `mr-fold-j3-at46-as-counted` (AT46 destroyed wording), r2 N-1 (join, pinned), r2 M-1 (G-D1: "every shape spends as before", then AT47 replaces `@2`; nothing spends wrong), r2 M-5 (re-runs, all run), r1 M-10 (pinned), r4 M-2 (step H's flags): none is now C or I.

## External facts checked

`older(4194979)`: BIP-68 type flag 2^22 = 4,194,304, plus 675 units of 512 s = 4 days; `older(4255054)`: 60,750 units = 31,104,000 s = 360 days; `after(1950000000)` ≥ 500,000,000 is a time lock (BIP-65), UTC date 2031-10-17 (`date -u`); tip time 1,900,000,000 → 2030-03-17 (AT45's <date>).

## Outside this slice

None Critical.
