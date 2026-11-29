s1: 0C/0I/0M/1N

# PR131 whole-diff s1: executed advice and design (FIXED shape small fix)

Reviewer: Opus xhigh, independent, class A s1. Target `11b851a6..0269c6f0` (production `crates/mr-codec/src/handout.rs`
only), authority `design/FIX_w14_stage2_fixed_shape.md` at `0269c6f0`, manual toolkit PR122 `0ab92485`.

**The one question: no.** On the built binary, every new or changed advice text, followed literally, leads to the
source refuge's own address. That covers the choice line, the deadline FIXED line, the owner/co-signer and unknown
DESTINATION, the `.;` join and the retired-card clause. It never leads to another shape, seat binding or card, and no
command it prints or leads to fails as printed. In every case where a holder departs from the text, the tool either
fails closed or the text itself warns against that step.

## What was run

- `mr 0.1.0-dev (0269c6f0)`, built from my own detached worktree `/scratch/code/shibboleth/rev-pr131-s1`. Rust
  1.85.0, `--locked`, dev profile, CARGO_TARGET_DIR inside the worktree. The worktree has been removed.
- Only signet and published BIP-39 vectors were used:
  - `abandon…about` (A), `legal winner…yellow` (H), `letter advice…above` (I), `zoo…wrong` (P).
  - Seat xpubs at m/270028'/1'/j' were derived with a stdlib BIP-32 script. It reproduces `Q_K0` and `Q_K1` byte for
    byte.
- Independent address oracle: an offline signet `bitcoind` (RPC client v25.0), `deriveaddresses` on every member
  descriptor.
- Tools, kits and every output are kept in `/scratch/code/shibboleth/rev-pr131-s1-tools/` (`k/` for kits, `out/`
  for runs, `*.sh` for the scripts).
- Kits:

  | kit | content | digest |
  |---|---|---|
  | one | `after(1260000)` FIXED | `14a7d95cd151ff3e` |
  | two | `after(1260000)`, `after(1280000)`, both FIXED (the R1 card) | `40b9ffa2912f3e45` |
  | co | two shapes of `or_d(multi(2,@0,@1,@2),and_v(v:pkh(@3),after(N)))`; roles creator A, co-signers I and P, heir H | `862bab56a931018d` |
  | succ | renumbering successor of two: live 0 replaces old 1, live 1 replaces old 0 | `b5601993c819effb` |
  | succd | dropping successor of two: live 0 replaces old 1, old 0 dropped | `65653fc522db2a13` |
  | succ1 | two-shape successor of one: live 1 replaces old 0 | `872ae871deb48363` |
  | mx1 | FIXED + ETERNAL; the same digest as two, since the choice is not stored | |
  | mx2 | [epoch-less FIXED, axis FIXED] | `42c8f3ddae2a478a` |
  | mx3 | [axis FIXED, epoch-less FIXED] | `2ccefedaa1758f1b` |
  | el1 | one-shape epoch-less | `d5b85a3e8f61e35c` |
  | el2 | two-shape epoch-less | `a43f9237527067b4` |

## Byte-for-byte texts

The four `handout.rs` literals, the four "New:" blockquotes of FIX §2.1, and toolkit PR122's four blockquotes
(unwrapped, `\<`/`\>` unescaped) are identical in all four places. The literals are the choice line with
`{e}`/`{s}` set to `<e>`/`<s>`, `SweepTo::Current`, `SweepTo::Unknown`, and the deadline branch with `{}` set to
`<current command>`. Each text is also a substring of `SPEC_w14_stage2_fixed_advice.md` and, whitespace-normalised,
of `SPEC_refugium_mr1.md`. The §7a `.;` sentence (2.2.5) is present. No old wording remains in either spec. In
`crates/*/src`, the only remaining "source member's epoch and policy" is `create.rs:4811`'s checklist item, which
FIX §3 excludes. `.destination()` has one call site (`spend_recipe`), so no other output can still print `.;`.

## Create-input table (commands the new texts print or lead to)

| Command | Required / accepted (`--help`) | As the text names it | Executed |
|---|---|---|---|
| `mr address CARD --epoch E --slot S [--shape K] --index I --height H --time T [--seat-check …] [--change]` | `--epoch --slot --index --height --time` required; `--shape` "(0 … K − 1; default 0)" | choice line clauses 1 and 2 | All holders, both shapes, every kit: `--shape k` equals the member's Core-derived receive and change addresses. Shapeless gives shape 0. |
| same, `--accept-deadline` | flag exists | deadline line "retries that same member" | two s1 at tip 1,276,000 and one e1 at 1,312,560: the same member's address (Core-checked) |
| `mr member CARD [--shape K] --as descriptor [--seat-check …]` (deadline line, second reach) | `--epoch --slot --height --time` required | "this run's `--shape`" | Shapeless: exit 1 with the new line, stdout empty. `--shape 1` with `--seat-check`: exit 0, only `after(1280000)`. |
| `mr address LIVE --card RETIRED --shape K … --kits-updated D` (clause 3) | `--kits-updated` required on a successor | "the live card's shape that replaces this run's, whatever its number" | succ live 0 gives `tb1qcasdw…z4p` (`after(1280000)`, same policy as the source, Core-checked). succ1 live 1 gives `tb1q4877…jmat` (`after(1260000)`). |
| `mr address RETIRED --card LIVE --shape K` (clause 1 on a retired source) | n/a | "on this card" | exit 1: "card 40b9… is retired: successor … replaces it". Fails closed. |
| printed `mr current … [--shape k] … --lead L …` (deadline line, argv unchanged) | `--height --time --lead` required | `L` filled as `30d` | D0a (`--shape 0`), E1a (`--shape 1`) and F0 (no `--shape`, one shape) each exit 0 with that shape's epoch |
| recipe step (1) rerun `mr member … --shape 1 … --for-spend --as descriptor` | all present | the run's own `--shape` | T1own's rerun, executed with `GIVEN_SEED_1` filled: `after(1280000)`, receive `tb1qzp3h…2h39` |

## Case table (built binary)

| Case | Printed | Followed to | Verdict |
|---|---|---|---|
| one shape, owner, e1, tip 1,312,560 (R2) | choice e1/s0; the R2 owner step (3) text matches once; unknown holder the same | `address --epoch 1`: deadline refusal with the new line, then `--accept-deadline` gives `tb1qvs48…4hcu` = member (Core) | OK |
| two shapes, owner, s0 / s1 / no `--shape` | one exact choice line each, before step (1); reruns carry `--shape 0`, `--shape 1`, `--shape 0`; `retired card. The wallet only watches` once; no `.;` | `--shape 0`: `tb1qu6m7…ch8k`/`tb1qflsh…c6l6y`. `--shape 1`: `tb1qzp3h…2h39`/`tb1q4qv4…2emg`. All equal to Core on the member descriptors. | OK (R1 reproduced) |
| two shapes, unknown holder (plates only), s0 and s1 | exact choice line and UNKNOWN `… card. The` | plates and both seat checks with `--shape k`: the same addresses as the owner's | OK |
| two shapes, known heir, s0 and s1 (two and co kits) | no choice line; HEIR `…(§7a); the wallet only watches` | n/a | unchanged |
| co-signer (seed I, 2-of-3), s0 and s1 | choice line; owner DESTINATION with "shape, epoch and policy"; ` The` | `--shape 0`: `tb1qgkca…prv8x`. `--shape 1`: `tb1qzyvd…msg`, with change. Each equals Core. | OK |
| compromised, s1 | no choice line; `…of this card; the wallet only watches` | n/a | unchanged |
| deadline, two shapes, tip 1,265,000, no `--shape` (address and member) | exit 1, new line once, `--for-spend and --shape 0` | the check fails for a shape-1 source; `--shape 1` exits 0 with no consent, `tb1qzp3h…2h39` | OK |
| deadline on the run's own shape (s1, tip 1,276,000) | new line, `mr current … --shape 1` | the check passes; `--accept-deadline` gives the same member | OK |
| deadline, one shape, with and without `--shape 0` (R3) | new line in both | `--accept-deadline` gives shape 0 | OK |
| retired source, renumbering live (two to succ), owner, unknown and heir | owner and unknown: choice line with clause 3; heir: none | clause 1 on the retired card: refused. Clause 3 via the member line's id `b24ac52a`: live `--shape 0`, the same `after(1280000)`. Live `--shape 1` (number kept): deadline refusal with the new line, which steers back. | OK |
| retired one-shape source, two-shape live (one to succ1) | choice line; member line `shape 0 (id c34ab4d0)` | clause 3 gives live `--shape 1` (id `c34ab4d0`, `after(1260000)`) | OK |
| retired source whose shape is dropped (two to succd), s0 | choice line; no replacing shape exists | shapeless live address gives the only live shape, which the successor kit says to sweep into ("dropped by this card: sweep its funds into a shape of this card"). Live `--shape 1`: refused (1 shape). Retired card: refused. | no wrong result (filed "Dropped shapes") |
| epoch-less one shape (el1) and two shapes (el2) | no choice line; ` The` join; reruns carry `--shape k` on el2 | `--shape k` equals the member | filed (epoch-less pointer) |
| mixed: mx1 s1 (ETERNAL at k = 1), mx2 s1 (axis at k = 1), mx3 s1 (epoch-less at k = 1) | mx1 and mx2: choice line. mx3 s1: none (filed r1 M-1). | `--shape 1` equals the member in all three | OK / filed |

## Findings

### Nits

- **N-1 [build `2d4e91dc`, text of FIX §3.1 / FIX review r1 I-1].** The deadline FIXED line ("check that this run's
  `--shape` (shape 0 without it) is the source member's shape") is printed on a hand-out refusal (`address`, or
  `member` without `--for-spend`). A holder there may be taking a fresh receive address, with no "source member".
  The referent is "the intended shape" from the same sentence. Executed (D0a, E1a, F0): the check and its retry still
  give the intended refuge, and no command is printed. Wording only.

### Filed items, re-checked with executed evidence (not re-graded)

- **"Clause 3 reading"** (r2). Literally followed, clause 3 gave the right refuge in each case: two to succ, one to
  succ1, and the live `--shape 1` refusal. Only a misreading reaches the wrong live shape (succ1 shapeless:
  `tb1qcasdw…`, a different lock).
- **"Dropped shapes"** (r2). No replacing shape exists. The successor kit's own instruction covers it, and every wrong
  argv fails closed.
- **r1 M-1 / epoch-less pointer.** Unchanged. `--shape k` is correct when given.

## Design concerns (ungraded)

- ETERNAL rollover on shape k ≥ 1: "ETERNAL may use the current epoch" and the migrate advice never say to keep the
  shape. Shapeless `mr current` answers shape 0 only (executed on two), so a shapeless rollover lands in shape 0.
  This is pre-existing; this PR adds the shape only to the FIXED clause.
- The retired-card refusal says "take addresses from the successor (`--kits-updated D`)". Adding that flag to the
  same retired-card command refuses again with the same text (L1k). This is pre-existing and fails closed.
