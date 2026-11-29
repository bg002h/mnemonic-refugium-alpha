# REVIEW-mr1-r52: adversarial review of the build errata E38–E42 fold (1b86496 vs 90ce628)

Scope: `design/SPEC_refugium_mr1.md` at `1b86496`, diff against `90ce628`
(fold of build errata E38–E42 from `SPEC_ERRATA_mr_v0_1.md`). Line
numbers are at `1b86496`. The errata text (E38–E42) was read as data. The
whole spec was scanned for "single-key", "alone spends", "spends today",
"ChunkSizes", "slices", "fingerprint-disputed", "display-only", "typed",
"stored numbering", "not satisfy" and `v(∅)`. The build branch
(`origin/claude/project-thread-o0042a`) was read for `chunk_sizes` and
`chunk_sizes_text` only.

**Counts: 0 Critical, 0 Important, 6 Minor, 5 Nit.**

## Independent checks

Scratch: `r52_check.py` in the session scratchpad. It is a fresh driver
over my r46 re-implementation of §6's v(S), the quorum definition and the
linear relevance test, taken from the spec text.

- **Quorum: brute force against the linear test.** 41,937 random trees
  (two seeds, 30,000 draws each), up to 9 seats. The trees mix `and`,
  alternatives, `andor`, `thresh`, `multi`, `tr`, locks (some 0),
  `1`/`0` constants and hash leaves, so v(∅) is finite in many of them.
  129,981 seat checks, **0 mismatches**.
- **E40's single-key reading.** v({σ}) ≤ thr and v({σ}) < v(∅) was
  checked against "{σ} is a minimal true set of [v(·) ≤ t] at some
  t ∈ T with t ≤ thr", at thr ∈ {0, 10, 20}. **0 mismatches.**
  v({σ}) was finite and within thr but not below v(∅) in 25,229 seat
  cases. So the clause bites whenever a keyless path exists. No member
  has such a path, though, because every member passes `sanity_check`
  (L7200, L7396), whose SiglessBranch check gives v(∅) = ∞ (Nit N-4).
- **E39's minimal-by-removal.** 27,466 random firing kits. After one
  ascending pass, the set left still fires and every single removal
  stops it (minimal). Re-running the pass to a fixpoint never changed
  the result, as expected: v is antitone in S, so one pass suffices.
  **0 failures.** The procedure is well defined and deterministic, and
  it always yields a set that spends today.
- **Worked examples, recomputed.**
  - E39: `and_v(v:pk(@1),older(144))` with kit {@1} gives `(@1)`.
  - E39: `thresh(2,multi(2,@0,@1,@2),a:pk(@3))` with {@0, @1, @3} gives
    `(@0 + @1 + @3)`. Each drop sends v to ∞.
  - E39: `or_d(pk(@0),or_d(pk(@1),pk(@2)))` with {@0, @1} gives `(@1)`.
    Dropping @0 leaves {@1} at v = 0; dropping @1 then leaves ∅ at ∞.
  - E40, σ in both: in `and_v(v:pk(@0),or_d(pk(@1),older(144)))`,
    v({@0}) = 144·660 = 95,040 s ≤ 2016·660, v(∅) = ∞, v({@0,@1}) = 0 and
    v({@1}) = ∞. So {@0, @1} is a quorum, by brute force and by the linear
    test. At 540 s, v({@0}) = 0.9 days, which prints as "after 21 hours".
  - E41, the dominated-path vector: no seat is in a quorum. Typed @2 and
    @0 are single-key open. Typed {@0, @1} = 100 blocks = v({@0}), so it
    is dominated. Seeds [B, A, B] by stored seat pass, as the fold says.
- **E38 arithmetic.**
  - 8 data symbols are 40 bits: the 37-bit header plus 3 pad bits,
    within the 0–4 allowed, so 0 bytes.
  - 9 symbols are 45 bits, so 1 byte and 0 pad.
  - The string layer has no minimum length (L3060–3061), and step (0)'s
    floor is 8 symbols (L3212), so both chunks pass step (0).
  - count − 1 = 1 gives 2 = max(2, ⌈0/45⌉) = max(2, ⌈1/45⌉).
  - Three or more chunks fail the count rule first, which comes before
    the slices rule in the set order (L3203–3210).
  - The slices rule comes before the recomputed id, so the chunk-set id
    of such a vector is never reached.
  - The claim "every chunk of a set carries at least 1 byte" holds for
    every writer framing. For count c ≥ 3, len > 45(c − 1) ≥ (c − 1)·⌈len/c⌉.
    For c = 2 and len ≥ 2, the last slice is ⌊len/2⌋ ≥ 1.
  - The header floor is 20 bits: 3 + 12 + 5, from L2500–2515.
- **E42 against §4 and §7.**
  - §7 L7217–7219 says `export` and `member --for-spend` take bindings
    that may differ from the rule.
  - `member` and `address` refuse a binding whose key does not satisfy
    its slot (L3531–3533).
  - `create` and `upgrade` refuse under the rule (L3606–3609).
  - `verify --keys` fails on such a plate (L3561–3562).
  - The §7 policy check (L8108–8116) exempts only `member --for-spend`,
    and only `member` has `--as policy`. `export` emits no BIP 388
    policy, so r43 I-1 and r44 N-3 apply unchanged, as the status block
    says.
  - **No contradiction found.**

## Critical

None.

## Important

None.

## Minor

- **M-1 (E38, L3203–3210 vs L3156–3170).** *Decode (D)*'s ordered
  set-rule list still reads "the slices are the formula's". Applied
  literally, the formula gives [0, 0] for len 0 and [1, 0] for len 1, so
  a port that compares against it accepts the very sets E38 refuses. The
  1-byte floor is stated only in the *Count and slices* bullet and as the
  parenthesis "(at least 1 byte)". **Fix:** at L3207–3208, read "the
  slices are the formula's, each at least 1 byte (content under 2 bytes
  has no such slicing and is refused with its own text, E38)".
- **M-2 (E38, L3235–3236).** The only vector is two 8-symbol chunks
  (len 0). The build's `chunk_sizes` refuses len 0 and len 1 on
  different conditions (`per == 0`, `before >= total`), and a naive
  formula port accepts [1, 0]. **Fix:** add "and a 9- and an 8-symbol
  chunk (content 1 byte, formula slices [1, 0]), refused likewise".
- **M-3 (E38, L3159–3161).** The placeholder `<got>` has no stated form.
  The build prints Rust's `{:?}` list, e.g. `[0, 1]`. **Fix:** "<got>
  being each chunk's byte count in index order, as `[0, 1]`".
- **M-4 (E39 and E41, L4684–4700, L7219–7227).** E39 prints `<keys>` as
  `@i`, dropped "in ascending seat order", at `create`. For a template
  typed out of first-appearance order (e.g. L6280), `create`'s own
  prints are not pinned to typed or stored numbering. §4 L3515–3519
  fixes only the role table and later verbs. E41's new note covers
  vectors' templates and seeds, not printed texts. So the printed
  `(@i + …)` and its order are ambiguous there. **Fix:** after "in seat
  order (*default*, E39)", add "(seats and `@i` in the stored
  numbering, as the role table prints them; `create` also prints the
  typed `@j` beside each)", or pin typed numbering. Either way, state it
  once for every `create` print that names `@i`.
- **M-5 (E40, L5645–5652).** The σ-in-both reading is a new refusal
  class with no vector. The build impact (3) says "text, not a vector".
  Under it, every template in which a required key has its own decay
  within 2016 blocks needs `--hot-cold-seed`, whatever the seeds, e.g.
  `thresh(2,pk(@0),s:pk(@1),sln:older(144))`. The quorum-seat choice is
  also underdetermined ("another seat of it when one is in a quorum,
  else σ"). Which other seat, and which σ when several seats qualify, is
  unstated. **Fix:** add the vector "`wsh(and_v(v:pk(@0),or_d(pk(@1),older(144))))`
  with seeds A on @0 and B on @1 is refused without the flag, naming @0
  for both roles". Pin "the lowest such seat" for σ and for the quorum
  seat. List the σ-in-both default among the items pending owner
  confirmation, since it widens r44 I-1's refusal to templates the
  ruling did not consider.
- **M-6 (E42, L3544–3545 vs L3593–3597).** The E42 exception is stated
  only in the later *Plates the rule cannot seat* paragraph. Step (2)
  itself (L3544–3545, "A slot satisfied by exactly one remaining key
  takes it") gives no pointer, which is the note the erratum asked for.
  Also, "when step (1) fills the path's other seats" reads as a
  condition, not an example. **Fix:** at step (2), append "(in a
  recovery verb, not a plate whose fingerprint differs on a shared
  origin path, below, E42)". At L3594, read "in step (2) as well, even
  as the one key left for a remaining seat of that path (as when step
  (1) fills its other seats)".

## Nit

- **N-1 (L7031–7033 vs L7062–7066).** §6 still defines single-key as
  v({@i}) finite ("the path it spends on is then single-key"), while the
  hot/cold test adds "below v(∅)". Add "(for the hot/cold test, also
  below v(∅), below)" at L7033.
- **N-2 (L7064–7065).** "{σ} is a minimal key set at t = v({σ})" is true
  only under the clause. Read "{σ} is then a minimal key set …".
- **N-3 (L4697).** "the higher seats survive" overstates the effect. A
  required low seat survives too. Read "lower seats are dropped first
  where the rest still fire".
- **N-4 (L5637–5639, L2016–2017).** Every member passes `sanity_check`
  (L7200, L7396), whose SiglessBranch check makes v(∅) = ∞ for every
  tested member. So the E40 clause is defensive and never decides a
  refusal. Saying so would stop ports looking for a case.
- **N-5 (L3596).** "the undecided group" is the build's term. §4 says
  "the slots left undecided" (L3566–3567). Use one term.

## Faithfulness

- Each fold matches its erratum's `mr` behaviour and suggested fold.
- The status block's arithmetic and cross-references were checked: E38
  bits, E40's one-seat case, and E41's placement at the L1638 status
  block rather than §6.
- No owner ruling listed in the status block is contradicted. M-5 notes
  that the σ-in-both widening deserves owner confirmation.
- No wire change. No other section contradicts the folded text.
