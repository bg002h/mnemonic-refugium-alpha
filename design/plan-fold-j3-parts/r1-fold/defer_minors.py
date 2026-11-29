#!/usr/bin/env python3
"""J3 plan review r1: file every Minor and Nit as deferred-minor (one entry per slice report).
Usage: python3 defer_minors.py <plan worktree>"""
import pathlib, sys
p = pathlib.Path(sys.argv[1]) / "design" / "FOLLOWUPS.md"
s = p.read_text()
anchor = "### `mr-fold-j1-plan-r3-build-stop-and-ask`"
assert s.count(anchor) == 1
WHY = "- **Why deferred:** owner ruling 2026-10-06 21:25 UTC (Minors and Nits are not fixed in the same PR; no re-review round for them); the report's Importants are folded by the J3 plan's r1 fold.\n"
TAIL = "- **Status:** `deferred-minor`\n- **Tier:** `v0.1-nice-to-have`\n\n"
E = []
def entry(slug, title, rep, commit, counts, items, owner):
    E.append(f"### `{slug}` — fold J J3 build plan review r1, slice {title}: the Minors and Nits, deferred\n\n"
             f"- **Surfaced:** 2026-10-18, the J3 build plan's review r1, slice {title} (`design/agent-reports/plan-fold-j3-r1-{rep}.md`, persisted in `{commit}`), {counts}; plan lines at `ad0b5ec8`.\n"
             "- **What:** by id (each report holds its full text and fix):\n" + "".join(f"  - {i}\n" for i in items)
             + WHY + f"- **Owning phase:** {owner}\n" + TAIL)
entry("mr-fold-j3-plan-r1-front-deferred-minors", "`front`", "front", "5beb0d62", "0C/1I/5M/5N", [
  "M-1: FOLLOWUPS `mr-fold-j3-cross-verb-local-seat-audit` stays `owed-to-build` after the build; step 11's B edits close only `mr-fold-j3-build`.",
  "M-2: that entry's **Disposition** still lists `member`'s `script:` line as kept (Q3 B maps it; the 46-reader tally is stale).",
  "M-3: §6 sends stop-and-ask notes to `status/` of the coordinator worktree; the directory is `…/refugium-coordinator/coordinator/status/` (repeats J2 plan §6).",
  "M-4: five §4.3 Kills cells name no mutation of their own rule (`fj3_flag_destroyed_one_value`, `fj3_addendum_needs_base`, `fj3_at47_hn_text`, `fj3_retired_hot_warning`, `fj3_at46_both_kinds_order`); §7 does not list them.",
  "M-5: step 1.5 runs `git commit -F target/gate/red-msg.txt` before the prose that says to write that file (fails closed).",
  "N-1: §5's shared expected quote line and its `sed` trim the step-0 form only; GREEN steps print the untrimmed 187/189 form, and the escape clause is mislabelled.",
  "N-2: §5 says \"the same eight commands\"; the block has nine command groups.",
  "N-3: `fj3_common`'s module doc says \"step 1, edit D2\"; it is D6.",
  "N-4: D10 says TRACE names no file for `fj3_member.rs` (this PR's TRACE **Files** sentence does); §4.3's `m10a_kits.rs` is in `crates/mr-codec/tests/`, not `crates/mr-cli/tests/`.",
  "N-5: FOLLOWUPS `mr-fold-j3-spec-asides`' step-S line and `…-spec-r3-deferred-minors`' step-K line contradict the answers above them (Q7 C+, Q9 B+); mark them superseded.",
], "the J3 plan r2 (it re-grades any item whose text the r1 fold touched); M-1, M-2 and N-5 to the J3 build's step 11 bookkeeping; M-3 to the J3 plan r2 (the r1 fold's `tail` I-1 rewrites the same §6 path).")
entry("mr-fold-j3-plan-r1-M-deferred-minors", "M (step 2)", "M", "c1922923", "0C/2I/2M/0N", [
  "M-1: text-mapped lines keep the shape's own key order while the comparing readers sort, so one path reads two ways across verbs (`create`/`decode` \"@3, @0\", `member` \"@0, @3\"); seats are right.",
  "M-2: FOLLOWUPS `mr-fold-j3-cross-verb-local-seat-audit` **Disposition** still says \"2 kept (`member`'s `script:` line …)\"; Q3 B maps it (same as `front` M-2).",
], "the J3 build (M-2 with its step 11 bookkeeping); M-1 to the J3 wording/spec pass.")
entry("mr-fold-j3-plan-r1-L-deferred-minors", "L (step 3)", "L", "bac1a446", "0C/2I/5M/2N", [
  "M-1: `shortfall` takes AT48's alternatives from one path; the Q8 erratum's \"such a path\" can be read across paths; the spec sentence should say \"on that path\" (no wrong output).",
  "M-2: `form_of`'s time-wait \"rounded up\" leg is unpinned (`/600` without `+599` survives every row).",
  "M-3: relative-time days \"rounded down\" is unpinned (both time rows use exact day multiples).",
  "M-4: `fj3_od_e_s_past_slot_end` cannot tell `e_s: 0` from `e_s: last` (needs a member with two absolute locks); say so in §7.",
  "M-5: Q1's §7 entry and L-Q1's consequence call `hot_of`'s choice unobservable; it is observable for a positional retired addendum (r1 L I-1, folded).",
  "N-1: `fj3_compute_openings_epoch0` claims every slot, but N's shapes have one slot; §7's known gaps do not list it.",
  "N-2: the `live_compromised`/`live_gone` new-seat retain, `SeedKey::fills`' fingerprint test and the hot seat's root-made rule survive every row; each unobservable on reachable inputs.",
], "the J3 plan r2 (M-5 re-graded there, since the r1 fold's L I-1 changes `hot_of`); the row gaps (M-2, M-3, M-4, N-1) to the J3 build as optional legs, else §7's known gaps; M-1 to the J3 wording/spec pass.")
entry("mr-fold-j3-plan-r1-V-deferred-minors", "V (step 4)", "V", "0df72f6d", "0C/0I/3M/1N", [
  "M-1: rows cannot fail for several inputs the code reads (`is_mr1` case, `retired_hot` index-only, `live_letter`'s live-addendum branch, first-vs-last bad `--held` value, lowest out-of-range `--held` seat, lowest AT87 letter, and five orders); the report gives five legs.",
  "M-2: on a retired card with a hot seat, a seat ITEM naming `@<h>` prints the retired-seat line and then step 7's `hot_seat_item` refusal; fails closed (spec wording).",
  "M-3: V-D10's card-0 warnings have no row; the mutation that drops them survives (needs a coin-type or §4 warning fixture).",
  "N-1: step 4's \"Expected: `unexpected: 1`\" has no stop-or-continue instruction.",
], "the J3 build (M-1's legs and M-3 as optional legs beside V's rows, N-1 in the plan r2); M-2 to the J3 wording/spec pass.")
entry("mr-fold-j3-plan-r1-OG-deferred-minors", "OG (steps 5 and 6)", "OG", "70e02703", "0C/1I/3M/2N", [
  "M-1: O-D1 / G-D2's \"a card given twice included\" in `run.cards.len() > 1` is pinned by no row (only the <shape> form changes).",
  "M-2: O-D12 says the shared forms are O's, but G1 appends its own copies (`gone_shape`, `gone_item_words`, `at43_*`) and G3 its own `shape_name`; same texts, two places.",
  "M-3: the privacy form's `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen` is pinned as text; no row ties the printed name to the page.",
  "N-1: O-D6's AT41 empty-<list> form puts privacy items' words in \"no seat of the live chain uses <what>\" on a mixed run (for the wording review).",
  "N-2: FOLLOWUPS L4106's \"with or without `--destroyed hot` and `--held @2`\" reads the pair only.",
], "the J3 plan r2 (M-2 is plan prose); M-1 and M-3 to the J3 build as optional legs; N-1 and N-2 to the J3 wording/spec pass.")
entry("mr-fold-j3-plan-r1-S-deferred-minors", "S (step 7)", "S", "5713e465", "0C/1I/1M/1N", [
  "M-1: no row checks the root line's condition (i) through `--destroyed root` (the mutation `root_named = run.plain.contains(&Item::Root)` survives); the report gives the probe as a leg of `fj3_at47_root_line_conditions`.",
  "N-1: S-D2 and S3's step-4 prose say `compromised` means \"named plain by a letter item\"; it also holds for a root-made seed when `root` is named plain (the readings never differ).",
], "the J3 build (M-1 as an optional leg); N-1 to the J3 plan r2.")
entry("mr-fold-j3-plan-r1-HK-deferred-minors", "HK (steps 8 and 9)", "HK", "740e8d53", "0C/0I/2M/1N", [
  "M-1: <letters>' alternatives come from the one path the shortfall names; H's decisions do not record it (add one decision line; no code change).",
  "M-2: H3 `older_epoch`'s per-card read of `--compromised` is unpinned (`.get(0)` survives); add it to §7's known gaps.",
  "N-1: step 8 says \"Three edit blocks\"; there are four (H4).",
], "the J3 plan r2.")
entry("mr-fold-j3-plan-r1-tail-deferred-minors", "`tail` (steps 10 to 13)", "tail", "7863e369", "0C/1I/6M/1N", [
  "M-1: Z1 and Z2 set FOLLOWUPS (11) and the Q7 manual line `resolved` at the toolkit PR's draft; step 12 says \"closed by the toolkit PR's merge\" (J2's r1-tail M2 again).",
  "M-2: step 12's \"run the `--step T --check` line below first\" names a line that does not exist (fails closed; J2's r1-tail M3 again).",
  "M-3: `target/gate/z-msg.txt` is described after the block that commits with it (fails closed).",
  "M-4: T19 touches `docs/manual/tests/`, so the toolkit PR's `manual-gui` CI gate also runs, and no step runs it; step 13 sets \"ready for review\" without checking either PR's CI.",
  "M-5: `fj3_at66_completed_by_refusals` runs AT66 through `los`, which adds the tip; a literal run first meets clap's missing `--height`/`--time` (fails closed).",
  "M-6: the heir page's \"(`member` refuses a plate of another card)\" holds only for a plate at one of this card's seat paths (pre-existing spec text, frozen; for the wording review).",
  "N-1: the \"FJ3 re-pinned test files\" paragraph lists `crates/mr-cli/tests/all.rs` (J2's r1-tail N4 again).",
], "the J3 plan r2 (M-1 to M-5 and N-1 are plan text near step 13, which the r1 fold's `tail` I-1 rewrites); M-6 to the J3 wording/spec pass.")
s = s.replace(anchor, "".join(E) + anchor)
p.write_text(s)
print(len(E), "entries")
