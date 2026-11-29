#!/usr/bin/env python3
"""Arithmetic behind DESIGN_refugium_os.md W1 (entropy sources).

Covers: bits per source, roll counts for hashed and hand-checkable dice,
the roll-count distribution of the hand-checkable method (exact DP),
the fairness of each emitted bit (exact enumeration), a biased-die example,
letter-collision odds for existing seeds, and walk 2b's window odds.
Does NOT cover: any randomness generation (none is done), BIP-39/BIP-85
derivations (checked against mr's own vectors elsewhere).
Stdlib only; run: python3 -I design/refugium-os-tools/entropy_arith.py
"""
from fractions import Fraction as F
from math import log2, ceil

ROOT_BITS = 237          # spec §5c: 256 - 4 (letter A) - 15 (mask)
SEED_BITS = 252          # ordinary lettered seed: 256 - 4 (letter)
print("== bits needed: root", ROOT_BITS, "ordinary lettered seed", SEED_BITS)
print("ordinary seed layout check: 7 + 22*11 + 3 =", 7 + 22 * 11 + 3)

# hashed dice (mr root's method): log2(6) bits per roll
for need in (ROOT_BITS, SEED_BITS):
    n = ceil(need / log2(6))
    print(f"hashed dice: {need} bits need >= {n} rolls ({n*log2(6):.1f} bits);"
          f" 99 rolls = {99*log2(6):.1f} bits; 92 rolls = {92*log2(6):.1f} bits")

# hand-checkable dice (B18): 1-4 -> 2 bits (1=00 2=01 3=10 4=11), 5 -> 0, 6 -> 1
MAP = {1: "00", 2: "01", 3: "10", 4: "11", 5: "0", 6: "1"}
mean = sum(F(len(MAP[f]), 6) for f in MAP)
print("hand dice: mean bits per roll =", mean, f"= {float(mean):.4f}")
# fairness: P(bit value) given the number of bits a roll emits
for k in (1, 2):
    faces = [f for f in MAP if len(MAP[f]) == k]
    for pos in range(k):
        ones = sum(1 for f in faces if MAP[f][pos] == "1")
        print(f"  rolls emitting {k} bit(s): bit {pos} is 1 in {ones}/{len(faces)}")
# exact distribution of the number of rolls to reach `need` bits
def roll_dist(need):
    # state: bits so far (< need) -> probability; rolls counted
    dist = {0: F(1)}
    out = {}
    r = 0
    while dist:
        r += 1
        nxt = {}
        for b, p in dist.items():
            for add, q in ((2, F(4, 6)), (1, F(2, 6))):
                nb = b + add
                if nb >= need:
                    out[r] = out.get(r, F(0)) + p * q
                else:
                    nxt[nb] = nxt.get(nb, F(0)) + p * q
        dist = nxt
    return out
for need in (ROOT_BITS, SEED_BITS):
    d = roll_dist(need)
    exp = sum(r * p for r, p in d.items())
    cum, pct = F(0), {}
    for r in sorted(d):
        cum += d[r]
        for t in (F(1, 2), F(99, 100), F(999999, 1000000)):
            if t not in pct and cum >= t:
                pct[t] = r
    print(f"hand dice {need} bits: min {min(d)} max {max(d)} mean {float(exp):.2f}"
          f" median {pct[F(1,2)]} p99 {pct[F(99,100)]} p99.9999 {pct[F(999999,1000000)]}")
    # probability the last roll overshoots by one bit (a 2-bit roll when 1 bit was needed)
# overshoot probability: P(state need-1 is visited) * P(2-bit roll)
def visit_prob(need):
    # P(bits ever equals need-1)
    p = [F(0)] * (need + 1)
    p[0] = F(1)
    for b in range(need):
        if b + 1 <= need: p[b + 1] += p[b] * F(2, 6)
        if b + 2 <= need: p[b + 2] += p[b] * F(4, 6)
    return p[need - 1]
for need in (ROOT_BITS, SEED_BITS):
    v = visit_prob(need) * F(4, 6)
    print(f"hand dice {need} bits: P(last roll gives one bit too many) = {float(v):.4f}")

# biased die example: face 6 with p=0.25, others share 0.75 equally
ps = {f: (F(1, 4) if f == 6 else F(3, 20)) for f in MAP}
H = -sum(float(p) * log2(float(p)) for p in ps.values())
bits = sum(ps[f] * len(MAP[f]) for f in MAP)
print(f"biased die (P6=0.25): Shannon entropy per roll {H:.3f} bits; hand method takes"
      f" {float(bits):.3f} bits per roll; P(next 1-bit roll emits 1) = "
      f"{float(ps[6]/(ps[5]+ps[6])):.3f}")

# pills: 11 bits per draw
print("pills: root 22 draws =", 22 * 11, "bits, first", ROOT_BITS, "kept;"
      " ordinary seed: 7 flips + 22 draws + 3 flips =", 7 + 22 * 11 + 3)
# coins
print("coins: root", ROOT_BITS, "flips; ordinary seed", SEED_BITS, "flips")

# letter collisions among existing seeds (random letters, 16 values)
for n in (2, 3, 4, 5, 6):
    p = F(1)
    for i in range(n):
        p *= F(16 - i, 16)
    print(f"{n} random-letter seeds share a letter: {float(1-p):.4f}")

# walk 2b window exhaustion per letter
print("walk 2b: P(no letter L in 4096 tries) = (15/16)^4096 = 2^%.1f" % (4096 * log2(15 / 16)))
