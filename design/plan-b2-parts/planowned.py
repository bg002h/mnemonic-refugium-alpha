#!/usr/bin/env python3
"""The mr-batch-2 build plan's plan-owned edits (its first commit), on the
frozen spec head `c2a004aa`: review r3's three Importants with the
reviewer's fix texts (I-3 (a) decided as the brief asks: the guard's
recorded hashes are test data), their echoes, the r3 minors entry and the
dispositions of the r1, r2 and r3 deferred minors (plan §3.3). Each anchor
is asserted to occur exactly the stated number of times. Run once, from the
worktree root: python3 -I design/plan-b2-parts/planowned.py
"""
import pathlib

SPEC = "design/SPEC_refugium_mr1.md"
ERR = "design/SPEC_ERRATA_mr_v0_1.md"
TRACE = "design/TRACE_mr_v0_1.md"
WORD = "design/WORDING_REVIEW.md"
FU = "design/" + "FOLLOWUPS.md"


def sub(path, old, new, count=1):
    p = pathlib.Path(path)
    s = p.read_text()
    n = s.count(old)
    assert n == count, (path, n, old[:90])
    assert new not in s or old in new, (path, "new text already present", new[:90])
    p.write_text(s.replace(old, new))


# ---- r3 I-1: AT4's `--seeds` clause (spec §5d AT4, WORDING B2-W6, TRACE).
sub(SPEC, """  arguments this kit's notes give, each with its flag, leaving `--seeds
  "KIT_SEEDS"` out when this kit holds no seed and `--keys` out when it
  holds no plate and no record; a seed with a passphrase cannot be given
""", """  arguments this kit's notes give, each with its flag, leaving `--seeds
  "KIT_SEEDS"` out when KIT_SEEDS is empty (this kit holds no seed, or
  only seeds with a passphrase, below) and `--keys` out when it holds no
  plate and no record; a seed with a passphrase cannot be given
""")
sub(WORD, """- **B2-W6** (AT4, changed part): > leaving `--seeds "KIT_SEEDS"` out when this kit holds no seed and `--keys` out""",
    """- **B2-W6** (AT4, changed part): > leaving `--seeds "KIT_SEEDS"` out when KIT_SEEDS is empty (this kit holds no seed, or only seeds with a passphrase, below) and `--keys` out""")
sub(WORD, "this kit's seeds once the addresses are taken, (§5d AT4; reviews r1 I-2, r2 I-1, I-2)",
    "this kit's seeds once the addresses are taken, (§5d AT4; reviews r1 I-2, r2 I-1, I-2, r3 I-1)")
# TRACE: the quotes of `p13s_at4_text` and `p13s_at4_seedless_runs`.
sub(TRACE, "out when this kit holds no seed", "out when KIT_SEEDS is empty (this kit holds no seed, or only seeds with a passphrase, below)", 2)
# TRACE: `p13s_at4_passphrase_runs`' PPC RED.
sub(TRACE, """**REDs**, measured: CO, SH, OH and PPC, the AT4 command filled with <B> first in `--seeds` (today's fill): exit 1, "mr: seat @0, letter B: no given seed has its fingerprint; seed 1 has this letter but fp 8d8cd58a, not the card's 1b2d827a: …"; CO2, """,
    """**REDs**, measured: CO, SH, OH and PPC, the AT4 command filled with <B> first in `--seeds` (today's fill): exit 1, "mr: seat @0, letter B: no given seed has its fingerprint; seed 1 has this letter but fp 8d8cd58a, not the card's 1b2d827a: …"; PPC, AT4's fill before review r3 I-1 (KIT_SEEDS empty and `--seeds "KIT_SEEDS"` kept, `--seeds ""`): exit 1, "mr: seed 1 is empty: a stray comma? remove it, or give the seed's words"; CO2, """)
# Errata E60 item 4: the record of the change.
sub(ERR, """   the architect batch2-r2; measured in nine set shapes).
5. **AT53 after a move**""", """   the architect batch2-r2; measured in nine set shapes). Review r3 I-1
   (a plan-owned edit of the build plan, `design/PLAN_build_batch-2.md`
   §3.4): `--seeds "KIT_SEEDS"` is left out when KIT_SEEDS is empty, so
   also at a kit whose every seed has a passphrase, where `--seeds ""` is
   refused, "seed 1 is empty", exit 1.
5. **AT53 after a move**""")

# ---- r3 I-2: §12 *Tests that change*, item 4.
sub(SPEC, """  for S in `fj1_succ_at4_at5`; nothing else changed.
- Item 5: `fj1_kits`' `fj1_kit_room_line_at53_at54` and
""", """  for S in `fj1_succ_at4_at5`; and `fj1_add`'s `fj1_add_at4_runs` and
  `fj1_add_hot_parent_seat_unused`, whose `lacks(…, "HOT_RECORD")` on a
  line of a shape without the hot seat (HN1's shape 0; AH) meets the
  passphrase clause's "in place of "HOT_RECORD"": each such `lacks(X,
  "HOT_RECORD")` becomes `lacks(X, "\\"HOT_RECORD\\" ")` and `lacks(X,
  "HOT_RECORD the ")` (the command's placeholder and its clause, which
  that line does not print); nothing else changed (review r3 I-2).
- Item 5: `fj1_kits`' `fj1_kit_room_line_at53_at54` and
""")

# ---- r3 I-3: §12 *Tests that change*, items 5 and 9; Build impact (5), (9).
sub(SPEC, """  `fj1_kit_upgrade_room_lines` (through the file's own `at53` helper,
  which takes the new text); the 12 snapshot files that hold AT53 in
""", """  `fj1_kit_upgrade_room_lines` (through the file's own `at53` helper,
  which takes the new text) and `fj1_kit_helper_at53_runs` (through the
  file's `at53_helper`, which takes the same two replacements);
  `fj3_kits`' `fj3_kit_outputs_gain_only_j3_lines`, whose base
  `tests/fj3_base/kits.json` holds a SHA-256 of each golden output, not
  its text: those hashes are test data, so each hash of an output that
  prints AT53 becomes the hash of that output with its AT53 lines in the
  new text, the build plan's measured values (each checked by putting
  those lines back to the text `chain_text::at53` printed at `3b84e918`,
  helper form included, which gives the recorded hash), no other hash
  changing and no code of the guard (review r3 I-3); the 12 snapshot
  files that hold AT53 in
""")
sub(SPEC, """   quote; nothing else in those files changes, and no guard or snapshot
   test's code changes.
""", """   quote; nothing else in those files changes; the recorded SHA-256
   hashes of `crates/mr-cli/tests/fj3_base/kits.json`, test data too, are
   updated as *Tests that change* says (review r3 I-3); and no guard or
   snapshot test's code changes.
""")
sub(SPEC, """  `jf16_upgrade_unsearched_bindings_hint_gated`'s `W::Auto` runs (every
  key a record).
""", """  `jf16_upgrade_unsearched_bindings_hint_gated`'s `W::Auto` runs (every
  key a record). `fi10_pointer`'s `fi_every_printed_pointer_names_a_section`
  is unchanged and still passes: the new remedy's pointer is formatted
  from `error::SEAT_KEY_POINTER` (Build impact (9); review r3 I-3).
""")
sub(SPEC, """   ", the remedy is §7 `upgrade`'s new text (searched, or no two seats
   could swap: the first; otherwise the second); else unchanged.
""", """   ", the remedy is §7 `upgrade`'s new text, its pointer formatted from
   `error::SEAT_KEY_POINTER`, never written as a literal
   (`fi_every_printed_pointer_names_a_section` counts the sources that
   write "in `mr --help`"; review r3 I-3) (searched, or no two seats
   could swap: the first; otherwise the second); else unchanged.
""")

# ---- §12 *Status*: review r3 and the freeze.
sub(SPEC, """must-decides decided by the architect; review r2 (0C/2I/2M/2N) folded,
its two Importants by the architect's final AT4 passphrase clause
(batch2-r2). `mr` only (CLI and mr-codec; no
""", """must-decides decided by the architect; review r2 (0C/2I/2M/2N) folded,
its two Importants by the architect's final AT4 passphrase clause
(batch2-r2); review r3 (0C/3I/3M/0N): frozen at `c2a004aa` (the thrash
breaker), its three Importants applied by the build plan's plan-owned
edits (`design/PLAN_build_batch-2.md` §3.4), its Minors deferred
(FOLLOWUPS `mr-batch-2-spec-r3-deferred-minors`); built by
`design/PLAN_build_batch-2.md`. `mr` only (CLI and mr-codec; no
""")

# ---- FOLLOWUPS: the r1 and r2 entries' dispositions; the r3 entry.
sub(FU, """  - **N-3** [author] "FOLLOWUPS bookkeeping."
- **Owning phase:** the mr-batch-2 build (M-4: as above).""", """  - **N-3** [author] "FOLLOWUPS bookkeeping."
- **Dispositions** (the build plan, `design/PLAN_build_batch-2.md` §3.3): M-1 built (step U copies §5c step 3's lines from the spec's block, two lines becoming four, which `fh_1_help_prints_the_procedure_word_for_word` reads word for word); M-2 built (step 1 replaces every AT53 text in `fj2_base/runs.json`, counted by a command, `fj2_root_outputs_gain_only_j2_lines` then passing); M-3 built (`p13s_seatmap_closed_heir_runs` takes Carol's command from the closing checklist's line for an heir whose card is sealed or with an executor, THEIR_KIT_SEAT_LINES a file of her kit's "seat key:" lines); M-4 unchanged (r4 M-9's entry keeps it, with that entry's owning phase); N-1 re-parked to mr-batch-3 (wording only: "your seed" for a plate); N-2 built (`p13s_seatmap_closed_heir_text`'s controls are E's seat 1 and seat 2 lines, unchanged; X's leg, which checks nothing, is dropped); N-3 built (step 7 marks `mr-r262-deferred-minors` M-6 closed by GREEN O, item 2, and `mr-fold-j1-plan-r1-deferred-minors` edits-r M-4 closed by GREEN N, item 11).
- **Owning phase:** the mr-batch-2 build (M-4: as above; N-1: mr-batch-3).""")
sub(FU, """  - **N-2** [fold r1] "AT53's gloss (L22001-22003), "`create`'s "mark the old ones" line, printed for every `--sibling` on any origin paths", overstates."
""", """  - **N-2** [fold r1] "AT53's gloss (L22001-22003), "`create`'s "mark the old ones" line, printed for every `--sibling` on any origin paths", overstates."
- **Dispositions** (the build plan, `design/PLAN_build_batch-2.md` §3.3): M-2 re-parked to mr-batch-3 (a change of AT53's printed text, "with every card that names that set"; it fails closed and needs two choices the printed texts advise against); N-1 built (the plan's skeleton keeps the off-path keys' `plates::coin_of(&k.path)` beside `coin_remedy` and passes it to `plates::create_coin_lead`; `p13s_create_coin_lead_text`); N-2 re-parked to mr-batch-3 (spec gloss text only; nothing printed).
""")
sub(FU, """- **Owning phase:** the mr-batch-2 build. Each later mr-batch-2 review re-grades those whose text a fold changed and reports any now C or I.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`

### `mr-batch-3-extra-plate-value-later-card`""", """- **Owning phase:** the mr-batch-2 build (M-2, N-2: mr-batch-3). Each later mr-batch-2 review re-grades those whose text a fold changed and reports any now C or I.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`

### `mr-batch-2-spec-r3-deferred-minors` — mr-batch-2 spec review r3: the Minors, deferred

- **Surfaced:** 2026-10-28, review r3 of spec PR 115 (`design/agent-reports/batch-2-spec-r3.md`, persisted in `c2a004aa`; 0 C / 3 I / 3 M / 0 N). The spec is frozen at `c2a004aa` (RULES "Thrash breaker"): its three Importants, I-1, I-2 and I-3, are applied by the build plan's plan-owned edits (`design/PLAN_build_batch-2.md` §3.4) and `closed` by that commit; the plan decides I-3 (a) as the brief asks (the guard's recorded hashes are test data, updated; no guard code changes).
- **Items** (titles quoted from the report; not fixed, RULES "Minors and Nits go to FOLLOWUPS"):
  - **M-1** [fold r2] "(fold r2 note (a)) "which must say "verify: passed"" against verify's caveat."
  - **M-2** [fold r2] ""if it is not among them, take no address here with that seed" at a seat that no shape of the new card uses."
  - **M-3** [fold r2] "The stop on a card without fingerprints is avoidable (owner rule (ii))."
- **Dispositions** (the build plan, `design/PLAN_build_batch-2.md` §3.3): M-1, M-2 and M-3 re-parked to mr-batch-3. Each fails closed and prints no command that fails as printed; AT4's passphrase clause is interim until `mr-m11-passphrase-prompt` (`open`, `v0.1-blocker`) lands (architect batch2-r2), and M-3's route (the kept device record, or an extra plate's label value, r3's owner rule (ii)) changes what a holder does, which is a spec round's. The build checks a line beginning "verify: passed" (M-1) and builds the stop as written (M-2, M-3; rows `p13s_at4_passphrase_runs`, `p13s_at4_passphrase_unchecked_runs`).
- **Owning phase:** mr-batch-3 (re-parked by the mr-batch-2 build plan, Dispositions).
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`

### `mr-batch-3-extra-plate-value-later-card`""")
print("planowned: applied")
