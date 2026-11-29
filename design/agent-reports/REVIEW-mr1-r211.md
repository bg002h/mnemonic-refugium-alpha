# REVIEW-mr1-r211: the fold "Build readings of PRs 48 and 49, Q1 to Q9, and bare sh()" (9b02f03a, after 9c0a1417)

Counts: 0 / 3 / 6 / 6

Scope: `git diff 9c0a1417 9b02f03a -- design/SPEC_refugium_mr1.md` (225
insertions, 24 deletions): the status entry (L5406-5510), §4's P list
(L7356-7359), §5a (L8111-8113, L8148-8149, L8177-8181, L8223-8264),
§6 *Far locks* (L12878-12881), §6 *Signer paths* (L13309-13312), §7
`create` (L14547-14557), §7 *Spending cost* (L15472-15487,
L15535-15538), §7 `current` (L16984-17004), §7 `export`
(L17859-17866). Checked against Bitcoin Core master
`src/script/descriptor.cpp` (fetched 2026-10-05), the vendored
rust-miniscript in `/home/claude/mr-build/vendor/miniscript`
(`descriptor/sh.rs`, `plan.rs`, `util.rs`, `lib.rs`,
`miniscript/types/extra_props.rs`, `miniscript/context.rs`,
`miniscript/satisfy/sat_dissat.rs`), md-codec `to_miniscript.rs`, and
`cost.rs` on `origin/claude/project-thread-o0042a`.

## Facts verified

- Core: `ParseScript` reaches "Miniscript expressions can only be used
  in wsh or tr." (L2742) for any miniscript in P2SH context; in P2SH it
  parses `pk` (L2398), `pkh` (L2409), `multi`/`sortedmulti` (L2438),
  `wpkh` (L2528) and `wsh` (L2555). The spec's list is right.
- Core's P2SH multi limit: `script_size + 3 > MAX_SCRIPT_ELEMENT_SIZE`
  (L2485-2490, comment "limits the maximum number of compressed pubkeys
  to 15"). 16 keys: 16·34 + 3 = 547; 15 keys: 513. Right.
- rust-miniscript `Sh::max_weight_to_satisfy` (sh.rs L176-207) for
  `ShInner::Ms`: scriptsig = push_opcode_size(ss) + ss +
  max_satisfaction_size; weight = 4·(varint(L) − varint(0) + L), no
  witness. `push_opcode_size` is 1 below 76, 2 below 256, 3 below
  65,536 (lib.rs L663). Legacy `max_satisfaction_size` is
  `max_script_sig_size`, for `multi` 1 + 73k (extra_props.rs L296): the
  dummy and each signature's push and sighash byte are counted.
- Vector `sh(multi(2,…3))`: rs = 2 + 3·34 + 1 = 105 (pk_cost); push 2
  (105 ≥ 76); sat 1 + 146 = 147; L = 254; varint(L) = 3; weight =
  164 + 4·(2 + 254) = 1,188 WU = 297 vB. Right. 164 = 41·4, and "164 +
  `max_weight_to_satisfy()`" (no "+ 1") is consistent with the §7
  convention, since the non-witness scriptSig length is already in the
  41 bytes and the function's varint difference.
- Q1: every live e_hi site (§7 `current` L16984-17004, §6 L13031) now
  reads E_s > e_hi / E_s ≤ e_hi; e_hi is capped at the largest E_s
  (L13484-13487, L18033-18035). Only the PR 49 status entry keeps the
  old wording (M-3).
- Q3 agrees with §7 `member`'s check order (L16799-16814: the slot's
  own refusal before the invalid-member refusal) and §5a.
- Rule scope: "A bare `sh()` is one whose body is neither `wsh()` nor
  `wpkh()`" (L8232-8233); every new text says "bare" except L8223 (M-1).
  No text refuses `sh(wsh(…))` or `sh(wpkh(…))`.
- "No wire change": true. The rule is P (policy), the rest is texts and
  a cost figure.
- Style: every added line is 74 characters or fewer (checked with
  Python); no gendered pronoun; backticks and double quotes balance in
  each new paragraph; no blockquote line starts with a list marker; no
  bare 0/1 miniscript in new text.

## Important

**I-1. The rule refuses `sh(pk(…))` and `sh(pkh(…))`, which Bitcoin
Core scans, and gives "Bitcoin Core cannot scan it" as the reason.**
L7356-7359, L8233-8243, L8247-8249, L8260-8261, L8178-8179,
L5448-5460. md-codec's `sh_inner_to_descriptor` (`to_miniscript.rs`
L600-639) sends any other `sh()` body through `node_to_miniscript::<Legacy>`,
so an md1 card can carry `sh(pk(@0))` or `sh(pkh(@0))`, and §5a
(L7920-7921) gives a bare `pk` a whole-script root unit, so such a
template was valid before this fold. Its lock-free form renders as
`sh(pk(K))` / `sh(pkh(K))`, which Core parses (L2398, L2409); the
spec's own parenthetical (L8239-8241) says so. The rule nonetheless
refuses it, at `create` and at `upgrade` ("`upgrade` makes no card of
it"), with a cause that is false. The md1 upgrade path makes this
concrete: an md1 `sh(pkh(@0))` card is refused by `upgrade` saying Core
cannot scan it, though Core can. *Fix:* either (a), recommended, word
the rule as "a bare `sh()` body is not miniscript beyond what Core
parses there": admit a lock-free `sh(pk(…))` and `sh(pkh(…))` beside
`multi` and `sortedmulti`, and refuse any lock (so the texts and the
P bullet name "a plain `pk`, `pkh`, `multi` or `sortedmulti`"); or (b)
keep the owner's narrower scope but give `pk`/`pkh` their own true
reason (for example "`mr` takes only multisig in a bare `sh()`") and
drop "so Bitcoin Core cannot scan it" for them. Either way the owner
ruling's scope should be confirmed against this case, since the card
put to the owner was about miniscript, which `sh(pk)` and `sh(pkh)`
without a lock are not, in Core's terms.

**I-2. Build impact (11) as written gives 1,180 WU, not 1,188, and the
self-check then refuses the member.** L5501-5504. For a bare `sh()`
the planner's `scriptsig_size` is `witness_size(template)` (plan.rs
L239-242), the template's items plus `varint_len(item count)` (util.rs
L50-52), so for 2-of-3 it is 147 + 1 = 148; `cost.rs`'s weight is
`(INPUT_BASE_WU − 4) + satisfaction_weight + witness_script_wu` = 160
+ 592 + x. Adding "the redeemScript's push and |rs|" makes x =
4·(2 + 105) = 428 and the total 1,180: the planner's 1-byte item-count
varint stands in for the scriptSig length, which is 3 bytes at L ≥ 253.
`max_weight_to_satisfy` gives 1,024, so 164 + 1,024 = 1,188 and the
no-`thresh` self-check (exact within 1 WU) fails by 8 WU. Note also
that `witness_script_wu` returns witness bytes (1 WU each) for
`wsh()`; for `sh()` the added bytes are non-witness and must be ×4.
*Fix:* Build impact (11) reads: "`cost.rs` adds, for
`DescriptorType::Sh`, 4 · (push_opcode_size(|rs|) + |rs| + varint(L)
− varint(item count)) WU, L the full scriptSig length, the
non-witness bytes the planner leaves out", keeping the 1,188 WU test,
which exercises the varint step since L = 254. A second vector below
the step (e.g. `sh(multi(1,…2))`: rs 71, push 1, L 146, 164 + 4·146 =
748 WU = 187 vB) would pin the small case.

**I-3. The new rule paragraph splits the row-check paragraph, so the
duplicate-row rule and §4's warning endings now sit under "A bare
`sh()` holds only …".** L8230-8288. In 9c0a1417 the threshold-search
text ran on without a break into "`export` names the skipped members
by slot, …" (old L8106-8107). The fold inserted the heading paragraph
between them, so L8265-8288 (`export`'s skipped-member descriptor, the
checked-form/written-form descriptor rule, "`create` also refuses (P) a
row that produces the same written script …", and §4's warning
endings) now read as part of the bare-`sh()` rule. It also puts two
near-copies of the `--next` descriptor sentence next to each other
(L8262-8264 and L8265-8268). *Fix:* move L8230-8264 (the new
paragraph) to after L8288, before *Cheapest form of an added lock*,
and rejoin "takes the member). Under the rule below, …" with
"`export` names the skipped members by slot, …" as one paragraph
("below" stays right).

## Minor

**M-1. The threshold-search text still says an `sh()` threshold "can
come after epoch 0", and one sentence drops "bare".** L8212-8228. The
sentence at L8212-8216 states the after-epoch-0 case in the present
tense and requires the search "a rule, not a choice", then L8223-8226
says the case can no longer arise. Under the rule every bare `sh()`
member that holds a lock fails from epoch 0 on the md1 tree, and the
bare-`sh()` cause is named first, so the search never meets a bare
`sh()` threshold; it is defensive only. L8223 says "an `sh()` body that
holds a lock", which read alone takes in `sh(wsh(…))`. Not harmful to
an implementer, but misleading. *Fix:* L8215 "so its threshold could
come after epoch 0 before the rule below; an implementation still
searches …", and L8223 "a bare `sh()` body that holds a lock".

**M-2. The empty-witness sentence does not follow.** L15484-15487 and
L5468-5470. "such an input adds 1 WU for its empty witness, which the
figure leaves out and the self-check's 1-WU stack-count tolerance
(below) covers": the self-check compares `mr`'s figure with
`max_weight_to_satisfy`, and neither counts that byte, so the
tolerance covers nothing here; and §7 calls it a "convention", not a
"tolerance". *Fix:* "…adds 1 WU for its empty witness, which the
figure leaves out, as `max_weight_to_satisfy` does (BIP 144: a
transaction with a segwit input encodes an empty witness as one zero
byte)". The same change in the status entry.

**M-3. The erratum to the PR 49 entry covers only its Build impact.**
L5421-5422 against L4915-4918 and L4952-4953. The PR 49 entry's
decision text still reads "on a slot still valid at e_hi" and "on a
slot that ends before e_hi"; only "at or past e_hi" (L4950) is
corrected. *Fix:* the erratum reads "Erratum to the PR 49 entry, its
J5 N3 text and Build impact (7), above: 'still valid at e_hi' and 'at
or past e_hi' read 'valid past e_hi' (E_s > e_hi), and 'ends before
e_hi' reads 'ends at or before e_hi' (E_s ≤ e_hi)".

**M-4. `classic`'s lockless refusal points a bare `sh(multi)` owner to
add-wait or add-deadline rows, which the new rule refuses.**
L8689-8692. A bare `sh(multi(…))` has L = 0, so `classic` is refused,
and its text sends the owner to "explicit add-wait or add-deadline
rows (§5a)", the next refusal. *Fix:* add to §5b "(on a bare `sh()`,
`none` only, §5a *A bare `sh()` holds only …*)" and have the refusal
on a bare `sh()` template name `none` and `wsh()` only; one test.

**M-5. Build impact (10) misses two of the new texts.** L5492-5501.
Untested: `upgrade`'s template refusal (": `upgrade` makes no card of
it; move its funds to a set whose template is in `wsh()`", L8253-8255)
and the `mr units` / `decode` mark "its bare `sh()` body would not be
a plain …" (L8177-8181). *Fix:* add tests "an md1 card of `sh()`
miniscript refused by `upgrade` with its text" and "`mr units` and
`decode` on `sh(multi(…))` mark add-wait and add-deadline with the
bare-`sh()` cause".

**M-6. Where the bare-`sh()` cause sits in the epoch orders is not
said, and Q3 narrows its no-path case to `wsh()`.** L8243-8246,
L17859-17866, L16804-16809. The rule says its failure "is the same at
every epoch of a slot", which is the property Q3 and `member`'s order
use to rank a slot's own refusal above member invalidity, but the rule
is a row-check cause, ranked after the invalid-member refusal. So past
E_s a bare-`sh()` slot's member is invalid, not skipped, in `export`
and in `member`. That is probably intended, but a reader can take it
either way. Separately, Q3 says "a `wsh()` row with no spending path",
where `member`'s order (L16807) and §7 `export` (L17849) say "a row
with no spending path" (a key-path-only `tr()` with an unspendable key
is one too, L8150-8151). *Fix:* after L8246 add "It is a row-check
cause, not a slot's own refusal (§7 `member`'s check order): past E_s
a member is refused as invalid first". Either drop "`wsh()`" at
L17859 and L5424, or say why the `tr()` case differs.

## Nit

**N-1.** L8239 and L5455: Core's string ends with a full stop ("…wsh
or tr."). The quote is fine as a fragment; quote it whole or mark the
cut.

**N-2.** L16989-16990: "e_hi is capped at the set's last valid epoch,
so there the slot's end, not the scan, limits the lead". The cap is
not why: for any E_s ≤ e_hi no epoch of the slot lies past e_hi. *Fix:*
"no epoch of the slot lies past e_hi (which is capped at the set's
last valid epoch), so the slot's end, not the scan, limits the lead".

**N-3.** L14543-14547: the second typed-letter text's condition is
still only "when no given seed checks it", which now overlaps the new
third. *Fix:* "when no given seed checks it and the card carries
fingerprints".

**N-4.** L14554-14557: "a lock that `open` set and the deadline
guardrail would refuse without the `--open-slot` exclusion counts":
it is not said what it counts as. *Fix:* "counts as a row the run
would refuse".

**N-5.** L5503-5504: "the build's observed 600 WU against 2,536 WU"
names no member, so the figures cannot be checked. *Fix:* name the
member they were measured on.

**N-6.** L12879-12881: the Q8 *default*'s reason ("one
`far_lock_verdict` order, the reason first, for refused and accepted
runs") says what is done, not why. *Fix:* add "so an accepted run reads
as the refusal it overrode".
