# J1 delta/anchor recon (fact-finding, no recommendations)

Worktree `/scratch/code/shibboleth/mr-plan-fold-j1`, branch `plan/fold-j1`, HEAD 93e81403. Spec = `design/SPEC_refugium_mr1.md`. Complements `plan-fold-j1-horizon-recon.md` (not repeated). Addenda and successors are NOT built: `header.rs:1100-1101` refuses the addendum flag as reserved; no `addendum` in `crates/mr-cli/src/*.rs`. Everything about chains below is spec text only.

Owner's question: "horizon is just a hint; the epoch delta is what could conflict between main and addenda." Short answer: the first half is wrong (the horizon binds the owner too); the second half is half-right (deltas are per shape, may differ, and no rule compares them).

## 1. Horizon is NOT advisory only: it also binds the owner

- L11319-11322: "Present, it replaces the default 10-year horizon in the heir's default scan (e_hi, §7) and in every owner guardrail that uses it (§6, §7 `create --accept-anchor`), so an owner who funds a 25-year sleep is found by the heir with no instruction."
- L11325-11326: "Both 180-day margins stay as they are (§6, §7), so the owner's and the heir's ranges still cancel."
- L24943-24951 (§6 "Members beyond the heir's default scan"): "`current`, `member` and `address` refuse any member of an epoch e > e_hi ... The horizon is the card's horizon field when present (§3), else 10 years, and both sides use the same one ... Override `--beyond-horizon`".
- L27087-27088 (`create`): "`create` refuses an anchor whose `D_k(0)` is before the tip or beyond tip + the horizon (the card's, §3, or 10 years), unless given `--accept-anchor`".
- L31588 "the owner may fund only epochs 0 ... e_hi".
- Code: `guard::e_hi(ev, tip, horizon_years)` `crates/mr-codec/src/guard.rs:2283`, used by the owner side (`guard.rs:2364,2379,2617`; `current.rs:280-285`; `create/policy.rs:330,349,549`; `create.rs:3607,3653`) and the heir side (`crates/mr-cli/src/export.rs:1090-1095`, "the card's horizon field").
- Where horizon is only the heir's: `--horizon` on `export` overrides it (L31585-31586), and `--exhaustive`. The set id excludes it (L12409-12413: "the horizon moves only the heir's default scan range (e_hi, §7) and the owner's matching guardrail").

## 2. Where deltas and anchors live

- Per card, per SHAPE block, not per card header. L11092-11098: "Shape block k: (a) 6 shape flags: delta_blocks, delta_seconds, anchor_height, anchor_time, preset, own-wallet; (b) delta_blocks ... (c) delta_seconds ... (d) anchor_height ... (e) anchor_time". L11005-11009: each shape is "a complete wallet set ...: template, slot table, deltas, anchors, own-wallet marks". L13317-13318: "Each shape has its own deltas, anchors and deadline functions over the one epoch e, and §5a and §5b apply per shape."
- Code: shape 0's axis is `Header.axis`, later shapes' is `ShapeHeader.axis` (`crates/mr-codec/src/header.rs:444`); `EpochAxis::has_axis()` = any delta, `eval.rs:240-242`.
- Addendum: has its own shape blocks, so its own deltas and anchors, typed in its `--shapes` file "read as today" (L21888 step 7: "`--addendum-to` only: its `--shapes` file read as today"). L20587-20588 shows a successor's `--shapes` blocks carry `epochs`, `delta-*`, `anchor-*`; the addendum's file format is "as today", i.e. the same per-block lines. It does not copy the parent's, and it has none by default. SILENT as an explicit sentence that an addendum's delta/anchor are its own or free.
- What an addendum DOES repeat from the parent (L20391-20396, L21089-21096 check 7): seat letters and rounds, purpose number, S_total, horizon. Delta and anchor are not in that list.
- Epoch axis on addendum shapes vs the parent's: SILENT on any rule tying them. Axis is per shape even inside one card (shape 0 may have none while shape 1 does), so nothing forbids either direction on a chain. Code (single card): `check_header_flags` `card.rs:1266-1272` tests "any shape has an axis" for the horizon.
- One related conflict (not delta): the horizon decode rule (L11323-11324, card-wide "a card with no epoch axis") plus "the addendum's horizon equals the parent's" (L20395-20396) cannot both hold for an addendum whose shapes have no axis under a parent with a horizon. Already in the horizon recon section 2; SILENT on resolving it.

## 3. Consistency rules, parent vs addenda, and successor

- Addendum: the chain-wide checks (L21061-21096) are 1 shape count, 2 seat count, 3 first new seat, 4 hot seat in one shape, 5 same shape twice, 6 Fingerprints/Pubkeys entries, 7 repeated values (letters, rounds, purpose number, S_total, horizon). NONE compares deltas, anchors, `epochs`, or deadline functions across cards. Rule 5 (L21079-21081) is "canonical rule 10 across the chain": two shapes with equal B_k, and B_k includes fields a-h (deltas and anchors) (L11165-11168), so two shapes with identical templates and identical deltas are refused, but differing deltas make them distinct shapes. Result: independent per card, no conflict refusal, no chain-check number.
- Contiguity check (L21032-21060) concerns σ_base only.
- Carry-over successor: keeps every shape, "changes no other field" (L20555-20559); shapes "listed in σ order (the base card's, then each addendum's ...), so each keeps its σ" (L20534-20536), so each shape's own delta/anchor are carried with it. It "adds no shape and no seat". Delta/anchor change on a carry-over: refused, `--epochs`, `--delta-blocks`, `--delta-seconds`, `--anchor-height`, `--anchor-time`, `--horizon` are each "refused with `--supersedes`" (L20594-20599).
- Room successor: "takes every shape from `--shapes <file>`" with its own `epochs`, `delta-*`, `anchor-*` lines (L20586-20589), so deltas and anchors may all change; a changed shape is "replaces shape <j>" (AT9). No text compares new deltas to the old ones (SILENT).
- Sibling "same-origin" question: not about deltas.

## 4. The heir's scan range for a set with several cards or shapes

- Within one card: per shape. L11205-11206: "`export` scans every shape's members, and its recovery ranges run per shape." Code `export.rs:1135-1150`: "a later shape's range is shape 0's, to its own last valid epoch and, in the default scan, its own e_hi" (`guard::e_hi(sev, tip, *horizon)` per shape, with the CARD's one horizon). Within one shape: max over kinds, L31579-31592 "For each kind k whose delta the header carries, e_k ... e_hi is the largest e_k, capped at the set's last valid epoch".
- Across main card and addenda: SILENT. No spec text computes (e_k, e_hi) over a chain. The recovery text L31597-31598 still says "In this version a set has one card (§4), so every kit holds the card the owner handed out from" (pre-fold-J wording, not updated). There is no J1 text on `export` over addendum cards in the lines read (L20310-21300 contain no `e_hi`, `delta` or `scan`). The addendum's shapes are shapes of the addendum card; by the per-shape rule they would each get their own e_hi from their own axis and the addendum's horizon (= parent's), but no sentence says `export` reads addendum cards' shapes this way (SILENT; not built).

## 5. Same epoch number, different deadlines

- Yes by construction, within one card already: e is one number, D_k differs per shape. L13317-13318 ("deadline functions over the one epoch e"); chain index is `c = 2·(S_total·e + σ)` for every shape of every card in the chain (L20374-20378: "So every member of every shape of the chain keeps c = 2·(S_total·e + σ)"). So epoch e of a shape with Δ=26,280 and epoch e of a shape with Δ=52,560 are different deadlines. Nothing says epochs of a main card and an addendum are the same time.
- Effect on owner guardrail: stated as per shape. L25000-25002 (§6 "Per shape"): "Every guardrail below runs per shape, against that shape's own slot 0, and so do `verify`'s warnings (each shape's own slot 0, equal rows, horizon and axis line ...)". The beyond-horizon refusal (L24943) computes e_hi "by exactly the function `export` uses" with the card's horizon; per shape via `ev`. The owner may fund epoch e in shape k up to shape k's e_hi, and e_hi differs per shape.
- Effect on the heir's scan: per shape (L11206; code export.rs:1135-1150), so a shape with a longer Δ has a smaller e_hi and one with a shorter Δ a larger e_hi, and the owner/heir ranges cancel shape by shape. Spec text addressing the main-vs-addendum case specifically (different deltas or kinds across cards): SILENT.
- Cross-shape epoch effects that ARE stated: "a slot that ends ends alone" (L25009-25010 and §5), "last valid epoch of each slot (of each shape, fold I)" (L25006-25007), validity per member and per kind (L32443-32448 item 15).
- Pre-fold-J consequence worth knowing: an addendum shape with no epoch axis contributes epoch 0 only (L31611-31612: a card with no delta has e_hi = 0), regardless of the parent's.
