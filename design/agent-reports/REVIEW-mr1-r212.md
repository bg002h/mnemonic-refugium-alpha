# REVIEW-mr1-r212: the fold "Build readings of PRs 48 and 49, Q1 to Q9, bare sh() and nested segwit cost" (9b02f03a, 5c8506c0, ad3a7f91, after 9c0a1417)

Counts: 0 / 0 / 4 / 7

Scope: `git diff 9c0a1417 HEAD -- design/SPEC_refugium_mr1.md` (369
insertions, 29 deletions), HEAD ad3a7f91. The latest commits were read
with particular care: 5c8506c0 (nested segwit cost) and ad3a7f91 (the
fold of r211). Checked against:

- Bitcoin Core master `src/script/descriptor.cpp`, fetched 2026-10-05
  (L2395-2810);
- the vendored rust-miniscript at `/home/claude/mr-build/vendor/miniscript`
  (rev ff4732e per `Cargo.lock`): `descriptor/sh.rs` L176-207 and
  L284-290, L382-391; `descriptor/segwitv0.rs` L70-84 and L266-272;
  `plan.rs` L235-264 and L280-300; `util.rs` L14-52; `lib.rs`
  L663-673; `descriptor/mod.rs` L478-487;
- `crates/mr-codec/src/cost.rs` on `origin/claude/project-thread-o0042a`
  (c9bca3e1).

## Facts verified

- **Vendored source matches the build branch.** The local
  `/home/claude/mr-build` HEAD (8b62361f) is an ancestor of
  `origin/claude/project-thread-o0042a` (c9bca3e1). `git diff` of
  `vendor/` and of `cost.rs` between the two is empty. `vendor/miniscript`
  is tracked (99 files), and its source is ff4732e. So the copy the
  author read is the build's.
- **Core.** Inside `sh()` (P2SH context), Core parses only these:
  - `pk` (L2398);
  - `pkh` (L2409);
  - `multi` and `sortedmulti` (L2438, with the 520-byte limit at
    L2485);
  - `wpkh` (L2528) and `wsh` (L2555).

  It refuses everything else:
  - `combo`, `sh`, `addr`, `tr`, `rawtr`, `raw` (top level only);
  - `multi_a` (tr only);
  - any miniscript: an expression that parses as miniscript gets
    "Miniscript expressions can only be used in wsh or tr." (L2742);
  - any other expression: "A function is needed within P2SH" (L2805).

  So every body the rule refuses is one Core does not parse, and "so
  Bitcoin Core cannot scan it" is true in each refused case. A
  `sh(wsh(…))` body is parsed in P2WSH context, where miniscript is
  admitted, so "Core parses miniscript in `sh(wsh(…))`" is right.
- **Cost vectors.** All four are recomputed and right.
  - `sh(multi(2,…3))`: rs = 1 + 3·34 + 1 + 1 = 105; push 2; sat
    1 + 2·73 = 147; L = 254; varint 3. Then 164 + 4·(3 − 1 + 254) =
    1,188 WU = 297 vB, and `max_weight_to_satisfy` = 4·(2 + 254) =
    1,024, so 164 + 1,024 = 1,188 exactly.
  - `sh(multi(1,…2))`: rs 71; push 1; L = 1 + 71 + 74 = 146. Then
    164 + 584 = 748 WU = 187 vB, exact.
  - `sh(wsh(pk(@0)))`: `Wsh::max_weight_to_satisfy` = 0 + 1 + 35 + 73
    = 109; `Sh` adds 35·4 = 140, giving 249. The input is 304 + (1 +
    73 + 1 + 35) = 414 = 164 + 249 + 1, which is 103.5 vB.
  - `sh(wpkh(@0))`: `Wpkh` gives 0 + 73 + 34 = 107; `Sh` adds 92,
    giving 199. The input is 256 + 108 = 364 = 164 + 199 + 1, which is
    91 vB.
- **"410 against 249".** `cost.rs` computes w = 160 +
  `satisfaction_weight` + `witness_script_wu`.
  - The parts are: `witness_size([sig])` = 73 + 1 = 74;
    `scriptsig_size` (ShWsh) = 1 + 1 + 1 + 32 = 35, which is 140 WU;
    and `explicit_script` is the witness script (`Sh::inner_script`),
    35 + 1 = 36.
  - So w = 160 + 74 + 140 + 36 = 410, and the self-check's
    |410 − (164 + 249)| = 3 > 1 refuses it.
  - The planner's comment counts "scriptSig len (1) + OP_0 (1) +
    OP_PUSHBYTES_32 (1) + hash (32)". It leaves out the 0x22 push, as
    the spec says.
  - With 36 bytes counted (144 WU), w = 414, within 1 of 413.
  - `sh(wpkh)` is refused at the build too: 160 + 108 + 92 = 360
    against 363.
  - Build impact (12) is exact and testable.
- **Bare `sh()` in the build.** `scriptsig_size` is
  `witness_size(template)` = items + varint(item count). For 2-of-3
  that is 147 + 1 = 148, so the build gives 160 + 592 = 752 WU.
  - The planner's template and `Plan::satisfy` never include the
    redeemScript (plan.rs L281-290), so "never the redeemScript" is
    right.
  - Build impact (11)'s term is 4·(2 + 105 + 3 − 1) = 436, giving
    1,188. Without the varint step it is 428, giving 1,180. For 1-of-2
    the figures are 460 + 288 = 748.
  - (11) is exact and testable. The varint(L) against varint(item
    count) explanation is right. The ×4 for non-witness bytes, apart
    from `witness_script_wu`, is right.
- **The empty-witness sentence.** It is right. `Sh::max_weight_to_satisfy`
  returns `Weight::ZERO` witness for `ShInner::Ms`, and the empty
  stack's 0x00 is in both the unsatisfied and the satisfied input.
  `plan.rs` L256-257 cites BIP 144's "Empty script witnesses are
  encoded as a zero byte".
- **r211's findings.**
  - I-1 is written on the recommended option.
  - I-2 is fixed exactly.
  - I-3 is fixed: the rule's paragraph now follows L8331. The
    row-check paragraph is rejoined at L8302-8308 ("takes the member).
    Under the rule below, …" then "`export` names the skipped members
    by slot," with no blank line), and "below" is still right.
  - M-1 to M-5 and N-1 to N-6 are folded as proposed.
  - M-6 is placed as the thread directed: a slot's own refusal (§5a
    L8357-8365, §7 `member` L16941-16944, `export` L17997-18004, Q3
    L5427-5436).
- **Lost text.** Every removed line of the diff was matched to its
  replacement. No clause was lost. The `current` text keeps the
  `--min-lead` "ends within the heir's scan" branch and both review
  cites. The typed-letter text keeps both earlier alternatives. The
  Spending-cost text keeps "The figure is the weight of a
  default-sighash spend" and "The figures are owner information, not
  frozen". The status entry has its blank `>` lines before (L5405) and
  after (L5585).
- **The status entry's line cites.** They are right at this fold.
- **Style.**
  - Every added line is 74 characters or fewer (Python, characters).
  - No gendered pronoun.
  - No added blockquote line starts with `-`, `*`, `+` or `n.`.
  - Backticks and double quotes balance in every touched paragraph.
    The touched paragraphs that do not balance parentheses already did
    not before (per-hunk net 0).
  - There is no new bare 0/1 miniscript.
  - Every new *default* gives a reason.
  - No new §7 command placeholder was added.

## Minor

**M-1. A slot-level cause gets a row-level ending, and "as any card with
a slot's own refusal" is not true.** L8376-8382.

- The three slot refusals report three ways:
  - a written-form failure gets the "note: … internal error" line
    (L8462-8470);
  - a no-path row gets "recovery derives every other member and names
    this one" (L8328-8329);
  - the row check gets its own ending.

  So "read as any card with a slot's own refusal" names no single
  behaviour.
- The row-check ending is the right kind of ending for this cause. Such
  a member may hold funds that another tool made, so it belongs with
  the row check in export's "keep this card" (L17995) and in the
  "never finds nothing" rule (L18148). The no-path ending would be
  wrong: a no-path member holds nothing.
- The row-check ending's words still do not fit, for two reasons:
  - "skips this row's members that fail it" reads as partial, though
    every member of the slot fails;
  - for a card from elsewhere whose *template* is bare-`sh()`
    miniscript, slot 0 is not a row. Then "this row's", the "a row the
    row check refuses" wording at L18148 and the L18218 note do not
    literally cover it.

*Fix:* "A card from elsewhere that breaks it is read as a card with a
row the row check refuses, ranked as a slot's own refusal: every
recovery verb names the slot in §4's warning, its cause "…", ending
"owner policy, which `create` refuses; recovery skips every member of
this slot and derives the rest" (*default*: the failure is the slot's;
its members may hold funds, so the card is kept as for a row-check
skip); slot 0 counts as a row for §4's warning, `export`'s "skipped:"
line and the "finds nothing" rule".

**M-2. Q3 and `export` give the cause as "a bare `sh()` body Core does
not parse", which takes in a size cause, and they call it "as built".**
L5427-5428, L17997-18001.

- Core does not parse a 16-key `sh(multi(…))` either (L2485-2490). That
  is a row-check size cause, which §7 `member` ranks *after* the
  invalid-member refusal (L16941-16946).
- So `export` would count it as skipped past E_s, while `member` refuses
  it as invalid.
- The bare-`sh()` cause is not yet built, so "*default*, as built"
  covers only the other two causes.

*Fix:* in both places, "a bare `sh()` body other than a plain `pk`,
`pkh`, `multi` or `sortedmulti`", as at L16942-16943, and "(*default*,
as built for the other two, …)".

**M-3. §7 *Spending cost* still says the function is "witness only".**
L15634-15636.

- The text reads: "at that rev the function is the weight a
  satisfaction adds to an unsatisfied input, witness only, so the 41
  non-witness bytes (164 WU) are not in it".
- The new text above it says otherwise. For a bare `sh()` the function
  is all scriptSig bytes (×4). For a nested form it adds 35 or 23
  scriptSig bytes ×4 (sh.rs L176-207).

*Fix:* "…witness only for `wsh()`, `wpkh()` and `tr()`, and with the
scriptSig's bytes for an `sh()` form (above), never the 41 non-witness
bytes (164 WU)".

**M-4. The Q1 boundary is pinned on one side only, and the test it
cites is not on the build branch.** L5527-5535.

- The rows pin E_s = e_hi (refused) and E_s < e_hi (refused). Nothing
  pins the clamp at E_s = e_hi + 1, the first epoch on the other side
  of the changed comparison. PR 49's `--lead 9999y` test uses a slot
  valid far past e_hi.
- "Both sides of E_s ≤ e_hi" means the two cases of ≤.
- `pr49_current_slot_ending_before_ehi_refuses` does not exist at
  `origin/claude/project-thread-o0042a` c9bca3e1, where PR 49 is not
  yet built. This is not wrong, but it cannot be checked.

*Fix:* "the build adds rows for E_s < e_hi (refused) and E_s = e_hi + 1
(answered at e_hi with the cap line), so both sides of the boundary are
pinned", and note that the cited row is in the build's pending PR 49
work.

## Nit

**N-1.** L5423-5425: "'at or past e_hi' read 'valid past e_hi'" gives
PR 49 Build impact (7) (L4950) the phrase "the slot's last valid epoch
is valid past e_hi". *Fix:* "'is at or past e_hi' reads 'is past e_hi
(E_s > e_hi)'".

**N-2.** L8362-8365: the M-6 *default*'s reason includes "its remedy,
`wsh()`, also lifts the 520-byte limit to 3,600". That does not bear on
the ranking. *Fix:* drop it, keeping "it holds from epoch 0 and the
slot's cause outranks member invalidity".

**N-3.** L15580-15586 and L15664-15668: the admitted `sh(pk)` and
`sh(pkh)` have no vector. The parenthetical on the satisfaction pushes
leaves out `pkh`'s key push (34 bytes).

- `sh(pk(@0))`: L = 73 + 1 + 35 = 109, so 600 WU, 150 vB.
- `sh(pkh(@0))`: L = 107 + 1 + 25 = 133, so 696 WU, 174 vB.
- The build's figures are 456 and 592, refused until (11) is in.

*Fix:* add "; for `pkh`, its key, 34 bytes with its push" and the two
vectors to (11)'s tests.

**N-4.** L5544-5549: Build impact (10) is garbled. It reads "and
`create` and `upgrade` the refusals §5a gives , as a slot's own refusal
in `member`'s and `address`' check order and `export`'s". There is a
stray space before the comma, and "as a slot's own refusal" attaches to
the `create` refusals. *Fix:* "…; `create` and `upgrade` give §5a's
refusals; `member`'s, `address`' and `export`'s check orders rank it as
a slot's own refusal; and §5b's `classic` text on a bare `sh()` …".

**N-5.** L8250-8259: the bare-`sh()` cause comes first, and every
operation on a bare `sh()` that adds a lock now meets it. So the
"its P2SH script would be over 520 bytes" mark in `mr units` and
`decode` can no longer show. *Fix:* "(the bare-`sh()` mark, first among
the causes, pre-empts the 520-byte one)".

**N-6.** L14660-14665: the `--open-slot` parenthetical ("a lock that
`open` set … counts as a row the run would refuse") sits under all
three flags, and it counts a lock as a row. *Fix:* move it after "and,
for `--open-slot`", reading "its row counts as one the run would
refuse".

**N-7.** L7995-8000: `sh(pkh(…))`, now admitted, is in neither unit
list. The whole-script list names a bare `multi`, `sortedmulti` or
`pk`; the script-less list names "top-level `pkh`". So its unit, and so
its `mr units` marks, are not stated. *Fix:* add `pkh` to the
whole-script list for a bare `sh()` body, or `sh(pkh)` to the
script-less list.
