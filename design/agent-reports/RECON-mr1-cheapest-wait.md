# RECON-mr1-cheapest-wait: the cheapest spelling of each add-wait / add-deadline rewrite

Date: 2026-10-05. Read-only recon. Nothing committed.

- **Inputs:**
  - `design/SPEC_refugium_mr1.md` §5a, "**Adding a wait**" and "**Adding a deadline**";
  - `design/agent-reports/RECON-mr1-no-bare-01.md`.
- **Owner's constraint:** no bare `0`/`1` in the text. Sugared `t:`, `l:`, `u:` and `and_n` are allowed (Coldcard EDGE accepts them).
- **Harness:** `scratchpad/cheapest/harness/` (`src/main.rs`, `analyze.py`, `rule.py`). It uses rust-miniscript **=12.3.7**, built offline. RECON-mr1-no-bare-01 §4 showed that 12.3.7 and md-codec's pin ff4732e give identical types, sanity and lifted policy.
- **Coldcard check:** Coldcard 6.6.1X's own `shared/miniscript.py`, via `scratchpad/nobare/ccpy/cc_check.py`.
- **Outputs:**
  - `harness/out.txt`: every row, with the type-error texts;
  - `harness/summary.psv`: per-scenario witness deltas;
  - `harness/rule_out.txt`: the rule applied to every group;
  - `cheapest/cc_out_long.txt` and `cheapest/cc_vs_rust.txt`.

## TL;DR

1. **`tv:L` → `n:L` is a free, context-free win.** Here L is `older(v)` or `after(D)`.
   - The two spellings have **identical types** in every one of the 988 valid A- and B-site members tested.
   - Both have an empty satisfaction.
   - `n:L` is 1 byte smaller and has the same op count.
   - So every rewrite that writes `tv:L` today can write `n:L`. That costs nothing and needs no check: it is valid and sane wherever today's form is.
2. **The or_d-X site (A).**
   - Use `andor(X,L,Z)` when the member type-checks with it. Otherwise use `andor(X,n:L,Z)`.
   - Plain `L` differs from `n:L` only in `u`. It was never valid-but-insane: across 500 groups it was either SANE or a type error ("not a unit").
   - So the choice is a pure BIP 379 type check.
   - Savings per spend: −2 B (−0.5 vB) where no ancestor needs `u`; −1 B (−0.25 vB) where one does.
3. **The and_n site (B), for B, u, e units.** This is where the real savings are.
   - **Positions that do not need `d`:** the and_v forms are sane and have the same paths, −5 or −6 B (−1.25/−1.5 vB). These are the top of a script or leaf, the Z of `or_d`, the Y/Z of `andor`, the children of `and_v` and `and_b`, and a child of `or_i`.
   - **Positions that need `d`:** −1 or −2 B, plus up to −34 B on the dissatisfying path for `pkh` (via `j:`).
   - Today's spec picks the and_n form from the unit's type alone, so it always pays the full `NOTIF 0 ELSE … VERIFY 1 ENDIF` overhead.
4. **The or_c-X site (C), `andor(X,v:L,Z)`:** no cheaper equivalent was found. Every alternative tried costs +3 B.
5. **The and_v form (V), `and_v(v:L,X)`:** `and_v(v:X,L)` saves 1 B when X ends in an opcode with a VERIFY form (`CHECKSIG`, `CHECKMULTISIG`, `EQUAL`, `NUMEQUAL`). Otherwise there is no saving.
6. **add-deadline (D) is identical.** Across all 651 paired groups, `after(1325536)` gives the same status, pick, script delta, witness delta and type as `older(144)`.
7. **The proposed rule** (§4) has been checked on 1,302 groups:
   - it **never** loses a member that today's form makes sane (0 lost);
   - it is **never worse than today on any spending scenario** (0 violations over every key-subset × lock-met/unmet scenario);
   - its pick is **never Pareto-dominated** by another tested candidate.
   - In 90 groups it also makes a sane member where today's form is malleable or a type error. That is a capability gain, and it changes the set of rows the row check refuses (§6).
8. **Coldcard 6.6.1X accepts every rust-SANE text** (5,368 of 5,368) and every composite pick.
9. **Scale.** The savings are real but small: at most 1.5 vB per spend, except the `pkh` dissatisfaction path, about 8.5 vB. Any change of spelling **changes member scripts and addresses**. It must be frozen per card version and all add-wait vectors re-cut (§6).

## 1. Method

**Sites.** The table gives each site, today's spelling, and the candidates measured.

| site | today | candidates measured |
|---|---|---|
| **A**: X of `or_d(X,Z)` | `andor(X,tv:L,Z)` | `andor(X,n:L,Z)`, `andor(X,L,Z)`, `or_d(and_n(X,n:L),Z)`, `or_d(nj:and_v(v:X,L),Z)` |
| **B**: and_n form (B, u, e unit) | `and_n(X,tv:L)` | `and_n(X,n:L)`, `and_n(X,L)`, `nj:and_v(v:X,L)`, `j:and_v(v:X,L)`, `and_v(v:X,L)`, `and_v(v:X,n:L)`, `and_v(v:L,X)` |
| **C**: X of `or_c(X,Z)` | `andor(X,v:L,Z)` | `or_c(and_n(X,n:L),Z)`, `or_c(nj:and_v(v:X,L),Z)` |
| **V**: and_v form | `and_v(v:L,X)` | `and_v(v:X,L)`, `and_v(v:X,n:L)` |

**Locks.** `L` is `older(144)` and `after(1325536)`.

**Units X.**

- wsh: `pk(A)`, `pkh(A)`, `multi(2,A,B,C)`, `thresh(2,pk(A),s:pk(B),s:pk(C))`, `and_b(pk(A),s:pk(B))`, `n:pk(A)`.
- tr: the same, with `multi_a(2,A,B,C)` in place of `multi`.
- V units:
  - `and_v(v:pk(A),older(4032))`;
  - `and_v(v:pkh(A),after(1400000))`;
  - `and_v(v:multi(2,A,B,C),older(4032))` (wsh) or `and_v(v:multi_a(…),older(4032))` (tr);
  - `thresh(2,pk(A),s:pk(B),sln:older(4032))`.

**Z values for A.** `pk(W)`, and the M15 non-`u` Z `and_v(v:pkh(H),after(1325536))`.

**Positions.** Each split or unit was placed in 22 B-typed parent positions:

- top;
- or_d X and Z; or_c X;
- or_b X and Z (under `a:`);
- thresh: first child, `a:` child, `s:` child;
- andor X, Y and Z; and_n X;
- and_b X and Y; and_v X and Y;
- or_i X;
- `l:` and `j:` under the Z of `or_d`;
- `or_i` and `u:` under the X of `or_d`.

For C there are 6 V-typed positions: `t:`, and_v X, or_c Z, andor Y and Z (V), and or_i (V).

**Measured for each candidate member:**

- the type (base, z/o/n/d/u, then e/f/s/m) and `sanity_check()`;
- whether the lifted policy (normalized, sorted) equals today's ("same paths");
- `script_size()` and `max_satisfaction_size()`;
- the **exact witness of every spending scenario**:
  - all 2^k subsets of the keys, × older met/unmet × after met/unmet;
  - each witness made by rust-miniscript's non-malleable `satisfy()`;
  - real keys, low-R ECDSA signatures (72 B) and 64 B Schnorr signatures;
  - total witness bytes counted, including the script (wsh) or the script plus the control block (tr).

Satisfiability per scenario was **identical** to today's form for every valid candidate (0 `SCEN-DIFF`, 0 `DIFF-PATHS`).

**Coldcard.** All 8,287 distinct texts went through Coldcard's parser, with the checks `descriptor.py` applies.

## 2. Results by site

The cells are status and saving. S = sane, m = valid but malleable, T = type error. Savings are script bytes, which are also bytes on every spending path, because the script is in the witness. The `older(144)` and `after(…)` results are identical, so one table serves both.

### 2a. Site A (or_d X): `L` vs `n:L` vs today's `tv:L`

The pattern is the same for every X in wsh and tr (pk, pkh, multi/multi_a, key-only thresh, and_b, n:pk):

```
position     today  n:      plain   rule picks
top          S      S -1    S -2    plain  -2
or_d.X       S      S -1    T       n:     -1    (or_d X needs u)
or_d.Z       S      S -1    S -2    plain  -2
or_c.X       S      S -1    T       n:     -1
or_b.X/.Z    S      S -1    S -2    plain  -2    (or_b needs d,e; not u)
thresh.X1/a: S      S -1    T       n:     -1    ("sub-fragment 0 is not a unit")
andor.X      S      S -1    T       n:     -1
and_n.X      S      S -1    T       n:     -1
andor.Y/.Z   S      S -1    S -2    plain  -2
and_b.X/.Y   S      S -1    S -2    plain  -2
and_v.X/.Y   S      S -1    S -2    plain  -2
or_i.X       S      S -1    S -2    plain  -2
l:@or_d.Z    S      S -1    S -2    plain  -2
or_i/u:@or_d.X  m   m       T       none (malleable before and after)
```

Counts:

- (today, n:, plain) = (S,S,S) ×308, (S,S,T) ×144, (m,m,T) ×48;
- plain is never `m` where `n:` is `S`;
- `max_satisfaction_size` is unchanged (+0) for every pick.

**Spending effect.** Plain `older` leaves `<v>` on the stack instead of `1`. The member is no longer `u`, but a lone B at the top is consensus-valid: CLEANSTACK leaves one true element in both segwit v0 and tapscript. Dissatisfaction, malleability (e/f/s/m) and timelocks are unchanged.

**Alternatives.** `or_d(and_n(X,n:L),Z)` and `or_d(nj:and_v(v:X,L),Z)` cost +3 B. The one exception is the trade-off in §5.

**M15 card**, `wsh(andor(pk(K),<wait>,and_v(v:pkh(H),after(1325536))))`. Its Z is not `u`, so the andor is never `u` and plain is always valid:

```
today  Bfsm SANE size 72 maxsat 108  andor(pk(K),tv:older(3),and_v(v:pkh(H),after(1325536)))
n:     Bfsm SANE size 71 maxsat 108  same paths, every scenario -1 B
plain  Bfsm SANE size 70 maxsat 108  same paths, every scenario -2 B   <- pick (-0.5 vB/spend)
```

Coldcard 6.6.1X accepts all three.

### 2b. Site B (and_n form): the rule's pick and its saving

For each cell, the first figure is the script saving. A range after it is the total-witness saving, where the dissatisfying path saves more.

wsh, `older(144)`:

| position | pk | pkh | multi | key-thresh | and_b | n:pk |
|---|---|---|---|---|---|---|
| top, or_d.Z, andor.Y/Z, and_b.X/Y, and_v.Y, or_i.X, l: | and_v(v:X,L) −6 | and_v(v:X,L) −6 | and_v(v:X,L) −6 | and_v(v:X,L) −6 | and_v(v:L,X) −5 | and_v(v:L,X) −5 |
| and_v.X (`v:` above) | and_v(v:L,X) −6 | −6 | −6 | −6 | −5 | −5 |
| or_d.X, andor.X, and_n.X, or_c.X, thresh.X1/a: (need d, u, e) | nj:and_v −1 | nj:and_v −1 (dissat −35) | nj:and_v −1 (dissat −3) | and_n(X,n:L) −1 | and_n(X,n:L) −1 | and_n(X,n:L) −1 |
| or_b.X/Z (need d, e; not u) | j:and_v −2 | j:and_v −2 (dissat −36) | j:and_v −2 (dissat −4) | and_n(X,L) −2 | and_n(X,L) −2 | and_n(X,L) −2 |

tr is the same, with these differences:

- for `multi_a` and key-only `thresh`, the d positions take `and_n(X,n:L)` −1 or `and_n(X,L)` −2, because `j:` needs X to be `n`;
- the `pkh` dissatisfaction path saves −34 or −35 B.

Why the figures come out as they do:

- **−6 vs −5.** The `v:` merges into X's last opcode (CHECKSIGVERIFY and the like) when X has a VERIFY form. This applies to pk, pkh, multi, multi_a and key-only thresh. It does not apply to `and_b` (BOOLAND) or `n:pk` (0NOTEQUAL).
- **The `j:` forms.** The dissatisfaction becomes one empty element instead of X's own: `pkh` saves its pubkey push of 34 B, and `multi` k-of-n saves k bytes. This is strictly better on the dissatisfying path and equal on the satisfying one. They exist only for `n`-typed X (pk, pkh, multi, and_b, n:pk); a key-only `thresh` or `multi_a` fails with "j: … input of size zero".
- **`and_v(v:X,n:L)`** is chosen only where `and_v(v:X,L)` is valid but **malleable** because it lacks `u`, while the `f` property still matters. These are the `u:`/`or_i` positions under the X of `or_d`, which are malleable today, so they are gains (§6).

Gained groups (today m or T, the rule finds S): 90.

- **wsh and tr, older and after:**
  - `or_d(pk(P),j:#)` becomes valid with `and_v(v:X,L)` (`and_n` drops `n`);
  - `or_d(or_i(#,pk(P)),pk(Q))` and `or_d(u:#,pk(P))` become sane with `and_v(v:X,n:L)`. That form is `f`, so the `or_i` is `e`: BIP 379 `e(or_i) = (eX ∧ fZ) ∨ (eZ ∧ fX)`.
- **V-site groups:** the non-`e` unit `thresh(2,pk,s:pk,sln:older)` gains the same way.

`max_satisfaction_size` is unchanged for every pick, except `nj:and_v` with `pkh` (−1).

### 2c. Site C (or_c X)

`andor(X,v:L,Z)` is already minimal. The alternatives cost +3 B on every path:

```
t:andor(pk(A),v:older(144),v:pk(W))          79B  today (pick)
t:or_c(and_n(pk(A),n:older(144)),v:pk(W))    82B  +3
t:or_c(nj:and_v(v:pk(A),older(144)),v:pk(W)) 82B  +3
```

For X = `pkh` there is a trade-off (§5). There is no rule change for C.

### 2d. Site V (and_v form)

`and_v(v:L,X)` → `and_v(v:X,L)` saves 1 B where X ends in CHECKSIG, CHECKMULTISIG, EQUAL or NUMEQUAL and the member stays valid. In the harness that is `lock-thresh` (EQUAL→EQUALVERIFY), −1 B. The V units that end in `CSV`/`CLTV` have no free verify, so there is no saving and today's form stays.

The same applies to the Y of an `andor` pair (`and_v(v:L,Y)` → `and_v(v:Y,L)`). It is covered by the B-site rows at `andor.Y`.

### 2e. Composite members (several inserted locks; final pass)

`harness/out.txt` (end). For each member the line shows today's form, then the rule's pick and its saving:

```
or_d(or_i(andor(pk(A),tv:older(144),and_v(v:pk(W),n:older(9))),andor(pk(C),tv:older(288),pk(D))),pk(Q))   SANE 202B
 → or_d(or_i(andor(pk(A),n:older(144),…),andor(pk(C),n:older(288),pk(D))),pk(Q))                          SANE 200B  -2
   (or_i under an or_d X needs both children u, so both locks stay n:)
thresh(2,and_n(pk(A),tv:older(144)),s:pk(P),s:pk(Q))  →  thresh(2,nj:and_v(v:pk(A),older(144)),…)          -1
wsh: and_n(multi(2,A,B,C),tv:older(144))  →  and_v(v:multi(2,A,B,C),older(144))                             -6
tr:  and_n(multi_a(2,A,B,C),tv:older(144)) → and_v(v:multi_a(2,A,B,C),older(144))                           -6
or_d(andor(pk(A),tv:older(144),pk(W)),and_n(pk(H),tv:after(1325536)))
 → or_d(andor(pk(A),n:older(144),pk(W)),and_v(v:pk(H),after(1325536)))                                     -7
andor(and_n(pk(A),tv:older(144)),pk(P),and_n(pkh(H),tv:after(1325536)))
 → andor(nj:and_v(v:pk(A),older(144)),pk(P),and_v(v:pkh(H),after(1325536)))                                -7
tr: andor(and_n(multi_a(…),tv:older(144)),pk(P),and_n(pk(H),tv:after(…)))
 → andor(and_n(multi_a(…),n:older(144)),pk(P),and_v(v:pk(H),after(…)))                                     -7
M15: andor(pk(K),tv:older(3),and_v(v:pkh(H),after(1325536))) → andor(pk(K),older(3),…)                      -2
```

All are SANE with the same paths and no scenario worse. Coldcard accepts all of them.

The common owner/heir case, `or_d(pk(owner), <heir + add-deadline>)`, becomes Liana's canonical `and_v(v:pk(H),after(D))`. It saves 6 B on every spend of that member, and 7 B with an owner wait as well.

## 3. Coldcard 6.6.1X cross-check

`cc_vs_rust.txt`. All texts used long alphanumeric key names. The stub's `KeyHashExpression` does `read(6)` then `seek(-6)`. With one-letter names near the end of a string that over-seeks and gives false `bad key 'kh(A'` refusals for `pkh`. Real keys are always longer than 6 characters.

| rust-miniscript | Coldcard ACCEPT | Coldcard REFUSE |
|---|---|---|
| SANE | **5,368** | **0** |
| valid, malleable | 364 | 0 |
| type error | 256 | 2,296 |
| composites and M15 picks | 7 | 0 |

The 256 "type error, Coldcard accepts" rows are Coldcard being laxer. `andor`/`and_n` there check X for B only and do not insist on `d`+`u`, e.g. `and_n(and_n(pk(A),older(144)),pk(P))`. The rule never emits these, because rust-miniscript is the gate.

So every form the rule can pick is accepted by Coldcard, including:

- `j:`, `nj:`, `n:` and plain `older`/`after` as an `andor` Y;
- `and_v(v:multi_a(…),after(…))` in tr.

## 4. Proposed selection rule

**Where it runs.** It is a **lowering pass** that runs **last**: after the row's rewrites *and* removals, on the final member tree, over each lock node the row inserted, in original unit order.

**Why last.** If A's `andor(X,L,Z)` were chosen before Z is removed, the removal would leave `and_n(X,L)`. That is not `u`, and it is a type error in a `thresh` or under an `or_d` X. Running last turns that case into a B-site, which the pass then handles. Template-authored nodes are never touched.

**The pass.** For each inserted lock, in order, the other locks are held at their current spelling (later ones still at today's). Take, from that site's list, the candidate with the **smallest script** whose resulting member passes the existing row check: BIP 379 type-correct, sane, and the same lifted paths (always true). Ties go to list order.

| site (as the rewrite builds it) | list (ties resolved left to right) |
|---|---|
| A: `andor(X,tv:L,Z)`, Z not the and_n `0` | `andor(X,L,Z)`, `andor(X,n:L,Z)` |
| B: `and_n(X,tv:L)`, including an A-site whose Z was removed | `and_v(v:L,X)`, `and_v(v:X,L)`, `and_v(v:X,n:L)`, `j:and_v(v:X,L)`, `and_n(X,L)`, `nj:and_v(v:X,L)`, `and_n(X,n:L)` |
| C: `andor(X,v:L,Z)` | unchanged |
| V: `and_v(v:L,X)` (and an andor pair's `and_v(v:L,Y)`) | `and_v(v:L,X)`, `and_v(v:X,L)` |

`tv:L` never appears in a list. Its type twin `n:L` is always present and 1 B smaller.

**Fixed cost order.** Script sizes relative to today's and_n form, where fv = 1 when `v:X` merges into X's last opcode:

| form | relative size |
|---|---|
| `and_v(v:X,L)` | −5−fv |
| `and_v(v:L,X)` | −5 |
| `and_v(v:X,n:L)` | −4−fv |
| `j:and_v` | −1−fv |
| `and_n(X,L)` | −2 |
| `nj:and_v` | −fv |
| `and_n(X,n:L)` | −1 |

The pick is therefore a fixed function of fv and of which candidates pass. The rule is equivalent to:

- **fv = 1:** `and_v(v:X,L)` ≺ `and_v(v:L,X)` ≺ `and_v(v:X,n:L)` ≺ `j:and_v` ≺ `and_n(X,L)` ≺ `nj:and_v` ≺ `and_n(X,n:L)`.
- **fv = 0:** `and_v(v:L,X)` ≺ `and_v(v:X,L)` ≺ `and_v(v:X,n:L)` ≺ `and_n(X,L)` ≺ `j:and_v` ≺ `and_n(X,n:L)` ≺ `nj:and_v`.

On ties the `j:` forms come first. Their dissatisfaction is never larger than X's.

**Pure-type form of A.** The A site needs no sanity call. `L` and `n:L` differ only in `u`, and plain was never valid-but-insane in 500 groups. So:

> write `andor(X,L,Z)` iff the member type-checks under BIP 379, else `andor(X,n:L,Z)`.

Equivalently, `n:` is needed iff an ancestor reached through `u`-propagating slots requires `u`. Those slots are:

- `andor` Y/Z;
- `or_d` Z;
- `or_i` either side;
- `and_v` Y;
- `j:`, `a:`, `s:`, `l:`, `u:`.

The ancestors that require `u` are:

- the X of `or_d`/`or_c`/`andor`/`and_n`;
- any `thresh` child.

**Why it never does worse than today.**

1. The type twin of today's spelling is always in the list: `n:L` for `tv:L`, and `and_n(X,n:L)` for `and_n(X,tv:L)`. It has the same BIP 379 type (verified in all 988 valid A/B members), the same op count (0NOTEQUAL vs VERIFY; the pushed `1` is not an op), the same satisfaction and dissatisfaction, and is 1 B smaller. So it passes whenever today's form passes, and the pass always finds a candidate. Measured: 0 lost across all 1,302 groups.
2. Every candidate has the same lifted policy and the **same satisfiable scenario set**, and its witness is **≤ today's on every scenario**. Measured: 0 violations over every key subset × lock state.
3. Among all tested candidates, including the A/C `or_d`/`or_c` wrappings, no candidate dominates the pick. The only incomparable alternatives are in §5.
4. With several locks, each greedy step keeps the member valid, so the result is valid. It is deterministic given the unit order.

**What it changes in witness behaviour** (none of these change which keys or locks can spend):

| form | change |
|---|---|
| plain `L` as an `andor` Y | the satisfying path leaves `<v>` instead of `1` on the stack (not `u`); still a single true element at the top |
| `and_v(...)` forms | the unit is no longer dissatisfiable (`d` lost, `f` gained); used only where nothing needs a dissatisfaction |
| `j:`/`nj:` forms | dissatisfaction is one empty element, and X is not executed on that path. Non-malleable by type (`e`); the satisfying path requires X's first witness element to be non-empty (`n`, guaranteed by the type) |
| `nj:` (wsh) | one more opcode than today (SIZE 0NOTEQUAL IF ENDIF 0NOTEQUAL vs NOTIF ELSE ENDIF). A member already at the 201-op limit fails the row check and falls through to `and_n(X,n:L)` (same ops as today). No limit applies in tapscript. |

## 5. Trade-offs the rule does not take

For X = `pkh(A)`, `or_d(nj:and_v(v:pkh(A),L),Z)` (A site) and `or_c(nj:and_v(v:pkh(A),L),Z)` (C site) cost **+3 B on the X path** but save **−28 to −31 B on the Z path**. They do so by dropping the `pkh` dissatisfaction (empty signature + 33/34 B pubkey).

This is not Pareto-better, so the rule keeps the minimal-script `andor` form. If the owner prefers "cheapest heir path" for `pkh` owners, it is a separate opt-in. `pkh` as the X of an `or_d` is rare; owner branches are usually `pk`.

## 6. Consequences for the spec and the build

1. **Scripts and addresses change** for every member with an add-wait or add-deadline. The choice must be part of the card version's frozen semantics, because recovery re-derives members from the card. Members already issued under the current rule, such as the signet rehearsal and M15, derive different addresses under the new one. Either version-gate the rule or apply it only to new sets. Every add-wait/add-deadline vector must be re-cut.
2. **Spec text** (§5a "Adding a wait" and "Adding a deadline"):
   - replace the unit-type-only choice ("B, u and e → and_n form") with the final-pass rule in §4;
   - keep today's forms as the sites' *structural* rewrite;
   - for the A site, state the pure-type form.
3. **The row check refuses fewer rows.** In 90 groups the rule finds a sane member where today's form is malleable or a type error:
   - `j:` under the Z of `or_d`;
   - an `or_i` or `u:` under the X of `or_d`, now made non-malleable by the `f` of the and_v forms.

   The spec's statement that the row check refuses those rows (P) would need updating, or the rule restricted to groups where today's form is sane.
4. **Determinism dependency.** The B and V picks depend on the row check (sanity), not only on BIP 379 typing. The checks involved are root `m` and `s`, no timelock mixing, and resource limits. All are BIP 379-specified, so the choice is reproducible by any BIP 379 implementation. The pin (ff4732e) should still be named, as it already is for the row check.
5. **Simpler fallback, if the full rule is too much.** Use `n:L` for `tv:L` everywhere, plus A's pure-type plain-`L` choice. That has no sanity dependence and keeps the and_n/and_v structure. It saves −1 to −2 B, and it misses B's −5/−6 B in non-d positions, the biggest saving in the common heir case.

## Savings table (per spend; vbytes = bytes / 4, witness discount)

| site | context | pick | script and every path | other paths |
|---|---|---|---|---|
| A (or_d X) | no ancestor needs u | `andor(X,L,Z)` | −2 B (−0.5 vB) | — |
| A | an ancestor needs u | `andor(X,n:L,Z)` | −1 B (−0.25 vB) | — |
| B (and_n form) | position needs no d; X has a VERIFY form | `and_v(v:X,L)` | −6 B (−1.5 vB) | — |
| B | position needs no d; X without one (and_b, n:pk) | `and_v(v:L,X)` | −5 B (−1.25 vB) | — |
| B | needs d+u, X `n` with VERIFY form (pk, pkh, multi) | `nj:and_v(v:X,L)` | −1 B | dissatisfaction: pkh −35 (tr −34), multi 2-of-3 −3 |
| B | needs d, not u (or_b children) | `j:and_v(v:X,L)` | −2 B | dissatisfaction: pkh −36 (tr −35), multi −4 |
| B | needs d+u, other X (key-only thresh, multi_a, and_b, n:pk) | `and_n(X,n:L)` | −1 B | — |
| B | needs d, not u, other X | `and_n(X,L)` | −2 B | — |
| C (or_c X) | any | unchanged | 0 | — |
| V (and_v form) | X has a VERIFY form | `and_v(v:X,L)` | −1 B | — |
| V | otherwise | unchanged | 0 | — |
| D (add-deadline) | — | identical to the add-wait rows | same | — |
| M15 card | wsh top | `andor(pk(K),older(3),…)` | −2 B (−0.5 vB) | — |

The figures are the same in wsh (witness script) and tr (leaf script). The tr control block is unchanged.

## Files

- `scratchpad/cheapest/harness/src/main.rs`: the harness: sites, positions, scenario witnesses, greedy composites and Coldcard case export.
- `scratchpad/cheapest/harness/out.txt`: 11.5k lines, every row with full type errors.
- `scratchpad/cheapest/harness/summary.psv`: one row per candidate, with a per-scenario witness-delta vector.
- `scratchpad/cheapest/harness/rule.py` and `rule_out.txt`: the rule's checks and its full pick table.
- `scratchpad/cheapest/harness/analyze.py` and `analysis.txt`: status matrices.
- `scratchpad/cheapest/cc_cases_long.txt`, `cc_out_long.txt` and `cc_vs_rust.txt`: Coldcard 6.6.1X results.
