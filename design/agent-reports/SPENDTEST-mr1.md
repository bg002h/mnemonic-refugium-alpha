# SPENDTEST-mr1 — can members beyond `<0;1>` be received and spent?

Run 2026-09-27 on regtest by the controller (not an agent). Script:
`scripts/regtest-spend/regtest_spend.sh`; full output in the two logs beside
it. Answers the Bitcoin Core half of spec §9 Q4/Q5. **Hardware signers and
BIP 388 registration are not tested here** and still gate the plan.

Setup: three regtest wallets supply account keys for owners A, B and heir H.
Template `wsh(or_d(multi(2,A,B),and_v(v:pk(H),after(L))))`, members as split-
chain descriptors (`…/c/*` receive, `…/c+1/*` change), imported into a
watch-only wallet and one signing wallet per key. H0 = 300, Δ = 100.

| step | member | Core 30.99 (master `64a7c7c`) | Core 25.0 (Bitcoin Satellite v0.2.4) |
|---|---|---|---|
| import, receive | (0,0) `<0;1>`, (1,0) `<64;65>`, (2,16) `<160;161>` | all import, all receive | same |
| 2-of-2 owner spend, change to `c+1` | (1,0) | broadcast | broadcast |
| migration: `sendall` (0,0) → (1,0), no change | (0,0) | 1 in, 1 out, confirmed | broadcast |
| heir alone, opened slot (`after(1)`) | (2,16) | accepted at height 112 | accepted |
| heir alone before `after(400)` | (1,0) | refused (`-26`, non-final) | refused (`-26`) |
| heir alone at height 400 | (1,0) | accepted | accepted |
| multipath spelling `<64;65>` in one descriptor | (1,0) | imports | refused ("A function is needed within P2WSH") |

Findings:

- A chain pair far from `<0;1>` behaves exactly like `<0;1>` in Core's
  descriptor wallet, including PSBT signing by separate wallets, `sendall`
  migration and the heir path's `after()`.
- Core 25 refuses the multipath spelling, as md's coordinator table says
  for 24–28; split-chain descriptors (the spec's `export` and
  `member --as descriptor` form) work on both.
- Not covered: hardware signers, BIP 388 policy registration per member,
  other coordinators (Sparrow, Liana, Nunchuk), time-based `after()`, taproot
  templates, relative locks on ladder slots.
