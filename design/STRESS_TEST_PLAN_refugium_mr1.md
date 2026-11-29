# Stress-test plan — `SPEC_refugium_mr1.md`

> Agreed in outline with the operator on 2026-09-27. Target: the draft spec at
> `design/SPEC_refugium_mr1.md` as of commit `800ebbf`. Exit: 0 Critical /
> 0 Important after the lens set below is exhausted, then the spec may go to
> `writing-plans`.

Run the steps in order; each is cheaper than the next and feeds it.

## Step 1 — machine-check every measurable claim (no reviewers)

Write a throwaway script (Rust against md-codec / rust-miniscript where
possible) and record its output in `design/agent-reports/FACTCHECK-mr1.md`.
Claims to settle:

- Halving ladder from `older(65535)`: `⌊65535/2ⁿ⌋ = 2^(16−n) − 1`, n = 0…15;
  clamp-at-1 behaviour; order never inverts under floor+clamp.
- Maximum epoch 8,388,607 under stride 32 and md1's 2²⁹ − 1 varint cap.
- Miniscript rejects `older(0)` / `after(0)`, accepts `after(1)`,
  `after(500000000)`, `older(1)`, time-flag `older(4194305)`; rejects
  height/time mixing within one path.
- BIP 68: 16-bit value, 512-s units, type flag bit 22; BIP 65 threshold
  500,000,000.
- BIP 388 / 389: what `/<M;N>/*` permits (range, ordering, distinctness).
- md1 embedding: md1 payload starts on a 5-bit boundary after a padded
  header, so md1 data characters appear verbatim in the `mr1` string.
- md1 canonical tree order is well defined for the locked-branch index
  (slots 16–31), including `andor` and nested `tr` leaves.
- SLIP-0173: `mr` still unregistered.

## Step 2 — journey walk with the operator (live)

Operator role-plays; at each step ask: what do they hold exactly, what does
the tool do, what else might they reasonably do. Classify each divergence as
refusal / warning / default / not our concern / docs only; change the spec
only where the wrong outcome is worse than saying nothing. Journeys:

1. Create a first set from scratch (template, deltas, first receive address).
2. Upgrade an existing md1 wallet; what happens to the old plate.
3. Pick an epoch with `mr current`; migrate from a relict before its deadline.
4. Travel: presign a move to a short slot; come back; funds received after
   signing.
5. Heir holding only the plates (mk1 + mr1), no notes, stock Bitcoin Core.
6. Heir holding only the old md1 plate.
7. A second card on the same keys (should be refused).
8. Slot 15 / 16–31 address requested by mistake.

Record findings in `design/agent-reports/JOURNEY-mr1.md`.

## Step 3 — independent review rounds

Lenses fixed up front (stop when these questions run out, not when a round
is clean):

- **Funds safety / adversarial:** silent-miss paths, key reuse, early heir
  access, rounding/clamping surprises, epoch overflow.
- **Recovery completeness:** can an heir with only plates find every member?
  Gap rule, slot coverage, forward compatibility of the format.
- **Protocol facts:** BIP 65/68/388/389, miniscript semantics, signer
  realities — checked against authoritative source text.
- **Encoding / determinism:** header layout, set id, chunking, two
  implementations (Rust, Go port) producing identical bytes.

Conventions: each reviewer writes its own report to
`design/agent-reports/<lens>-r<N>.md` as its final action; persist commit
first, fold commit second (with the fact-check output in its message);
re-review only non-trivial folds, scoped to "did the fold fix it, did it add a
defect". Tiering: sonnet for mechanical checks, opus for design/adversarial.

**UC (multi-agent orchestration) for step 3: consent requested 2026-09-27,
not yet granted.** Without it, run the lenses as individual agents.
