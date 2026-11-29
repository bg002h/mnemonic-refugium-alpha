# W-14 investigation, lens "wire format, derivation and cards" (2026-10-26)

Investigation for the joint mr + mr-gui W-14 design. Not a design, not a review; nothing here is graded. Fixed inputs taken as ruled: `refugium-coordinator/coordinator/status/design-q-cold-seat-derivation.md` ("Brainstorm notes" and "Rulings on Fable's 9 decisions", D1–D9, terms, @i table, seed help, multi-shape, "wire-format changes are allowed"), the options report `fable-roles-seeds-timelocks-options-2026-10-25.md` and the recon `recon-epochs-timelocks-seats-2026-10-25.md`. Ground truth read at mnemonic-refugium `4eb04410` (spec `design/SPEC_refugium_mr1.md`, 28,145 lines; "spec Ln" below), refugium-wallet `f081c7b` (GUI spec `design/SPEC_ui_refugium_wallet.md`, "GUI Ln"), mnemonic-toolkit `crates/mnemonic-toolkit/src/final_word.rs` and `src/cmd/final_word.rs`. External facts checked against the BIP texts fetched from `bitcoin/bips` master (no local copy of BIP-85, BIP-32 or BIP-39 exists under `/scratch/code/shibboleth`; `scripts/factcheck/sources/` holds only 65, 68, 379, 388, 389 and SLIP-173): BIP-85 path `m/83696968'/39'/{language}'/{words}'/{index}'`, HMAC-SHA512 key `bip-entropy-from-k` with message k, **no stated bound on the index**, 256 bits kept for 24 words, every level hardened; BIP-32 hardened indexes 2³¹ … 2³² − 1, an invalid child key (parse256(IL) ≥ n or kᵢ = 0, probability below 2⁻¹²⁷) is skipped, an invalid master key (IL = 0 or ≥ n), the fingerprint = first 32 bits of Hash160 of the public key; BIP-39 256 entropy bits + 8 checksum bits = 264 bits = 24 words in 11-bit groups. Arithmetic in this report is mine; none of it was run as code.

**Headline.** The rulings need **no mandatory change to the mr1 layout**: grown seats are a derivation constant plus a walk rule and a recovery mode of `mr child`; fixed vs eternal, the pinned epoch, the executor fallback and the one-year delta are create-time and runtime behaviour; the alone-spend table and the same-seed closure are computed from the card plus the seeds or a declaration. Two wire changes are worth making because wire changes are free today: widen the **horizon field 5 → 6 bits** (life dates to 63 years; today's cap of 31 years, spec L27516, cannot hold "heir turns 35" for any heir now under four, and a FIXED gift funded at epoch 35 falls outside the heir's default scan) and fix the **grown-window formula for coins ≥ 2** (the obvious `278220 + 4096·coin` collides with root windows at coin 2; both windows are defined for coins 0 and 1 only). The largest open question is not wire at all: whether a Refugium's refuges are **shapes on one card** (what fold I built: "one card per seed set", K ≤ 8, spec L10172-10190) or **one card per refuge** (the TERMS ruling's words, "one mr1 card"). That decision drives the rounds field, the bundle list, the Refugium page and the GUI's model, so it is Decision 1.

## 1. Derivation windows and walk rule 2b

### 1.1 What exists

- Reserved index ranges of a seed's BIP-85 BIP-39 children (spec L9818-9831): 0 … 15 the hot seat (`bip85.rs:38-40` `HOT_RESERVED = 16`); other uses "take 16 … 270,027 or above 278,219"; 270,028 … 278,219 of the 24-word children are the root chains, `BASE(coin) = 270028 + 4096·coin` (`bip85.rs:129-133`, `root.rs:144-151` `coin()` returns 0 for mainnet, 1 otherwise, `base()`), so coin 0 is 270,028 … 274,123 and coin 1 is 274,124 … 278,219.
- The root chain walks one shared index counter over the mask letters in order (`bip85.rs:211-259`; spec L13608-13624): letter D's child on mask {B, D} is found *after* B's link, never at D's first index from the base (spec L13626-13629). The letter test is `ent[0] >> 4 == L` (`bip85.rs:240`; spec L13602-13606, from BIP-39's word 1 = top 11 bits); the walk skips an invalid k and an invalid child master (`bip85.rs:228-251`; BIP-32's two rules above).
- A child's words depend on the parent's passphrase (`seeds.rs:841-856` derives from `self.seed`, which is PBKDF2 over the passphrase; spec L13505-13511), so a grown child is a function of (parent words, parent passphrase, coin, L).
- Recovery today (`mr child`, `child.rs:97-131`) accepts a letter-A root only (`read_root` → `check_root`, `root.rs:64-78`, T4) and matches each seat by **fingerprint** against the card's Fingerprints TLV (`child.rs:155-200`), with a card-level refusal when nothing matches (`child.rs:242-246`).
- `create --root` re-derives every child and checks each root-child seat's `--keys` key by fingerprint **and xpub** (spec L21685-21700, T20c/T20r); `rootrun.rs:336-351` refuses a `--seeds` seed whose letter a mask lists but which is not that child; `rootrun.rs:501-515` joins the children into the seed set, so the same-seed guardrail sees them as seeds of their own (spec L16563-16565).

### 1.2 Options for the window

| | Option | Cost | Verdict |
|---|---|---|---|
| W1 | **`BASE2(coin) = 278220 + 4096·coin`, coins 0 and 1 only** (recommended): coin 0 = 278,220 … 282,315, coin 1 = 282,316 … 286,411; §1a's "above 278,219" becomes "above 286,411"; `root::coin` already yields only 0 or 1, and `chain_probe`'s bound `base + window ≤ 2³¹` (`bip85.rs:192-196`) stays | one constant `GROWN_BASE = 278_220` beside `ROOT_CHAIN_BASE`, one §1a sentence, no wire | the ruling's numbers; contiguous with the root windows (270,028 + 2·4096 = 278,220) |
| W2 | `BASE2(coin) = 278220 + 4096·coin` for any coin | same | **collides**: BASE(2) = 278,220 = BASE2(0). Only avoidable by interleaving (`270028 + 8192·coin` root, `+4096` grown), which moves coin 1's root window and every signet root vector (spec L13651-13667, L13700-13717: 40 published indexes) |
| W3 | One window shared by root and grown walks, told apart by the parent's letter (A = root chain order, other = per-letter walk) | none beyond W1 | a letter-A seed used as an *ordinary* parent would read as a root (T5 refuses a seated root, spec L13697-13699), so it is not available anyway; but two readings of one window is what 2b was chosen to avoid |

Recommend **W1** with the coin restriction stated in the spec ("both windows are defined for coin 0 and coin 1; `mr` refuses any other coin"), because mr's `Network` has no third coin (`root.rs:144-147`).

### 1.3 Exact walk rule text (for §5c, beside *Root mode*)

```
GROWN_BASE(coin) = 278220 + 4096·coin            # coin 0 mainnet, 1 signet/test/regtest; no other coin
grown(P_master_key, coin, L), L in A … P:
    prefix = P / 83696968' / 39' / 0' / 24'
    for i in GROWN_BASE(coin) … GROWN_BASE(coin) + 4095:
        k = CKDpriv(prefix, i')
        # a miss: k invalid (BIP-32, < 2^-127), the letter wrong, or the child's own
        # BIP-39 seed gives an invalid master key (BIP-32); every miss counts toward the window
        if k valid and HMAC-SHA512("bip-entropy-from-k", k)[0] >> 4 == L
           and master(mnemonic(ent[0..32]), "") valid:
            return (L, index i, mnemonic(ent[0..32]), fp(mnemonic, ""))
    refuse T3g ("seed <L_P>'s grown window passes index <base+4095> without letter <L>")
```

Properties the spec should state: (i) every letter's search starts at `GROWN_BASE`, so the child for L is a function of (P, passphrase, coin, L) alone and adding a seat later never moves an existing child (the ruling's reason); (ii) `grown(P, coin, L_P)` for the parent's own letter exists but is never seated (the letter is taken, spec L14358-14359: two seats with one letter are one seed); (iii) a 12-word child is never grown (the 12-word refusal, spec L13540-13549); (iv) the walk is per letter, so a creator who grows B, D and later H computes three independent walks, and `mr child` on the same parent prints the same B and D whatever letters are asked (unlike the root chain, spec L13626-13629).

**Cost bounds.** P(letter L at an index) = 1/16, so expected 16 tries per letter: one CKDpriv (one HMAC-SHA512) and one entropy HMAC per try, one PBKDF2 (2,048 HMAC-SHA512 rounds, BIP-39) per hit. For all 15 other letters: ≈ 480 HMACs + 15 PBKDF2 ≈ 31,000 HMAC-SHA512, well under a second on any PC and seconds on a signer-class CPU. Window exhaustion per letter: (15/16)⁴⁰⁹⁶ = e^−264.4 ≈ 2^−381 (the code's own bound for the free-letter search is "below 2^−380", `bip85.rs:88-93`); over 15 letters still below 2^−377. The last index examined for a full 15-letter set is the maximum of 15 geometric draws, expected ≈ 16·(ln 15 + 0.58) ≈ 53 indexes above the base, bounded by the window.

### 1.4 Recovery procedure from mr1 + the creator's ms1 (what the heir does, no GUI)

Inputs: the card (any chunk set), the parent plate P (24 words or its ms1 string, letter ≠ A, or a root for the chain), the parent passphrase if any, the network. Steps:

1. Read the card; take the seat map and the Fingerprints TLV (written on every card, spec L146; T2 refuses `--no-fingerprints` on a root card, spec L10300-10303: extend that refusal to a card with any grown seat, below).
2. For every letter L on the seat map other than P's own: compute `grown(P, coin, L)` and its master fingerprint (one PBKDF2 per letter).
3. For every seat i of letter L: compare the child's fingerprint with the card's entry for seat i; on a match, derive the child's xpub at `m/270028'/coin'/(32·r_i + i)'` (`layout.rs:262`, spec L10702-10716, the rounds field for r_i, spec L10848-10857) and compare it with the seat's xpub in the payload. **Match = fingerprint and xpub** (the ruling's "full stored key"; a fingerprint alone is 32 bits, BIP-32, and the xpub is on the card). A fingerprint match with an xpub miss is a wrong round or network, named as such; no match at any seat of L = "letter L is not grown from this plate" (an independent seed).
4. Print the matched children's words on the seed-print channel as `mr child` does (`child.rs:134-151`), each labelled "seat @i, letter L, grown from plate <L_P> at index <i>".

This is `mr child` with a non-root parent. It needs no field on the card (the ruling's "no parent letter on the card") and gives zero false positives. A passphrase typo gives every letter with other keys and matches nothing, which the T20r-style card-level line already says for roots (`child.rs:242-246`). Mainnet and signet children differ (different windows), so a signet rehearsal's children are not the mainnet set; the kit must say which network the plate was grown for (the card carries the network through the path's coin, spec L10709-10711).

**Verb shape** (the SEED HELP ruling forbids a new verb for the final word; this is recovery): extend `mr child` with `--parent` (read any non-root seed as the parent; a letter-A seed stays a root) rather than a new verb, keeping `--check`, `--letters` and the card argument as today (`child.rs:33-50`). Decision 4.

### 1.5 Letters are a Refugium-wide resource

The walk makes a grown seed's letter its identity, and letters must be distinct across every seed one person holds together (spec L14395-14402; `export` takes at most 16 seeds, spec L10522-10524). With many refuges, the **Refugium-wide people/seeds list (ruled) must own the letter allocation**: a co-signer's independent seed with letter H in refuge 2 forbids growing H for an heir who will hold both cards. The GUI's seed-plan screen allocates letters once per Refugium, not per refuge; mr cannot see other cards' seeds and only prints the rule (spec L14400-14402). The 16-letter cap is then a cap on **seeds one holder keeps together**, not on the Refugium.

## 2. Is there a Refugium-level artefact?

### 2.1 What exists today, two containers

- **Shapes on one card** (fold I, spec L10172-10190): one card holds K ≤ 8 complete wallet sets ("shapes") over **one seat list, one seat map, one bundle list, one set id**; members of shape k use chain `c = 2·(S_total·e + σ)`; S_total ≤ 256; the hot seat in exactly one shape. A shape is exactly the ruling's "refuge" (one template, one descriptor family, its own deltas and anchors). Vectors and tests exist (`fi_card_chain_formula_s_total`, `fi_card_create_epoch1_chain_moves_by_room` in `crates/mr-codec/tests/`).
- **Several cards** linked by bundle-list kind-0 entries, "another `mr1` card, by the first 32 bits of its set id" (spec L10473-10476; `header.rs:357-363`), at most 16 entries (`header.rs:138-140`), with seeds reused across cards at different seats (spec L13512-13516) and the **sibling check** refusing the same seed at the same seat and round on two cards (spec L22350-22380), remedied by bumping the seat's round (15 bits per seat at round 1, spec L10857). The GUI spec already models a profile as several setups sharing one bundle, "The bundle list on the card names sibling cards" (GUI L5424-5440).

The TERMS ruling says a refuge is "one shape, one descriptor, one mr1 card". Read literally it picks the second container and makes every card K = 1. Read as "one card describes it" it allows the first. The two differ materially:

| | Shapes on one card (K ≤ 8) | One card per refuge |
|---|---|---|
| Seat keys | one key per seed per card seat, shared by every shape that maps the seat (addresses differ by chain σ) | one key per seed per (card, seat, round); rounds bump on reuse |
| Heir's recovery | one card, one scan over every shape (`export` scans every shape, spec L10309-10311) | one scan per card; the heir must find every card (bundle entries, ≤ 16) |
| Caps | 8 refuges, 32 seats, 16 letters per card | 16 sibling entries per card; letters still 16 per holder |
| Identity | one set id, one digest, one plate stub set per seat (spec L10276-10286) | one set id per refuge |
| Words | "refuge k of card X" | "card X" = the refuge |
| Birthday series (D5) | one shape, Δ = 1 year, epoch e = birthday e | same, one card |
| Built today | yes (fold I) | yes (sibling check, bundle, rounds) |

Recommend: **the card stays the Refugium's container for one seed set; a refuge is one shape of it**; a second card only when a seed set is kept apart on purpose (a different backup strategy for a whole set, or more than 8 refuges or 16 letters). The GUI names each shape as a refuge and never shows "shape". The ruling's wording needs Brian's word (Decision 1).

### 2.2 The artefact: options

| | Option | Survives decades with no GUI? | Verdict |
|---|---|---|---|
| A1 | **Nothing new on the wire**; the Refugium index lives in the GUI profile file (one encrypted file per profile, GUI L5317-5320) **and** as a printed **Refugium page** in every kit (people, roles, seeds with letters and backup strategy, "grown from", every refuge with its card's set id and shape ids, the alone-spend table) | yes: paper in every kit; the cards cross-link through bundle entries and shapes | **recommended** |
| A2 | A Refugium card (a new mr1 kind, or a kind-3 bundle entry) listing every card and seed | yes, but it is a second thing to engrave and keep, carries no key, and must be re-issued at every change; kind 3 is reserved "for a later version" (spec L10495-10496) | not recommended |
| A3 | A 32-bit "Refugium tag" in the header, equal on every card of one Refugium | links cards found apart; costs a card flag (all 8 are assigned, `header.rs:73-90`) and 32 bits; the bundle list already does this with 32 bits per link | not recommended |
| A4 | GUI file only | no | rejected by the ruling ("printed in every kit") |

What the page must carry to survive: per person: name, role(s), which seeds they hold (letter, backup strategy: engraved ms1 / device only / SD), which seeds are grown from which plate ("B grown from A": the journal line of D3); per refuge: card set id, shape id (`"mr1/shape"` display id, spec L10269-10274), template in words, the @i table (Person | Role | Seed | @i | spending paths it signs), delta and anchor with the date band, fixed or eternal (D1/D6), pinned epoch if any (D8); the alone-spend table (§5). mr prints the per-refuge parts in its kits today (`kits.rs:1729` `build_kits`, roles from `--role`, `kits.rs:90-100`); the Refugium-wide parts (people across cards, backup strategies) are GUI data. Decision 5 is who composes the page: recommend the GUI composes it from mr's kit output plus its own list, and mr adds one kit line per card, "this card is one of <N> in your Refugium: see the Refugium page" when given `--refugium-of <N>` (a kit text flag, no wire, manual lockstep).

## 3. Per-refuge card content needed by the rulings

| Ruling | What carries it | Wire? | Where |
|---|---|---|---|
| D9 executor fallback default on single-key gifts | a second spending path in the template: `or_i(and_v(v:pk(@H),after(A)), and_v(v:pkh(@E),after(A + j·Δ)))`; both `after()`s move by e·Δ (spec L12424-12430), the anchor is the smaller; a new preset row (`gift`, `gift-noexec`) in `create.rs:379` `TEMPLATE_PRESETS` and spec L22070-22075 | no | create-time template; the kit prints "the executor can spend from <date band>"; roles need an `executor` and a `gift` token (`kits.rs:90-100` has creator, heir, cosigner, helper; executor is only a kit *mode*, spec L9516) |
| D8 pinned epoch below `--min-lead` | `current --epoch e` (new; `current.rs:88-109` has `--slot`, `--min-lead`, `--beyond-horizon`, no epoch) and `create --pin-epoch e` printing the lead; the first-receivable rule gains a pin exception (spec L12509-12516, L22062-22066) | no | runtime |
| D1/D6 fixed vs eternal | GUI setup attribute + kit note ("this refuge is pinned to <date>: do not move coins") | no (a shape flag would be the 7th: all six are assigned, `header.rs:95-108`; adding one shifts every shape block and recomputes every set id, digest and header vector) | GUI + kit text |
| D5 default Δ = 52,560 blocks | `guard.rs:66` `SUGGESTED_DELTA_BLOCKS` 65,536 → 52,560; `guard.rs:69` `SUGGESTED_DELTA_SECONDS` 39,321,600 → 31,536,000 (365 d); spec L11666-11668, L22053-22057, L22350; the floor 16,384 (`guard.rs:59`) stays, 52,560 needs no `--small-delta` | no (the varint carries any value ≤ 2²⁹ − 1, `header.rs:167`) | constant; see §4 for what it touches |
| D2 heights past 2038 with a date band | heights already the default (spec L12458-12466); `anchor_height` < 500,000,000 (`header.rs:169`); a new printed-date pair at 570 s and 630 s per block beside today's 540 s (`tip.rs:39` `DATE_SECONDS_PER_BLOCK`, `tip.rs:349-357` `height_when`); the guardrail rates 540/600/660 (`paths.rs:1504-1520` `Rate`) are a different thing and should stay | no | print only; 15 spec lines say "9 minutes per block" |
| Life dates to 35 (brainstorm) | the horizon field: 5 bits, 11 … 31 years (`header.rs:117-121`, spec L10419-10428, L27516); a FIXED refuge funded only at epoch 35 is **outside the heir's default scan** (e_hi from the horizon + 180 days, spec L20709) | **yes, if wanted**: 6 bits, 11 … 63 | §4 item 1 |
| Grown seats | nothing (ruled) | no | `GROWN_BASE` + walk rule |
| @i table per refuge | the seat map (letters) + roles from `--role`; the card has no roles by design (spec: roles are kit declarations) | no | kit text |

Everything in the table but the horizon is create-time logic or text. The **horizon** is the one place the rulings outrun the wire: a one-year Δ series to a 35th birthday is 35 epochs; with the horizon capped at 31 years the heir's default `export` stops short and the gift at epoch 35 is found only with `--beyond-horizon`, which an heir decades later must be told in the kit. Wire changes being free, widen it.

## 4. Wire and layout changes, with costs

Recommended (two):

1. **Horizon 5 → 6 bits, values 11 … 63.** `header.rs:118` `HORIZON_BITS = 5` → 6, `HORIZON_MIN` unchanged, decode refusal "0 … 10" unchanged; spec L10419-10421, the grammar line `horizon 5 bits + floor flag(0)` at L10197, L27516. Cost: 1 bit on cards with the horizon flag only. Invalidates: the header vectors and digests of every card with a horizon (79 vector files mention "horizon", 3 are named for it; `m4_hdr_*` horizon rows in TRACE; set ids are **unchanged** because the set-id preimage omits the horizon field, spec L10260-10264); the GUI's `EpochData` horizon wording (GUI L3895-3907) is text only.
2. **`GROWN_BASE = 278_220`, coins 0 and 1 only.** Not a layout change: a derivation constant in `bip85.rs` beside `ROOT_CHAIN_BASE` (L129-133), a `grown()` function parallel to `chain_probe()` (L180-263) without the shared counter, spec §1a L9826-9831 ("above 286,411") and a §5c *Grown seats* subsection with vectors (the BIP-85 test xprv and `abandon ×23 art`, as the chain has, spec L13651-13667). Invalidates nothing; adds vectors.

Considered and not recommended (each listed with its cost, as asked):

| Change | Field, bit cost, location | Invalidates | Why not |
|---|---|---|---|
| "Pinned / no-roll" mark | 7th shape flag, 1 bit per shape block, `header.rs:95-108` + spec L10218-10220 | every card's bytes, set id and digest; all header vectors (`fold_i_identity.json` and the `m4_hdr_*` rows) | the heir's scan is the same either way; only the GUI's reminder consumes it (D1: no reminders for FIXED); kit text carries it |
| Parent map (grown-from letter per seat) | 4 bits × m after the seat map, under a card flag (all 8 assigned, `header.rs:73-90`; the two reserved ones, successor and addendum, are fold J's, spec L10429-10445) | seat-map vectors, every card with grown seats | ruled out by D3 ("no parent letter on the card"); recovery needs nothing |
| Refugium tag | 32 bits under a new card flag | all header vectors | bundle kind-0 links do it (A3) |
| Bundle count 4 → 5 bits (32 entries) | `header.rs:138` `BUNDLE_COUNT_BITS`, spec L10474; 1 bit per card with a bundle list | 116 vector files mention "bundle"; digests of those cards (set id unchanged, it omits the bundle list, L10262-10263) | only a Refugium of more than 17 cards needs it; shapes hold 8 refuges per card |
| Kind-2 child entry index 4 → 19 bits (name a grown child's account) | `header.rs:146-148`, spec L10484-10486 | bundle child vectors (`m4_hdr_vec_bundle_child_*`) | a grown seed is a seat's seed, backed by its own plate or regrown; its single-sig accounts, if any, are named by its own letter as today (spec L10510-10514) |
| Default Δ 65,536 → 52,560 | not wire: `guard.rs:66-69`; the preset's privacy note (spec L22119-22126: every preset lock is `1,260,000 + k·65,536`) | 44 test files and 9 snapshots mention 65,536, 11 TRACE rows quote it; the preset rows at spec L22070-22075 keep `after(1260000)` | **do it** (ruled); listed here only for the count |
| Printed-date band 9.5/10.5 min | not wire: `tip.rs:39`, 15 spec lines, 12 test files and the 46 CLI snapshots that print dates | those snapshots and their TRACE rows | **do it** (ruled); keep `Rate` 540/600/660 for the guardrails (Decision 9) |

md1 interplay: none. P stays an md1 payload; grown seats are ordinary xpubs at convention paths; the Fingerprints TLV (4-byte master fingerprint per placeholder, md-codec `canonicalize.rs:348`) is what recovery pre-filters on. The one rule to add on the md1 side of `create`: a card with a grown seat (detected or declared) refuses `--no-fingerprints`, as T2 does for a root (spec L10300-10303), because a wrong parent passphrase gives the right letters with other keys and the heir would match nothing.

## 5. The alone-spend table

**Inputs, exactly.**

1. Per refuge: the card's evaluator (template, rows, deltas, anchors) and the member set (e, s) up to the horizon; `Evaluator::member_count(e, s, rate, tip)` (`paths.rs:717`) gives `Count`, and `Count::value(S)` (`paths.rs:503-505`) is v(S) = the earliest wait after a deposit at which the seat set S can satisfy member (e, s), `None` = never; `Count::reading` (`paths.rs:508-520`) names the lock that sets it; `in_quorum` (`paths.rs:642`) says whether a seat sits inside a multi-key quorum. This is the machinery `hot_cold_guard` already uses per seat (`hot.rs:711-760`).
2. Per person p: the **regrow closure** R(p) = seeds p holds ∪ every seed grown from a seed in R(p), transitively (a child of a child is a child; the walk is defined on any 24-word parent). Then the seat closure S(p) = every card seat whose seed is in R(p). The only non-card input is the parent relation, which comes from (a) the seeds at hand at `create` (derive `grown(P, coin, L)` for every letter on the map, ≤ 15 walks per parent) or (b) a declaration `--grown @i=P` when the parent is absent (D4), or (c) the GUI's plan.
3. Person → seeds: the role declarations (`--role`, `kits.rs:163` `RoleDecl`, letters mandatory for creator/heir/cosigner), extended with `executor` and `gift`.

**Output, per refuge, per spending path π of member (e, s), per person p:** "alone now" when keys(π) ⊆ S(p) and v_π = 0; "alone after <date band>" when keys(π) ⊆ S(p) and v_π is a lock; "with <k> others" when p's seats cover part of a quorum; "never" otherwise. Plus per path "collapses to one person" when some p alone meets it at some epoch. Two rates (the 9.5/10.5 band) for the printed date; the 540/660 guardrail rates stay the guardrails'.

**Can mr compute it from cards + seeds alone?** Seats and paths: yes, from the card. The closure: yes when the parents' seeds are given (derive and match, as `create --root` does, `rootrun.rs:336-351`) or declared. Persons: **no**, the card has no roles; `create` has them from `--role` and prints the table into every kit (ruled); a later `mr decode --alone` can print the **per-letter** table (letter L alone / with others / never), which is the same table without names and needs nothing but the card, and the person table again when given `--role` lines. Across refuges, the Refugium page lists per person the union over cards; that composition is the GUI's (§2.2).

## 6. The same-seed guardrail under grown seeds

Today `same_seed(a, b)` is equal fingerprints, else equal letters (`hot.rs:433-439`; spec L16565-16572); `same_seed_guard` refuses a pair inside one `thresh`/multi or across one conjunction unless `--same-seed` (`hot.rs:546-580`); `child_on_cold_seat` refuses, with no override, any of a seed's 32 conventional children on a cold seat (`hot.rs:584-600`, `create.rs:1549-1559`; spec L16585-16595) and prints "cannot be detected" without seeds.

| | Option | Verdict |
|---|---|---|
| G1 | GUI only | the CLI issues cards too; the check must be in `create` (D4 says so) |
| G2 | **`create`: a regrower id on `SeatKey`** (recommended): `SeatKey` gains `regrower: Option<Fingerprint>` = the fingerprint of the ultimate parent (the seed itself when independent); filled from auto-detection (for every parent seed given, derive `grown(P, coin, L)` for every letter on the map and match fingerprint + xpub, ≤ 15 walks per parent) or from `--grown @i=P` when the parent is absent; `same_seed` becomes "same regrower"; the conventional-child refusal stays for 0 … 15 and the grown window is **allowed** on cold seats | the guardrail then sees siblings and a parent with its child as one signer, which is the ruling ("Grown => same signer") |
| G3 | Decode-time rule | impossible: the card carries no parent data (ruled) |

Refusal texts G2 needs (create-time, roles from `--role`): a grown seat in a quorum with its regrower or sibling → the existing SameSeed refusal with `how` = "grown from one plate <L_P>" (spec L16572-16580 names the quorum it weakens); a grown **co-signer** → refused, overridable by `--grown-cosigner` with a warning (ruled "overridable refusal"); a grown executor → warning; a grown gift → the kit line "the giver can take it back". Where the parent is absent and nothing is declared, `create` prints that grown seats could not be detected (today's L16594-16595 line, reworded for both windows). The spec text to change is L16561-16572 (one sentence: "the same seed, or two seeds one plate regrows, is one signer") and L16585-16595 (the window exception).

## Decisions for Brian (most important first)

1. **Container.** Is a refuge one *shape of a card* (fold I's K ≤ 8 shapes over one seat list, built) or one *card*? Recommend: shape of a card; a second card only for a seed set kept apart on purpose or past 8 refuges / 16 letters / 32 seats; amend the TERMS wording to "one shape (its descriptor) on a card".
2. **Horizon field 5 → 6 bits (11 … 63 years).** Needed for life dates past 31 years with a one-year Δ (a newborn's 35th birthday). Recommend yes; 1 bit, set ids unchanged, horizon vectors redone.
3. **Grown window for coins ≥ 2.** `278220 + 4096·coin` collides with the root window at coin 2; define both windows for coins 0 and 1 only and refuse others. Recommend yes.
4. **Recovery verb.** Extend `mr child` with `--parent` (any non-root seed; match by fingerprint then xpub; refuse `--no-fingerprints` on a card with grown seats) rather than add a verb. Recommend yes.
5. **Who composes the Refugium page.** GUI composes (people, seeds, backup strategies, every refuge, alone-spend union) and prints it into every kit; mr prints the per-refuge @i and alone-spend tables and one "one of N" line. Recommend that split.
6. **Roles.** Add `executor` and `gift` tokens to `--role` (kits), needed by D9's texts and the person table. Recommend yes.
7. **Default Δ seconds.** 31,536,000 s (365 d) beside 52,560 blocks. Recommend yes.
8. **Bundle list cap.** Keep 16 entries (no wire change); a Refugium past 17 cards relies on the page. Recommend keep.
9. **Rates.** The 9.5/10.5 band replaces 9 minutes in *printed dates* only; the guardrails keep 9/10/11 (`Rate`), since they are one-sided safety margins, not estimates. Recommend yes.
10. **Shared-key reuse across shapes.** On a K-shape card one seed at card seat @i has one key in every shape that maps it (addresses differ by chain). Accept as is (the kit holds the card anyway) or require distinct seats per shape (more seats, same letters). Recommend accept.
