# Options report: roles, seeds, grown seats, kinds of refugium, timelocks, GUI (2026-10-25)

Read-only options report for the W-14 brainstorm, for Brian and the coordinator to walk through. Not a design, not spec text. Fixed inputs: `refugium-coordinator/coordinator/status/design-q-cold-seat-derivation.md` (Brian's notes, 2026-10-25). Ground truth checked against `design/SPEC_refugium_mr1.md` at `cfbe5185` (spec Ln = line there), `crates/mr-codec/src`, the GUI spec `refugium-wallet/design/SPEC_ui_refugium_wallet.md`, and the local source texts `scripts/factcheck/sources/bip-0065.mediawiki`, `bip-0068.mediawiki`, `bip-0379.md`. BIP-85 has no local source copy; its facts below are taken from the spec's own citations of BIP-85 (L56, L115, L117) and from memory, and are marked (BIP-85, unverified here). Terms: Refugium = the set over time; epoch = period; refugium = one wallet in an epoch; `@i` = placeholder; seat letters A … P.

## Executive summary

1. The biggest finding is good news: **today's epoch model already gives every coin a fixed date.** `D_k(e) = A_k + e·Δ_k` is a constant per epoch (spec L12424-12430); what "moves" is only *which epoch the creator deposits into*. A pinned-date refugium (ZenHODL, birthday gift) needs **no "fixed after()" wire marker**: deposit into the one epoch whose deadline is the date, and never auto-roll. A prefunded birthday series is one card with Δ = one year: epoch e = the e-th birthday, scanned, displayed and funded with the machinery that exists.
2. **Dates after 2038-01-19 cannot be time locks** in any miniscript tool (BIP 379 `after(n)`, n < 2³¹; spec L12458-12466). A child born after January 2020 turns 18 after that date. Life-date anchors must therefore be **heights** (spec's default, Q37) with a shown drift band; this conflicts with the natural reading of "life dates" as time locks and must be surfaced to the creator, not hidden.
3. Grown (BIP-85) seats need **zero card bits for discovery**: the card already carries every seat's xpub and letter; "mr1 + creator's ms1" recovers a seat by walking the creator's children by letter and matching the seat's key. What is missing is one **walk rule for an ordinary (non-root) parent** and a one-line declaration (`--grown @i=P`) so `create` and the kits can state the trust cost. Root mode (L13582-13640) already does this for letter-A roots and writes nothing on the card (canonical rule 7, L10246).
4. The trust cost is a **person-level closure**: a person signs for their own seats plus every descendant seed's seats. mr's same-seed guardrail (L16565-16572) decides by fingerprint and cannot see BIP-85 siblings; a 2-of-3 of the creator's children passes it today. The decision is where that check lives (GUI only, or `create` given a declaration) and the per-role default: heirs grown (default), co-signers independent (Guided refuses grown), executor either (warn), gifts grown but **labelled "the giver can take it back"**, because a single-key gift whose seed the giver can regrow is not irrevocable.
5. No-expiry consequences: a revocable gift's creator branch is live forever; a derived heir seed is shared with the creator forever. The only way a gift or an heir's wallet becomes truly theirs is a **sweep to a fresh independent seed** ("graduation"), which the GUI should offer at the date.
6. Wire impact of every recommended option: none on the mr1 layout. Spec text: a parent walk rule, a `--grown` guardrail, two or three preset additions, GUI-spec sections. Options that do touch the wire (per-lock fixed bit, parent map, intent bit) are listed and not recommended.

## 1. Seeds per role

Facts. Hot seat: always a BIP-85 child of a cold seed, conventional index 0 … 15, first free letter (L9818-9824, `bip85.rs` `HOT_RESERVED = 16`). Cold seats from a parent: only root mode, letter-A root with a 15-bit letter mask, 24-word children at `BASE(coin) = 270028 + 4096·coin`, chain walk in mask order (L13582-13640, `ROOT_CHAIN_BASE`, `ROOT_WINDOW = 4096`); a root fills no seat itself (T5). One seed may fill several seats; path = seat, so each seat has its own key (L10700-10716; GUI spec L1828-1830). Same-seed guardrail: refused inside one `thresh`/multi or across one conjunction unless `--same-seed`; equal fingerprint decides, letters only as fallback (L16565-16572). BIP-85 children have their own fingerprints and letters, so **the guardrail does not see siblings**. Nothing on the card says that seat `@i`'s seed is a child of seat `@p`'s.

### Options for the dependence model

| | Option | Trust cost | Cost |
|---|---|---|---|
| 1a | **Root only** (status quo): the creator's seeds are a root's children; every other seed independent. | Root is a backup-only object; heirs' seeds are root children, which is Brian's intent; co-signers cannot be root children by convention, but nothing refuses it. | None. Does not meet "creator's own ordinary seed grows heirs". |
| 1b | **Any seed is a parent** (recommended): an ordinary seed at a seat may grow children by a fixed walk rule (§2); a root stays the special case for "make the whole set from one plate". | Same as 1a, plus the creator can use an existing seed. | Spec: parent walk rule; `create --grown`; kits print the closure. No wire. |
| 1c | **Per-role rule enforced by `create`**: grown allowed only on seats whose role is heir/gift/hot. | Strongest, but the card has no roles; `create` would need role flags on every seat and the GUI already knows roles. | Spec grows a role vocabulary it has avoided; GUI duplicates it. Not recommended. |

### Per-role defaults (recommended)

Principle: a person's signing power = seats of their own seeds ∪ seats of every seed they can regrow. Evaluate every path, every epoch, per person; show "can spend alone" and "collapses to one person" per path.

| Role | Default seed | Grown from creator is… | Where |
|---|---|---|---|
| Creator (owner) | own cold seed(s); a root if making a new set | n/a | — |
| Hot | child of a creator seed, index 0 … 15 | the rule today | exists |
| Heir | **grown** (child of the creator's seed) | harmless: the creator can spend any time anyway; heir path collapses to "creator or heir" which it already is | default, say so once |
| Co-signer | **independent** | collapses the quorum: 2-of-3 with two creator children is 1-of-1 in effect | Guided **refuses**; Advanced warns and takes an override (`--grown` makes mr's guardrail treat grown seats as one signer for the `thresh`/conjunction test) |
| Executor | either | fine while the creator lives; after death whoever holds the creator's plate is the executor too | **warn** and print it in the executor kit |
| Gift recipient, revocable (creator branch) | grown | nothing new: the creator branch already spends | default |
| Gift recipient, single-key | grown by default | **the gift is revocable in effect**; an independent seed makes it irrevocable but unrecoverable if the recipient loses it before the date | **warn in both directions**, user picks; print the chosen truth in the kit |
| Creator filling several `@i` | own seed at several seats: existing guardrail; **several own seeds (root children) in one quorum**: allowed today ("user may want 2 or 3 seeds for 3 or more @i", L13604) | it is the creator's own quorum, no collapse of someone else's trust | allowed; the alone-spend table shows "you alone: yes" which is the point |

Several seats per seed is already supported and needs no change; the guardrail already covers the dangerous placements of one seed. What is new is the sibling case, and it is detectable only by declaration (GUI knows) or by giving `create` the parent (it can derive and match fingerprints, as it already does to detect a conventional child on a cold seat, L16654-16660). Recommend: GUI passes `--grown @i=<parent letter>`; `create` with the parent seed present also detects it and refuses an undeclared grown co-signer seat the way it refuses an undeclared hot child today.

## 2. Grown-seat derivation and discovery

### Walk rule for an ordinary parent

| | Option | Pro | Con |
|---|---|---|---|
| 2a | Reuse the root loop (mask order, `BASE(coin)`) with mask = all 15 letters | one algorithm | the root's chain depends on the mask order, so a parent "with every letter" and a root with mask {B, D} give different children for D; two readings of one window; the parent's own letter is in the way |
| 2b | **Independent per letter, own window** (recommended): child(P, coin, L) = first 24-word child at index ≥ `BASE2(coin)` whose letter is L and whose master key is valid, with `BASE2 = 278220 + 4096·coin` (right after the root windows); all 16 letters, the parent's own letter's child simply never used (its letter is taken on the card). | no dependence on which letters are used; adding a letter later never moves an existing child; one window per network, reserved in §1a like the root's | a second reserved range in §1a ("16 … 270,027 or above 278,219" becomes "… or above 286,411"); ≈ 16 tries per letter |
| 2c | Record `(parent letter, index)` per grown seat on the card | no walk rule needed; any index | wire: ~4 + 19 bits per grown seat, a new header field, a layout change; "mr1 + ms1 recovers every seat" then depends on the card having been written right |

Recommend 2b. The per-letter rule means the seat map's letter *is* the child's identity, which is the root ruling's "each child follows its letter, not a seat number" (L13616).

### Minimum the mr1 card must record

Zero bits. Recovery given mr1 + the creator's ms1: for every letter L in the seat map other than the creator's, derive child(P, coin, L), derive its key at `m/270028'/coin'/(32·r + i)'` for every seat i with letter L, compare with the seat's xpub in the md1 payload (the Fingerprints TLV, on every card, makes the compare cheaper: one fingerprint per child). A match proves the seat is grown; a miss means the seat's seed is independent. Determinism needs only 2b's rule in the spec. The root mode already relies on exactly this ("nothing is written anywhere but the root's own words", L13648-13649).

Optional, not recommended for v1: a 1-bit "grown seats present" hint. It saves the heir nothing (the derivation is seconds) and costs a layout change (all 8 card flags and all 6 shape flags are defined, `header.rs` L64-107).

### Heir handover and the heir's own backup

| | Option | Note |
|---|---|---|
| H1 | Heir gets a signer **preloaded** with the child (Coldcard: words typed by the creator, PIN set, device and PIN handed separately; the creator never shows words to the heir) | the creator already can regrow the seed, so typing it on the heir's device exposes nothing new; the heir's device records (fingerprint, xpub) go in the heir kit as today |
| H2 | Heir gets **their own ms1 plate** of the child (today's per-seed kit) | the heir can recover without the creator's plate; the plate also lets the heir read the words, which H1 avoided |
| H3 | **Both routes, stated** (recommended): kit line "your seed is child <L> of plate <P>: with this card and plate <P>, `mr child` regrows it" plus the heir's own plate, or, if the creator chooses H1 alone, the kit says the heir's only recovery is the creator's plate | the GUI shows the two routes as two rows in the heir's kit summary; a lost device with no plate and no access to plate P is a loss, and the kit must say so |

Recommend H3 with H2 as the Guided default (one plate per seed is what the seed sitting makes today, GUI spec §4.6.3 item 8), H1-only as an Advanced choice with its warning.

## 3. Catalogue of refugium kinds

Notation: `C` creator key, `X` hot child, `H` heir, `E` executor, `Qk/n` quorum; `D(e)` the epoch deadline. All `wsh`; each has a `tr(UNSPENDABLE(liana), …)` form as the presets do (L22041-22075). The no-expiry rule (Brian): a branch that is spendable at some height stays spendable; so every "before the date" wish is a wish about *deposits*, not scripts.

| Kind | Sketch | Locks | Across epochs | No-expiry consequence |
|---|---|---|---|---|
| **Hot** | `pk(@X)` as one alternative, or its own cheap wallet (L16599-16620) | none, or a template `older()` rows can open | no `after()`: valid in every epoch | a stolen hot device spends at once where the path is open (today's warning) |
| **Heir (owner-heir)** | `or_d(pk(@C), and_v(v:pkh(@H), after(D(e))))` | height `after` | the creator rolls deposits to the first receivable epoch; `D(e)` moves with `e` | after `D(e)` both can spend; the owner sweeps to a later epoch or accepts it |
| **Co-sign quorum** | `or_d(thresh(k, …), and_v(v:pkh(@H), after(D(e))))`; with refresh `or_i(and_v(v:pkh(@H1), older(w)), …)` | `after` + optional block `older` ≤ 65,535 | as above; `older()` never moves | a quorum member who is also a grown child of another member is one signer (§1) |
| **Executor** | heir branch `and_v(v:thresh(2, pk(@H), s:pk(@E)), after(D(e)))` (heir needs the executor), or executor-alone later: `and_v(v:pkh(@E), after(D(e)))` on a slot with `shift +j` (L12579) | `after`, two epochs | both exist today with slots | an executor's power never lapses; after death whoever holds C's plate also holds every grown seat (§1) |
| **ZenHODL (date)** | `and_v(v:pk(@C), after(D(e)))`: one key, no free path (the "cold paths all locked" case, L24932) | `after` | **pinned**: deposit into the epoch whose deadline is after the trip; the GUI hides the auto-roll | after the date the wallet is an ordinary single-sig: roll before the next trip, or it is unprotected |
| **ZenHODL (wait)** | `and_v(v:pk(@C), older(w))` | `older` ≤ 65,535 blocks (~410 d at 9 min; ~455 d at 10) or 65,535 × 512 s ≈ 388 d (BIP 68 L36-L40) | no epoch axis at all (L12489-12493); the `scale` ladder gives a wallet per wait | each coin's wait runs from its own deposit: a top-up mid-trip is not protected for the full span |
| **Birthday gift, revocable** | the owner-heir sketch with `@C` = giver, `@H` = child; anchor = the first gift birthday, Δ = one year | height `after` (time only before 2038) | **epoch e = birthday e**: one card, one shape, each year its own epoch and addresses; "fixed" = never roll a deposit, pin it to its epoch | the giver can take it back forever; after the date it is 1-of-2; truly the child's only after a sweep |
| **Birthday gift, single-key** | `and_v(v:pk(@H), after(D(e)))` | as above | as above | nobody spends before the date; after it the child alone; if `@H` is grown, the giver can still regrow it (§1); if independent and lost, the coins are lost; an executor fallback `or_i(…, and_v(v:pkh(@E), after(D(e+5))))` is the honest middle |
| **Converting (Brian's "converts to eternal")** | same scripts; the conversion is in the epoch axis: the gift date is epoch e*, and epochs > e* are the recipient's ongoing refugium | — | two readings for Brian (decision 6): (i) after the date the same addresses simply stay open, deposits after the date are the recipient's at once, the GUI relabels the refugium "now <name>'s" and keeps it; (ii) at the date the recipient **graduates**: makes an independent seed, their own Refugium, and sweeps; the gift Refugium is closed | (i) keeps the giver's branch and regrow power alive forever; (ii) is the only path to real ownership |

Two points the catalogue forces: a birthday series needs the heir scan horizon ≥ the series length (horizon field 11 … 31 years, L10422-10430; default 10), and K ≤ 8 shapes per card (L12408-12414) is enough because the series is epochs, not shapes.

## 4. Timelocks

Facts checked. BIP 65: `nLockTime` < 500,000,000 is a height, otherwise a time; kinds must match (bip-0065 L243-250). BIP 68: 16-bit value, bit 22 = time flag, 512 s units, so ≤ 65,535 blocks or 65,535 × 512 s (L36-L44, L79-83). BIP 379: in `and_*` and `thresh` with k ≥ 2 no mixing of height and time of the same class; any mixing is legal in other combinators, and absolute with relative is always legal (bip-0379 L162-173; property `k`, L329). Miniscript `after(n)`: 1 ≤ n < 2³¹ (spec L12458-12466, rust-miniscript `MAX_ABSOLUTE_LOCKTIME`); consensus would allow 2³² − 1 but no descriptor tool does. Spec today: epochs move every `after()` of a kind by `e·Δ_k`; `older()` never moves; Δ ≥ 16,384 blocks or 9,830,400 s unless `--small-delta`; Δ = 0 refused (L11603); heights by default (Q37). Block-to-time text uses 9 min per block, rounded down.

### after(): height vs time, by anchor

| Anchor | Option | Verdict |
|---|---|---|
| Round span (2 y, 5 y) | height (52,560 blocks per year at 10 min; 58,400 at 9) | default; drift is a few weeks per year either way; the spec's 9-minute convention makes shown dates land earlier than reality on average (real long-run average is nearer 9.5-10 min), which is the safe side for "the heir waits at least" but the wrong side for "the gift arrives by" |
| Life date before 2038-01-19 | time lock | exact to the day; the series ends at 2038 (L12458-12466); recommend only when the user asks, with the end date shown |
| Life date after 2038 | **height only** | no alternative exists in miniscript; the GUI must show a band ("between Mar and Sep 2041 at 9-10 min per block") and let the giver pick the early or late edge |

Flag for Brian: "life dates" in his notes reads as calendar dates; for most heirs now under 18 that means heights with a drift of months. Not a design choice, a protocol limit.

### older(): picked by wallet, 2^k ladder, cap

Already what the slot table does: `scale` k (−15 … +15) halves or doubles every `older()` per row (L12576, `eval.rs` `scale()`), `set-wait` sets it, and the `classic` preset is the halving ladder. Brian's "8-16 bits on the wire": the template's `older()` is a literal 32-bit md1 value; a row's `scale` argument is a zigzag varint of k; nothing else. No change needed. The cap is the 16-bit BIP 68 field, not a format choice; a wait longer than ~13 months is an `after()` in the next epoch (the spec's own advice, L28050-28060) or a `to-deadline` row.

### Fixed vs moving after() under epochs

| | Option | Wire | Verdict |
|---|---|---|---|
| 4a | **Pin by epoch choice** (recommended): a fixed-date refugium deposits into epoch e* whose `D(e*)` is the date and never auto-rolls; a series uses Δ = the series step | none | matches the model exactly; the creator's "moving" heir deadline and the recipient's "fixed" gift date are the same wire with different deposit policy |
| 4b | Per-lock "fixed" mark (template bit vector per unit, or a new row opcode `pin`) | layout change (no free flag; opcode 10 of 16 is free but rows do not reach slot 0) | gives one shape both a moving and a pinned `after()`; not needed once a pinned refugium is its own shape or card |
| 4c | Δ = 0 as "this shape is pinned" | rule change (L11603 refuses zero) | no series possible in that shape; 4a covers it |
| 4d | A card "intent" bit ("do not roll") | layout change | the heir does not need it; the GUI profile and kit notes carry intent |

What 4a needs instead of wire: (i) `create`/`current` accept a pinned deposit epoch even when a later epoch is the "first receivable" one (today `create` moves deposits to the first receivable epoch when epoch 0's deadline is within `--min-lead`, L22062-22066; a gift to a 17-year-old for 18 is exactly a deposit with a short lead, so the pin must override, with the lead shown); (ii) the horizon raised for long series; (iii) the GUI's epoch columns labelled by the anchor's meaning (age) rather than by numeral.

## 5. GUI: people → roles → seeds → shapes → timelocks

Today (GUI `452f1db`): Step 1 picks one of three presets; Δ, anchors, kind, `older()` length, slots are read-only text; the dashboard already has epoch columns with date, height, amount and status; the Epochs screen is a placeholder.

Screens in words, in order:

1. **People.** A list: name, relation, and a role chip per person (me, heir, co-signer, executor, gift recipient); a person may hold several chips. Nothing about keys yet.
2. **What should happen.** One card per kind from §3, each in one sentence with its people slotted in ("Brian spends any time; Alice after Brian is gone", "Alice gets this on her 18th birthday; Brian can take it back", "Nobody, not even you, until <date>"). Picking cards builds the shapes of the card (several refugiums per person = several cards picked). The revocable/single-key choice for a gift is a toggle on the gift card with the two truths written beside it (§1, gift rows).
3. **Seeds plan.** Generated, not typed: "Your seed grows: hot, Alice, Ben. Carol and Dan bring their own. Plates to engrave: 1 root (yours), 2 theirs." Below it the **alone-spend table**: rows = people, columns = each path of each refugium, cell = "alone / with <n> others / never" at epoch 0 and after each deadline. A Guided refusal (grown co-signer) shows as a red cell with the fix ("Carol makes her own seed"). This table is the trust model made visible and is where Brian's "who can regrow and sign what" lives.
4. **Dates and waits.** Two visually different controls, never on one slider:
   - **Date** (`after`): a calendar picker; beside it the band ("between Jun and Nov 2041 by block height") and a switch "rolls forward with you every <Δ>" / "pinned to this date". Rolling shows a ruler with tick marks at each epoch's date; pinned shows one flag on the ruler. For a series, the ruler's ticks are labelled by age.
   - **Wait after each deposit** (`older`): a duration picker capped at 388 days (time) or 65,535 blocks, drawn as an arc from a coin, with the ladder as a row of wallets ("pay into the 3-month wallet, the 6-month wallet …"). Text under it: "each coin's wait starts when it arrives".
5. **Timeline.** One horizontal line per refugium; epochs as columns (existing dashboard); `after()` deadlines as vertical lines in each column; each funded coin as a dot with its own `older()` arc; a legend "a line moves with the epoch; an arc moves with the coin". After a deadline passes the column turns "open: <who> can spend" and, for a gift, offers "sweep to <name>'s own wallet" and, for ZenHODL, "roll to the next epoch before your trip".
6. **Kits.** Per person: what they get (device, plate, card, sheet), and the two recovery routes for a grown seed (§2 H3).

## Decisions for Brian (most important first)

1. **Pin by epoch, no wire marker for fixed dates** (4a): a fixed-date refugium is a deposit policy on today's epoch model. Recommend yes.
2. **Life dates are heights** with a shown drift band; time locks offered only for dates before 2038 and only on request. Recommend yes (forced by BIP 379).
3. **Any seat's seed may be a parent** (1b), with the per-letter walk in its own window `278220 + 4096·coin` (2b) and zero card bits for discovery. Recommend yes; keep root mode unchanged.
4. **Per-role defaults**: heirs grown, co-signers independent (Guided refuses grown), executor either with a warning, gifts grown with the "giver can take it back" truth printed; `create --grown @i=P` extends the same-seed guardrail to "same regrower". Recommend yes.
5. **Birthday series = one card, Δ = one year, epoch e = birthday e**, horizon raised to cover the series. Recommend yes.
6. **"Converts to eternal" means which**: (i) the same wallet stays open and becomes the recipient's, or (ii) graduation: a fresh independent seed and a sweep. Recommend (ii) as the offered action, (i) as what happens if they do nothing, both shown.
7. **Heir backup default**: the heir's own ms1 plate plus the "regrow from plate P" line (H3), preloaded-device-only as Advanced. Recommend yes.
8. **Pinned deposits with a short lead**: `create`/`current` honour a pin below `--min-lead` with the lead shown (needed for a top-up near the date). Recommend yes, Advanced-only in the GUI.
9. **Single-key gift fallback**: Guided offers an executor branch at a later epoch so an independent recipient seed lost before the date is not a total loss. Recommend offer, not default.

## Wire/spec impact summary

| Item | mr1 wire | mr1 spec | mr CLI | GUI spec/code |
|---|---|---|---|---|
| Pin by epoch (4a) | none | §5 first-receivable rule gains a pin exception; horizon advice | `create --pin-epoch e` / `current --pin`; prints lead | Date control with roll/pin switch; age-labelled columns |
| Heights for life dates | none | one sentence in §4 (already heights by default) | drift band in printed dates (9 and 10 min) | band in the picker |
| Parent walk rule (2b) | none | §1a reserves `278220 … 282315 + 4096·coin`; §5c "Grown seats" with vectors | `mr child --from <seed>` for any seed; `create` matches grown seats when the parent is given | seeds plan screen |
| `--grown @i=P` guardrail | none | §7 `create`: same-regrower rule; kit lines | new flag; refusal/warning texts; manual chapter in lockstep | passes the flag; alone-spend table |
| Catalogue presets (ZenHODL date/wait, gift revocable/single-key) | none | §7 presets table +4 rows, templates checked sane in rust-miniscript | preset names | kind cards |
| Heir backup routes (H3) | none | §6 kit notes: two-route line | kit text | kits screen |
| Rejected: per-lock fixed bit (4b), parent map (2c), intent bit (4d), Δ = 0 (4c) | layout change or rule change | — | — | — |

## New ideas worth raising

- **Epoch-as-birthday**: the epoch axis is a calendar for gifts; the same card, dashboard and scan serve a series of 18 gifts with no new concept.
- **Alone-spend table** as the GUI's trust artefact, computed over the regrow closure per person, and printed into every kit so a holder decades later reads who else could sign.
- **Graduation** as a first-class action: when a gift or an heir's wallet opens, the GUI offers a fresh independent seed and a sweep, because a grown seed is shared forever and a creator branch never expires.
- **Executor fallback on single-key gifts**: the honest middle between revocable and irrevocable-but-losable.
- **9-vs-10-minute band in every printed date**: the spec's single 9-minute convention is fine for "at least" waits and misleading for "by this date" gifts; two edges cost one more number.
- **A grown seed's letter is its identity**: with the per-letter walk, adding a seat later never moves an existing child, so a creator can grow a new heir onto an existing set's letters without touching the others.
