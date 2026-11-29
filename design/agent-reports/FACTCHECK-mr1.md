# FACTCHECK-mr1 — stress-test step 1

Target: `design/SPEC_refugium_mr1.md` at `800ebbf`. Run 2026-09-27.

- Script: `scripts/factcheck/` (Rust, `cargo run --offline`), against md-codec
  0.48.3 (descriptor-mnemonic `18b4a761`, path dependency), rust-miniscript at
  the constellation's pinned rev `ff4732e`, rust-bitcoin 0.32. Full output:
  `scripts/factcheck/factcheck-output.txt`.
- Standards text fetched 2026-09-27 from `raw.githubusercontent.com`
  (bitcoin/bips master, satoshilabs/slips master) into
  `scripts/factcheck/sources/`; quotes below are from those files.
- Sample cards: six templates made with `md encode --path bip48` (taproot:
  `m/48h/0h/0h/3h`), template-only with an explicit shared origin, plus one
  Liana-shape `tr(UNSPENDABLE(liana),…)` card. Sizes are for these cards.

## Discrepancies (severity is for the review loop to set)

**D1. The ladder does not reach one block** (§5, the ladder paragraph).
Slots 0–14 give `⌊65535/2ˢ⌋` =
`[65535, 32767, 16383, 8191, 4095, 2047, 1023, 511, 255, 127, 63, 31, 15, 7, 3]`.
Slot 14 is 3 blocks; 1 is only reached at n = 16 or through slot 15, which
also opens every absolute lock. The spec's "65535, 32767, 16383, … , 1 (≈455
days down to one block)" is wrong for the slots that exist. Smaller values do
bottom out at 1 (`older(12960)`: slot 13 = 1).

**D2. Miniscript caps `after(n)` at 2³¹ − 1, not 2³² − 1** (§5, epoch axis).
BIP 379 (`bip-0379.md:135`): "`older(n)`, `after(n)` | 1 ≤ n < 2³¹".
rust-miniscript: `after(2147483648)` → "absolute locktimes in Miniscript have
a maximum value of 0x7fffffff". The spec only refuses an epoch past
2³² − 1, so it would derive members that miniscript rejects. For time locks
this ends the set at 2038-01-19: `after(1800000000)` with a one-year delta
has epochs 0 … 11 only (the spec's bound would allow 79). Height locks are
unaffected: `after(900000)` with Δ = 52,560 blocks runs to epoch 9,495 before
reaching 500,000,000.

**D3. Liana-shape taproot members cannot be md1 cards** (§5 "every member can
be exported as an md1 card"; §7 `mr member --as md1`). md-codec refuses any
use site other than `<0;1>` on a `LianaUnspendable` internal key:
`<0;1>` encodes, `<2;3>` → `UnspendableUseSiteNotCanonical`
(`md-codec/src/validate.rs:597`). That rule exists because devices derive the
unspendable key along `<0;1>`; what the internal key of member (e, s) should
be is undefined. §4 admission does not mention this shape.

**D4. "The md1 card's data characters appear unchanged inside the `mr1`
string" holds only when both are single strings** (§3 layout). The payload
claim itself holds: for all six cards, the md1 data symbols appear verbatim
in the `mr` symbol stream, starting right after the padded header. But:

- A single codex32 string carries at most 80 data symbols
  (`md-codec/src/codex32.rs:25`). A trial header (4-bit version, 2 presence
  flags, `delta_blocks` = 52,560 as an md1 varint) is 30 bits = 6 symbols, so
  card F (78 data symbols as md1) becomes 84 as `mr1` and must be chunked
  while the md1 card is not. Chunk headers break the verbatim run.
- Members grow as the chain grows: card F encodes as a single md1 string at
  `<2;3>` (79 symbols) but not at `<64;65>` (81, `PayloadTooLongForSingleString`)
  or at the maximum chain (91). `mr member --as md1` must fall back to
  chunked md1 for large templates.
- `md encode` recommends `--fingerprint @N` per slot for keyless templates and
  says it "costs about one extra md1 chunk", so realistic cards are often
  chunked already.

Measured data symbols (md1 at `<0;1>` → at the maximum chain → as `mr1` with
the 6-symbol trial header):

| card | template | md1 | max chain | mr1 |
|---|---|---|---|---|
| A | `wsh(or_d(pk,and_v(v:pkh,older(65535))))` | 27 | 40 | 33 |
| B | `wsh(or_i(… after(1000000)), multi 2)` | 30 | 43 | 36 |
| C | `wsh(or_d(multi 2, … after(1800000000)))` | 30 | 43 | 36 |
| D | `tr(@0,{…older(10)},{…older(time 5)})` | 38 | 51 | 44 |
| E | `wsh(andor(multi 2-of-3, older, or_i(…)))`, 7 keys | 55 | 68 | 61 |
| F | same shape, 14 keys, 4 locks | 78 | 91 (refused single) | 84 |

## Confirmed

- `⌊65535/2ⁿ⌋ = 2^(16−n) − 1` for n = 0…15 (16/16).
- `max(1, ⌊v/2ˢ⌋)` is monotone in v for every v ≤ 65535 and s ≤ 14
  (exhaustive), so the ladder never inverts the order of two relative locks.
- Halving must act on the 16-bit value with the type flag kept, as §5 says
  ("in its own units"): halving the raw `4194305` gives `2097152`, which
  drops bit 22.
- 65535 blocks ≈ 455.1 days; 65535 × 512 s ≈ 388.4 days.
- Maximum epoch = 8,388,607; member (8388607, 31) is `<536870910;536870911>`.
  md-codec encodes and round-trips that chain for all six cards and refuses
  `<536870911;536870912>` (varint cap 2²⁹ − 1).
- Miniscript: `older(0)` and `after(0)` rejected ("minimum value of 1");
  `after(1)`, `after(500000000)`, `older(1)`, `older(4194305)`,
  `after(2147483647)` accepted; `after(1)` also in tap context.
- Height and time `after()` in one path: rejected by the sane parser
  ("Contains a combination of heightlock and timelock"), **accepted by
  `from_str_insane`**; on different `or_i` branches, accepted. The `mr` tool
  must run the sane check (or md-codec's), not rely on parsing alone.
- `older(65536)` is accepted by rust-miniscript but refused by `md encode`
  ("BIP-68 reads only the low 16 bits … locks for 0 blocks"). In-units halving
  never produces such a value.
- BIP 65: `LOCK_TIME_THRESHOLD` = 500,000,000. BIP 68: type flag `1 << 22`,
  512-second units, mask `0x0000ffff` (`bip-0068.mediawiki:36,40,79,83`).
- BIP 388 (`bip-0388.mediawiki:153`): `/<NUM;NUM>/*` needs "two distinct
  decimal numbers NUM representing unhardened derivations". No ordering and
  no adjacency rule. Line 195: two occurrences of the same placeholder with
  `<M;N>` and `<P;Q>` must have disjoint sets. BIP 389 (lines 49–50): tuples
  in one descriptor must have equal length; no duplicate within a tuple.
  `<c;c+1>` shared by every key satisfies all of these.
- SLIP-0173: `md`, `mk`, `ms` registered (lines 332, 333, 354); `mr` and
  `mt` absent.

## Not machine-checked

- §5 locked-branch index (split rule, canonical tree order, `andor`, nested
  `tr` leaves): md1 decode→encode round-trips the tree unchanged, but the
  split rule has no implementation yet. For reviewers and for the Rust test
  vectors.
- Header bit layout, set-id hash, chunk header: still open in §9; the 30-bit
  header above is a trial layout for sizing only.
- Signer acceptance of `<M;N>` beyond `<0;1>` (open question 4).
