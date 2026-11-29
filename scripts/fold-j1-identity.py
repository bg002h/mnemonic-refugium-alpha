#!/usr/bin/env python3
"""Fold J slice J1's independent identity vectors (spec "Fold J, slice
J1", Build impact (1); TRACE row `fj1_hdr_identity_matches_independent_script`;
plan `design/PLAN_build_fold-j1.md`).

Writes `crates/mr-codec/tests/vectors/fold_j1_identity.json`: for each of
the six TRACE fixture cards N, A, A2, S, SA and R, its header bits, set
id, card digest, each shape's display id and the chain index of each
(shape, epoch, slot) listed. Every value is computed here, with the Python
standard library only, from the spec's text (`design/SPEC_refugium_mr1.md`
§3 *Shapes*: "The card's grammar" with the successor and addendum links,
"Shape block k" with fields (j) and (k) on an addendum's shape 0,
"Identity"; §5d: member (e, s) of addendum shape k uses chain
`c = 2·(S_total·e + σ)`, σ = σ_base + Σ_{j<k} S_j + s), never from `mr`'s
code. A link field is computed from the card it names (S's `pred_digest`
and `pred_set_id` are N's digest and set id, computed here first).

Inputs, written below (`CARDS`): each card's header field values and each
shape's carried payload P_k as hex with its bit length. P_k is md-codec's
`encode_payload_unadmitted` of the shape's payload (path-less under the
path convention), which fold J does not change: each was measured at
`53113fef` from a first card `mr create` made with the same template in
local seats and the same seeds' Fingerprints TLV entries (the TRACE
fixture seeds `root_fixtures::own_seed(L, i, "")`), so the build's later
cards carry the same P_k.

    python3 scripts/fold-j1-identity.py           # write the JSON
    python3 scripts/fold-j1-identity.py --check   # regenerate and diff it

`--check` exits 1 when the committed file differs from what this script
writes, 0 when it is the same.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "crates" / "mr-codec" / "tests" / "vectors" / "fold_j1_identity.json"

# Spec §3 *Purpose number on the card*: the value version 0 writes under
# the path-convention flag.
PURPOSE_NUMBER = 270028

# The measured payloads (see the module doc): P_k bit length and hex.
N0 = (176, "2082001821822182f988d8cd58a6d4480cdec022b94b")  # multi(2,@0,@1,@2): B, C, F
N1 = (188, "20420018260a2669570000335402f091b19ab15b51203370")  # or_d(pk,and_v(v:pk,older)): B, C
A0 = (136, "204200182182142f091b19ab152a3ed0c9")  # multi(2,@0,@1): B, G
A2_0 = (136, "204200182182142f096a24066f2a3ed0c9")  # multi(2,@0,@1): C, G
S0 = (176, "2082001821822182f988d8cd58a6d4480cded07494bc")  # multi(2,@0,@1,@2): B, C, H

# Seed letters as 4-bit values (A = 0).
B, C, F, G, H = 1, 2, 5, 6, 7

# The cards, in an order where every card a link names comes first. Field
# names follow the spec: per shape (f) U = units, (g) S_k = slots, (h)
# preset (an id), (j) n and (k) mapping (k >= 1, and shape 0 of an
# addendum); `s_total` is S_total; `link` is None (a first card),
# {"successor": card name} or {"addendum": parent card name, "sigma_base",
# "n_new"}. `chains` lists the (shape, epoch, slot) whose chain index is
# computed.
CARDS = [
    {
        "name": "N",
        "trace": "fixture N (first card, K = 2, room 16)",
        "network": "testnet",
        "header": {
            "horizon": None,
            "link": None,
            "s_total": 18,
            "seat_map": [B, C, F],
            "convention": True,
            "rounds": None,
            "shapes": [
                {"units": 1, "slots": 1, "preset": 0},
                {"units": 2, "slots": 1, "preset": 0, "n": 2, "mapping": [0, 1]},
            ],
        },
        "payloads": [N0, N1],
        "chains": [(0, 0, 0), (0, 1, 0), (1, 0, 0), (1, 1, 0)],
    },
    {
        "name": "A",
        "trace": "fixture A (addendum of N: sigma_base 2, n_new 1, m 4)",
        "network": "testnet",
        "header": {
            "horizon": None,
            "link": {"addendum": "N", "sigma_base": 2, "n_new": 1},
            "s_total": 18,
            "seat_map": [B, C, F, G],
            "convention": True,
            "rounds": None,
            "shapes": [
                {"units": 1, "slots": 1, "preset": 0, "n": 2, "mapping": [0, 3]},
            ],
        },
        "payloads": [A0],
        "chains": [(0, 0, 0), (0, 1, 0)],
    },
    {
        "name": "A2",
        "trace": "fixture A2 (addendum of N given A: sigma_base 3, n_new 0)",
        "network": "testnet",
        "header": {
            "horizon": None,
            "link": {"addendum": "N", "sigma_base": 3, "n_new": 0},
            "s_total": 18,
            "seat_map": [B, C, F, G],
            "convention": True,
            "rounds": None,
            "shapes": [
                {"units": 1, "slots": 1, "preset": 0, "n": 2, "mapping": [1, 3]},
            ],
        },
        "payloads": [A2_0],
        "chains": [(0, 0, 0), (0, 1, 0)],
    },
    {
        "name": "S",
        "trace": "fixture S (carry-over successor of N: seat @2 letter H, round 1)",
        "network": "testnet",
        "header": {
            "horizon": None,
            "link": {"successor": "N"},
            "s_total": 18,
            "seat_map": [B, C, H],
            "convention": True,
            "rounds": [(2, 1)],
            "shapes": [
                {"units": 1, "slots": 1, "preset": 0},
                {"units": 2, "slots": 1, "preset": 0, "n": 2, "mapping": [0, 1]},
            ],
        },
        "payloads": [S0, N1],
        "chains": [(0, 0, 0), (0, 1, 0), (1, 0, 0), (1, 1, 0)],
    },
    {
        "name": "SA",
        "trace": "fixture SA (S given A: three shapes, A's at sigma 2)",
        "network": "testnet",
        "header": {
            "horizon": None,
            "link": {"successor": "N"},
            "s_total": 18,
            "seat_map": [B, C, H, G],
            "convention": True,
            "rounds": [(2, 1)],
            "shapes": [
                {"units": 1, "slots": 1, "preset": 0},
                {"units": 2, "slots": 1, "preset": 0, "n": 2, "mapping": [0, 1]},
                {"units": 1, "slots": 1, "preset": 0, "n": 2, "mapping": [0, 3]},
            ],
        },
        "payloads": [S0, N1, A0],
        "chains": [(0, 0, 0), (1, 0, 0), (2, 0, 0), (2, 1, 0)],
    },
    {
        "name": "R",
        "trace": "fixture R (room successor of N: every seat round 1, room 16)",
        "network": "testnet",
        "header": {
            "horizon": None,
            "link": {"successor": "N"},
            "s_total": 18,
            "seat_map": [B, C, F],
            "convention": True,
            "rounds": [(0, 1), (1, 1), (2, 1)],
            "shapes": [
                {"units": 1, "slots": 1, "preset": 0},
                {"units": 2, "slots": 1, "preset": 0, "n": 2, "mapping": [0, 1]},
            ],
        },
        "payloads": [N0, N1],
        "chains": [(0, 0, 0), (1, 0, 0)],
    },
]


class Bits:
    """An MSB-first bit list."""

    def __init__(self) -> None:
        self.b: list[int] = []

    def put(self, v: int, n: int) -> "Bits":
        if v < 0 or v >= 1 << n:
            raise ValueError(f"{v} does not fit {n} bits")
        self.b.extend((v >> (n - 1 - i)) & 1 for i in range(n))
        return self

    def put_bytes(self, data: bytes) -> "Bits":
        for byte in data:
            self.put(byte, 8)
        return self

    def varint(self, v: int) -> "Bits":
        """md1's LP4-ext varint (spec §3 "Varint encoding as md1"): a 4-bit
        length L then L bits; L = 15 escapes to the 4-bit high length, the
        extension [L_high:4][low:14][high:L_high]."""
        length = v.bit_length()
        if length <= 14:
            self.put(length, 4)
            if length:
                self.put(v, length)
        else:
            high = length - 14
            self.put(15, 4).put(high, 4).put(v & 0x3FFF, 14).put(v >> 14, high)
        return self

    def extend(self, other: list[int]) -> "Bits":
        self.b.extend(other)
        return self

    def packed(self) -> bytes:
        """Packed into bytes, the last zero-filled."""
        bits = self.b + [0] * (-len(self.b) % 8)
        return bytes(
            sum(bit << (7 - i) for i, bit in enumerate(bits[k : k + 8]))
            for k in range(0, len(bits), 8)
        )


def payload_bits(nbits: int, hexs: str) -> list[int]:
    data = bytes.fromhex(hexs)
    bits = [(data[i // 8] >> (7 - i % 8)) & 1 for i in range(len(data) * 8)]
    if nbits > len(bits) or any(bits[nbits:]):
        raise ValueError("P's hex holds bits past its length")
    return bits[:nbits]


def shape_block_a_to_h(w: Bits, s: dict) -> None:
    """Fields (a) … (h) of a shape block (none of these cards has a delta,
    an anchor or an own-wallet field: the six shape flags are 0 but the
    preset flag)."""
    for f in [False, False, False, False, s.get("preset") is not None, False]:
        w.put(int(f), 1)
    w.put(s["units"], 5)  # (f) U written as its value
    w.put(s["slots"] - 1, 5)  # (g)
    w.put(s["preset"], 2)  # (h) the preset id, 2 bits


def header_bits(h: dict, lengths: list[int], set_id_form: bool, done: dict) -> Bits:
    """The card's header (spec §3 *Shapes*, "The card's grammar", with the
    successor and addendum links read straight after the horizon field);
    in the set id's form the horizon, bundle and seat-letter card flags are
    cleared and the horizon field, m and the seat map omitted. The
    successor and addendum flags and the link fields stay in both forms."""
    shapes = h["shapes"]
    k_count = len(shapes)
    link = h["link"]
    addendum = link is not None and "addendum" in link
    successor = link is not None and "successor" in link
    card = not set_id_form
    w = Bits()
    w.put(0, 3)  # the version: 0
    card_flags = [
        h["horizon"] is not None and card,
        successor,
        addendum,
        True,  # the shape table: every card here has room or K >= 2
        False,  # bundle (none here)
        h["convention"],
        h["rounds"] is not None,
        h["seat_map"] is None and card,
    ]
    for f in card_flags:
        w.put(int(f), 1)
    if h["horizon"] is not None and card:
        w.put(h["horizon"], 5).put(0, 1)  # the horizon and the floor flag
    if successor:
        pred = done[link["successor"]]
        w.put_bytes(bytes.fromhex(pred["digest"]))  # pred_digest, 64 bits
        w.put_bytes(bytes.fromhex(pred["set_id"]))  # pred_set_id, 64 bits
    if addendum:
        parent = done[link["addendum"]]
        w.put_bytes(bytes.fromhex(parent["set_id"]))  # parent_set_id, 64 bits
        w.put(link["sigma_base"], 8)  # σ_base
        w.put(link["n_new"], 5)  # n_new
    w.put(k_count - 1, 3).put(h["s_total"] - 1, 8)
    for k, s in enumerate(shapes):
        shape_block_a_to_h(w, s)
        if k >= 1 or addendum:
            w.put(s["n"] - 1, 5)  # (j)
            for seat in s["mapping"]:  # (k)
                w.put(seat, 5)
        if k < k_count - 1:
            w.varint(lengths[k])  # (l)
    if h["seat_map"] is not None and card:
        w.put(len(h["seat_map"]) - 1, 5)
        for letter in h["seat_map"]:
            w.put(letter, 4)
    if h["convention"]:
        w.varint(PURPOSE_NUMBER)
    if h["rounds"] is not None:
        w.put(len(h["rounds"]) - 1, 5)
        for seat, rnd in h["rounds"]:
            w.put(seat, 5).varint(rnd)
    return w


def sha256(*parts: bytes) -> bytes:
    d = hashlib.sha256()
    for p in parts:
        d.update(p)
    return d.digest()


def card_values(c: dict, done: dict) -> dict:
    h = c["header"]
    ps = [payload_bits(n, x) for n, x in c["payloads"]]
    if len(ps) != len(h["shapes"]):
        raise ValueError(f"{c['name']}: one payload per shape")
    lengths = [len(p) for p in ps]
    hb = header_bits(h, lengths[:-1], False, done)

    # Set id: SHA-256("mr1/set" ‖ B) cut to 64 bits, B the set id's header
    # form, then u16be(total_bits_k) ‖ P_k per shape, byte-padded.
    b = header_bits(h, lengths[:-1], True, done)
    for p in ps:
        b.put(len(p), 16).extend(p)
    set_id = sha256(b"mr1/set", b.packed())[:8]

    # Digest: SHA-256("mr1/card" ‖ u32be(Lh) ‖ H ‖ Σ_k (u32be(total_bits_k)
    # ‖ P_k) ‖ pad), its first 8 bytes.
    d = Bits().extend(hb.b)
    for p in ps:
        d.put(len(p), 32).extend(p)
    digest = sha256(b"mr1/card", len(hb.b).to_bytes(4, "big"), d.packed())[:8]

    # Display id: the first 32 bits of SHA-256("mr1/shape" ‖ B_k), B_k =
    # fields a–h with the own-wallet flag cleared ‖ u8(n_k) ‖ the mapping
    # as n_k 5-bit card seats (shape 0 of a first card or a successor:
    # 0 … n₀ − 1; of an addendum: its written mapping) ‖ u16be(total_bits_k)
    # ‖ P_k, MSB-first, one zero pad.
    addendum = h["link"] is not None and "addendum" in h["link"]
    ids = []
    for k, (s, p) in enumerate(zip(h["shapes"], ps)):
        if k == 0 and not addendum:
            # n₀ is P_0's md1 n: bits 5 … 9 of the payload hold n − 1.
            n0 = int("".join(map(str, p[5:10])), 2) + 1
            mapping = list(range(n0))
        else:
            mapping = s["mapping"]
        bk = Bits()
        shape_block_a_to_h(bk, s)
        bk.put(len(mapping), 8)
        for seat in mapping:
            bk.put(seat, 5)
        bk.put(len(p), 16).extend(p)
        ids.append(sha256(b"mr1/shape", bk.packed())[:4].hex())

    # Chains: c = 2·(S_total·e + σ), σ = σ_base + Σ_{j<k} S_j + s (σ_base
    # 0 on a card that is not an addendum).
    sigma_base = h["link"]["sigma_base"] if addendum else 0
    chains = []
    for k, e, s in c["chains"]:
        base = sigma_base + sum(x["slots"] for x in h["shapes"][:k])
        chains.append([k, e, s, 2 * (h["s_total"] * e + base + s)])

    return {
        "header_bits": "".join(map(str, hb.b)),
        "set_id": set_id.hex(),
        "digest": digest.hex(),
        "display_ids": ids,
        "chains": chains,
    }


def document() -> str:
    cards = []
    done: dict = {}
    for c in CARDS:
        out = card_values(c, done)
        done[c["name"]] = out
        h = dict(c["header"])
        h["rounds"] = [list(r) for r in h["rounds"]] if h["rounds"] is not None else None
        cards.append(
            {
                "name": c["name"],
                "trace": c["trace"],
                "network": c["network"],
                "header": h,
                "shapes": [{"p_bits": n, "p_hex": x} for n, x in c["payloads"]],
                "out": out,
            }
        )
    doc = {
        "note": "Written by scripts/fold-j1-identity.py (stdlib Python, from the "
        "spec's text); checked by the codec row "
        "fj1_hdr_identity_matches_independent_script. Not written by `mr vectors`.",
        "cards": cards,
    }
    return json.dumps(doc, indent=2, ensure_ascii=False) + "\n"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument(
        "--check",
        action="store_true",
        help="regenerate and compare with the committed file",
    )
    a = ap.parse_args()
    text = document()
    if a.check:
        try:
            have = OUT.read_text(encoding="utf-8")
        except OSError as e:
            print(f"fold-j1-identity: cannot read {OUT}: {e}", file=sys.stderr)
            return 1
        if have != text:
            print(
                f"fold-j1-identity: {OUT.relative_to(ROOT)} differs from what the "
                "script writes",
                file=sys.stderr,
            )
            return 1
        print(f"fold-j1-identity: {OUT.relative_to(ROOT)} matches ({len(CARDS)} cards)")
        return 0
    OUT.write_text(text, encoding="utf-8")
    print(f"fold-j1-identity: wrote {OUT.relative_to(ROOT)} ({len(CARDS)} cards)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
