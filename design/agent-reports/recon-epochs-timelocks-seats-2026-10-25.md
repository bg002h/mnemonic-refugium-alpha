# Recon: epochs, time deltas, timelocks and seats (2026-10-25)

Read-only recon. Sources read: `design/SPEC_refugium_mr1.md` at mnemonic-refugium HEAD `f46cd7d8` (branch `claude/project-thread-91j40f`); `crates/mr-codec/src`, `crates/mr-cli`; the GUI repo `/scratch/code/shibboleth/refugium-wallet` at main `452f1db` (spec `design/SPEC_ui_refugium_wallet.md`, code `crates/mr-gui`, `crates/refugium-view`). Only `mr --help` and `mr create --help` were run (installed `mr 0.1.0-dev (922027fe)`). "Spec Ln" = line in SPEC_refugium_mr1.md. Anything inferred is marked INFERRED. No audit and no design proposals.

## 1. What an epoch is; how a later epoch is derived

Two things change with epoch `e`: the derivation branch and every absolute lock.

- Branch (Spec L12392-12394): "A card declares S slots, 1 ≤ S ≤ 32 ... Member (e, s), 0 ≤ s < S, uses `/<c;c+1>/*` with `c = 2·(S·e + s)`." Slot 0 at epoch 0 is `<0;1>`, the template as written (Spec L12394-12395). Same account xpubs for every member; only the unhardened branch differs (Spec §2, L9901-9904). Last epoch the chain allows is ⌊2²⁸ / S⌋ − 1 (Spec L12397-12399). Code: `eval.rs` `index_limit_epoch` L765-767 (`(1u64 << 28) / self.chain_slots - 1`).
- Shapes (fold I): with the shape table, `c = 2·(S_total·e + σ)`, σ = base_k + s, S_total ≤ 256 (Spec L12408-12414; code `eval.rs` `with_chain` L771-).
- Locks (Spec L12424-12430): "For each absolute kind k (height or time) whose delta the header carries, the set has a **deadline function** `D_k(e) = A_k + e·Δ_k`, where Δ_k is `delta_blocks` or `delta_seconds`, the anchor A_k is the smallest `after()` of kind k in the template, or ... the `anchor_height` / `anchor_time` the header carries (§3). Every template `after(H)` of kind k at slot 0 becomes `H + e·Δ_k`." So: what is added is `e·Δ_k` to each template `after()` value (and to the anchor, for header-anchored deadlines). The first epoch's descriptor is the template as written; a later epoch is that template with each `after(H)` replaced by `after(H + e·Δ)` on the branch `<c;c+1>`.
- Code: `eval.rs` `deadline()` L757-761 (`A + e·Δ`, checked 64-bit); step-2 comment in `tree.rs` `AfterVal::Template` ("`H + (e + j)·Δ_k`").
- `older()` does NOT move with the epoch (no `e` term). Spec L22115-22118 (presets): heir 1's `older(65535)` "does not move with the epoch".
- No epoch axis: a card with no delta has exactly e = 0 (Spec L12489-12493, "**No epoch axis.**").
- Validity per member and kind (Spec L12432-12456): epoch exists when a carried `D_k(e)` is in range (height < 500,000,000; time ≤ 2³¹ − 1).
- "First receivable epoch" = smallest e whose carried deadlines are all at least `--min-lead` after the tip (Spec §5, after L12500).

## 2. One delta or several; units and limits

- Up to two deltas, one per absolute lock kind, shared by every slot. Spec L11660-11663 (Plan/§4 D): "One Δ per lock kind (`delta_blocks`, `delta_seconds`), shared by every slot: there is no per-slot epoch stride (owner, closing §9 Q27)". Code: `eval.rs` `EpochAxis { delta_height, delta_time, anchor_height, anchor_time }` L219-231.
- Separate for `after()` and `older()`? There is no delta for `older()` at all. Deltas drive only absolute locks (`after()`). `older()` values change only through slot-table row operations (see 3). Per-shape: each shape has its own deltas and anchors over the one epoch e (Spec L12411-12413).
- Height vs time:
  - `delta_blocks`: md1 LP4-ext varint (≤ 2²⁹ − 1); `delta_seconds`: fixed 32 bits (Spec L10382-10386; code `header.rs` TIME_BITS L114-115, writer L837-843). Spec L10337-10341: `delta_blocks` present iff some slot produces a height `after()` or owner opts in (`--epochs`); `delta_seconds` likewise.
  - Anchors: `anchor_height` 1 … 499,999,999 (md1 varint); `anchor_time` 500,000,000 … 0x7FFF_FFFF in 32 bits (Spec L10342-10345; `header.rs` L168-172).
  - Min delta (P, overridable `--small-delta`): 16,384 blocks or 9,830,400 s; suggested 65,536 blocks / 39,321,600 s (Spec L11652-11669; `guard.rs` L59-69).
- Limits and how handled:
  - BIP-65 500,000,000 threshold: kind comes from the lock, "never from the number" (Spec L12609-12611, "Evaluation"); code `tree.rs` `LOCKTIME_THRESHOLD`; clamp: below kind minimum → minimum (height 1, time 500,000,000; Spec L13137-13140).
  - After-time upper bound 2³¹ − 1 (BIP 379; rust-miniscript `MAX_ABSOLUTE_LOCKTIME`), so a time delta ends the set by 2038-01-19 (Spec L12458-12466); 32-bit fields would allow to 2³² − 1 but a new version is needed (Spec L10397-10401).
  - 65,535: the `older()` value field (16 bits) cap; wait args (set-wait, add-wait, to-wait) 1…65535; shift/to-deadline/add-deadline j: |j| ≤ 65,535 (Spec L12576-12584, L11617-11619; code `eval.rs` `MAX_J` L43, `check_op_argument`). It is not a limit on Δ.
  - BIP-68 512 s: a time `older()` is a 16-bit count of 512-s units with bit 22 as type flag (`tree.rs` L66-82 `OLDER_TIME_FLAG = 1 << 22`; Spec L11644-11649 requires no other bits set; L26863-26868 hand-out). `delta_seconds` is absolute-time seconds; I found no multiple-of-512 check on it (grep of codec and cli for `% 512` returned nothing). BIP-68 512 s granularity applies only to `older()` (and to `to-wait` on a time `after()`: "a time `after` becomes time `older((1<<22) | v)` (v units of 512 s)", Spec L12581).
  - Max `older()`: ~410 days (blocks, at the spec's 9-minute rate) and ~388 days (time) (Spec L28058-28060).
  - Block-to-time conversions in printed text use 9 minutes per block, rounded down (Spec L20726, L20497 etc.).

## 3. The owner's recollection: "older() gets divided by powers of 2 and it's somehow part of the mr wire format"

Verdict: PARTLY RIGHT, but it is not an epoch/delta mechanism and not a per-card exponent field.

- What exists is the slot-table row operation `scale` (Spec §5a table L12576): "`scale` | k, signed, −15…+15, k ≠ 0 | every `older()` value v (its 16-bit value field; the time flag is kept) → `min(65535, max(1, ⌊v · 2ᵏ⌋))`. Negative k divides (the old halving), positive k multiplies." Code: `eval.rs` `scale()` L1272-1281 (`v << k` or `v >> -k`, clamp 1..=65535); applied at `apply_op` L1094-1098 to each `Lock::Older`.
- Where it lives on the wire: the slot table, per row, per unit. Row = U-bit change mask, then per changed unit a 4-bit opcode then argument (Spec §5b L13375-13386; `rows.rs` `OPCODE_BITS = 4`, `OPCODES_IN_USE = 10`). Opcodes: off 0, **scale 1**, set-wait 2, add-wait 3, shift 4, open 5, to-wait 6, to-deadline 7, add-deadline-height 8, add-deadline-time 9. Argument for scale is k, zigzag `(n << 1) ^ (n >> 63)` then md1 LP4-ext varint (`rows.rs` `zigzag`, `arg_kind`: opcode 1 → `Arg::Signed`; `write_row`/`read_row`). Range check k ≠ 0, |k| ≤ 15 (`eval.rs` L1172).
- Where it is not: the template's `older()` is carried in the md1 payload as a literal 32-bit value (tags 0x1B/0x1C; Spec §2 L9904-9906); nothing on the card stores a power-of-2 for the template's own `older()`. No per-card or header exponent field exists. The header carries only the four delta/anchor fields (see 2).
- Where the powers of two appear in a preset: `classic` (preset id 1, 2 bits) = rows 1-14 are `scale` with k = −s (s = 1…14) on every unit holding an `older()`, row 15 `open` on all lock units, row 16+k `open` on the k-th lock unit; S = 16 + L ≤ 32 (Spec §5b L13320-13327; `rows.rs` `classic_rows` L314-). This is the "old halving ladder" of the replaced universal 32-slot table (Spec L12385, "a halving ladder").
- Also: "Why no halving of `after()`" (Spec L13143-13147): an `after()` has no half; the equivalent for absolute locks is `shift` (j epochs) per unit.
- Effect: a slot (not an epoch) gets a different `older()` length: member (e, s) applies row s to the template, so `scale` is per slot and identical at every epoch.

## 4. "Finer time resolution"

- No per-slot or per-epoch stride. Spec L11660-11663 and L27162 / L27681: "There is **no per-slot epoch stride**: the card keeps one Δ per lock kind, shared by every slot (r23 N1), and an owner who wants finer timing picks a smaller Δ, down to the 16,384 block minimum (§4)."
- So the only epoch-step choice is the card-wide Δ chosen at `create` (`--delta-blocks N`, `--delta-seconds S`; `--small-delta` allows below the minimum, Spec L11666-11669), different per shape (shape block carries own deltas, Spec L10300-10304). A later epoch cannot use a different step than epoch 1; D_k(e) is linear in e.
- Within a card, slots can differ from slot 0 by whole epochs only (`shift` j, `to-deadline` j, `add-deadline-*` j at `e + j`; Spec L12579, L12582-12584), or in `older()` length (scale/set-wait/add-wait/to-wait). Sub-epoch granularity for an absolute lock is not available; for relative locks it is the `older()` value (blocks, or 512-s units).
- Both kinds can coexist on a card with their own Δ and anchor (Spec L12432-12456: validity "per member and per kind"); CLI: `mr create --epochs --delta-blocks N --anchor-height A` (anchor-only epochs, Spec L11601-11609).
- INFERRED: "finer" via a time delta in seconds is possible only to the 9,830,400 s minimum without `--small-delta`; I found no coarser/finer switch by epoch.

## 5. Shapes and which timelock functions each uses

Two meanings of "shape" exist; both stated.

(a) Spec "shapes" (fold I, §3 L10159-10300): K shapes per card (1 … 8), each a complete wallet set (own template, slot table, deltas, anchors) over one shared seat list, S_total ≤ 256, `--shapes <file>` in `mr create` (help: "`template` in card seats or `preset`, `slots`, `epochs`, `delta-*`, `anchor-*`, `own-wallet`"). A shape's lock functions are whatever its template/rows contain.

(b) The three template presets, each `wsh` or `-tr` (`UNSPENDABLE(liana)`) (Spec L22041-22075; `mr-cli/src/create.rs` `TEMPLATE_PRESETS` L379):

| preset | template (wsh) | timelock functions | delta written |
|---|---|---|---|
| `owner-heir` | `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))` | `after()` height only | `delta_blocks` = 65,536 |
| `2of3-heir` | `wsh(or_d(thresh(2,pk(@0),s:pk(@1),s:pk(@2)),and_v(v:pkh(@3),after(1260000))))` | `after()` height only | 65,536 |
| `3of5-2heirs` | `wsh(or_d(thresh(3,...),or_i(and_v(v:pkh(@5),older(65535)),and_v(v:pkh(@6),after(1260000)))))` | `older(65535)` block (heir 1, per UTXO) and `after(1260000)` height (heir 2) | 65,536 (moves only the `after`) |

Spec L22056-22060: "A preset writes its template and, unless `--delta-blocks` is given, `delta_blocks` = 65,536"; all use height `after()`; none uses time locks or time `older()` by default. `--delta-seconds` can be added alongside (L22057-22062).

Slot-table presets (not templates): `none` (id 0, S = 1) and `classic` (id 1) (see 3).

## 6. What mr-gui shows and lets the user choose today

State: GUI at `452f1db` is fixture-driven. `crates/refugium-view/src/fixtures/wizard.rs` header: "Stand-in drafts for the create wizard ... until plan A9 and the mr library (plan M0) supply the real ones." mr-codec is pinned at mnemonic-refugium `a63892c` (workspace `Cargo.toml`); `refugium-view` uses mr-codec for date/duration wording only (`dashboard/format.rs` `wait_text`, `tip::height_when`). Values are sample data; a "Sample data until plan A9..." line is shown (`step1()`).

- Sidebar "Epochs": a placeholder screen: "The epoch horizon is built in plan U2, on plan A2's setup model." (`mr-gui/ui/shell.slint` L114-117).
- Dashboard (built on fixtures): section "Epoch horizon · <setup>" with one column per epoch (`dashboard.slint` L779-788, `EpochColumn` L283-410): numeral or the Origin shield glyph for epoch 0, a bar for funds held, amount, date ("about Mon YYYY", from the library), the height in mono, and a status tag (Empty, Funded, Refresh soon, Move soon, Open). Selecting a column shows its title, amount, each path in words, and a "Plan the move" button (L796-817). Lead shown beside the title. Roman numerals ("Epoch III"; Arabic above XXXIX; "(mr epoch 3)" wherever a command is shown; accessible names "Epoch 3", "Origin epoch") (`dashboard/format.rs` L152-190; UI spec §5.4, L2290-2301).
- Create wizard Step 1 "Who can spend, and when?" (`fixtures/wizard.rs` `step1()` L186-): the user picks one of three preset cards (`owner-heir`, `2of3-heir`, `3of5-2heirs`; blurbs are mr's verbatim; heir lines show the deadline as a date plus height, heir 1's wait via `wait_text(65_535)`); mr's privacy note and, for `3of5-2heirs`, mr's heir-1 note and a to-deadline alternative line. The header switch Guided / Advanced / Manual; Advanced adds lines: "Slot table: none (Guided)", "classic, with `--reorder-slot` ...", and "Each epoch moves the heir deadline by 65,536 blocks, about 409 days". Intro text: "Every preset's heir deadline moves by the same step each epoch, and every future epoch is backed up by the same plates."
- Not selectable in the GUI today: Δ (the 65,536 line is read-only text), anchors, time vs height, `older()` length, rows/scale, slot count. No text inputs exist in the wizard/dashboard `.slint` (grep for LineEdit/TextInput/SpinBox/Slider/ComboBox: only the mode switch). Manual shows a fixed template string (`manual_template` = `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))`); `view.rs` L348: "A9a: Manual's template entry is deferred".
- UI spec intent (not built): Step 1 "A preset ... or Manual ... moving by Δ (default 65,536 blocks, its duration worded by the library)"; Advanced "offers `classic` ... or edited rows" (UI spec L2494). No UI-spec text lets the user change Δ.

## 7. Seats

- Seat = placeholder index `@i` (0 … 31 in spec, m ≤ 32). Every key sits at `m/Pr'/coin'/(32·r + i)'`, Pr = 270028 (the purpose number on the card), i = the seat, r = the seat's key round (Spec L10700-10716; `layout.rs` `PURPOSE_NUMBER = 270_028`). Path = seat, so each seat of one seed has its own key (UI spec L1829-1830: "one seed may fill several seats; path = seat, so each seat gets its own key").
- Seed letters (§5c L13411-13430): every BIP-39 seed has a letter A … P = top 4 bits of entropy = the 128-word block of word 1 (not word 1's initial). "The letter names the seed, not a seat."
- Seat map: maps each seat to a letter, 4 bits per seat; up to 16 distinct letters (Spec L14343-14347). Identity map (seat i filled by letter i) sets the seat = letter flag and writes neither m nor the map (Spec L10368-10372 and L14346-14352). Shapes: map is over card seats (Spec L10172-10190, `layout.rs` `CARD_SEAT_BITS`). `--word1 @j=WORD`, `--seat-map` supply letters at `create` (Spec L14425-14437).
- Several seats per seed: supported. Two seats with the same letter are the same seed (Spec L14357-14358 region: "Two seats with the same letter are filled by the same seed"; fingerprints break ties only on an `upgrade` card). Guardrail: `create` refuses a template where two placeholders filled by the same seed sit inside one `thresh`/multi or on two sides of one conjunction on a path unless `--same-seed` (Spec L16565-16572); reuse across separate alternatives is allowed. Admission also requires distinct origin paths per seat (holds by construction under the path convention, Spec L14395-14406). GUI spec: "Seeds, not seats ... one seed may fill several seats" (L1829).
- Hot seat BIP-85 rule: the hot seed is always a BIP-85 child of a cold seed (Spec L16599-16604 "Hot seat and hot wallet"; §1a). BIP-85 path `m/83696968'/39'/0'/{12,24}'/{i}'` (English), i = 0 … 15: "the hot seed at the first index whose child's letter is free on the card (§5c, owner, closing §9 Q25), usually 0. **Indexes 0 … 15 of a cold seed's BIP-39 children, of either length, are reserved for `mr`'s hot seat**" (Spec L9818-9824). Code: `bip85.rs` `HOT_RESERVED = 16` (L38-40); free-letter search for non-hot uses starts at 16 and stops at 16+4096 (`FREE_SEARCH_LIMIT` L93, L119). A conventional child (0 … 15) fills only the hot seat; other uses take 16 … 270,027 or above 278,219 (Spec L9828-9831). The hot-seat test (structural, Spec L16622-16650): `@X` occurs once, in a branch, whose leaves are that key plus only `older`/`after`/`1`, with no key in an enclosing conjunct.
- BIP-85-derived cold seats: supported only via root mode (fold I, §5c "Root mode", L13582-13640). A root (letter A, 15-bit letter mask) makes 24-word BIP-85 children from index `BASE(coin) = 270028 + 4096·coin`, the first child with each masked letter; "a root's chain child (index 270,028 … 278,219, *Root mode* below) fills the seat its letter names" (Spec L13584-13588; code `root.rs` L267-269, `bip85.rs` `ROOT_CHAIN_BASE = 270_028`, `ROOT_WINDOW = 4096`). Conventional children 0 … 15 never fill a cold seat; `create` detects them (given the seeds) and refuses: "a BIP-85 child may fill only the hot seat" (Spec L16654-16660). Indexes 270,028 … 278,219 of any seed's 24-word children are reserved for root chains (Spec L9826-9828).
- CLI: `mr root` and `mr child` verbs exist (`mr --help`).

## Open / unclear

- The word "types" in question 5 is not a spec term; reported as presets (3 templates x wsh/tr) and spec "shapes" (K per card). If the owner meant something else (e.g. toolkit wallet types), not found here.
- No multiple-of-512 or other granularity rule on `delta_seconds` found in spec or code; the spec text read does not state one. (Not verified by running `mr create` with an odd value.)
- The spec statement of the maximum time `older()` (~388 days) and block `older()` (~410 days at 9 min) is in §10 (L28058-28060); the preset text calls 65,535 blocks "about 455 days at 10 minutes" (L22115-22116). Both are in the file.
- GUI wizard behaviour was read from code and fixtures only; nothing was run. Whether a later GUI branch (`origin/claude/*` branches exist) changes Step 1 was not checked; only `main` at `452f1db` was read.
- `design/DRAFT_refugium_rotation.md` (§5d successor sets, deferred) and `design/PLAN_mr_parallel_epochs.md` (scan parallelism) exist; not read for this recon. Successor/floor flags are reserved and must be 0 in v1 (Spec L10426-10440).
- The errata file (`SPEC_ERRATA_mr_v0_1.md`, 14,590 lines) was only grepped; E7 (flag order) and the scan/e_hi entries mention epochs, none contradicted the spec lines quoted above in what was read.
