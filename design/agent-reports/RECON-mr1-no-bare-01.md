# RECON-mr1-no-bare-01: bare `0`/`1` in mr1 rewrites vs. Coldcard EDGE

Date: 2026-10-05. Scope: the "option 2" the owner agreed to ("`mr` would never
write a bare `1` or `0` in any rewrite … `create` should warn about `l:`,
`u:`, `and_n`"), after Coldcard EDGE 6.6.1X refused the add-wait member
`andor(pk(K),and_v(v:older(3),1),heir)` in the signet rehearsal.
Spec: `design/SPEC_refugium_mr1.md` @ master c3b90a15. Build: `origin/claude/project-thread-o0042a` @ 4b3ab681.
(Note added by the spec thread: the quote above is condensed; option 2's
text was written by the M15 thread and agreed by the owner, and §5a of
the spec quotes it in full.)
Read-only recon. Nothing committed. Scratch: `/tmp/claude-0/-home-claude/848c127d-3868-5b37-b43b-e5b00c901318/scratchpad/nobare/`.

## TL;DR

1. **Coldcard refuses only the bare `0` and `1` tokens.** Its parser
   implements `t:`, `l:`, `u:` and `and_n` natively, as their own classes
   that compile to the BIP 379 opcodes. It does not desugar them and does
   not refuse them. So part of the ruling's premise is wrong: `create` has
   no reason to warn about `l:`, `u:` or `and_n`.
2. **The bare `1` comes from mr's own text renderer, not from the
   rewrite's script.** `mr member --as policy` (mr-codec `tree.rs`
   `Renderer`) writes the md1 tree "unsugared" on purpose: `and_v(X,1)`,
   `or_i(0,X)`, `or_i(X,0)` and `andor(X,Y,0)`. md-codec's
   `descriptor_to_template` (`render.rs`) does the same. rust-miniscript's
   Display, which `--as descriptor` uses, prints the same nodes as `t:`,
   `l:`, `u:` and `and_n`. The same script written in sugar,
   `andor(pk(K),tv:older(3),pk(H))`, parses on Coldcard.
3. **The bug is wider than rewrites.** A user template with the common
   heir idiom `sln:older(144)` or an `l:`/`u:` branch already reaches
   Coldcard as `s:or_i(0,n:older(144))` / `or_i(0,…)`, and Coldcard refuses
   it at member (0, 0), before any row. The build's own vector
   `m3_walk_vec_bare_thresh_older.json` stores
   `wsh(thresh(2,…,s:or_i(0,n:older(144))))`.
4. **Recommended fix (zero script change):** render canonical miniscript
   text everywhere. Write `t:`/`l:`/`u:`/`and_n` exactly as rust-miniscript
   does, with joined wrapper letters (`tv:`, never `t:v:`). Then no rewrite,
   preset or row operation can put a bare `0`/`1` on the wire. Scripts,
   addresses, md1 cards and `WalletPolicyId` (hashed over tree bytes) are
   unchanged. Add a test that runs every rendered member through a port of
   Coldcard's grammar.
5. **If the owner wants no True/False *node* at all (a script change):**
   - The `or_d` X form has a type-identical constant-free replacement,
     `andor(X,n:older(v),Z)`. It is 1 byte smaller and sane wherever the
     old form is.
   - Option 1, `andor(X,older(v),Z)`, loses `u`. It is a type error as the
     X of `or_d`/`andor` and as a `thresh` child.
   - **The `and_n` form has no general constant-free replacement.**
     `nj:and_v(v:X,older(v))` works only for an X that is `n`: `pk`,
     `multi` (wsh), `and_b(pk,s:pk)`, `n:pk`. It does not work for a
     key-only `thresh` or for `multi_a`. Every other candidate is either
     not `d` or malleable in positions that need `d`.

## 1. Coldcard firmware: what the parser accepts

**Source.** `Coldcard/firmware` tag `2026-08-31T1606-v6.6.1X` →
commit `d84054db6bcc41a769e504bbf2b0ca963b081be0`, file `shared/miniscript.py`
(1172 lines), fetched from raw.githubusercontent.com. Two corrections to the
citation in the brief:

- **`3e32e32` is not v6.6.1X.** `3e32e32a49c551b35e7bb3cecbf910241f553537`
  is `refs/heads/master` = tag `2026-09-30T2026-v5.6.3` (Mk4 non-EDGE). At
  that commit `shared/miniscript.py` does not exist (raw fetch 404; tree has
  no file matching `mini`).
- **`refs/heads/edge` is stale.** It is `158c8a7`, 2024-03-18. The
  authoritative EDGE source is the v6.6.1X tag. The operator list is
  L875–900 there.

**Operators.** `OPERATORS` (L875–899):
`pk_k, pk_h, older, after, sha256, hash256, ripemd160, hash160, andor, and_v,
and_b, and_n, or_b, or_c, or_d, or_i, thresh, multi, sortedmulti, multi_a,
sortedmulti_a, pk, pkh`. `OPERATOR_NAMES` is at L900.

**Wrappers.** `WRAPPERS = [A, S, C, T, D, V, J, N, L, U]` (L1171).
`WRAPPER_NAMES` (L1172) lower-cases these to `a s c t d v j n l u`.

**No `0` or `1` terminal.** `Miniscript.read_from` (L174–192) reads up to
`(` with `read_until(s, b"(")` (desc_utils.py L87–95). It then requires
`char == b"("`, or raises `"Missing operator"` (L181). It looks the name up
in `OPERATOR_NAMES`, or raises `"Unknown operator '%s'"` (L183). A bare
constant has no `(`, so it always fails:

- mid-string, the error is e.g. `Unknown operator '1),pk'`;
- at the end of the string, it is `Missing operator`.

**Wrapper prefix: exactly one colon.** L179 `wrappers, op = op.split(":")`.
`t:v:older(3)` raises `too many values to unpack`; Coldcard needs
`tv:older(3)`. rust-miniscript also rejects `v:n:pk` ("multiple instances
of «:»"; harness).

**Native implementations (no desugaring):**

| fragment | class (line) | compiles to |
|---|---|---|
| `and_n(X,Y)` | `AndN` L502 | `X NOTIF 0 ELSE Y ENDIF` (`\x64\x00\x67`, L512) |
| `t:X` | `T` L998 | `X 1` (`\x51`, L1003) |
| `l:X` | `L` L1134 | `IF 0 ELSE X ENDIF` (L1139) |
| `u:X` | `U` L1162 | `IF X ELSE 0 ENDIF` (L1165) |

The type checks are:

- `AndN.verify`: X is B and "d or u", Y is B.
- `T.verify`: X is V.
- `L` and `U`: X is B.

So the *script* constants are fine. Only the *text* tokens `0` and `1` are
missing from the grammar.

**Which of the listed items it accepts:**

| item | accepted? |
|---|---|
| `0`, `1` | **refused** |
| `and_n`, `andor`, `or_i`, `or_d`, `or_c`, `or_b`, `and_b`, `and_v`, `thresh`, `multi`, `multi_a`, `sortedmulti`, `sortedmulti_a` | accepted |
| `a: s: c: d: v: j: n: l: u: t:` | accepted |

**Top-level checks.** `shared/descriptor.py` L139–145 (wsh) and L125–137
(tap leaves) check:

- the top-level type is `B`;
- `verify()`;
- `is_sane()`, which only refuses mixing `multi` with `multi_a`;
- no duplicate keys.

**Coldcard does not track e/s/f/m/k**, so it is laxer than rust-miniscript.
The rust-miniscript row check stays the gate. The Coldcard check is an extra
grammar/operator gate.

**Executed evidence.** I ran Coldcard's own `miniscript.py` unchanged, with
stubs for `ngu`, `serializations` and key parsing (`scratchpad/nobare/ccpy/`,
`cc_check.py`, outputs `cc_out.txt`, `cc_out2.txt`). It applies
descriptor.py's checks.

| text (wsh) | Coldcard 6.6.1X |
|---|---|
| `andor(pk(K),and_v(v:older(3),1),pk(H))` | REFUSE `Unknown operator '1),pk'` |
| `andor(pk(K),tv:older(3),pk(H))` | ACCEPT |
| `andor(pk(K),t:v:older(3),pk(H))` | REFUSE `too many values to unpack` |
| `andor(pk(K),n:older(3),pk(H))` | ACCEPT |
| `andor(pk(K),and_v(v:older(3),1),0)` | REFUSE `Missing operator` |
| `and_n(pk(K),tv:older(3))`, `and_n(multi(2,A,B,C),tv:older(144))` | ACCEPT |
| `or_d(andor(pk(A),pk(B),0),pk(D))` (E36 as written) | REFUSE |
| `or_d(and_n(pk(A),pk(B)),pk(D))` (E36 sugared) | ACCEPT |
| `or_i(0,pk(A))` / `or_i(pk(A),0)` | REFUSE |
| `l:pk(A)` / `u:pk(A)` | ACCEPT |
| `thresh(2,pk(A),s:pk(B),s:or_i(0,n:older(144)))` (mr's rendering of `sln:`) | REFUSE `Unknown wrapper ,` |
| `thresh(2,pk(A),s:pk(B),sln:older(144))` | ACCEPT |
| `andor(pk(A),0,pk(B))`, `or_b(pk(A),a:0)`, `or_d(pk(A),1)` | REFUSE (no sugar exists) |
| tr leaf `and_n(pk(K),tv:older(3))` | ACCEPT |

Across all 1,468 harness texts (§4), I compared Coldcard with rust-miniscript:

- **Sugared or `n:` forms:** every form rust-miniscript calls SANE, Coldcard
  accepts (sugar_t 160/160, `n:` 80/80, `nj:` 56/56).
- **Constant-bearing forms:** every one is refused.
- **Bare-free forms:** no rust-SANE, bare-free text is refused.
  `cc_vs_rust.txt` has 0 `UNEXPECTED` rows.

**Other signers (not verified on a device).** libwally-core master
`src/descriptor.c` parses `t`, `l`, `u` (L1288/1330/1333) and `and_n`
(L2466). Jade 1.0.41's pinned libwally version is not checked here. Jade
accepted the unsugared policy in the rehearsal. Whether it also accepts
`tv:` should be confirmed in the next signet pass.

## 2. What text reaches a signer

**rust-miniscript Display sugars these nodes.** I checked 12.3.7
(`src/miniscript/astelem.rs` L29–41 `wrap_char`, L57–58, L63–66, L79–82) and
md-codec's pin ff4732e (`src/miniscript/display.rs` L88–101, L242–243,
L265–275). Both print:

| node | printed as |
|---|---|
| `AndV(X, True)` | `t:X`, wrappers joined: `tv:older(3)` |
| `OrI(False, X)` | `l:X` |
| `OrI(X, False)` | `u:X` |
| `AndOr(X, Y, False)` | `and_n(X,Y)` |
| `True` / `False` anywhere else | bare `1` / `0` (e.g. `andor(X,0,Z)`, `or_d(X,1)`) |

The parser maps `and_n` → `AndOr(X,Y,False)` (12.3.7 astelem.rs L287–291).

**md-codec** (`/home/claude/descriptor-mnemonic` @ 6cf6599 = mr's pin):

- `to_miniscript.rs` builds a rust-miniscript `Descriptor` (`Tag::True/False`
  → `Terminal::True/False`, L913–914). Display is sugared.
- `render.rs` (`descriptor_to_template`, used for `md decode`/`inspect` and
  mr's lexer "stored" line) writes `and_v(`/`andor(`/`or_i(` literally and
  `Tag::True`→`1`, `Tag::False`→`0` (L252–268, L312–330, L350–356).
  **Unsugared.**
- md1 has tags for True (0x23) and False (0x22) but none for t:/l:/u:/and_n
  (`tag.rs` L134–135, L198–199).

**mr build** (`origin/claude/project-thread-o0042a`):

- `crates/mr-codec/src/render.rs::render_member` → md-codec
  `to_miniscript_descriptor_with_network` → **sugared**. This path serves
  descriptors, export and Core import.
- `crates/mr-codec/src/render.rs` ~L715 (`bip388_policy`) →
  `crates/mr-codec/src/tree.rs::Renderer` → **unsugared by design**. The doc
  comment at tree.rs ~L465–470 says: "nothing is sugared: md1's
  `or_i(0,X)`, `and_v(X,1)` and `andor(X,Y,0)` are written as such, which is
  how the spec writes its vectors". `Tag::True`→`'1'`, `Tag::False`→`'0'` at
  L611–612.
- `scripts/signet-rehearsal/run.sh` `coldcard_file` (L297–307) builds the
  Coldcard import file from `mr member --as policy`'s `policy template:`
  line, with keys substituted. So **Coldcard got the unsugared policy
  text**. `M15-signet-script-review-r2.md` L9 records the addwait template
  as `wsh(andor(pk(@0/<2;3>/*),and_v(v:older(3),1),...))`.
- The rewrites build the nodes in `eval.rs`:
  - `t_v_lock` (L1100–1106): `and_v(v:L,1)`;
  - `and_n_form` (L1123–1129): `andor(X,and_v(v:L,1),0)`;
  - the or_d X rewrite (L1147).

  Twenty-plus vector JSONs and the m3 tests hold the unsugared text and
  would need regenerating.

## 3. Every place a rewrite, preset or row operation can make a constant

The line numbers below are in `SPEC_refugium_mr1.md` @ c3b90a15.

**Row operations that never change structure.** `keep`, `scale`,
`set-wait`, `shift`, `open`, `to-wait` and `to-deadline` (table L6139–6152)
only change values. They never create a constant.

**Presets (§5b, L6504–6593).**

- `none` has no rows.
- `classic` uses only `scale` and `open`.

So **no preset makes a constant**, apart from what the rewrites below make
when an explicit row asks for them.

**Rewrites and rules that do:**

| # | where (lines) | what it writes now | node made | sugared text (Coldcard OK) |
|---|---|---|---|---|
| A | add-wait, X of `or_d(X,Z)`: L6238; add-deadline: L6307–6308 | `andor(X,and_v(v:older(v),1),Z)` / `…v:after(D)…` | True | `andor(X,tv:older(v),Z)` |
| B | add-wait `and_n` form: L6240–6250 (note L6243 spells `t:v:older(v)`, which **both Coldcard and rust-miniscript reject**: must be `tv:`); add-deadline: L6309–6310 | `andor(X,and_v(v:older(v),1),0)` | True + False | `and_n(X,tv:older(v))` |
| C | whole-script root unit example: L6276–6279 | `wsh(andor(multi(2,@0,@1,@2),and_v(v:older(v),1),0))` | as B | `wsh(and_n(multi(2,@0,@1,@2),tv:older(v)))` |
| D | removal of an `andor` Z with B-typed Y: L6218–6219; E36 discussion L6345–6355; vector L6443–6446; fold note L1866–1869 | `andor(X,Y,0)`, e.g. `wsh(or_d(andor(pk(@0),pk(@1),0),pk(@3)))` | False | `and_n(X,Y)`, `wsh(or_d(and_n(pk(@0),pk(@1)),pk(@3)))` |
| E | template constants carried through any row (`l:`, `u:`, `and_n`, `t:` in the template as written): L6157–6159, L6220–6223, L6390–6397, vectors L6437, L6462–6463; heir idioms `sln:older(144)` / `sln:after(…)` at L2074, L2103, L2148, L2161–2163, L6470, L6485, L6489, L8515, L12079 | rendered by mr as `or_i(0,…)`, `or_i(…,0)`, `s:or_i(0,n:older(144))` | from the template | `l:`, `u:`, `sln:older(144)` |
| F | `and_v` form (L6251–6254, L6310–6311); or_c X form `andor(X,v:older(v),Z)` (L6239, L6309); removal `and_v(v:X,Y)`; `or_c` survivor `v:X` | — | none | already constant-free |
| G | sortedmulti example L6291 | `andor(sortedmulti(…),and_v(v:older(144),1),0)` | as B | refused anyway (D) |
| H | vector list L6205–6207: "add-wait on the X of an `or_d` with off on its Z (giving `andor(X,and_v(v:older(v),1),0)`)" | as B | as B | `and_n(X,tv:older(v))` |

What the rules guarantee about constants:

- **Removal never creates a new constant except in D.** L6220–6223 count a
  template's constant alternative as already removed, and "no dead `0` is
  ever left standing".
- **Every constant a rewrite makes sits in a slot that has sugar:**
  - the right child of `and_v` (`t:`);
  - the third child of `andor` (`and_n`);
  - a child of an `or_i` whose other child is not constant (`l:`/`u:`).
- **After sugaring, no rewrite, preset or row operation emits a bare `0` or
  `1`.** A bare constant can only come from a user template that puts a
  constant in an unsugarable slot, e.g. `andor(X,0,Z)`, `or_d(X,1)`,
  `or_b(X,a:0)`, `or_i(0,0)` (prints `u:0`). Of these, only the first is
  sane by itself. `or_d(pk(A),1)` is INSANE ("All spend paths must require a
  signature"), and `create` would refuse it anyway.

**Spec aside (not for the ruling).**

- L6244–6245 say the `and_n` form "keeps X's o and n". The harness shows it
  keeps `o` but **drops `n`**: `pk(A)` is `B onduesm`, while
  `and_n(pk(A),tv:older(3))` is `B oduesm`. BIP 379's `andor` has no `n`
  rule.
- `sln:older(144)` = `s:l:n:older(144)` = `s:or_i(0,n:older(144))`.

## 4. Candidate replacements and harness evidence

**Harness.** `scratchpad/nobare/harness/` (`src/main.rs`) uses
miniscript **=12.3.7**, built `--offline`. A copy at
`scratchpad/nobare/harness13/` uses md-codec's pin **rust-miniscript
ff4732e (13.0.0)** as a path dependency. **The two outputs are identical
column-for-column** (type, sanity, lifted policy, display).

For each unit X it tries every form in the positions below. It reports:

- the type, as base + z/o/n/d/u, then malleability
  (e = unique dissat, f = forced, s, m);
- `sanity_check`;
- whether the normalized, sorted lifted policy equals the old form's
  ("same-paths");
- whether the AST equals the old form's ("same-script");
- the script size.

Positions (`#` is the unit; the harness joins wrapper letters):

| label | position | needs |
|---|---|---|
| top | `#` | nothing |
| or_d.X | `or_d(#,pk(Z))` | B d u, e for m |
| or_b.X | `or_b(#,a:pk(Z))` | B d, e |
| or_b.Z | `or_b(pk(Z),a:#)` | W d, e |
| thresh.Xi | `thresh(2,pk(Z),s:pk(Y),a:#)` | W d u, e |
| andor.X | `andor(#,pk(Y),pk(Z))` | B d u, e |
| or_i<or_dX | `or_d(or_i(#,pk(Y)),pk(Z))` | malleable before any rewrite, so it is a control |
| or_i.top | `or_i(#,pk(Z))` | B |
| and_v.Y | `and_v(v:pk(Z),#)` | B |

Outputs:

- `harness/out_12_3_7.txt`: 1,468 rows.
- `harness/summary_12_3_7.txt`.
- `harness13/out_ff4732e.txt` and `harness13/summary_ff4732e.txt`.

Legend: S = sane, m = parses but malleable/insane, T = type error. The
columns follow the position order above.

### 4a. `or_d` X form (A): X of `or_d(X,Z)` gets a lock

The same pattern held for every X tried, in wsh and tr: `pk`, `multi` or
`multi_a`, a key-only `thresh`, `and_b(pk,s:pk)` and `n:pk`.

```
old       andor(X,and_v(v:older(3),1),Z)   S S S S S S m S S
sugar     andor(X,tv:older(3),Z)           S S S S S S m S S   same script
n:        andor(X,n:older(3),Z)            S S S S S S m S S   same paths, type identical, 1 B smaller
opt1      andor(X,older(3),Z)              S T S S T T T S S   loses u
```

Types for X = `pk(A)` in wsh:

- the old and `n:` forms: `B duesm`, 77 B and 76 B;
- opt1: `B desm`, 75 B.

opt1 is a type error wherever the parent needs `u`: "requires its left child
be a unit". Where it is sane, its spending paths are the same.

### 4b. `and_n` form (B, C, H): a B, u, e unit X gets a lock

```
X = pk / multi(wsh) / and_b(pk,s:pk) / n:pk (wsh and tr):
old/sugar     and_n(X,tv:older(3))          S S S S S S m S S
and_n + n:    and_n(X,n:older(3))           S S S S S S m S S   (still has the False node)
nj:and_v      nj:and_v(v:X,older(3))        S S S S S S m S S   constant-free; type ⊇ old (adds n)
j:and_v       j:and_v(v:X,older(3))         S T S S T T T S S   not u
and_v(vX,L)   and_v(v:X,older(3))           S T T T T T T S S   not d
and_v(vL,X)   and_v(v:older(3),X)           S T T T T T m S S   not d
and_b sdv:    and_b(X,sdv:older(3))         S m m m m m m S S   d but not e → malleable
and_b a:      and_b(X,a:older(3))           S T T T T T m S S   not d
thresh sdv    thresh(2,X,sdv:older(3))      T everywhere        sdv: is not u
X = key-only thresh(2,pk,s:pk,s:pk) (wsh/tr), multi_a (tr):
nj:and_v / j:and_v                          T everywhere        "j: around a fragment which might be satisfied by an input of size zero"
```

The other candidates behave the same as above for these X.

Examples from `out_12_3_7.txt`:

- `or_d(nj:and_v(v:pk(A),older(3)),pk(Z))` is SANE with the same paths.
- `thresh(2,pk(Z),s:pk(Y),anj:and_v(v:pk(A),older(3)))` is `B duesm`,
  SANE, 119 B against the old form's 120 B.

The non-e X `thresh(2,pk(A),s:pk(B),sln:older(144))` with an added
deadline:

- every and_n variant is malleable, as the spec already says;
- `and_v(v:after(D),X)` is sane at top/or_i/and_v.Y and a type error in d
  positions;
- this is unchanged by any choice here.

**Conclusion for B.** No constant-free form is a type-exact replacement for
the `and_n` form for every B, u, e unit:

- `d` plus `e` (needed by `or_d`/`andor` X, `or_b`, `thresh` children)
  requires a unique, non-malleable dissatisfaction of "X and the lock";
- `older`/`after` have none;
- the only constructions that give one are `and_n` (the constant `0`) and
  `j:` (needs X to be `n`: no `thresh`, no `multi_a`);
- adding another alternative (e.g. an unspendable key) changes the spending
  rules and the keys.

`nj:and_v(v:X,older(v))` covers the n-typed X in every position the old form
covers. For the rest (key-only `thresh`, `multi_a`, other non-n X), a
constant-free rewrite exists only where the position does not need `d`:
top of a script or leaf, a child of `or_i`, the Y of `and_v`. There the
`and_v` forms are sane. In d positions the row would have to be refused.

### 4c. Removal leftover (D, E36)

| text | type | result |
|---|---|---|
| `or_d(andor(pk(A),pk(B),0),pk(D))` | `B duesm` | SANE |
| same, displayed | | `or_d(and_n(pk(A),pk(B)),pk(D))`: same script, Coldcard OK |
| constant-free `or_d(and_b(pk(A),s:pk(B)),pk(D))` | `B duesm` | SANE, same paths, 110 B vs 112 B |

The constant-free form works only for this shape:

- `and_b(X,s:Y)` needs Y to be `o` (so that `s:` applies) and `d`;
- for `e` it needs `s` on both X and Y;
- a Y with a lock, e.g. `and_v(v:pk,older)`, is not `d`.

So it is not a general rule. `and_v(v:X,Y)` is a type error here, as E36
recorded.

## 5. Templates a user types: idioms with constant sugar

Every idiom below already parses on Coldcard when written in sugar. **None
needs a warning.** What breaks them today is mr's unsugared policy
rendering.

| idiom | AST | Coldcard (sugared text) | mr policy text today |
|---|---|---|---|
| `thresh(k,…,sln:older(n))` / `sln:after(n)` | `s:or_i(0,n:older)` | ACCEPT | `s:or_i(0,n:older(n))` → REFUSE |
| `l:X` / `u:X` in `or_d`/`or_i` heir branches | `or_i(0,X)` / `or_i(X,0)` | ACCEPT | `or_i(0,X)` → REFUSE |
| `and_n(X,Y)` | `andor(X,Y,0)` | ACCEPT | `andor(X,Y,0)` → REFUSE |
| `tv:…` / `t:` | `and_v(X,1)` | ACCEPT if joined (`tv:`) | `and_v(X,1)` → REFUSE |
| constant in an unsugarable slot: `andor(X,0,Z)`, `or_b(X,a:0)`, `or_i(0,0)`, `or_d(X,1)` | — | **REFUSE whatever the rendering** | same |

The only real warning case is the last row. Of those shapes only
`andor(X,0,Z)` is sane in rust-miniscript.

## 6. Recommendations

**R1 (primary, covers A–E with no wire change). Sugar every text
renderer.**

- **What changes.** mr-codec `tree.rs` `Renderer`, md-codec `render.rs`
  `descriptor_to_template`, and the spec's prose and vectors print
  `AndV(X,True)` as `t:`, `OrI(False,X)` as `l:`, `OrI(X,False)` as `u:`
  and `AndOr(X,Y,False)` as `and_n(X,Y)`. Wrapper letters are joined
  exactly as rust-miniscript's display.rs does (ff4732e L60–101, L242–275).
- **What does not change.** Scripts, addresses, md1 card bytes and
  `WalletPolicyId` (md-codec identity.rs: hashed over canonical tree bytes)
  all stay the same.
- **Bonus.** `--as policy` then agrees with `--as descriptor` and Core's
  canonical text.
- **This satisfies "mr never writes a bare 1 or 0" literally** for every
  rewrite, preset and row operation (§3).
- **Spec edits.**
  - Fix L6243 to `and_n(X,tv:older(v))`. Coldcard and rust-miniscript both
    reject `t:v:`.
  - Restate L6238, L6242, L6278, L6306–6310 and L6219/L6347–6350/L6444 in
    sugared form, as the md1 *representation* note at L6390–6397 already
    allows.

**R2 (the test the owner asked for).** For every preset and every row
operation over the vector corpus, at epochs 0, first receivable and E_s:

- render `--as policy` and `--as descriptor`;
- assert no fragment position holds a bare `0`/`1`;
- assert every name is in Coldcard's `OPERATOR_NAMES` (L875–900) and every
  wrapper prefix is a single colon-terminated run over `a s c t d v j n l u`
  (L179, L1171).

Optionally run Coldcard's `miniscript.py` itself, as this recon does. The
script uses only stub imports.

**R3 (create warning).** Do not warn on `l:`, `u:`, `and_n` or `t:`:
Coldcard accepts them. Warn (or refuse with a Coldcard seat) only when the
template, or a member, has a constant that remains a bare token after
sugaring (§5 last row).

**R4 (only if the owner still wants no True/False node, i.e. a script
change frozen per card version, with every add-wait vector re-cut).**

- **A:** use `andor(X,n:older(v),Z)`. It is type-identical, sane wherever
  the old form is, and 1 byte cheaper. **Do not adopt option 1**
  (`andor(X,older(v),Z)`): it is a type error as the X of `or_d`/`andor`
  and as a `thresh` child.
- **B/C/H:** use `nj:and_v(v:X,older(v))` when X is `n`. Otherwise use the
  `and_v` form where the position does not need `d`, and refuse the row
  (P, and D if decidable from the template) where it does. Today's `and_n`
  form is sane in exactly those d positions, so this would remove
  capability: e.g. add-wait on a key-only `thresh` or a `multi_a` leaf
  inside an `or_d`/`or_b`/`thresh`.
- **D:** no general constant-free survivor. Keep `andor(X,Y,0)`; with R1 it
  is written `and_n(X,Y)`.

My recommendation is R1 + R2 + R3, and to reject R4. R4 costs coverage and
re-cuts vectors to fix what is purely a printing defect. The ruling should
be re-put to the owner with these facts: §1 shows that `l:`/`u:`/`and_n`
are accepted, and §5 shows that the `sln:` idiom is broken today.

## Sources

- Coldcard/firmware tag `2026-08-31T1606-v6.6.1X` (d84054db):
  - `shared/miniscript.py` L111–192, L369–712, L875–900, L998–1172;
  - `shared/desc_utils.py` L87–95;
  - `shared/descriptor.py` L90, L125–145, L420.
- `git ls-remote https://github.com/Coldcard/firmware.git` (master =
  3e32e32 = v5.6.3; edge = 158c8a7, 2024).
- rust-miniscript 12.3.7 (`~/.cargo/registry/src/…/miniscript-12.3.7`):
  `src/miniscript/astelem.rs` L29–150, L283–300.
- rust-miniscript ff4732e (`~/.cargo/git/checkouts/rust-miniscript-ce5fa57e8900265e/ff4732e`):
  `src/miniscript/display.rs` L60–135, L242–275.
- md-codec @ 6cf6599: `render.rs` L252–356, `to_miniscript.rs` L913–914,
  `tag.rs` L134–135, `identity.rs` L146–289.
- mr build @ 4b3ab681:
  - `crates/mr-codec/src/tree.rs` ~L465–615;
  - `crates/mr-codec/src/render.rs` L1–40, L160–215, ~L700–720;
  - `crates/mr-codec/src/eval.rs` L1095–1215;
  - `scripts/signet-rehearsal/run.sh` L257–307;
  - `design/agent-reports/M15-signet-script-review-r2.md` L9;
  - `crates/mr-codec/tests/vectors/m3_walk_vec_bare_thresh_older.json`,
    `m3_walk_vec_l_wrapper.json`.
- libwally-core master (374df23) `src/descriptor.c` L1288, L1330–1333, L2466.
