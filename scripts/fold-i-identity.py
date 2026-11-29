#!/usr/bin/env python3
"""Fold I's independent identity vectors (plan
`design/IMPLEMENTATION_PLAN_mr_fold_I.md` D4).

Writes `crates/mr-codec/tests/vectors/fold_i_identity.json`: for each of
seven named cards, its header bits, set id, card digest, each shape's
display id and the chain index of each (shape, epoch, slot) listed. Every
value is computed here, with the Python standard library only, from the
spec's text (`design/SPEC_refugium_mr1.md` §3 *Shapes*, "The card's
grammar" L10044-10057, "Shape block k" L10070-10081, "Identity"
L10114-10125, and the chain `c = 2·(S_total·e + σ)`, σ = base_k + s,
L10031-10033), never from `mr`'s code. The codec row
`fi_card_identity_matches_independent_script` rebuilds each card from
these inputs with the build, writes it, decodes it and compares every
output with this file.

Inputs, written below (`CARDS`): each card's header field values and each
shape's carried payload P_k as hex with its bit length. P_k is md-codec's
`encode_payload_unadmitted` of the shape's payload (path-less under the
path convention), which fold I does not change; each card's `source` says
where its payload came from. The rows-form slot table (none of these
cards has one) would be given as its bits (M5's row layout, which fold I
does not change either).

    python3 scripts/fold-i-identity.py           # write the JSON
    python3 scripts/fold-i-identity.py --check   # regenerate and diff it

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
OUT = ROOT / "crates" / "mr-codec" / "tests" / "vectors" / "fold_i_identity.json"

# Spec §3 *Purpose number on the card* (spec PR 35): the value version 0
# writes under the path-convention flag.
PURPOSE_NUMBER = 270028

# The cards (plan D4: (1) to (7)). Field names follow the spec: per shape
# (a) the shape flags are implied by the fields present, (b) delta_blocks,
# (c) delta_seconds, (d) anchor_height, (e) anchor_time, (f) U = units, (g)
# S_k = slots, (h) preset (an id) or rows_bits, (i) own_wallet (one entry
# per row 1 … S − 1: null unmarked, else its open-consent bit), (j) n and
# (k) mapping for k ≥ 1. `chains` lists the (shape, epoch, slot) whose
# chain index is computed.
CARDS = [
    {
        "name": "upgrade-convention",
        "plan": "(1) an `upgrade` card, K = 1, room 0, with the path convention",
        "source": "`mr upgrade` of the owner-heir md1 "
        "wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000)))) whose paths are the "
        "convention written out (test seeds A, B of tag m13b), --delta-blocks 65536, "
        "preset none, testnet",
        "network": "testnet",
        "header": {
            "horizon": None,
            "room": 0,
            "seat_map": None,
            "bundle": None,
            "convention": True,
            "rounds": None,
            "shapes": [
                {"delta_blocks": 65536, "units": 2, "slots": 1, "preset": 0},
            ],
        },
        "payloads": [(188, "20420018260a266976c004ce7802f088e5d02b9bb5fc9ca0")],
        "chains": [(0, 0, 0), (0, 1, 0)],
    },
    {
        "name": "upgrade-bip48",
        "plan": "(2) an `upgrade` card, K = 1, room 0, from a BIP 48 md1 "
        "(explicit paths, flag clear)",
        "source": "`mr upgrade` of the owner-heir md1 at m/48'/1'/i'/2' per seat "
        "(test seeds A, B of tag m13b, with the md1's Fingerprints TLV), "
        "--delta-blocks 65536, preset none, testnet",
        "network": "testnet",
        "header": {
            "horizon": None,
            "room": 0,
            "seat_map": None,
            "bundle": None,
            "convention": False,
            "rounds": None,
            "shapes": [
                {"delta_blocks": 65536, "units": 2, "slots": 1, "preset": 0},
            ],
        },
        "payloads": [
            (251, "a052d84709496c238e5400304c144cd2ed80099cf005e111cba057376bf93940")
        ],
        "chains": [(0, 0, 0), (0, 1, 0)],
    },
    {
        "name": "j1",
        "plan": "(3) J1's card (`create`, K = 1, room 16)",
        "source": "`mr create` of J1's template wsh(or_d(pk(@0),and_v(v:pkh(@1),"
        "older(52560)))) with seeds B and D of tag fi1, --seat-map B,D, preset "
        "none, testnet (no root: FI-1 precedes the root verbs)",
        "network": "testnet",
        "header": {
            "horizon": None,
            "room": 16,
            "seat_map": [1, 3],
            "bundle": None,
            "convention": True,
            "rounds": None,
            "shapes": [{"units": 2, "slots": 1, "preset": 0}],
        },
        "payloads": [(188, "20420018260a2669770000335402f08a86945f5b33ad83f0")],
        "chains": [(0, 0, 0)],
    },
    {
        "name": "j4",
        "plan": "(4) J4's (K = 2)",
        "source": "J4's shapes over seats B, D and the hot child (C): shape 0 J1's "
        "template on card seats 0, 1; shape 1 wsh(or_d(pk(@0),and_v(v:pkh(@1),"
        "older(4320)))) on card seats 0, 2; keyless, the Fingerprints TLV of "
        "seeds B, D of tag fi1 and child 24/0 of seed A of tag m13a; room 16; its "
        "hot-child bundle entry left out (`create --shapes` is FI-4's); testnet",
        "network": "testnet",
        "header": {
            "horizon": None,
            "room": 16,
            "seat_map": [1, 3, 2],
            "bundle": None,
            "convention": True,
            "rounds": None,
            "shapes": [
                {"units": 2, "slots": 1, "preset": 0},
                {"units": 2, "slots": 1, "preset": 0, "n": 2, "mapping": [0, 2]},
            ],
        },
        "payloads": [
            (188, "20420018260a2669770000335402f08a86945f5b33ad83f0"),
            (188, "20420018260a2669770000043802f08a86945f510f7771b0"),
        ],
        "chains": [(0, 0, 0), (1, 0, 0)],
    },
    {
        "name": "j3",
        "plan": "(5) J3's (K = 3)",
        "source": "J3's three shapes (journeys B6 §5): shape 0 wsh(or_d(multi(2,@0,"
        "@1,@2),and_v(v:pkh(@3),older(52560)))); shape 1 the 3-of-5 over card "
        "seats 0, 1, 2, 4, 5 and heir seat 6; shape 2 the 2-of-2 over card seats "
        "4, 5 and heir seat 3; keyless, the Fingerprints TLV of seeds B, C, E, D, "
        "F, H, G of tag fi1 (--seat-map B,C,E,D,F,H,G); room 16; testnet",
        "network": "testnet",
        "header": {
            "horizon": None,
            "room": 16,
            "seat_map": [1, 2, 4, 3, 5, 7, 6],
            "bundle": None,
            "convention": True,
            "rounds": None,
            "shapes": [
                {"units": 2, "slots": 1, "preset": 0},
                {
                    "units": 2,
                    "slots": 1,
                    "preset": 0,
                    "n": 6,
                    "mapping": [0, 1, 2, 4, 5, 6],
                },
                {"units": 2, "slots": 1, "preset": 0, "n": 3, "mapping": [4, 5, 3]},
            ],
        },
        "payloads": [
            (
                275,
                "20c20018260608864cd2f700003354031102a1a517d3c6609d71611e0918f6675b07e0",
            ),
            (
                359,
                "21420018260611014e266975c0000cd500c6905434a2fa3c6609d70b08f048c58a44"
                "f8b8cbf686d31a0cd6cc94",
            ),
            (238, "2082001826060845334b9c0000cd500be605227c5c5bf686d31acceb60fc"),
        ],
        "chains": [(0, 0, 0), (1, 0, 0), (2, 0, 0)],
    },
    {
        "name": "m15-owner-heir",
        "plan": "(6) `m15_offline.rs` `owner-heir` (S = 17, room 16)",
        "source": "`mr create --template-preset owner-heir --preset classic` of "
        "`m15_offline.rs` (the M15 partition's bacon and zebra seeds, letters B "
        "and P), signet",
        "network": "signet",
        "header": {
            "horizon": None,
            "room": 16,
            "seat_map": [1, 15],
            "bundle": None,
            "convention": True,
            "rounds": None,
            "shapes": [{"delta_blocks": 65536, "units": 2, "slots": 17, "preset": 1}],
        },
        "payloads": [(188, "20420018260a266976c004ce7802f0934d44b015d3883760")],
        "chains": [(0, 0, 0), (0, 1, 0)],
    },
    {
        "name": "m15-3of5-2heirs",
        "plan": "(7) `m15_offline.rs` `3of5-2heirs` (S = 18)",
        "source": "`mr create --template-preset 3of5-2heirs --preset classic "
        "--reorder-slot` of `m15_offline.rs` (the partition's seven seeds, "
        "letters B, F, G, M, N, O, P), signet",
        "network": "signet",
        "header": {
            "horizon": None,
            "room": 16,
            "seat_map": [1, 5, 6, 12, 13, 14, 15],
            "bundle": None,
            "convention": True,
            "rounds": None,
            "shapes": [{"delta_blocks": 65536, "units": 3, "slots": 18, "preset": 1}],
        },
        "payloads": [
            (
                513,
                "21820018261a110a07144e291c5338a8ca66975c0000ffff4cd2f36002673c018f51"
                "34d44b00631f8940102c358e7351309bcd99e5c107b40de46b472e9c41bb00",
            )
        ],
        "chains": [(0, 0, 0), (0, 1, 0)],
    },
]


class Bits:
    """A bit string, most significant bit first (spec §3 "Bit packing")."""

    def __init__(self) -> None:
        self.b: list[int] = []

    def put(self, v: int, n: int) -> "Bits":
        if v < 0 or v >= 1 << n:
            raise ValueError(f"{v} does not fit {n} bits")
        self.b.extend((v >> (n - 1 - i)) & 1 for i in range(n))
        return self

    def varint(self, v: int) -> "Bits":
        """md1's LP4-ext varint, minimal: [L:4][payload:L], L = 15 an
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


def shape_block_a_to_h(w: Bits, s: dict, own_flag: bool) -> None:
    """Fields (a) … (h) of a shape block; the own-wallet flag written only
    when `own_flag` (the display id's B_k and the set id clear it)."""
    present = lambda k: s.get(k) is not None  # noqa: E731
    flags = [
        present("delta_blocks"),
        present("delta_seconds"),
        present("anchor_height"),
        present("anchor_time"),
        present("preset"),
        present("own_wallet") and own_flag,
    ]
    for f in flags:
        w.put(int(f), 1)
    if present("delta_blocks"):
        w.varint(s["delta_blocks"])
    if present("delta_seconds"):
        w.put(s["delta_seconds"], 32)
    if present("anchor_height"):
        w.varint(s["anchor_height"])
    if present("anchor_time"):
        w.put(s["anchor_time"], 32)
    w.put(s["units"], 5)  # (f) U written as its value
    w.put(s["slots"] - 1, 5)  # (g)
    if present("preset"):
        w.put(s["preset"], 2)  # (h) the preset id, 2 bits (Q11)
    else:
        w.extend([int(c) for c in s["rows_bits"]])


def own_wallet_field(w: Bits, marks: list) -> None:
    """Field (i): one mark bit per row, then each marked row's consent."""
    for m in marks:
        w.put(int(m is not None), 1)
    for m in marks:
        if m is not None:
            w.put(int(m), 1)


def header_bits(h: dict, lengths: list[int], set_id_form: bool) -> Bits:
    """The card's header (spec §3 *Shapes*, "The card's grammar"); in the
    set id's form the horizon, bundle and seat-letter card flags and every
    shape's own-wallet flag are cleared and the horizon field, m, the seat
    map, the bundle list and every own-wallet field omitted."""
    shapes = h["shapes"]
    k_count = len(shapes)
    slot_sum = sum(s["slots"] for s in shapes)
    s_total = slot_sum + h["room"]
    shape_table = k_count > 1 or h["room"] > 0
    card = not set_id_form
    if h.get("bundle") is not None:
        raise ValueError("this script writes no bundle list")
    w = Bits()
    w.put(0, 3)  # the version: 0
    card_flags = [
        h["horizon"] is not None and card,
        False,  # successor
        False,  # addendum
        shape_table,
        False,  # bundle (none here)
        h["convention"],
        h["rounds"] is not None,
        h["seat_map"] is None and card,
    ]
    for f in card_flags:
        w.put(int(f), 1)
    if h["horizon"] is not None and card:
        w.put(h["horizon"], 5).put(0, 1)  # the horizon and the floor flag
    if shape_table:
        w.put(k_count - 1, 3).put(s_total - 1, 8)
    for k, s in enumerate(shapes):
        shape_block_a_to_h(w, s, own_flag=card)
        if card and s.get("own_wallet") is not None:
            own_wallet_field(w, s["own_wallet"])
        if k >= 1:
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


def card_values(c: dict) -> dict:
    h = c["header"]
    ps = [payload_bits(n, x) for n, x in c["payloads"]]
    if len(ps) != len(h["shapes"]):
        raise ValueError(f"{c['name']}: one payload per shape")
    lengths = [len(p) for p in ps]
    hb = header_bits(h, lengths[:-1], set_id_form=False)

    # Set id: SHA-256("mr1/set" ‖ B) cut to 64 bits, B the set id's header
    # form, then u16be(total_bits_k) ‖ P_k per shape, byte-padded.
    b = header_bits(h, lengths[:-1], set_id_form=True)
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
    # as n_k 5-bit card seats (shape 0: 0 … n₀ − 1) ‖ u16be(total_bits_k) ‖
    # P_k, MSB-first, one zero pad.
    ids = []
    for k, (s, p) in enumerate(zip(h["shapes"], ps)):
        if k == 0:
            # n₀ is P_0's md1 n: bits 5 … 9 of the payload hold n − 1.
            n0 = int("".join(map(str, p[5:10])), 2) + 1
            mapping = list(range(n0))
        else:
            mapping = s["mapping"]
        bk = Bits()
        shape_block_a_to_h(bk, s, own_flag=False)
        bk.put(len(mapping), 8)
        for seat in mapping:
            bk.put(seat, 5)
        bk.put(len(p), 16).extend(p)
        ids.append(sha256(b"mr1/shape", bk.packed())[:4].hex())

    # Chains: c = 2·(S_total·e + σ), σ = base_k + s, base_k = Σ_{j<k} S_j.
    s_total = sum(s["slots"] for s in h["shapes"]) + h["room"]
    chains = []
    for k, e, s in c["chains"]:
        base = sum(x["slots"] for x in h["shapes"][:k])
        chains.append([k, e, s, 2 * (s_total * e + base + s)])

    return {
        "header_bits": "".join(map(str, hb.b)),
        "set_id": set_id.hex(),
        "digest": digest.hex(),
        "display_ids": ids,
        "chains": chains,
    }


def document() -> str:
    cards = []
    for c in CARDS:
        h = dict(c["header"])
        h["shapes"] = [
            {
                "delta_blocks": s.get("delta_blocks"),
                "delta_seconds": s.get("delta_seconds"),
                "anchor_height": s.get("anchor_height"),
                "anchor_time": s.get("anchor_time"),
                "units": s["units"],
                "slots": s["slots"],
                "preset": s.get("preset"),
                "rows_bits": s.get("rows_bits"),
                "own_wallet": s.get("own_wallet"),
                **({"n": s["n"], "mapping": s["mapping"]} if "mapping" in s else {}),
            }
            for s in c["header"]["shapes"]
        ]
        cards.append(
            {
                "name": c["name"],
                "plan": c["plan"],
                "source": c["source"],
                "network": c["network"],
                "header": h,
                "shapes": [{"p_bits": n, "p_hex": x} for n, x in c["payloads"]],
                "out": card_values(c),
            }
        )
    doc = {
        "note": "Written by scripts/fold-i-identity.py (stdlib Python, from the "
        "spec's text); checked by the codec row "
        "fi_card_identity_matches_independent_script. Not written by `mr vectors`.",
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
            print(f"fold-i-identity: cannot read {OUT}: {e}", file=sys.stderr)
            return 1
        if have != text:
            print(
                f"fold-i-identity: {OUT.relative_to(ROOT)} differs from what the "
                "script writes",
                file=sys.stderr,
            )
            return 1
        print(f"fold-i-identity: {OUT.relative_to(ROOT)} matches ({len(CARDS)} cards)")
        return 0
    OUT.write_text(text, encoding="utf-8")
    print(f"fold-i-identity: wrote {OUT.relative_to(ROOT)} ({len(CARDS)} cards)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
