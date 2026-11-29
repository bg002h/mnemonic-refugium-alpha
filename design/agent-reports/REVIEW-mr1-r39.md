# REVIEW mr1 r39: adversarial review of the owner-ruling fold for FUNDS I5 (d234456)

- **Scope:** `git diff 21a46be d234456`: `design/SPEC_refugium_mr1.md` (+74/−15) and `design/agent-reports/FOLD-stress2-minors.md`. The fold applies the owner ruling of 2026-09-29, "Require a flag", to stress-2 FUNDS I5 / VERIFY-A V7. Each edit was checked against the whole spec:
  - the heir spend-today test (§5c kits by role, 660 s one-sided rate, E28 §1, r35 M-7);
  - the every-seat rule (r21 N4) and the r21 I3 exception and vector;
  - the hot-seat test and the per-slot hot-path warning (§5c, Q25, stress-2 I9, r36 N-4);
  - `upgrade`'s epoch-0 rule (§5 "first receivable epoch", §5c) and rows s ≥ 1 (r23 M6), with migration (§7a, Q22);
  - the §7 `create`/`upgrade` synopses, the §7 kit notes, §1a, §10 and §9 Q26;
  - every "heir" + "hot" mention in the body (lines > 1300).
- Line numbers refer to the spec at d234456.

## Counts

0 Critical / 1 Important / 5 Minor / 4 Nit

## Verified correct

- **`owner-heir --hot @0` (4903–4914).** The preset is `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))` (5807). With `--hot @0`, seat @0 is the hot child and seat @1 is H.
  - `bob=heir:H,hot` holds both seats, with the hot seat counted as held because Bob lists `hot` (r21 N4, 3607–3609). So the every-seat rule refuses it. That rule has no override, and the flag's text excludes it (3667–3668), so the role is refused with and without the flag. **The stated outcome is correct.**
  - The hot branch `pk(@0)` has no lock, so the rerun fires. Bob's note therefore drops the `hot` suggestion. This is also correct: before this commit the note suggested a role that is always refused.
- **The r21 I3 vector (3797–3816).** The seats are @0 = A, @1 = hot child, @2 = H.
  - `bob=heir:H,hot` leaves seat A unheld, so the every-seat rule passes.
  - The base test passes: `after(1260000)` is far above any 2026 tip.
  - The rerun fires, because the hot branch `pk(@1)` has no lock.
  - So the refusal without the flag, the kit with the flag, and "slot 0 in the list" are all consistent.
- **The rate and threshold.** The rerun uses 660 s and 2016 · 660 s, like the base heir test (r35 M-7) and the per-slot hot-path warning (4296–4299, r36 N-4). This is consistent with E28 §1 and Q6: the one-sided tests keep 660 s.
- **Monotonicity.** By hot-seat rules 3 and 4 (4259–4270), the hot key sits alone in a key-only branch. So the rerun fires exactly when the base test fires or the hot branch is open at slot 0. The refusal text "through the hot child" is accurate whenever the base test passes (see I-1 for when it does not).
- **Synopses and bookkeeping.**
  - `--heir-holds-hot-path` appears in both synopses (5768, 6278) and in the `create` prose (6164–6167). `upgrade` inherits it through "work exactly as in `create`".
  - The status block (1219–1220, 1274–1290) and the disposition table row and DEFER-OWNER item are consistent with the spec text.
- **Migration.** Slot 0 is the whole template (5263–5265), so no row can switch the hot path `off` at slot 0. Migration never moves funds under this test's scope. It adds no new interaction.

## Important

### I-1: `upgrade` at epoch 0 contradicts the base rule, and its refusal message is wrong

**Where:** 3633–3636 and 3660–3670.

**The problem:**
- The base heir test at `upgrade`'s epoch 0 **only warns**. The spec calls a passed heir deadline "a main use case" (§6).
- The new text says the hot-held rerun runs at `upgrade` "epoch 0 included". It also says the flag "admits no heir role whose seeds fire the test without `hot`, which **stays refused with no override**".
- The rerun can only fire more often than the base test. So at epoch 0 of an upgraded wallet whose heir deadline has passed, any heir listing `hot` gets one of two readings:
  - (a) Literal reading: the role is refused with no override. `bob=heir:H` alone would only warn, yet adding `hot` becomes impossible, even though the heir already spends every epoch-0 UTXO through their own path.
  - (b) Other reading: the rerun fires, and the printed refusal says the kit "would spend deposits at slot 0 today **through the hot child**: rerun with `--heir-holds-hot-path`". That is false: the heir's own path spends them, and the flag's text says it cannot admit this role.

Either way a port has to guess, and neither reading follows the owner's ruling, which targeted the hot path only. A port that implements the text literally breaks the main `upgrade` use case for heirs who hold the hot child.

**Fix:** replace "which covers `hot` alone … no override" (3661–3662) with:

> which covers `hot` alone: the rerun decides only where the test above, without `hot`, passes at the same epoch. An heir role whose seeds fire that test without `hot` is handled by that test alone: refused with no override by `create`, and at `upgrade`'s epoch 0 only warned (above), with no flag needed or admitted for its `hot`.

Then change 3665–3667 to:

> `upgrade` runs the same rerun and needs the same flag, epoch 0 included, where the test without `hot` passes, since the hot path is the owner's today and not a passed heir deadline (*default*).

Add a vector: the r21 I3 template upgraded at a tip past `after(1260000)`, with `bob=heir:H,hot`. Epoch 0 prints only the base warning, with or without the flag. At the first receivable epoch the rerun decides as in `create`.

## Minor

- **M-1 (3610–3611, 3632, 3660): "no override" versus "the only override of this test".** The rerun is described as "the slot-0 test above a second time". So "This refusal has **no override**" (3632) and "the only override of this test" (3660) contradict each other on a plain reading. The parenthetical at 3610–3611 also carves an exception into a test whose own refusal still reads "no override".
  - Fix at 3632: "This refusal (the heir's seeds, `hot` set aside) has **no override**."
  - Fix at 3660: "the only override of this **rerun**".
- **M-2 (3656–3660, 4910–4914): which refusal prints first is unstated.** In `owner-heir --hot @0`, both the every-seat rule and the rerun fire. If a port checks the rerun first, it prints "rerun with `--heir-holds-hot-path`", and the rerun is then refused by the every-seat rule. The vector expects the every-seat refusal, but no text says so. Fix: "The every-seat rule is checked first; a role it refuses never gets the rerun's message."
- **M-3 (6031–6035): the note can still suggest `hot` where the every-seat rule refuses it.** The note drops the `hot` suggestion only when the rerun fires. Take a custom template where the heir's seeds plus the hot seat are every seat, and the hot branch is locked at slot 0 beyond 2016 · 660 s, for example `wsh(or_d(and_v(v:pk(@0),older(5000)),and_v(v:pkh(@1),after(1260000))))` with `--hot @0`. There the rerun passes, the note still suggests `…,hot`, and `create` refuses that role. Fix: extend the condition to "whose slot-0 test with the hot seat counted as held fires, **or whose role with `hot` would hold every seat (r21 N4)**", and add the vector above.
- **M-4 (3669–3670): the "not needed" warning is only stated for `create`.** Only `create` is named as printing "`--heir-holds-hot-path` is not needed here", while build impact (22) says "warning when the flag is unused" for both commands. Fix: "`create` and `upgrade` warn …".
- **M-5 (8104–8106): §10 still describes `hot` in an heir kit without the flag.** It says "unless that heir's role lists `hot`, which also lets the heir spend it and the hot path today", with no mention of the new gate. Fix: append "(which needs `--heir-holds-hot-path` when the hot path spends at slot 0 today, §5c)".

## Nit

- **N-1 (4855–4858): unclear subject in the edited sentence.** After the inserted clause, "it prints for a parent that a **co-signer** lists …" now reads as if `hot` prints it. Fix: end the sentence after "(kits, above; owner ruling 2026-09-29)." and start "`create` prints for a parent that a co-signer lists …".
- **N-2 (3660): the flag covers every heir at once.** One flag admits every heir role listing `hot` in the run. Fix: when it admits any role, print "`--heir-holds-hot-path` hands the hot path to heir <name>" once per admitted role.
- **N-3 (3652–3656): state what the rerun reduces to.** By hot-seat rules 3 and 4, where the base test passes, the rerun fires exactly when the hot branch is open at slot 0. That is the same condition as the slot-0 per-slot hot-path warning (4293–4299). Saying so lets ports share the code and lets the vectors cross-check.
- **N-4 (scope): state that the other cases are out of scope on purpose.** The rerun looks at slot 0 of the template only. So two cases need no flag, although the kit note still names them:
  - an heir listing `hot` on a card with `--hot-child` but no `--hot`: that heir holds only the cheap wallet today;
  - an heir listing `hot` where only a row s ≥ 1 opens the hot path (such rows already need `--open-slot` or consent).

  Add one sentence saying both are outside the ruling on purpose, so a later review does not flag them as gaps.
