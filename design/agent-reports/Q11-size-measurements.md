# Q11 size measurements: mr1 card sizes against the provisional chunk layout

Date: 2026-09-29. Measurement only: no code or doc in any repository was
changed. Inputs:

- mnemonic-refugium, branch `claude/project-thread-o0042a` at `8afec3b`
  (read-only). The writer and decoder of phases M4 to M8, with the provisional
  Q11 values of `crates/mr-codec/src/layout.rs`.
- md-codec 0.48.4 at `/home/claude/descriptor-mnemonic` (`be1058f`). Its
  `crates/md-codec/src` is identical to the pinned rev `6cf6599`
  (`git diff --stat 6cf6599 HEAD -- crates/md-codec/src` is empty).
- mnemonic-engrave `design/journeys/inputs-rcw/policy-{tr,wsh}.txt` and
  `inputs-pathological/wallet-policy{,-tr}.txt`, with the seed-to-seat
  mapping from `derive-pathological-keys.sh`.

Harness: a copy of the workspace at `/home/claude/scratch-q11/` (no `vendor/`,
no `.git`), with one example,
`/home/claude/scratch-q11/crates/mr-codec/examples/q11_sizes.rs`. It was built
with the dev profile (`opt-level = 2`, debug assertions on, no `--release`),
and `target/` is under `/home/claude/scratch-q11/`. The raw output is
`/home/claude/scratch-q11/results.tsv`. Every card below was written by
`chunked::encode_card_strings`, which decodes each card back before it returns
it. So every card measured passes decode (all D rules), and its (0, 0) md1 card
comes from the decoded card's own `Card::md1_00()`.

Conventions. A **char** is one engraved character of a whole string: `mr1` or
`md1`, the data symbols and the 13 checksum symbols. **Content** is Q11's
chunked content: the header's symbols, then P, then zero bits to a byte
boundary. **H** is the header's field bits and **P** is the carried payload.
**md1** is the (0, 0) md1 card that the mr1 card carries, as `decode` prints
it: built from P⁺, so with its origin paths rebuilt, in md-cli's form (single
when it fits 80 symbols, else md-codec's `split_unadmitted`).

---

## 1. md1's own limits (md-codec 0.48.4)

| limit | value | source |
|---|---|---|
| Single-string cap | 80 data symbols = 400 bits; 3 + 80 + 13 = **96 chars** | `codex32.rs:25` (`REGULAR_DATA_SYMBOLS_MAX = 80`), `:18` (13-symbol checksum), enforced at `:89` in `wrap_payload` (`:82`) |
| Chunk header | 37 bits: 4-bit version, chunked flag, 20-bit chunk-set id, 6-bit count − 1, 6-bit index | `chunk.rs:52-56` |
| Chunk count cap | 1 … 64 (a count of 1 is legal in md1) | `chunk.rs:27`, `:38`; `split` refuses more than 64 at `:302` |
| Bytes per chunk, **writer** | count = ⌈bytes·8 / 320⌉, so at most **40 bytes** per chunk (37 + 320 = 357 bits = 72 symbols = **88 chars**) | `chunk.rs:225` (`SINGLE_STRING_PAYLOAD_BIT_LIMIT = 64 * 5`), `:301`, `:314` |
| Bytes per chunk, **reader** | (symbols·5 − 37) / 8, so up to **45 bytes** at 80 symbols (96 chars) | `chunk.rs:402` |
| Max payload, writer | 64 × 40 = **2,560 bytes = 20,480 bits**; 64 × 88 = **5,632 chars** | the above |
| Max payload, reader | 64 × 45 = 2,880 bytes; 64 × 96 = 6,144 chars | the above |

mr's own bound on P is md1's writer maximum: `card.rs:83`,
`MAX_TOTAL_BITS = 20_480` (spec §3, "`total_bits` ≤ 20,480").

## 2. mr1's provisional layout (as measured)

- Single string: at most 80 data symbols (`bch.rs:63`). The writer chooses the
  single form when the header symbols plus P fit 80 symbols (`chunked.rs:470`),
  so at most **96 chars**.
- Chunked: a 37-bit header (`layout.rs:182`), at most (400 − 37) / 8 = **45
  bytes** of content per chunk (`layout.rs:190`), and 2 … 64 chunks
  (`layout.rs:165`, `:172`, `chunked.rs:64`). Count = max(2, ⌈len/45⌉)
  (`chunked.rs:179`), and slices are balanced at ⌈len/count⌉ (`chunked.rs:189`).
  A full chunk is 37 + 360 = 397 bits = 80 symbols = **96 chars**.
- **The largest mr1 card** is 2,880 content bytes, in 64 chunks of 96 chars =
  **6,144 chars**. That is 1.09 × md1's writer maximum in chars and 1.125 × in
  bytes. **2,880 is exactly md1's reader ceiling** (64 × 45), not its writer
  ceiling (64 × 40).

## 3. Templates

The spec's three `create` presets (§7), in both forms, are used verbatim:

| name | template |
|---|---|
| owner-heir | `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))` |
| owner-heir-tr | `tr(UNSPENDABLE(liana),{pk(@0),and_v(v:pk(@1),after(1260000))})` |
| 2of3-heir | `wsh(or_d(thresh(2,pk(@0),s:pk(@1),s:pk(@2)),and_v(v:pkh(@3),after(1260000))))` |
| 2of3-heir-tr | `tr(UNSPENDABLE(liana),{thresh(2,pk(@0),s:pk(@1),s:pk(@2)),and_v(v:pk(@3),after(1260000))})` |
| 3of5-2heirs | `wsh(or_d(thresh(3,pk(@0),s:pk(@1),s:pk(@2),s:pk(@3),s:pk(@4)),or_i(and_v(v:pkh(@5),older(65535)),and_v(v:pkh(@6),after(1260000)))))` |
| 3of5-2heirs-tr | `tr(UNSPENDABLE(liana),{thresh(3,pk(@0),s:pk(@1),s:pk(@2),s:pk(@3),s:pk(@4)),{and_v(v:pk(@5),older(65535)),and_v(v:pk(@6),after(1260000))}})` |

The engrave journeys' wallets needed adaptation. `NUMS` below is the BIP 341 H
point `50929b74…803ac0`, kept as the bare key the originals use.

| name | template used | adaptation |
|---|---|---|
| RCW-tr | `tr(NUMS,{multi_a(3,@0,@1,@2),{and_v(v:older(32768),multi_a(2,@3,@4)),{and_v(v:after(1173520),pk(@5)),and_v(v:after(1383520),pk(@6))}}})` | The three `and_v(v:sha256(…), X)` became `X`, because `create`/`upgrade` refuse a hash fragment (spec §4 P, "hashlocks are deferred in this release"). The paths `270028'/0'/8'/0'` were dropped for the path convention. |
| RCW-wsh | `wsh(or_i(multi(3,@0,@1,@2),or_i(and_v(v:older(32768),multi(2,@3,@4)),or_i(and_v(v:after(1173520),pk(@5)),and_v(v:after(1383520),pk(@6))))))` | The same, with paths `270028'/0'/9'/1'`. |
| pathological-wsh | `wsh(or_i(and_v(v:after(1000000),multi(3,@0,@1,@2)),or_i(and_v(v:after(1893456000),multi(2,@3,@4,@5)),or_i(and_v(v:older(65535),multi(2,@6,@7)),and_v(v:older(4255898),multi(1,@8,@9,@10))))))` | The two sha256 conjuncts were removed. It needs **both** deltas, `delta_blocks` 65,536 and `delta_seconds` 39,321,600, because it has a height and a time `after()` (in different branches, which is legal). Its natural seat map is **A,A,A,A,B,B,B,B,C,C,C** (three masters, per `derive-pathological-keys.sh`), so it is a written, non-identity map. |
| pathological-tr | `tr(NUMS,{and_v(v:after(1000000),multi_a(3,@0,@1,@2)),{and_v(v:after(1893456000),multi_a(2,@3,@4,@5)),{and_v(v:older(65535),multi_a(2,@6,@7)),and_v(v:older(4255898),multi_a(1,@8,@9,@10))}}})` | The same. |
| RCW-tr / pathological-wsh **AS ENGRAVED** | the original texts from `inputs-rcw/policy-tr.txt` and `inputs-pathological/wallet-policy.txt`, with the hashes kept | Not issuable (P), but decode reads them. They are measured to show what the hashlocks cost. |

I used the RCW from `inputs-rcw/policy-*.txt`, which has 7 keys. The
transcript's line-54 form differs: it has 6 keys and a keyless sha256 leaf.

### Card variants

The epoch axis for each card is `delta_blocks` 65,536, plus `delta_seconds`
39,321,600 when the template has a time `after()`. Anchors come from the
template's own `after()`s. Every variant except "upgrade keyed" uses the path
convention.

| variant | slot table | seat map | TLVs | other fields |
|---|---|---|---|---|
| min none/no-fp | preset `none` (S = 1) | identity (flag) | none (`--no-fingerprints`) | — |
| min none/fp | `none` | identity | Fingerprints (the default) | — |
| min classic/fp | preset `classic` (S = 16 + L) | identity | Fingerprints | — |
| 31 light rows/fp | 31 custom rows, 1–2 units each, small arguments | identity | Fingerprints | — |
| **typical** | **8 custom rows**, 2 units each, small arguments (`shift:±1`, `scale:-1`, `add-wait:4320`, `add-deadline-height:+1`, `off`, …) | **written, non-identity** (the pathological map; otherwise @0 and @1 swapped) | Fingerprints | **bundle of 3** (a kind-0 card, `B:84:0`, and the hot child `A/24/0:86:0` with letter P), **horizon 25** |
| **worst realistic** | **31 rows**, every changeable unit changed in every row, heavier arguments (`set-wait:52560`, `to-wait:52560`, `add-wait:52560`, …) | written, non-identity | Fingerprints | the **full bundle list of 16** (5 kind-0, 4 kind-1, `held`, 5 lettered accounts, 1 child), horizon 31, an **own-wallet field** with 8 marked rows, and **rounds**: every seat at round 1 (a moved set) |
| worst + upgrade keyed | the same as worst realistic | written | Fingerprints **and Pubkeys** (every seat keyed) | flag clear: explicit origin paths (the pathological wallet's BIP 48 accounts, RCW's `270028'/…`), no rounds |

The custom rows were built to pass every decode rule (D). They were not run
through `create`'s policy checks (P: the member row check, duplicate members),
and those checks do not change any size.

---

## 4. Results

Columns: n seats, U units, S slots, rows bits, H bits, P bits, content bytes,
data symbols. **mr1**: strings (chars per string) = total chars. **md1**: the
P⁺ bits of the (0, 0) md1 card, strings (chars per string) = total chars.

### The six `create` presets

| template | variant | n/U/S | rows | H | P | content B | data sym | **mr1** | md1 P⁺ | **md1** |
|---|---|---|---|---|---|---|---|---|---|---|
| owner-heir | min no-fp | 2/2/1 | 2 | 52 | 106 | 21 | 33 | 1 (49) = **49** | 161 | 1 (49) = 49 |
| owner-heir | min fp | 2/2/1 | 2 | 52 | 188 | 31 | 49 | 1 (65) = **65** | 243 | 1 (65) = 65 |
| owner-heir | classic fp | 2/2/17 | 2 | 52 | 188 | 31 | 49 | 1 (65) = **65** | 243 | 1 = 65 |
| owner-heir | 31 light | 2/2/32 | 723 | 773 | 188 | 121 | 193 | 3 (89,89,86) = **264** | 243 | 1 = 65 |
| owner-heir | **typical** | 2/2/9 | 206 | 350 | 188 | 68 | 108 | 2 (78,78) = **156** | 243 | 1 = 65 |
| owner-heir | **worst** | 2/2/32 | 1014 | 1562 | 188 | 220 | 351 | 5 (94 each) = **470** | 254 | 1 = 67 |
| owner-heir-tr | min no-fp / fp | 2/2/1 | 2 | 52 | 109 / 191 | 21 / 31 | 33 / 50 | 1 = **49 / 66** | 164 / 246 | 1 = 49 / 66 |
| owner-heir-tr | typical | 2/2/9 | 206 | 350 | 191 | 68 | 109 | 2 = **156** | 246 | 1 = 66 |
| owner-heir-tr | worst | 2/2/32 | 1014 | 1562 | 191 | 220 | 352 | 5 = **470** | 257 | 1 = 68 |
| 2of3-heir | min no-fp | 4/2/1 | 2 | 52 | 152 | 26 | 42 | 1 (58) = **58** | 269 | 1 (70) = 70 |
| 2of3-heir | min fp | 4/2/1 | 2 | 52 | 305 | 45 | 72 | 1 (88) = **88** | 422 | 2 (67,65) = 132 |
| 2of3-heir | 31 light | 4/2/32 | 723 | 773 | 305 | 135 | 216 | 3 (96 each) = **288** | 422 | 2 = 132 |
| 2of3-heir | **typical** | 4/2/9 | 206 | 358 | 305 | 84 | 133 | 2 (91,91) = **182** | 422 | 2 = 132 |
| 2of3-heir | **worst** | 4/2/32 | 1014 | 1590 | 305 | 237 | 379 | 6 (83–88) = **523** | 441 | 2 = 138 |
| 2of3-heir-tr | min no-fp / fp | 4/2/1 | 2 | 52 | 155 / 308 | 27 / 46 | 42 / 73 | 1 = **58 / 89** | 272 / 425 | 1 = 71 / 2 = 134 |
| 2of3-heir-tr | 31 light | 4/2/32 | 723 | 773 | 308 | **136** | 217 | **4** (78 each) = **312** | 425 | 2 = 134 |
| 2of3-heir-tr | typical | 4/2/9 | 206 | 358 | 308 | 84 | 134 | 2 = **182** | 425 | 2 = 134 |
| 2of3-heir-tr | worst | 4/2/32 | 1014 | 1590 | 308 | 238 | 380 | 6 = **525** | 444 | 2 = 138 |
| 3of5-2heirs | min no-fp | 7/3/1 | 2 | 52 | 251 | 39 | 62 | 1 (78) = **78** | 464 | 2 (70,70) = 140 |
| 3of5-2heirs | min fp | 7/3/1 | 2 | 52 | 513 | 71 | 114 | 2 (81,80) = **161** | 726 | 3 (73,73,70) = 216 |
| 3of5-2heirs | classic fp | 7/3/18 | 2 | 52 | 513 | 71 | 114 | 2 = **161** | 726 | 3 = 216 |
| 3of5-2heirs | 31 light | 7/3/32 | 586 | 636 | 513 | 145 | 231 | 4 (83,83,83,78) = **327** | 726 | 3 = 216 |
| 3of5-2heirs | **typical** | 7/3/9 | 191 | 355 | 513 | 109 | 174 | 3 (83,83,80) = **246** | 726 | 3 = 216 |
| 3of5-2heirs | **worst** | 7/3/32 | 1936 | 2554 | 513 | 384 | 614 | 9 (88–93) = **832** | 754 | 3 = 223 |
| 3of5-2heirs-tr | min no-fp / fp | 7/3/1 | 2 | 52 | 254 / 516 | 39 / 72 | 62 / 115 | 1 = **78** / 2 = **162** | 467 / 729 | 2 = 142 / 3 = 218 |
| 3of5-2heirs-tr | typical | 7/3/9 | 191 | 355 | 516 | 109 | 175 | 3 = **246** | 729 | 3 = 218 |
| 3of5-2heirs-tr | worst | 7/3/32 | 1936 | 2554 | 516 | 384 | 615 | 9 = **832** | 757 | 3 = 223 |

### The engrave wallets

| template | variant | n/U/S | rows | H | P | content B | data sym | **mr1** | md1 P⁺ | **md1** |
|---|---|---|---|---|---|---|---|---|---|---|
| RCW-tr | min no-fp | 7/4/1 | 2 | 52 | 271 | 41 | 66 | 1 (82) = **82** | 484 | 2 = 145 |
| RCW-tr | min fp | 7/4/1 | 2 | 52 | 533 | 74 | 118 | 2 (83,83) = **166** | 746 | 3 = 222 |
| RCW-tr | classic fp | 7/4/19 | 2 | 52 | 533 | 74 | 118 | 2 = **166** | 746 | 3 = 222 |
| RCW-tr | 31 light | 7/4/32 | 634 | 684 | 533 | 153 | 244 | 4 = **339** | 746 | 3 = 222 |
| RCW-tr | **typical** | 7/4/9 | 206 | 370 | 533 | 113 | 181 | 3 (85,85,83) = **253** | 746 | 3 = 222 |
| RCW-tr | **worst** | 7/4/32 | 2835 | 3453 | 533 | 499 | 798 | 12 (83–91) = **1,084** | 774 | 3 = 227 |
| RCW-tr | worst + upgrade keyed | 7/4/32 | 2835 | 3378 | 4568 | 994 | 1590 | 23 (65–94) = **2,133** | 4568 | 15 = 1,268 |
| RCW-wsh | min no-fp / fp | 7/4/1 | 2 | 52 | 269 / 531 | 41 / 74 | 65 / 118 | 1 = **81** / 2 = **166** | 482 / 744 | 2 = 145 / 3 = 219 |
| RCW-wsh | typical | 7/4/9 | 206 | 370 | 531 | 113 | 181 | 3 = **253** | 744 | 3 = 219 |
| RCW-wsh | worst | 7/4/32 | 2835 | 3453 | 531 | 499 | 798 | 12 = **1,084** | 772 | 3 = 227 |
| RCW-wsh | worst + upgrade keyed | 7/4/32 | 2835 | 3378 | 4573 | 995 | 1591 | 23 = **2,135** | 4573 | 15 = 1,269 |
| RCW-tr as engraved | min no-fp / fp | 7/4/1 | 2 | 52 | 1093 / 1355 | 144 / 177 | 230 / 282 | 4 = **324 / 379** | 1306 / 1568 | 5 = 383 / 433 |
| RCW-tr as engraved | typical | 7/4/9 | 206 | 370 | 1355 | 216 | 345 | 5 = **464** | 1568 | 5 = 433 |
| RCW-tr as engraved | worst | 7/4/32 | 2835 | 3453 | 1355 | 602 | 962 | 14 = **1,302** | 1596 | 5 = 440 |
| RCW-tr as engraved | worst + keyed | 7/4/32 | 2835 | 3378 | 5390 | 1097 | 1754 | 25 = **2,345** | 5390 | 17 = 1,486 |
| pathological-wsh | min no-fp | 11/4/1 | 2 | 84 | 362 | 56 | 90 | 2 (69,69) = **138** | 706 | 3 = 214 |
| pathological-wsh | min fp | 11/4/1 | 2 | 84 | 776 | 108 | 173 | 3 (81 each) = **243** | 1120 | 4 (80 each) = 320 |
| pathological-wsh | classic fp | 11/4/20 | 2 | 84 | 776 | 108 | 173 | 3 = **243** | 1120 | 4 = 320 |
| pathological-wsh | 31 light | 11/4/32 | 521 | 603 | 776 | 173 | 277 | 4 = **371** | 1120 | 4 = 320 |
| pathological-wsh | **typical** | 11/4/9 | 160 | 372 | 776 | 144 | 231 | 4 (81 each) = **324** | 1120 | 4 = 320 |
| pathological-wsh | **worst** | 11/4/32 | 3031 | 3737 | 776 | 565 | 904 | 13 (83–94) = **1,211** | 1157 | 4 = 327 |
| pathological-wsh | worst + upgrade keyed | 11/4/32 | 3031 | 3622 | 6923 | 1319 | 2110 | 30 (93–94) = **2,819** | 6923 | **22** (65–88) = 1,913 |
| pathological-tr | min no-fp / fp | 11/4/1 | 2 | 84 | 364 / 778 | 57 / 108 | 90 / 173 | 2 = **139** / 3 = **243** | 708 / 1122 | 3 = 214 / 4 = 320 |
| pathological-tr | typical | 11/4/9 | 160 | 372 | 778 | 145 | 231 | 4 = **327** | 1122 | 4 = 320 |
| pathological-tr | worst | 11/4/32 | 3031 | 3737 | 778 | 565 | 904 | 13 = **1,211** | 1159 | 4 = 327 |
| pathological-tr | worst + upgrade keyed | 11/4/32 | 3031 | 3622 | 6925 | 1319 | 2110 | 30 = **2,819** | 6925 | 22 = 1,913 |
| pathological-wsh as engraved | min no-fp / fp | 11/4/1 | 2 | 84 | 910 / 1324 | 125 / 177 | 199 / 282 | 3 = **271** / 4 = **379** | 1254 / 1668 | 4 = 347 / 6 = 478 |
| pathological-wsh as engraved | typical | 11/4/9 | 160 | 372 | 1324 | 213 | 340 | 5 = **461** | 1668 | 6 = 478 |
| pathological-wsh as engraved | worst | 11/4/32 | 3031 | 3737 | 1324 | 633 | 1013 | 15 = **1,375** | 1705 | 6 = 483 |
| pathological-wsh as engraved | **worst + keyed** | 11/4/32 | 3031 | 3622 | 7471 | **1,387** | 2220 | **31** (83–96) = **2,963** | 7471 | 24 = 2,061 |

Cross-check against the engrave journey. The keyed pathological md1 measured
here (22 chunks, 6,923 bits) matches the "22 keyed md1" chunk count of the real
pathological backup (`descriptor-mnemonic/design/FOLLOWUPS.md:2237-2240`).

### Header anatomy (RCW, from the measured H)

| part | typical | worst realistic |
|---|---|---|
| version 3, 12 flags, U 5, S 5 | 25 | 25 |
| `delta_blocks` 65,536 (LP4-ext extended form) | 25 | 25 |
| horizon and floor flag | 6 | 6 |
| rows | 206 | **2,835** |
| own-wallet field (31 marks + 8 consent bits) | — | 39 |
| written seat map (5 + 4·7) | 33 | 33 |
| bundle list | 75 (4 + 34 + 14 + 23) | 415 (16 entries) |
| rounds (all 7 seats at round 1) | — | 75 |
| **H** | **370** | **3,453** |

The pathological wallet adds 32 bits for `delta_seconds`, which the spec fixes
at 32 bits.

### The largest the layout allows

Built with the real encoder: a 16-leaf `tr(NUMS,{…})` with an `after()` in
every leaf (U = 16), S = 32, and **every unit changed in every row with the
widest argument** (`shift:-65535…`, 30 bits per unit). It also has 31 own-wallet
marks with consent, 16 written seats, 16 bundle entries with account 2²⁹ − 1,
16 rounds at 16,777,215, `delta_blocks` 2²⁹ − 1 and a horizon.

- The measured header is **H = 16,441 bits (2,055 bytes)**, of which the rows
  are 31 × 480 = 14,880 bits. With the fields that did not fit this template
  at their maximum (all four delta and anchor fields = 138 bits, 32 written
  seats = 133, 32 rounds = 1,189), the layout's **maximum H is 17,198 bits ≈
  2,150 bytes**, computed from the field widths and consistent with the measured
  16,441.
- With the Fingerprints TLV: content 2,266 bytes, **51 chunks, 4,849 chars**.
  It is written and decodes.
- With the Pubkeys TLV as well (P = 10,090 bits): content 3,317 bytes. It is
  **refused**: "needs 74 chunks; a chunked card has at most 64".
- The maximum P that mr admits (20,480 bits = 2,560 bytes) plus the maximum H
  is about 4,710 bytes, or 105 chunks. So **the header grammar and the
  md1-sized payload together can overflow 2,880 bytes, and the cap is a real
  bound**. `create` and `upgrade` refuse such a card up front (spec §7).

---

## 5. Where the cap and the chunk size bind

**The 2,880-byte cap does not bind any realistic card.**

- The cards `create` can issue (on the path convention, keyless or with
  Fingerprints) peak at **565 bytes, 13 chunks and 1,211 chars**: the
  pathological wallet's worst realistic card, at 20 % of the cap. A typical
  card is 68–145 bytes and 2–4 chunks.
- The largest realistic card of any kind is an **`upgrade` of a fully keyed
  md1** (Pubkeys TLV for every seat) with a worst-case header: **1,319 bytes, 30
  chunks, 2,819 chars** for the pathological wallet. With its hashlocks kept
  (decodable, not issuable) it is 1,387 bytes, 31 chunks and 2,963 chars. Both
  are under half the cap.
- The cap binds only when a large payload meets a large header. At md1's
  writer maximum (P = 2,560 bytes), a header fits only if it is **at most
  about 320 bytes (≈ 2,555 bits)**. A typical header (350–372 bits) fits
  easily. A worst-realistic header (3,378–3,737 bits, 422–467 bytes) does not:
  an `upgrade` of a maximum-size md1 cannot also carry 31 fully populated rows.
  No md1 in the corpus or the journeys is near 2,560 bytes (the keyed
  pathological vault is 866 bytes).

**The 45-byte chunk binds only in the rounding of the count.** Slices are
balanced (⌈len/count⌉), so most chunks carry fewer than 45 bytes. The count
steps up one byte past each multiple of 45:

- 2of3-heir-tr with 31 light rows is 136 bytes, so **4 chunks**. The wsh form,
  at 135 bytes, takes 3.
- Across the 62 chunked cards measured, a 46-byte chunk (a header of 32 bits or
  less) would save one chunk in 9 cases (136, 499, 633, 994, 995, 1,097 and
  1,319 bytes).
- **The 37-bit header has 3 bits of slack.** (400 − 40) / 8 is still 45, so the
  chunk header could grow to 40 bits at no capacity cost, for example to a
  23-bit chunk-set id. Shrinking it gains a byte per chunk only at 32 bits or
  less.

**The single-string threshold.** A single mr1 string holds header symbols
plus P ≤ 400 bits. A minimal header is 52 bits (84 with both deltas), so P ≤
about 345 bits (315 with both deltas). Among the presets, only owner-heir (both forms) and 2of3-heir
(both forms) stay single at their minimum with the default Fingerprints TLV.
3of5-2heirs goes single (78 chars) to 2 chunks (161 chars) when the TLV is on.
Any custom table pushes every template into chunks: 8 rows add about 160–206
bits.

## 6. Is 20-bit id / 6-bit count / 6-bit index adequate?

- **Count and index, 6 bits (64 chunks): needed, not oversized.** Realistic
  convention cards stay at 15 chunks or fewer, and the realistic maximum is 31
  (the keyed upgrade with hashlocks). That is just under what a 5-bit field
  (32 chunks = 1,440 bytes) would hold. But the spec requires mr to carry any
  md1 up to 20,480 bits (`card.rs:83`), and md1's own maximum alone needs ⌈2,560
  / 45⌉ = 57 chunks. A 5-bit count would make roughly 1,440–2,560-byte md1s
  uncarriable. Keep 6 bits unless the owner lowers the P bound.
- **Chunk-set id, 20 bits: adequate.** It is framing, not identity. Reassembly
  also recomputes it from the content hash and refuses a mismatch
  (`chunked.rs:382`), so a mixed set passes only if two independent 20-bit
  checks collide (about 2⁻⁴⁰) and the counts and slice sizes also line up.
  Among k sets held together, the chance that two share an id is about
  k²/2²¹: 1.9 × 10⁻⁴ for 20 sets (a full bundle list plus the card). A shared
  id would only make sorting chunks into sets ambiguous, and the content-hash
  check refuses any wrong combination. 16 bits would still do; the 3 spare bits
  (§5) would allow 23 at no cost.
- **The chunked flag and the 4-bit chunk version** are redundant in mr1
  (the form is chosen by string count, and the card header carries its own
  3-bit version). They cost nothing: they fit inside the 3-bit slack of the
  45-byte chunk. They also keep md-codec's field widths and let
  `decode_strings` name a lone chunk (`Error::LoneChunk`).

## 7. mr1 compared with md1

- **Per chunk, mr1 is denser.** mr1 packs up to 45 bytes per chunk (80
  symbols, 96 chars), while md-codec's writer packs 40 (72 symbols, 88 chars).
  So for the same bytes mr1 needs about 11 % fewer chunks.
- **Minimal convention cards are often smaller than the md1 they carry**,
  because the mr1 carries P without paths and the printed md1 carries P⁺ with
  the rebuilt paths. P⁺ − P = 55 bits for 2 seats, 117 for 4, about 213 for
  7 and 344 for 11. For example, the pathological wallet at minimum is 138
  chars of mr1 against 214 of md1, and 3of5-2heirs is 78 against 140.
- **Typical cards cost about 1.0–2.4 × the md1**: 156 against 65 chars for
  owner-heir, 246 against 216 for 3of5, and 324 against 320 for pathological.
  **Worst-realistic cards cost 3.7–7 ×** (RCW: 1,084 against 227). The rows,
  not the payload, dominate them.
- **Against md1's maximum:** the largest realistic mr1 (2,963 chars, 31
  chunks) is 53 % of md1's writer maximum (5,632 chars, 64 chunks), and the
  largest issuable convention card (1,211 chars) is 22 %.

## 8. Surprises

1. **`classic` is free on the card.** Its H is identical to `none`'s (a 2-bit
   preset id either way), whatever its S (17–20 here).
2. **The default Fingerprints TLV is the largest payload cost on multi-seat
   cards**: about 38 bits per seat (82 for 2 seats, 262 for 7, 414 for 11). It
   roughly doubles P, costing more than the path convention saves (about 27–31
   bits per seat). It alone moves 3of5-2heirs and RCW from a single string to
   2 chunks, and the pathological wallet from 2 chunks to 3.
3. **The Pubkeys TLV of an `upgrade`d keyed md1 is about 65 bytes per seat** and
   is the only realistic route toward the cap: 866 of the pathological card's
   1,319 bytes.
4. **Rows dominate large headers.** Every-unit rows with 16-bit arguments cost
   about 91 bits per row on U = 4 (2,835 bits for 31 rows). The spec's §5b
   estimate ("8 custom rows add roughly 21–52 symbols") matches the measured
   typical rows (160–206 bits = 32–41 symbols).
5. **The 2,880 cap is md1's reader ceiling, not md1's writer ceiling**
   (2,560). mr1's own writer fills 80-symbol chunks, which md1's reader
   accepts but md1's writer never emits.
6. **Every legal `delta_blocks` takes LP4-ext's extended form.** The minimum Δ
   is 16,384 = 2¹⁴, a 15-bit value, so the field is always 23 to 37 bits. The
   suggested 65,536 costs 25. This is a one-off cost per card, not a Q11
   issue.
7. **The spec's bundle-entry sizes (34 / 9 / 14 / 23 bits) match the encoder
   exactly.**
8. No encoder defect was found. Every measured card round-tripped through
   the writer's own decode, and the one over-cap card was refused with the
   intended error.

## 9. Summary for the Q11 decision

- Measured realistic mr1 cards span 49 chars (1 string) to 1,211 chars (13
  chunks) as `create` issues them, and up to 2,963 chars (31 chunks, 1,387
  bytes) for a keyed `upgrade`. None comes within half of the 2,880-byte or
  64-chunk cap.
- The cap binds only for adversarial headers (the grammar allows about 2,150
  bytes of header) or for an `upgrade` of an md1 near md1's own maximum
  combined with a heavy slot table. `create` and `upgrade` refuse those up
  front.
- Keep 64 chunks, because md1's maximum payload needs 57 chunks at 45
  bytes. The 20-bit id is adequate. The 37-bit chunk header has 3 free bits
  at 45 bytes per chunk, which could widen the id at no cost. Otherwise the
  provisional layout needs no change on size grounds.
