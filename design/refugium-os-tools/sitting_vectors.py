#!/usr/bin/env python3
"""W1 spec vectors (SPEC_mr_sitting.md §9.6): fixed fixture draws for a drawn
seed of letter C and the words they make, by coins, hand dice and pills.
Stdlib only; reads the BIP-39 English list from vendor/bip39. Run from the
repo root: python3 -I design/refugium-os-tools/sitting_vectors.py
Prints the fixture strings and the 24 words; the spec pastes its output.
Does NOT cover: BIP-32/85 derivation, fingerprints, ms1 strings (the build's
tests compute those with mr_codec)."""
import hashlib, re, sys

src = open("vendor/bip39/src/language/english.rs", encoding="utf-8").read()
WORDS = re.findall(r'"([a-z]+)"', src)
assert len(WORDS) == 2048, len(WORDS)

def fixture_bits(tag, n):
    out = ""
    i = 0
    while len(out) < n:
        h = hashlib.sha256(f"{tag} {i}".encode()).digest()
        out += "".join(f"{b:08b}" for b in h)
        i += 1
    return out[:n]

def dice_hand(rolls, n):
    m = {"1": "00", "2": "01", "3": "10", "4": "11", "5": "0", "6": "1"}
    bits = ""
    for k, r in enumerate(rolls, 1):
        bits += m[r]
        if len(bits) >= n:
            if k != len(rolls):
                raise ValueError(f"roll {k} reached {n} bits; {len(rolls)} given")
            return bits[:n]
    raise ValueError(f"{len(rolls)} rolls make {len(bits)} of {n} bits")

def rolls_for(bits):
    # inverse of dice_hand: emit 2-bit rolls for pairs (fixture only)
    inv = {"00": "1", "01": "2", "10": "3", "11": "4"}
    out = ""
    i = 0
    while i + 2 <= len(bits):
        out += inv[bits[i:i+2]]; i += 2
    if i < len(bits):
        out += "5" if bits[i] == "0" else "6"
    return out

def words_of(ent_bits):
    assert len(ent_bits) == 256
    ent = int(ent_bits, 2).to_bytes(32, "big")
    cs = f"{hashlib.sha256(ent).digest()[0]:08b}"
    allbits = ent_bits + cs
    return [WORDS[int(allbits[i*11:(i+1)*11], 2)] for i in range(24)], ent.hex()

LETTER_C = "0010"
bits = fixture_bits("mr-sitting fixture C", 252)
coins = "".join("H" if b == "1" else "T" for b in bits)
rolls = rolls_for(bits)
assert dice_hand(rolls, 252) == bits
words, ent = words_of(LETTER_C + bits)
# pills: 7 flips, 22 words, 3 flips
first7, mid, last3 = bits[:7], bits[7:249], bits[249:]
pills = [WORDS[int(mid[i*11:(i+1)*11], 2)] for i in range(22)]
print("letter C, 252 holder bits")
print("coins:", coins)
print("dice-hand rolls (%d):" % len(rolls), rolls)
print("pills flips7:", "".join("H" if b=="1" else "T" for b in first7))
print("pills words:", " ".join(pills))
print("pills flips3:", "".join("H" if b=="1" else "T" for b in last3))
print("entropy hex:", ent)
print("words:", " ".join(words))
assert words[1:23] == pills, "words 2-23 are the pill words"
print("check: words 2-23 equal the pill words: ok")
# small dice-hand vectors
print("dice_hand('123456', 10) =", dice_hand("123456", 10))
print("dice_hand('11', 3) =", dice_hand("11", 3))
for bad in [("1", 3), ("111", 3)]:
    try:
        dice_hand(*bad)
    except ValueError as e:
        print("dice_hand%r refused: %s" % (bad, e))

# root 1 (letters B,D): 237 flips
rbits = fixture_bits("mr-sitting fixture root 1", 237)
print("root 1 coins (237):", "".join("H" if b == "1" else "T" for b in rbits))
mask = "".join("1" if L in "BD" else "0" for L in "BCDEFGHIJKLMNOP")
rw, rent = words_of("0000" + mask + rbits)
print("root 1 words:", " ".join(rw))

def brought(tag, letter, nbytes):
    i = 0
    while True:
        e = hashlib.sha256(f"{tag} {i}".encode()).digest()[:nbytes]
        if e[0] >> 4 == letter:
            b = "".join(f"{x:08b}" for x in e)
            cs = f"{hashlib.sha256(e).digest()[0]:08b}"[: nbytes * 8 // 32]
            a = b + cs
            return [WORDS[int(a[k*11:(k+1)*11], 2)] for k in range(len(a) // 11)]
        i += 1

print("brought 24 (letter K):", " ".join(brought("mr-sitting fixture brought24", 10, 32)))
print("brought 12 (letter M):", " ".join(brought("mr-sitting fixture brought12", 12, 16)))
print("brought 24 (letter B, clash):", " ".join(brought("mr-sitting fixture clashB", 1, 32)))
