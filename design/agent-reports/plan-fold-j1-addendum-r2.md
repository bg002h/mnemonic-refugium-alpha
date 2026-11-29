addendum-r2: 0C/1I/0M/1N

# J1 build addendum, review r2 (LAST round; independent, adversarial)

Head `8ba6a9b2`. Scope: `git diff 0a00c025..8ba6a9b2 -- design/ ':!design/agent-reports'`, the steps, rows and edit blocks it touches, r1's report and the record's STOP 2 / U7 sections. Code read at `53113fef` (`kits.rs` `parse_role` :224, `check_roles` :2082-2213, `build_kits` :1729; `common.rs:95-97`). Probe: worktree `scratch-j1-add-r2` off `53113fef`, a codec test through `m10a_kits::r21` (removed afterwards).

Verdict on the one question: I-1 and I-2 are folded as ruled. The `why` names the role in backticks and the PLAN cell, TRACE row and record pin `public_text`'s form. Both texts end with the role-out clause, and the role-is-all leg exists. All 12 copies of the clause agree, and no stale copy is left in PLAN, TRACE or the record. The remedy fails in one case it reaches: the role is the creator's.

## Important

**I-1 [r1-fold] "or the role out when `hot` is all it lists" cannot be followed when the role is the creator's: the next run is refused with `NoCreator`, and that text's remedy can bind a seed to the wrong participant.**
- Where: PLAN `design/PLAN_build_fold-j1.md:3458` and `:3464` (change (4) `why`), `:3427` and `:4309` (change (1), edit A19's `RoleChildLetterAddendum` text), `:4611` (row); TRACE `design/TRACE_mr_v0_1.md:6274`; record `design/PLAN_build_fold-j1-addendum.md:94-98` and `:150-160`.
- Failure (advice lens, followed literally): a first card with a hot child accepts a creator that lists only `hot`. Probe: `r21(&["alice=creator:hot", "bob=heir:H", "carol=cosigner:A"])` and `r21(&["alice=creator:hot", "carol=cosigner:A,H"])` both return `Ok`, with kits for every role. Its addendum, made with the base card's roles as every fixture addendum is, lists `alice=creator:hot`. Change (4) refuses it: "… leave `hot` out of this role, or the role out when `hot` is all it lists". The holder takes the role out. The plan says `check_roles` gets "four changes and no other", so its creator count (:2091-2093) is unchanged and runs first: "mr: no role is the creator: add `--role NAME=creator:LETTERS`", exit 1. Probe: dropping the creator from `r21`'s roles gives exactly that text. Followed literally, the holder must now give some participant `creator:LETTERS`. If alice is named again with a letter she does not hold (say `alice=creator:B`), seed B is bound to her kit on the addendum: a wrong seat binding. If carol is named, carol already has `carol=cosigner:…`, which gives `RoleDuplicate`. Nothing printed says which participant should be the addendum's creator when the base card's creator holds only the hot device. This is an undecided point: no text or rule in the plan covers it. `RoleChildLetterAddendum`'s clause has the same gap for `alice=creator:J`. That role is less likely, since a first card refuses `creator:J`.
- Likelihood test: the run fails closed (exit 1, names the problem), but the printed remedy, followed literally, fails. It needs one unusual condition: a creator that lists only `hot` (normally the creator lists every seed, `kits.rs:91`; no fixture does it). An addendum that copies its base card's roles is the path the fixtures model. So it stays Important. It is the same class as r1 I-2.
- Fix (LAST round, so stop-and-ask for the build; the owner picks one):
  (a) Give a creator's role its own tail. In change (4), when `r.role == Role::Creator`, the `why` is "`<name>`: `hot` names no hot child on an addendum, which cannot change the hot seat: leave `hot` out of this role; when `hot` is all the creator lists, make creator a participant who holds a seed of this card (that participant's one `--role`) and leave `<name>` out". Edit A19 gets a matching creator variant or field. Add a leg: AH's vector with `alice=creator:B,D` replaced by `alice=creator:hot` and `carol=creator:B,D` added gives exit 1 and that line; dropping alice gives exit 0.
  (b) Keep the ruled texts and record the creator case as known: a third leg pins the follow-on `NoCreator` line (exit 1) and the record says "a creator that lists only `hot` must be re-chosen; `mr` names no candidate". This leaves the generic `NoCreator` remedy as the only advice.

## Checked, no finding
- Create-input table: every leg uses AH's vector (`fj1_common::ah`, PLAN:13285-13303: `--addendum-to`, `--no-other-addenda`, `--shapes`, `--word1 @3=…`, `--keys` B and G, roles alice/bob/dan). The row's `v` is that vector plus `eve`, so "the role out" is exactly `ah`'s vector and its strings equal `ah(&hn).strings` by construction. `parse_role` accepts `eve=cosigner:hot` and `eve=cosigner:G,hot` (`hot` is an item; letters are non-empty). None of the three legs adds a flag, so no clap conflict is reachable.
- Case table (role loop order alice, bob, dan, eve; items in typed order):
  - `G,hot`: G passes the child-letter, shared and `used` tests (seat @3); `hot` reaches change (4). Remedy `G`: exit 0.
  - `hot` only: change (4) fires. The role out: exit 0 (no other `check_roles` or `heir_tests` rule needs a cosigner; only `NoCreator` counts a role, see I-1).
  - `G,J` and `J` only: change (1) fires with the U7 text. The remedies `G` and the role out run.
  - Both, `J,hot` or `hot,J`: the first item refuses, its remedy leaves the other, and the second refusal's role-out clause then applies. Both orders end in the role out, and neither loops.
  - One of those plus a bad letter: the other refusal (`ListedLetterUnused` etc.) fires in typed order, and each remedy runs alone.
  - First card: `card.hot` is `Some`, so `hot` passes and change (1) gives today's `RoleChildLetter`. Without `--hot-child`, today's text is unchanged. Successors: `addendum_seats` is `None` and `chain_hot` is `None`, so nothing changes.
  - An addendum of a base card with no hot entry: change (4) fires (gated on `addendum_seats`), and change (1) cannot fire.
- I-1 form: the only path is `create.rs:3504` `build_kits(&kc, &roles)?` → `public_text` arm :95-97 → "mr: `--role`: `eve`: …; write `--role NAME=ROLE[:LETTERS]`". The author's `Failure::from` probe covers this, and the `--addendum-to` path reaches the same `build_kits` call (PLAN:3378, :3425).
- Gate line, FOLLOWUPS entry `mr-fold-j1-addendum-r1-deferred-minors`: these record r1's M/N verbatim in substance (not re-reported). No deferred minor's text changed in this fold, so there is nothing to re-grade.

## Nit
- N-1 [r1-fold] FOLLOWUPS:4092 (the closed U7/STOP 2 tracking line) still quotes STOP 2's remedy as "leave `hot` out of this role" without the new clause. It is a historical summary and cites no row text.

Origin: I-1 and N-1 come from b0902216 (r1 fold, Opus high). None is pre-r1.

0 C / 1 I / 0 M / 1 N
