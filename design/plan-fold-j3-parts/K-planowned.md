# Section K: plan-owned edits (TRACE, FOLLOWUPS)

For the lead's plan-owned commit. One function, `part_k`, in
`planowned.py`'s form (`rep`, `rep_in_entry`; each anchor occurs once at
`2abac883`, checked below). It adds section K's six new TRACE rows to
section "Fold J, slice J3" (each also in `K-red.md`, edit R701, and in
`K-green.md`'s *Rows homed here*, all homed K), and one disposition line
to each of the three deferred-minor entries this section was given. The
row-text fixes of the rows J3 changes (the five §7a rows and the four
`fj2_t21` rows) and the five allowlist lines they drop are E700 to E713
in `K-red.md`, not here; the "FJ3 re-pins" TRACE note is K20 in
`K-green.md` (it lands with the GREEN commit that makes the re-pins).

```python
def part_k():
    # ---- TRACE rows (section K, lesson (a)): after `fj3_destination_rule_lines`.
    rep(TRACE,
        "| fj3_destination_rule_lines | |\n",
        "| fj3_destination_rule_lines | |\n"
        "| §5f | L24086 | \"<heir> each `heir` role's name, in `--role` order, joined as a list with \"or\" in place of \"and\"\" | (plan step K, lesson (a): AT52's <heir>) N's command with its roles replaced by `--role alice=creator:B --role bob=heir:C --role carol=cosigner:F --role erin=heir:C`: carol's kit notes end \"P: useless … zoo\", \"If any plate or signer of yours is lost or stolen, tell alice the same day, even if you rarely sign. If you cannot reach alice, tell bob or erin\", \"alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page\"; with `--role alice=creator:B --role dave=heir:C --role carol=cosigner:F --role bob=heir:C --role erin=heir:C`: the same with \"tell dave, bob or erin\" (`--role` order, not sorted) | O | FJ3 | fj3_kit_at52_heir_list | |\n"
        "| §5f | L24087 | \"with no `heir` role the second sentence is left out\" | (plan step K, lesson (a): AT52 with no heir; plan decision K-D3) N's command with its roles replaced by `--role alice=creator:B,C --role carol=cosigner:F`: carol's kit notes end \"P: useless … zoo\", \"If any plate or signer of yours is lost or stolen, tell alice the same day, even if you rarely sign.\" (the first sentence, its period kept), then AT73 naming alice; stdout holds no \"If you cannot reach\" | O | FJ3 | fj3_kit_at52_no_heir | |\n"
        "| §5f | L24086 | \"the first such role in `--role` order\" | (plan step K, lesson (a): <creator>) N's command with its roles given as `--role bob=heir:C --role carol=cosigner:F --role alice=creator:B`: carol's kit notes end \"P: useless … zoo\", AT52 (\"… tell alice … tell bob\"), AT73 naming alice; bob's end \"P: useless … zoo\", AT73 naming alice; alice's end \"P: useless … zoo\", AT72, AT73; N's roles with `--role dave=creator:C` added: exit 1, \"mr: two creators, alice and dave: one role is the creator\", no \"card digest:\" on stdout (so <creator> is never in doubt) | O | FJ3 | fj3_kit_at52_creator_named | |\n"
        "| §5f | L24074 | \"On every card `create` or `upgrade` makes\" | (plan step K, lesson (a): AT72's condition on `upgrade`, built by the same kit builder) UK (J1's `upgrade --room 4` of `uk_md1`, roles as N): alice's kit notes hold a line starting \"When a newer card for this set reaches you: \" (AT53) and end \"P: useless … zoo\", AT72, AT73; carol's end \"P: useless … zoo\", AT52 (\"… tell bob\"), AT73; bob's end \"P: useless … zoo\", AT73; U (J1's `upgrade-bip48`, room 0): alice's kit notes hold no AT53 line and end \"P: useless … zoo\", AT73 | O | FJ3 | fj3_kit_at72_upgrade | |\n"
        "| §5f | L24078 | \"room above 0, or a later card\" | (plan step K, lesson (a): AT72 follows AT53's condition, not the room) S0, J1's S command on N0 (a carry-over successor of a room-0 card): stdout holds no \"this set may have\" (no AT1 or AT2), alice's kit notes hold a line starting \"When a newer card for this set reaches you: \" and end \"P: useless … zoo\", AT72, AT73 | O | FJ3 | fj3_kit_at72_later_card_room0 | |\n"
        "| §5f | L24089 | \"in every kit, when the run has a `creator` role\" | (plan step K, lesson (a): AT73 in every kit) N's command with its roles replaced by `--role alice=creator:B --role bob=heir:C --role carol=cosigner:F --role dave=helper --role erin=heir:C --role zed=heir:C --heir-card erin=open --heir-card zed=executor:dave`: alice's kit notes end \"P: useless … zoo\", AT72, AT73; carol's \"P: useless … zoo\", AT52 (\"… tell bob, erin or zed\"), AT73; bob's (sealed), dave's (helper), erin's (open) and zed's (executor-mode) \"P: useless … zoo\", AT73 | O | FJ3 | fj3_kit_at73_every_kit | |\n")
    # ---- FOLLOWUPS: the deferred minors section K was given.
    rep_in_entry(
        "mr-fold-j3-spec-r2-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step K:** M-3 left Minor (§7a's call is prose the "
        "user completes, \"with every other card of the set as `--card`, "
        "`--held` and the tip\"; `mr` prints no such command; measured by "
        "step K's author: `mr lost-or-stolen <HN's strings> hot --held @0 "
        "@1 --height H --time T`, no `--network`, exits 0 and reads the "
        "testnet card as main); M-6 left Minor (fails closed: `mr address` "
        "on a successor without `--kits-updated` refuses with AT3, which "
        "names `--kits-updated <d>` with the digest, and (b) says \"once it "
        "is in every kit\"); M-5's destination-rule part decided with row "
        "`m14_regtest_hot_lost_step4`, rewritten by step K (it takes its "
        "destination with `mr address` on the successor, `--kits-updated` "
        "its digest, and sweeps to it on Core).\n"
        "- **Why deferred:**")
    rep_in_entry(
        "mr-fold-j3-spec-r3-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step K:** the I-4 note re-graded Important with r4 "
        "M-3 (the advice lens on (b)'s new parenthetical: after a seed "
        "theft on a card with a hot seat, (b)'s \"`mr lost-or-stolen` with "
        "`hot` prints its command\", followed literally, gives a successor "
        "that replaces the hot seat only and keeps the stolen seed's seat): "
        "candidate J3-PLAN-OPEN question K-Q1 (the lead numbers it); built "
        "as frozen until the owner rules.\n"
        "- **Why deferred:**")
    rep_in_entry(
        "mr-fold-j3-spec-r4-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step K:** M-3 re-graded Important (r3's I-4 note, "
        "above; candidate J3-PLAN-OPEN question K-Q1); M-4 left Minor (no "
        "text step K builds reaches it; `address --compromised` refuses, "
        "fails closed, and the carried shape's addresses are the "
        "successor's).\n"
        "- **Why deferred:**")
```

## Check (run by this section's author)

`part_k` alone on a scratch copy of `2abac883`'s `design/` (worktree
`/scratch/code/shibboleth/mr-j3-sec-K0`), with `rep`/`rep_in_entry`
copied from `planowned.py`; then `python3 scripts/trace-quote-check.py`
and the FJ3 row count, before and after (K-green.md *Machine checks*,
item 9).
