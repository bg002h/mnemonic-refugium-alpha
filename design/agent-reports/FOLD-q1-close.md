# Fold: owner ruling closing Q1 (2026-10-04)

Ruling: Brian answered "Keep both" (15:11 UTC) to the two Q1 choices put to him in the spec thread. They were (1) the set-id hash: keep SHA-256 over "mr1/set" plus the preimage, cut to 64 bits, rather than a BIP-340 tagged hash; and (2) the version field: keep 3 bits, writing 0, rather than widening to 4 bits.

## r99 dispositions (0 / 0 / 4 / 5)

- m1: fixed. The new status entry names what it supersedes.
- m2: fixed. The Build impact now says the constants lose their prefix as Q11's did, and that `Question::Q1` goes once nothing carries it. It also names the doc comments and the plan lines.
- m3: fixed. The header fields and the status entry say that the format called v1 is written as version value 0.
- m4: fixed. The header-layout vectors are marked as pinned with the follow-ups' vectors.
- n1, n2, n4, n5: fixed.
- n3: kept. The §9 Q1 closing paragraph already quotes "Keep both".

## r100 dispositions (0 / 0 / 0 / 2)

- Ragged lines, and the stress-2 I8 entry not named among those superseded: kept. They are layout only, and the generic supersedes clause covers that entry.
