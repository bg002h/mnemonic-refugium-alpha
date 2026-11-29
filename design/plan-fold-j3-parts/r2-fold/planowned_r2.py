#!/usr/bin/env python3
"""J3 plan review r2 fold: the plan-owned TRACE and FOLLOWUPS edits.
Usage: python3 planowned_r2.py <repo root>. Each edit replaces one text that occurs once."""
import pathlib, sys
R = pathlib.Path(sys.argv[1])
TRACE, FU = R / "design" / "TRACE_mr_v0_1.md", R / "design" / "FOLLOWUPS.md"
def rep(p, old, new, cnt=1):
    s = p.read_text()
    if s.count(old) != cnt:
        sys.exit(f"{p.name}: {s.count(old)} occurrences of {old[:110]!r}")
    p.write_text(s.replace(old, new))
# L-V I-1
rep(TRACE, """AH takes its own base card HN's hot entry, so the line prints) | W | FJ3 | fj3_retired_hot_no_line | |""",
"""AH takes its own base card HN's hot entry, so the line prints); HN with `--card <HN's kept-hot-seat successor (fj1_kits.rs)>`, `hot --held @0`: exit 0, no stderr line holds "is retired" (the children agree; J3 plan review r2 L-V I-1) | W | FJ3 | fj3_retired_hot_no_line | |""")
# L-V I-2
rep(TRACE, """N, `--destroyed journal --held @0`: "`journal`: rewrite it from your kit notes and cards" | O | FJ3 | fj3_destroyed_item_lines | |""",
"""N, `--destroyed journal --held @0`: "`journal`: rewrite it from your kit notes and cards"; HN, `--destroyed hot --held @0` and `hot --held @0,@1`: exit 0, no line "seat @2 (hot): assumed safe, since you did not name it" (with `hot` named, plain or `--destroyed`; J3 plan review r2 L-V I-2) | O | FJ3 | fj3_destroyed_item_lines | |""")
# HK-tail I-1
rep(TRACE, """(codec) `lost::openings` of RV's shape 1 for card seats {@1} is now, and for {@0} none | O | FJ3 | fj3_compute_renumbered_shape | |""",
"""(codec) `lost::openings` of RV's shape 1 for card seats {@1} is now, and for {@0} none; (J3 plan review r2 HK-tail I-1) the card of `wsh(thresh(2,pk(@0),s:pk(@1),sln:after(1001000)))`, seats B and C, `ms1@1 --held @0`: exit 0, its one AT48 line "you cannot sweep shape 0 now with the seeds you hold. Its 1 of {B, C} path opens to you at height 1,001,000; then sweep it with `mr member <its strings> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`." (AT43's words for that path) | O | FJ3 | fj3_compute_renumbered_shape | |""")
rep(FU, """row `fj3_retired_hot_warning` (its AH leg): `owed-to-build`.
""", """row `fj3_retired_hot_warning` (its AH leg): `owed-to-build`.
  - **J3 plan review r2 HK-tail I-1** (plan decision H-D2): AT48's <path> by step G's `lost::path_key_words`, the walk AT43 uses (a `thresh` with a lock child reads its remaining quorum, "1 of {B, C}"); row `fj3_compute_renumbered_shape` (its thresh leg): `owed-to-build`.
""")
print("ok")
