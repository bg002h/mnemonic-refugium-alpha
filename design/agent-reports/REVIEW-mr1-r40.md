# REVIEW mr1 r40: adversarial re-review of the "Require a flag" fold and its r39 fold (d234456, 9112a17)

- **Scope:** `git diff 21a46be 9112a17`: `design/SPEC_refugium_mr1.md`, `design/agent-reports/FOLD-stress2-minors.md` and `design/agent-reports/REVIEW-mr1-r39.md`.
- **Checked against the whole spec:**
  - the base heir spend-today test: 660 s, the 2016 · 660 s threshold, `create`'s refusal and `upgrade`'s epoch-0 warning (§5c kits by role);
  - the every-seat rule (r21 N4) and the r21 I3 vectors;
  - the hot-seat test (rules 1–4) and the per-slot hot-path warning;
  - §5's first receivable epoch and deadline functions, §6's deadline guardrail and the (0, 0) sweep rule, and §7's tip check;
  - the owner-heir `--hot @0` preset, the §7 synopses, the flag prose and the kit notes;
  - §10, the status block with build item (22), and the disposition table.
- **Line numbers** refer to the spec at 9112a17.
- **Template parses** were checked with rust-miniscript 12 (Segwitv0, scratch crate).

## Counts

0 Critical / 1 Important / 3 Minor / 4 Nit

## r39 findings: fold check

| r39 | Where | Verdict |
|---|---|---|
| I-1 | 3687–3694, 3705–3708, 1285–1288 | Fixed. The rerun decides only where the test without `hot` passes. `upgrade`'s epoch 0 only warns, and the flag is neither needed nor admitted there. The vector was added (3869–3879); see M-2 for gaps in it. |
| M-1 | 3656–3657, 3687–3688 | Fixed. "No override" is scoped to the test without `hot`, and the flag to the rerun. |
| M-2 | 3681–3683, 4977–4978 | Fixed. The every-seat rule is checked first. |
| M-3 | 6096–6107 | The condition is fixed, but **the added vector's template is not valid miniscript** (I-1 below). |
| M-4 | 3712–3713 | Fixed. The "not needed" warning is now given for both `create` and `upgrade`. |
| M-5 | 8178–8181 | Fixed. See N-3 for the wording. |
| N-1 | 4916–4920 | Fixed. |
| N-2 | 3702–3705 | Fixed. |
| N-3 | 3694–3699, 3867–3868 | Fixed. |
| N-4 | 3714–3721 | Fixed. |

## Verified correct

- **The reduction claim (3694–3699).** §5a makes a `thresh` opaque (3174–3175), so the hot branch B can never sit under a threshold that combines it with another key. By hot-seat rules 1, 3 and 4, `@X` occurs only in B and B needs no outside key. So where the test without `hot` passes, the rerun fires exactly when B is open at slot 0. That is the per-slot warning's condition at the same epoch (4349–4356), and for `upgrade` both are also run at epoch 0 (2877–2879).
- **The r21 I3 `create` vector (3847–3868).** Seats: @0 = A, @1 = hot child, @2 = H.
  - `bob=heir:H,hot` leaves seat A unheld, so the every-seat rule passes.
  - The test without `hot` passes, because `after(1260000)` is far off at a 2026 tip.
  - The rerun fires through the unlocked leaf `pk(@1)`.
  - So these outcomes are all consistent: no suggestion of `hot` for `bob=heir:H`, a refusal naming the flag, the kit with the flag, and the slot-0 warning.
- **The `upgrade` vector's claims (3869–3879).**
  - At a tip past 1,260,000, epoch 0's heir leaf spends now, so the test without `hot` fires and `upgrade` only warns; the rerun does not decide there. The outcome is the same with or without the flag.
  - The first receivable epoch has D(e) = 1,260,000 + e·Δ ≥ tip + `--min-lead`. The default 30 days is 4,320 blocks (at 600 s, 5414–5416), which is more than 2016. So the test without `hot` passes there, and the rerun fires through `pk(@1)`.
  - **No acceptance flag is needed for the passed deadline.**
    - §6's (0, 0) rule (5545–5553) says `upgrade` "still issues the card" when a (0, 0) deadline has passed. `--accept-deadline` guards only produced hand-out members, and the first receivable epoch is by definition at least `--min-lead` out.
    - `--accept-set-end` is not needed: a height deadline function covers any horizon.
    - The first receivable epoch is at least 0, so the "epoch 0 must be valid" refusal does not apply.
    - The only possible exception is `--accept-tip`, depending on how the vector's tip is chosen (M-2).
- **Owner-heir `--hot @0` (4969–4978).**
  - The every-seat rule refuses `bob=heir:H,hot` with and without the flag.
  - The rerun would fire, since `pk(@0)` has no lock.
  - The kit note drops `hot` under both of its conditions.
- **The 2016 · 660 s claim for `older(5000)`.** A block wait above 2016 blocks is never "today" (3647–3648). So a hot branch locked by `older(5000)` is not open at slot 0, and the rerun passes, *given a parseable template* (I-1).
- **Bookkeeping.**
  - Both synopses carry the flag (5832, 6351).
  - `upgrade` inherits the flag's prose through "roles and kits … work exactly as in `create`" (6353–6359).
  - The flag prose (6236–6240) matches §5c.
  - §1a and §9 Q26 need no change: neither says an heir may list `hot` freely.
  - The status block (1218–1220, 1274–1306), build item (22), the disposition row and the DEFER-OWNER entry all agree with the body.

## Important

### I-1: The `older(5000)` vector's template does not typecheck (6101; build item (22) at 1299–1300)

**Where:** `wsh(or_d(and_v(v:pk(@0),older(5000)),and_v(v:pkh(@1),after(1260000))))`.

**The problem:**
- `or_d(X,Z)` requires X to be `Bdu`. `and_v(v:pk(@0),older(5000))` is `B` but neither `d` nor `u`.
- rust-miniscript refuses it: "fragment «or_d(…)» requires its left child be dissatisfiable".
- md1 therefore cannot carry this template, and `create` refuses it at parse, before any role check. None of the vector's stated outcomes (the rerun passes, no `hot` suggestion, the every-seat refusal with and without the flag) is reachable.
- Build item (22) requires ports to add this vector, so a port that follows the spec fails it at parse.
- The spec's own convention is violated too: "each vector template parses sane in rust-miniscript" (4347–4348). The template came verbatim from r39 M-3's suggested fix, so that suggestion was wrong.

**Fix:** at 6101, replace the template with the `or_i` form. It typechecks and is sane:

> `create "wsh(or_i(and_v(v:pk(@0),older(5000)),and_v(v:pkh(@1),after(1260000))))"`

This template still passes the hot-seat test for `@0`: B is the `or_i` alternative, whose leaves are `pk_k(@0)` and `older`, joined by `and_v` and the `v:`/`c:` wrappers. The equivalent `andor(pk(@0),older(5000),and_v(v:pkh(@1),after(1260000)))`, whose (X, Y) pair is the branch, also passes. Add "(parses sane in rust-miniscript ff4732e)" to the vector. No change to its outcomes is needed.

## Minor

- **M-1 (6096–6097; 1291–1293): the kit-note condition was not aligned with r39 I-1.** The note drops the `hot` suggestion when "the slot-0 test with the hot seat counted as held fires". After I-1, that rerun decides only where the test without `hot` passes.
  - At `upgrade` epoch 0 past the heir deadline, the hot-held test fires *because of the heir's own path*. So for `bob=heir:H` on a template whose hot branch is locked beyond 2016 · 660 s, the note withdraws a `hot` suggestion that would be admitted with no flag.
  - The note also never says which epoch counts in `upgrade`.
  - **Fix:** "in an heir's kit whose rerun (§5c: the slot-0 test with the hot seat counted as held, at an epoch tested where the same test without `hot` passes) fires, or whose role with `hot` would hold every seat …". Mirror this in item (22)'s "whose rerun fires".
- **M-2 (3869–3879): the `upgrade` vector is underdetermined.** Four inputs are left to the port:
  - The md1's `@1` key must be child 24/i of A at the index `upgrade`'s search takes. `upgrade` uses the same `--hot-child` search as `create` (4580), so any other `@1` fails the (0, 0) decode check.
  - The mandatory history input for `--hot-child` (r28, 4579–4581) is not named, for example `--first-hot-child A`. The older(5000) vector (6101–6103) needs one too.
  - The tip must be a `--height` past 1,260,000 with a `--time` extrapolated at 600 s from the release's tip anchor (5785–5790). Otherwise the vector needs `--accept-tip`, and its "an heir's default scan may not reach…" print.
  - The vector relies on the default `--min-lead`. Below about 15 days, the test without `hot` also fires at the first receivable epoch, and `upgrade` refuses with no override.
  - **Fix:** name all four in the vector.
- **M-3 (3700–3701, 6093): the note's slot list can now be empty.** "this kit's hot child spends the hot path at slots <s…>" prints wherever the role keeps `hot`. After the ruling, the common case admitted without the flag is one where the rerun passes: the hot branch is locked beyond 2016 · 660 s at slot 0. When, in addition, no row s ≥ 1 opens it, the list is empty. Fix: "…at slots <s…>" when the list is non-empty; otherwise "…spends the hot path <N days> after each deposit at slot 0 and the cheap hot wallet today" (N at 9 minutes per block, rounded down, as elsewhere).

## Nit

- **N-1 (3859):** "with `bob=heir:H,hot` alone `create` refuses" reads as if Bob lists nothing else. Write "without `--heir-holds-hot-path`, `create` refuses".
- **N-2 (3861–3866, 3878–3879, 4973–4978, 6105–6107): the vectors omit the flag's two prints.**
  - When the flag admits Bob (the `create` and `upgrade` vectors), expect "`--heir-holds-hot-path` hands the hot path to heir bob" and no "not needed" warning.
  - The owner-heir and older(5000) runs with the flag are refused by the every-seat rule. State whether a refused run still prints "`--heir-holds-hot-path` is not needed here". Suggestion: it does not, since the refusal already names the rule.
- **N-3 (8178–8181):** the sentence chains "which also lets the heir spend it and the hot path today (§1a, §5c), which needs …". Replace with: "…and the hot path when it is open; listing `hot` needs `--heir-holds-hot-path` when the hot path spends at slot 0 today (§5c, r39 M-5)."
- **N-4 (4918–4919):** "needs `--heir-holds-hot-path` when the hot seat spends at slot 0 today" omits "where the heir's own seeds do not" (r39 I-1). Add it, or point to §5c for the exact condition.
