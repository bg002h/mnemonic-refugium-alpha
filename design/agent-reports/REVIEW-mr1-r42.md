# REVIEW mr1 r42: adversarial re-review of the r41 fold (11d9910)

- **Scope:** `git diff 1af5fe1 11d9910`, which folds `design/agent-reports/REVIEW-mr1-r41.md` into `design/SPEC_refugium_mr1.md`.
- **Line numbers** refer to the spec at 11d9910.
- **Checked against:**
  - §5 epoch axis (2851–2935): D_k(e), the anchor as the smallest `after()`, the first receivable epoch;
  - §5b preset `none` (3316);
  - §5c: the heir test (3686–3716), the rerun and its prints (3735–3816), the r21 I3 and `upgrade` vectors (3951–4010);
  - the hot-seat rules 1–4 and the per-slot warning (4437–4497), the hot/cold guardrail (4515–4558), the `--hot-child` search, floor and history input (4640–4760);
  - the BIP-85-root and no-cold-owner-key warnings (5040–5160);
  - §6: the open-test threshold (5241–5250), the `--min-lead` conversion (5550–5552), the far-lock, lock-up and deadline guardrails (5601–5700);
  - §7: the tip/anchor check (5920–5930), both synopses, the cheap-wallet note (6226–6254) and the flag prose (6382–6386);
  - §1a (1433–1438) and §10 (8318–8327).
- **Template check:** rust-miniscript 12.3.7 (offline scratch crate, `Descriptor<String>`, internal key replaced by a placeholder):
  - `tr(I,{pk(A),{and_v(v:pk(B),after(1300000)),and_v(v:pk(C),after(1260000))}})` parses and passes `sanity_check`;
  - so does the same template with `and_v(v:after(1300000),older(144))` on the hot leaf, which is the combined-lock case.
  - I could not check ff4732e itself. The fold's "parses sane in rust-miniscript ff4732e" (3785, 1356) is consistent with 12.3.7 but was not independently verified at that commit.

## Counts

0 Critical / 0 Important / 5 Minor / 4 Nit

## r41 findings: fold check

| r41 | Where (11d9910) | Verdict |
|---|---|---|
| I-1 | 3760–3773, 6233–6235, 1297–1302 | Fixed. The empty-list form now covers absolute, relative and combined locks. The three-seat vector at 3776–3805 is arithmetically correct (below). Residuals: M-1, M-2, N-2, N-3. |
| M-1 | 3756–3757, 3773–3776, 6235–6237, 1302–1305 | Fixed. The three forms are keyed on `--hot`, the no-`--hot` form takes precedence, and §7 and item (22) mirror it. The §7 substitution reads grammatically: "…which puts child <len>/<i>'s own ms1 plate here and spends this wallet today". |
| M-2 | 3816–3818, 1292–1293 | Fixed in both places. |
| M-3 | 3995–4001 | Fixed in substance, but the boundary is off by one: see M-3. |
| M-4 | 3954–3956, 5069, 5087–5094, 6247; 1306–1310 | Fixed for the flag's vectors and the r20 I1 vector, and "the usual mandatory arguments" now includes the history input. Other hot-child vectors still lack it: see M-4. |
| N-1 | 3984–3990 (and 3787–3789) | Fixed. The child index and `--delta-blocks 65536` are named, and 65,536 is at least 16,384 (2583), so no `--small-delta` is needed. |
| N-2 | 3992–3994, 3804–3805 | Fixed. |

## Arithmetic and guardrails of the three-seat vector (3776–3805)

The vector is `tr(UNSPENDABLE(liana),{pk(@0),{and_v(v:pk(@1),after(1300000)),and_v(v:pk(@2),after(1260000))}})` with `--hot @1`, `--height 1250000`, `--delta-blocks 65536` and `--preset none`.

**Epoch axis and first receivable epoch**
- The anchor is 1,260,000, the smallest height `after()` (2854).
- The default `--min-lead` is 30 days = 2,592,000 s / 600 = 4,320 blocks (5550–5552).
- D(0) = 1,260,000 ≥ 1,250,000 + 4,320 = 1,254,320, so the first receivable epoch is 0 whatever Δ is. Correct.

**Heir tests**
- Test without `hot`: H's leaf opens at 1,260,000, which is 10,000 blocks after the deposit, more than 2016. The test passes.
- Rerun: the hot leaf opens at 1,300,000, which is 50,000 blocks after the deposit, more than 2016. The rerun passes, so no flag is needed. `pk(@0)` is A's, and Bob does not hold A.
- Every-seat rule: Bob holds @1 (hot) and @2 (H) but not @0 (A), so it does not refuse. Correct.

**Printed duration**
- 50,000 blocks × 9 min = 450,000 min = 312.5 days. Correct.

**Hot-seat test on @1**
- Rule 1: @1 occurs once and is not the internal key.
- Rule 2: it sits in a tap-leaf branch.
- Rule 3: the branch contains only `pk` and `after` under `and_v`/`v:`.
- Rule 4: no conjunction encloses the branch.
- The test passes.

**Guardrails that do not fire**
- Deadline guardrail: both locks are at least 4,320 blocks out.
- Far-lock, lock-up and reorder: these compare rows with slot 0, and S = 1 has no rows.
- Horizon and the epoch-0 validity refusal: a height Δ runs to 500 M.
- Tip/anchor check: `--time` is extrapolated at 600 s, and 1,250,000 is above any 2026 anchor.
- Per-slot hot-path warning: the hot path is not open.
- Other-rows heir print: there are no rows.
- `--hot-cold-seed`: there is no multi-key quorum.
- Hot/cold guardrail: the child's letter fills only @1.
- Heir-lists-parent refusal: Bob does not list A.
- Extra plates: the creator does not list H.
- No-cold-owner-key warning: `pk(@0)` is owner-cold and open at once.

**Warnings that do fire**
- "seed A is a single-sig cold key and a BIP-85 root" (5054–5055), as the vector says.

**Verdict:** every claim in the vector holds. See M-5 for the fact that its "no 'not needed' warning" clause is vacuous.

## Upgrade vector numbers (3979–4010)

- Epoch 0: D(0) = 1,260,000 is below the tip of 1,270,000, so epoch 0 is not receivable.
- Epoch 1: D(1) = 1,260,000 + 65,536 = **1,325,536**, which is 55,536 blocks past the tip and at least 4,320. So the first receivable epoch is 1. Correct.
- At epoch 1, the heir's path opens 55,536 blocks out, so the test without `hot` passes. The unlocked `pk(@1)` fires the rerun. Correct.
- "at this Δ and tip it does not": correct for any `--min-lead`, because 55,536 is more than 2016.

## Contradiction scan for `--heir-holds-hot-path`

Checked all 22 occurrences: 1279–1305, 1436, 3691, 3742–3743, 3784, 3807, 3815, 3966–3976, 4005–4008, 5048, 5108–5113, 5968, 6382–6386, 6497 and 8326.

- The flag's condition, "where the heir's own seeds do not", now reads the same in §1a, §5c (5048), §7 (6382–6384) and §10.
- The every-seat precedence, the no-override test without `hot`, and the "not needed" suppression are consistent between §5c, the owner-heir text and item (22).
- No contradiction was found. There is one wording nit (N-1) and one gap for `upgrade`'s epoch 0 (M-1).

## Minor

- **M-1 (3760–3765, 6233–6235, 1297–1299): the empty-list form is pinned to the first receivable epoch, which misleads on an `upgrade` whose rerun fires at epoch 0 only.**
  - Example: `upgrade` of `tr(U,{pk(@0),{and_v(v:pk(@1),after(1200000)),and_v(v:pk(@2),after(1300000))}})` with `--hot @1`, `bob=heir:H,hot`, Δ 65,536 and tip 1,250,000.
  - At epoch 0 the heir lock is 50,000 blocks out, so the test without `hot` passes. The hot lock is past, so the rerun fires and the flag is needed (3808–3810).
  - The first receivable epoch is 1 (D(1) = 1,265,536). There the hot lock is 15,536 blocks out, so the slot list is empty.
  - Bob's note would then read "…spends the hot path at slot 0 from <date of 1,265,536>…" while his hot child spends the upgraded (0, 0) funds today.
  - This also contradicts "the common case admitted without the flag" (3761), since this run needs the flag.
  - **Fix:** after "…of the first receivable epoch" (3764) add: "; in `upgrade`, when the hot branch is open at (0, 0), the note first says 'this kit's hot child spends the hot path at (0, 0) today', and 'the common case admitted without the flag' then does not hold". Mirror this in item (22).
- **M-2 (3767–3769, 1300, 1324): "(every deposit from then)" is too broad across epochs.**
  - That lock opens the hot path only for deposits to that epoch's slot-0 member.
  - A deposit handed out at a later epoch (`current` moves receiving forward) carries the lock shifted by e·Δ.
  - An heir reading the note would believe every later deposit is spendable immediately.
  - **Fix:** "(every deposit to this epoch's slot 0 from then)", and "(from then, every deposit to this epoch's slot 0 <M days> after it)". Mirror both in item (22) and in the vector's expected text at 3798–3799.
- **M-3 (3997–4001): the boundary should be "14 days or less", not "below 14 days".**
  - The open test counts "a block wait of 2016 blocks or fewer" as within the threshold (5245–5246).
  - `--min-lead 14` converts to exactly 2016 blocks (5550–5552), so a first receivable deadline exactly 2016 blocks out is admitted by the deadline guardrail and fires the test.
  - **Fix:** "At 14 days or less (2016 blocks at 600 s) the test without `hot` can fire…".
- **M-4 (4054, 4429, 5147): three more `--hot-child` vectors omit the mandatory history input and do not invoke "the usual mandatory arguments".**
  - The vectors are the r22 I2 refusal vector (`--hot @0 --hot-child H:24`), the §5c guardrail vector and the r27/r28 no-cold-owner-key vectors.
  - The history refusal (4754–4759) has no specified order against the refusals and warnings these vectors expect, so their expected outcomes are unreachable, or at best port-dependent.
  - **Fix:** add `--first-hot-child H` or `--first-hot-child A` to each, or add one sentence at 5089: "every `create`/`upgrade` vector with `--hot-child` takes the usual mandatory arguments, the history input `--first-hot-child <parent>` included, unless it says otherwise".
- **M-5 (3801–3802, 1324–1325): no vector exercises the positive "`--heir-holds-hot-path` is not needed here" warning, and the new vector's "no 'not needed' warning" is vacuous because the flag is not given.**
  - **Fix:** extend the three-seat vector: "the same with `--heir-holds-hot-path` admits no role, prints no 'hands the hot path' line, warns '`--heir-holds-hot-path` is not needed here', and issues the same kit". Mirror this in item (22).

## Nit

- **N-1 (1436–1438):** "an heir's role lists it only with `--heir-holds-hot-path` when…" can be read as "only when". Write "an heir's role that lists it needs `--heir-holds-hot-path` when…".
- **N-2 (3770–3773):**
  - M rounded down to whole days is "0 days" for any relative lock under 160 blocks. Such locks are common in the combined case, because the absolute lock keeps the path closed. Print M in hours below one day, or as "<M> blocks".
  - "N, M and the date are at 9 minutes per block" does not apply to time locks. Add: "a time lock's date is its own timestamp, and a time `older` is converted from its seconds".
- **N-3 (3766–3771):** the combined form is exact only as "the later of <date> and <M days> after each deposit", which is simpler and also covers deposits made between the tip and the date. The tie case (absolute lock = tip + M) is also undefined. Say "an absolute lock at least as late as the relative one prints 'from <date>'".
- **N-4 (3785, 1356):** the vector's sanity claim cites ff4732e, but r41 and this review verified it only at rust-miniscript 12.3.7. Either cite 12.3.7, or say that the claim was checked at ff4732e in the fold.
