# REVIEW mr1 r41: adversarial re-review of the r40 fold (1af5fe1)

- **Scope:** `git diff 9112a17 1af5fe1`, which folds `design/agent-reports/REVIEW-mr1-r40.md` into `design/SPEC_refugium_mr1.md`.
- **Checked against the whole spec:**
  - §5c kits by role: the heir spend-today test, the rerun, the flag's prints, and the out-of-scope cases;
  - the hot-seat rules 1–4, the per-slot hot-path warning, the `--hot-child` search, the floor and the mandatory history input;
  - §6: the deadline guardrail, the `--min-lead` conversion and the (0, 0) sweep rule;
  - §7: the tip/anchor check, `upgrade`'s synopsis and "works exactly as in `create`", the kit notes and the flag prose;
  - §10's hot-wallet paragraph, the status block with build item (22), and the r21 I3, owner-heir and `older(5000)` vectors.
- **Scan:** every occurrence of `--heir-holds-hot-path`, of "lists `hot`" and of `,hot` in the spec was checked against the owner ruling ("Require a flag", 2026-09-29).
- **Line numbers** refer to the spec at 1af5fe1.
- **Template parses** were checked with rust-miniscript 12.3.7 (Segwitv0, offline scratch crate):
  - the new `or_i(and_v(v:pk(A),older(5000)),and_v(v:pkh(B),after(1260000)))` parses and is sane;
  - the old `or_d` form fails with "requires its left child be dissatisfiable", which confirms r40 I-1;
  - `or_i(and_v(v:pk(A),after(1300000)),and_v(v:pkh(B),after(1260000)))` is also sane. It is the witness for I-1 below.

## Counts

0 Critical / 1 Important / 4 Minor / 2 Nit

## r40 findings: fold check

| r40 | Where | Verdict |
|---|---|---|
| I-1 | 6145–6157, 1305–1306 | Fixed. The `or_i` template typechecks and is sane (re-verified). The hot branch is an `or_i` alternative, so it passes hot-seat rules 2–4. `older(5000)` is more than 2016 blocks, so the rerun passes. |
| M-1 | 6140–6143, 1293–1294 | Fixed. The condition matches §5c 3708–3714. |
| M-2 | 3900–3911, 6149–6151 | Fixed, with residual gaps: see M-3, N-1 and N-2. Also, the r21 I3 `create` vector and the owner-heir vector still lack the history input (M-4). |
| M-3 | 3716–3725, 6139–6140, 1295–1297 | Fixed in form, but the empty-list print is wrong for absolute locks (I-1), and its interaction with the new no-`--hot` print is unresolved (M-1). |
| N-1 | 3885–3886 | Fixed. |
| N-2 | 3893–3895, 3917–3919, 3736–3739, 5019–5021, 6155–6157 | Fixed for the every-seat case. The same rationale was not applied to the other no-override refusal (M-2). |
| N-3 | 8227–8230 | Fixed. "it" is the cheap wallet, which is correct. |
| N-4 | 4958–4960 | Fixed. |

## The fold's three extra changes

1. **The every-seat case was removed from the "not needed" list (3733–3739).**
   - This is correct and consistent with 5019–5021, 6155–6157 and item (22) at 1292 ("not on a run the every-seat rule refuses").
   - The every-seat refusal refuses the whole run and is independent of the epoch, so no run can both be refused by it and reach the warning.
   - The remaining list is incomplete in the other direction: see M-2.
2. **The child-index hedge "i = 0 unless that child's letter is taken" (3902–3903).**
   - This is correct in substance. `--first-hot-child A` gives an empty floor (4646–4648), so the search takes the first index whose letter is free.
   - The hedge does not say what i is when index 0 is taken, and "taken on the card" is narrower than the free-letter rule, which also excludes the parent's letter when no seat uses it (4998–5003). Here the parent's letter is seat @0's, so the result is the same. See N-1.
3. **The new print for `--hot-child` without `--hot` (3725–3726).**
   - It is consistent with the out-of-scope paragraph (3742–3744) and with §10 8219–8220 (`--hot-child` alone makes only the cheap wallet).
   - Its precedence against the empty-list form is not defined.
   - It is not mirrored in the §7 note or in item (22). See M-1.

## New vector inputs (3900–3911)

- **`--height 1270000` and `--time` extrapolated at 600 s from the tip anchor.**
  - The anchor check (5827–5835) extrapolates "at 10 minutes per block" with a 180-day margin and refuses a height below the anchor. So an exactly extrapolated time passes, and 1,270,000 is above any 2026 mainnet anchor.
  - `--accept-tip` and its print are correctly absent.
  - The date is before 2038, so the time-bound rules do not apply.
  - See N-2 on reproducibility.
- **`--first-hot-child A` on `upgrade`.**
  - It is admissible: the md1 input is not an mr card, so no given input contradicts the attestation (4649–4653).
  - It is the mandatory history input (4619–4622).
- **Default `--min-lead` of 30 days.**
  - 30 days is 4,320 blocks at 600 s (5457–5459), which is more than 2016. So the test without `hot` passes at the first receivable epoch, and the rerun fires through `pk(@1)`.
  - The "below about 15 days" clause is off: see M-3.
- **Epoch 0 past `after(1260000)`.**
  - The test without `hot` fires, and `upgrade` only warns (3676–3680) and still issues the card (§6, 5590–5597).
  - No flag is needed or admitted. This is consistent with item (22) and with 3730–3732.

## Empty-slot-list print: §5c, §7, item (22)

- §5c (3716–3725) and item (22) (1295–1297) agree on the form.
- §7 (6139–6140) defers to §5c ("replaced as in §5c's print when that list is empty"). That is consistent for a card with `--hot`, but I-1 applies to all three places, and M-1 applies to §7 and (22).

## `--heir-holds-hot-path` scan

- No remaining contradiction with the ruling was found in:
  - §1a (1390–1402);
  - the history blocks (186–188 and 236–240; these are historical);
  - 3651–3655, 4155, 4958–4960 and 5012–5021;
  - §7's flag prose (6285–6289);
  - both synopses (5875, 6400);
  - `upgrade`'s inheritance (6401–6408);
  - §10 (8226–8230).
- The residual issues are M-2 (the warning on a refused run) and M-4 (the flag's vectors being unrunnable as written).

## Important

### I-1: The empty-list print "…<N days> after each deposit at slot 0" is false whenever the hot branch carries an absolute lock (3720–3725; mirrored at 6139–6140 and 1295–1297)

**The problem:**
- Hot-seat rule 3 (4364–4366) allows `after` in the hot branch B.
- §6's deadline guardrail (5576–5579) refuses any hand-out whose absolute lock is closer than `--min-lead`. So at the first receivable epoch, any `after()` on the hot branch is at least 30 days out. The branch is therefore **never** open at slot 0, the rerun passes, no flag is needed, and, when no row s ≥ 1 opens it, the slot list is empty.
- So every template with an absolute lock on its hot branch lands in the new empty-list form. An example is `wsh(or_i(and_v(v:pk(@0),after(<D>)),and_v(v:pkh(@1),after(1260000))))`, which is sane in rust-miniscript 12.3.7.
- For such a template, "spends the hot path <N days> after each deposit at slot 0" is wrong:
  - the path opens at a fixed height or date, for every deposit at once;
  - it opens at no fixed delay after each deposit;
  - a later deposit waits less.
- A port cannot compute a single N from the text (from which deposit? at which epoch?). The kit note also misleads the heir about when they hold the funds: from that date, the hot path spends every slot-0 deposit.
- The same flaw exists for a branch combining `older` and `after`, where the opening is the latest of the two.

**Fix:** at 3720–3725, replace the empty-list clause with:

> when it is empty, the common case admitted without the flag, it prints "this kit's hot child spends the hot path at slot 0 <after N days | from <date>> for a deposit at tip <height>, and the cheap hot wallet today", where the opening is the hot branch's at slot 0 of the first receivable epoch for a deposit at the tip (the latest of its locks: a relative lock counted from the deposit, an absolute one at its height or time), "from <date>" when an absolute lock is the latest, then adding "(every deposit from then)", N at 9 minutes per block, rounded down, as elsewhere (r40 M-3, r41 I-1)

Then:
- at 1295–1297, change the quoted form to "… at slot 0 <after N days | from <date>> for a deposit at tip <height> …";
- §7 at 6139–6140 needs no text change beyond what M-1 adds.
- Add a vector: the `after()` hot-branch template above with `bob=heir:H,hot` and no flag. This role holds only H and the hot seat, and seat @0 is the hot seat, so to avoid the every-seat refusal use a three-seat template, e.g. `tr(UNSPENDABLE(liana),{pk(@0),{and_v(v:pk(@1),after(<D>)),and_v(v:pk(@2),after(1260000))}})` with `--hot @1`. It is admitted without the flag and prints the "from <date>" form.

## Minor

- **M-1 (3716–3726; 6134–6140; 1295–1297): the no-`--hot` print has no defined precedence and is not mirrored.**
  - Precedence: on a card with `--hot-child` but no `--hot` there is no hot path, so "that list of slots" is empty and both the empty-list form and the no-`--hot` form apply.
  - §7: the cheap-wallet suggestion ("…spends the hot path at slots <s…>, every deposit there, and this wallet today") only gains the empty-list substitution. On a no-`--hot` card it would therefore name a hot path that does not exist, with an undefined N.
  - Item (22) omits the no-`--hot` print.
  - **Fix:** in §5c, write "on a card with `--hot`: … non-empty …; empty …; on a card with `--hot-child` but no `--hot`, 'this kit's hot child spends the cheap hot wallet today'". At 6139–6140 add "and, on a card without `--hot`, 'which puts child <len>/<i>'s own ms1 plate here and spends this wallet today'". In (22) add "and the no-`--hot` form ('this kit's hot child spends the cheap hot wallet today')".
- **M-2 (3733–3739): the "not needed" warning still fires on a `create` run refused with no override by the test without `hot`.**
  - That case is still in the "admits no role" list ("is decided by the test without `hot`"). In `create`, and at `upgrade`'s first receivable epoch, that decision is always a no-override refusal.
  - r40 N-2's rationale ("the refusal already names the rule") applies equally.
  - **Fix:** "a run refused by the every-seat rule or by the test without `hot` prints no such warning"; mirror this in item (22) at 1292 ("not on a refused run").
- **M-3 (3909–3911): "below about 15 days the test without `hot` fires at the first receivable epoch too" is wrong on two counts.**
  - The heir path's lock is a height, so the threshold is 2016 blocks, with no 660 s conversion. `--min-lead` converts to blocks at 600 s (5457–5459), so the bound is 14 days, not about 15.
  - Below that bound the test fires only when the first receivable deadline also falls within 2016 blocks of the tip, which depends on Δ.
  - **Fix:** "below 14 days (2016 blocks at 600 s), the test without `hot` can fire at the first receivable epoch too, when that epoch's deadline is within 2016 blocks of the tip, and `upgrade` then refuses with no override".
- **M-4 (3871–3872 and 4995–4997): the flag's r21 I3 `create` vector and the owner-heir vector still omit the mandatory history input.**
  - "The usual mandatory arguments" (defined at 4997–5001, r23 N3) predates r28 and does not include the history input. The fold itself treats it as extra by adding `--first-hot-child A` to the `older(5000)` vector (6150).
  - Both vectors therefore hit "seed A's hot-child history is missing" (4665–4669) before any role check. That makes the flag's refusal, the kit with the flag, the "hands the hot path" print and the every-seat refusal all unreachable as written.
  - **Fix:** add `--first-hot-child A` to both commands, or add "and the history input (`--first-hot-child A` in these vectors, r28)" to the definition at 4998–5001.

## Nit

- **N-1 (3899–3903): two inputs are still loose.**
  - The hedge reads as if i were either 0 or unspecified. Write "the first index whose child's letter is free (neither A, the parent's, nor H), i = 0 when child 24/0's is".
  - "a delta" is unnamed. Name one (e.g. `--delta-blocks 52560`), so that the first receivable epoch is fixed and `--small-delta` (2559) cannot enter.
- **N-2 (3905–3907): the vector's `--time` follows "the release's tip anchor", which each release refreshes (5838–5840).**
  - The vector's input and its printed dates ("tip = <height>, ≈ <date>" and the deadline dates) therefore change per release. No verdict changes, because the card is height-only.
  - Add: "its printed dates follow the anchor; no verdict depends on them".
