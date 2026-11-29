# REVIEW-mr1-r170 — fold of r169 (skip and name row-check failures)

C / I / M / N = 0 / 2 / 8 / 4

Scope: `git diff origin/master -- design/SPEC_refugium_mr1.md` on
`claude/project-thread-4lxmv5` @ 1559783c5. That covers:
- the status entry, L4163-4243;
- the M11 and PR 41 marks, L2332, L2372, L3917;
- §2, L4742-4757;
- §5a, L6804-6846, L6900-6945;
- §6, L11188;
- §7 `--keys`, L11414-11426, L11464, L11489-11493;
- §7 `decode`, L13731;
- §7 `member`, L14031-14045;
- §7 `address`, L14100;
- §7 `export`, L14563-14568 and L15002-15009.

Build claims were checked against `origin/claude/project-thread-o0042a`.
The local tracking ref was stale at 4b3ab6819. The remote tip by
`git ls-remote` is fd427786c. Every commit after faf495957 touches only
`scripts/signet-rehearsal/` and `design/agent-reports/`, so the crates are
identical at both. rust-miniscript and md-codec facts were checked against
the build's `vendor/` tree:
- miniscript at ff4732e: `miniscript/mod.rs`, `analyzable.rs`,
  `context.rs`, `descriptor/segwitv0.rs`;
- md-codec 0.48.4: `to_miniscript.rs`.

## Status of r168 and r169 findings

- r168 C-1: fixed by withdrawing the scan. Members are kept out of every
  Core call.
- r168 I-1 to I-3: fixed.
- r168 M-1 to M-7: fixed. M-6 has a residue in wording (N-1).
- r168 N-1, N-2: fixed.
- r169 I-1 (no spend route): addressed. The descriptor is printed for a
  hand recovery, and the `--try-seatings` stem no longer arises.
- r169 I-2 (heir-file window, rescan completeness): moot, since there
  are no address calls.
- r169 I-3 (address-object batching): moot. The output volume concern
  moves to the descriptor lines (I-2 below).
- r169 M-1: fixed. The misplaced `sortedmulti` is now "md-codec refuses
  to write", and its D-rule reach is stated.
- r169 M-2, M-3: fixed. A residue remains in the size case (M-4).
- r169 M-4: fixed. The rationale is now `scantxoutset` only.
- r169 M-5: fixed. The parse-error clause is gone.
- r169 M-6: partly fixed. Two refusals are still missing from the "aside"
  list (M-6).
- r169 M-7: fixed. Build impact covers the classification and `--next`.
  `--next` has a new contradiction (M-1).
- r169 N-1 to N-3: fixed.
- **No `addr()`-design remnants.** The only `addr(` left is the status
  entry's own history ("r168's `addr()` scan, folded first, … is
  withdrawn"). A grep for "address call", "by address", "hand-built",
  "funds need", "unranged", "recovery still derives" and "so its funds
  are found" finds nothing else.

## Important

**I-1. The skipped-member line does not say which card, which seating,
or what happens when a seat is missing. Ports will diverge, and one case
has no true text.**

The line is "member (<e>, <s>) is skipped: … <descriptor>", where
<descriptor> is the member's descriptor "as `export` prints the others".
A descriptor depends on the keys filled in.

- **Seatings.** Under `--try-seatings`, or with candidate seatings, each
  seating gives a different descriptor for the same (e, s). The spec
  does not say whether the line is printed once per seating, or how
  seatings are told apart. Every other descriptor `export` prints is
  tagged "[card <d8>, seating <k>]" (`export.rs` L2240-2244).
- **Cards.** A run with several cards (`--card`) gets identical-looking
  "member (0, 1)" lines from different cards, with no card named.
- **Missing seat.** A seating that leaves a seat missing "emits no
  descriptor" (§7 `export`; `export.rs` L2212-2219). Neither ending fits
  it:
  - "its descriptor …: <descriptor>" cannot be written;
  - "no descriptor can be written for it (<cause>)" lists only ill-typed,
    over-size and misplaced-`sortedmulti` causes.
- **`--next` refusal.** The new refusal says "never the missing-seat
  refusal, as no seat is missing". It does not say which refusal wins
  when a seat is also missing.
- **The K! bound.** The bound "counts only the seatings of members that
  are emitted". A run whose `--next` targets name only skipped members
  emits none, so the seating count behind those per-seating lines is
  unbounded.

Fix:
- tag the line as the descriptors are tagged, "[card <d8>, seating
  <k>]";
- say it is printed per seating;
- give the missing-seat case a text, such as "no descriptor can be
  written for it under seating <k> (seat <i> missing)";
- say whether the K! bound counts these members.

Build impact (2) needs the same.

**I-2. Under `--exhaustive`, the per-member descriptor lines on stderr
are unbounded. Recommendation: bound them to one line per (card, slot),
and print descriptors only for `--next` member targets.**

The count is large because of how the row check behaves:
- Every well-typed cause the spec lists is the same at every epoch:
  - timelock mixing and malleability are fixed by types;
  - in rust-miniscript, the ops count (`check_local_consensus_validity`)
    and the stack items do not depend on lock values (`context.rs`
    L520-563, L638-655);
  - only the script size grows, and that is a no-descriptor case.
- So a slot that fails for such a cause skips **every** member of the
  slot in the run, and each one gets its own line.

Line counts per failing slot:

| Run | Members skipped | Descriptors printed |
|---|---|---|
| Default scan, worked example | 23 | 46 (one split-chain pair each) |
| `--exhaustive`, example set (18,990 epochs) | 18,990 | 37,980 per seating, up to ×24 under K! = 4 |

The `--exhaustive` case is about 900k descriptors on stderr for one
slot. At several hundred bytes each, that is hundreds of MB. It buries:
- §4's warning;
- the written-form notes;
- every other stderr line.

This volume is proportionate to what `export` would have printed for
those members on stdout. But stdout is the scan output, while stderr is
where the user reads warnings.

Recommendation:
- **Print one line per (card, slot)**, on stderr and on stdout, naming:
  - the epoch runs, as the build's invalid-member line already does:
    "skipped: slot S at epochs 21 … 22, 25 (invalid members)"
    (`export.rs` L1556-1564, `runs_text`);
  - the cause;
  - the route to the descriptors: "for a member's descriptor, run `mr
    export SAME_ARGUMENTS --next 0:<e>/<s>`".
- **Print per-member descriptors only for `--next` member targets.**
  That keeps them bounded by the user's choice and by K!. It composes
  with the new `--next` text, "their descriptors, where one can be
  written, are in the warnings above".
- **Acceptable fallback:** keep per-member lines in the default scan and
  in `--epochs` runs, which are bounded by e_hi, and use the compact
  line under `--exhaustive`. The cost is two rules where one would do.

Either way, state the rule so that ports print the same lines. Build
impact (2) needs it too.

## Minor

**M-1. The status entry and §7 disagree on whether a `--next` target
naming only skipped members is refused, and mixed targets fall through
to a false text.**

- **Status entry and Build impact (2):** "a `--next` member target
  naming only such members is refused naming them".
- **§7 `export` (L15002):** "So is a card whose `--next` member targets
  name only members the row check refuses …". "So is" attaches it to
  the preceding class, which is *named*, "in a run that has other
  descriptors … not refused", and refused only in an empty run. The two
  differ in a multi-card or accounts run.
- **Mixed targets match neither text:**
  - one row-check-failing member plus one invalid member;
  - targets naming only written-form failures, which are skipped "with
    no descriptor" and are not "owner policy".

  Both still reach "no member of it derives from the keys and seeds
  given (each missing seat is named above)", which r169 M-7 showed is
  false here.
- **Wording:** "in the warnings above" assumes stderr lines print before
  this stdout line. Say "on stderr".

**M-2. §4's warning ending is now false for `export`, and Build impact
keeps it.**

The row check's ending, "recovery derives every other member and names
this one", is kept "as built", and Build impact (2) says "the row
check's and the no-path row's unchanged". That ending is false in three
ways:
- The warning names one (slot, epoch), the first failure at 0 or E_s.
  But `export` now skips every member of the run in that slot that
  fails, which is every one for an epoch-independent cause (I-2). It
  does not derive "every other member".
- `member --for-spend` prints the same warning, then refuses the member
  it is asked for.
- The build's own test pins the false sentence: `m11_cross.rs`
  L158-163, "Every other member is still derived".

Suggested ending: "owner policy, which `create` refuses; recovery skips
this row's members that fail it, names each, and derives the rest". Add
it to Build impact (2), together with the `m11_cross.rs` and
`m9_guard.rs` L113-117 suffix pins.

**M-3. The normative text keeps skipped members out of Core calls only.
The non-Core outputs are covered only in Build impact, and the heir file
gets no word.**

- **Three texts say "Core call".**
  - §5a and the status entry say "no Core call, neither a scan nor an
    import".
  - §7 `export` says "which no Core call takes".
- **Non-Core outputs are in Build impact only.** Only Build impact (2)
  adds "address-index list, heir file". The address-index output is
  Electrum/Esplora, not Core: "checking the first 20 addresses of each
  descriptor". Read literally, the normative text leaves those
  addresses in. Say "no call or output" in §5a and in §7's `--history`
  bullets.
- **The heir file is silent about skipped members.** All skip lines and
  §4's warning are on stderr. The heir file is stdout's content, headed
  by "the … epoch range it covers". So it omits a slot with no word, and
  its "this file holds every descriptor" line is no longer exact.
- **Fix:** print the compact slot line from I-2 on stdout too, as the
  build's "skipped:" lines already are (`export.rs` L1529-1566), so that
  it reaches the heir file. The "finds nothing" causes could name it.

**M-4. "Core does not take it" and "a P2WSH script over 3,600 bytes"
are wrong in the lowered-size corner.**

- **What the row check judges.** It judges the **checked** form at the
  member's epoch (`guard.rs` L439-454).
- **When lowering is decided.** It is decided once per slot at minimum
  values (`checked_passes`, `eval.rs` L1527-1536). So a slot whose
  checked form exceeds 3,600 bytes only at later epochs is still
  lowered. The written form "is never larger", and it may fit.
- **Effect.** Such a member then has a well-typed, sane written script
  that md-codec writes and Core takes. Yet:
  - the row check refuses it;
  - `export` skips it;
  - the line says "Core does not take it".

  If "a P2WSH script over 3,600 bytes" means the checked form, the line
  is false. If it means the written form, the line gives no
  descriptor-less reason at all.
- **Fix.** Say which form the classification judges: the script the
  member has, its written form when lowered. Then either:
  - scan a member whose written script passes, a corner only a card of
    another release reaches;
  - or keep the skip, and print "Core may take its written form" for
    it.

**M-5. `<cause>` in the no-descriptor line is not defined.**

The line is "no descriptor can be written for it (<cause>)", and the
spec does not say whether <cause> is:
- the row check's cause as §4 prints it;
- md-codec's error;
- or a fixed phrase per class.

As built, the row check reports the size case as "not well-typed: …"
followed by miniscript's "MaxWitnessScriptSizeExceeded" text, because
`member_analysis` maps every `Descriptor::from_str` failure to
`type_error` (`eval.rs` L1568-1595; `context.rs` L535-545). Define
<cause>, with a fixed phrase for the size case, such as "its P2WSH
script is over 3,600 bytes, which is not standard".

**M-6. The §7 `member` check order still leaves out two refusals the
build puts first.**

The order is stated "as built, the card's, network and key refusals
aside". Two more refusals come before the member checks:
- **The tip check.** `member` without `--for-spend` and `address` both
  run `TipArgs::check` with `refuse = true`, which can exit 1, before
  `ev.member`. See `member.rs` L127-131, `address.rs` L91, `handout.rs`
  L41-63.
- **The form check.** `member --for-spend --as md1` is refused before
  the card is read (`member.rs` L85-89).

Say "the card's, network, key, tip and output-form refusals aside", or
list them. The status entry's (3) needs the same change.

**M-7. "its split-chain descriptor" is singular, but a split-chain
descriptor is a pair.**

Each member renders as a receive descriptor and a change descriptor
(`render_member` builds `alt` 0 and 1, `render.rs` L181-188). §7
`member` speaks of "either chain of a split-chain pair". Say whether
the line carries both, in which order and with what separator, or
whether it puts one per line.

**M-8. (4) misses one `--sibling-keys`-reachable key text, and Build
impact's change to a shared constant reaches it.**

- **The depth-check refusal is not listed.** A stripped record whose
  xpub sits at a hardened step is refused with `STRIPPED_RECORD_HINT`
  (`plates.rs` L676-687). That hint carries the `--keys "…"` example
  and the shell advice. It is a key text a `--sibling-keys` value or a
  `--keys-file` line can trigger. The status entry's list in (4) leaves
  it out:
  - the no-hardened-step warning's example;
  - the merged-records hint's example;
  - the seed-material refusal;
  - the missing-strings refusal.
- **Build impact edits the shared constant.** Build impact (4) changes
  "the no-hardened-step warning's file-line tail (`plates.rs`
  `STRIPPED_RECORD_HINT`)". That constant is shared with this refusal,
  so the change would alter it as well, though the spec defines the
  file-line tail for the warning only.
- **Spec and build already disagree on this refusal.** §2 (L4760) says
  it ends "with §7's merged-records hint". The build appends the
  stripped hint, and `read_key` suppresses the merged hint after it
  (`plates.rs` L143).
- **Fix.** Name this refusal in (4) and §2, decide its file-line form,
  and list `plates.rs` L683 in Build impact.

## Nit

**N-1. "a recovery verb skips" in two places, though `member
--for-spend` is a recovery verb (§4 L5866) that refuses.**
- §6 L11188 reads "a recovery verb skips a member failing it, and
  `member` and `address` refuse it".
- §5a L6902 reads "a recovery verb skips that member … derives the
  others and names it".

Say "`export` (its `--try-seatings` included) skips".

**N-2. The cause lists are slightly off.**
- "(every member of the slot, the script limits aside, which grow with
  the epoch)": only the script **size** grows with the epoch. The ops
  and stack counts do not depend on lock values (I-2), so say "the
  script size aside".
- "(a well-typed member: timelock mixing, malleability, the ops and
  stack limits)" reads as a closed list. rust-miniscript's
  `sanity_check` also refuses a sigless branch and repeated keys
  (`analyzable.rs` L225-239). Say "a well-typed member that fails its
  sanity checks (timelock mixing, malleability, the ops or stack
  limits, …)".

**N-3. Build impact (2) asks for "the row check per member of the run
at its epoch", which can be done once per slot.**

Under `--exhaustive` this is about 607k rust-miniscript parses at
S = 32. §5a already gives the shortcut:
- "Lock values do not change types, and script size grows monotonically
  with the epoch, so these epochs stand for all".
- So a slot with no finding at 0 and E_s has no failing member.
- An epoch-independent cause fails every member.
- The size case has one threshold epoch.

Permit the per-slot shortcut, as the PR 41 entry's (2) did for types
and sanity.

**N-4. Build impact (2) leaves two doc comments that quote the deleted
§5a sentence.** Both are at "spec §5a L2601: … derives every other
member, and names the one it skipped":
- `eval.rs` L455-461 (`from_walk`);
- `mr-codec/tests/m5_fold.rs` L48-50.

The r168 fold listed them, and the r169 fold's rewrite dropped them.

## Checked, no finding

- **Line lengths.** Every added line is ≤ 74 characters, counted in
  characters.
- **Pronouns.** No gendered pronouns.
- **Balance.** Quotes, backticks and parentheses balance in every new
  quoted text: the two skip lines, the `--next` refusal, §4's two
  endings, the `--keys-file` tail, and the `<flag>` and `<position>`
  rules.
- **Statements that hold:**
  - "Core does not take it" holds for every sanity failure outside the
    M-4 corner (r169's Core source check).
  - "for a recovery by hand with other tools (not for Core or a signer)"
    is accurate.
- **md-codec writes these members as claimed.** `from_ast` type-checks
  and runs `check_global_validity` only, not `sanity_check`
  (`mod.rs` L322-338).
  - A malleable, mixing or ops-limit member therefore renders.
  - A `wsh()` script over 3,600 bytes is refused by Segwitv0
    `check_global_policy_validity` (`context.rs` L535-545), as stated.
  - `Wsh::new` adds only top-level type checks (`segwitv0.rs` L41-45).
  - The misplaced `sortedmulti` refusal is md-codec's own
    (`to_miniscript.rs` L841-857).
- **Checked form, unlowered, when it fails sanity.** This matches the
  build. `apply_row` writes the lowered form only when `checked_passes`
  holds (`eval.rs` L918-925), and `render_member` renders
  `shape.written()`.
- **Consistency with the once-per-slot checks.** The per-member skip at
  each member's epoch agrees with them. By §5a's monotonicity, a slot
  with no finding at 0 or E_s has no failing member, so §4's slot
  warning always accompanies a skip. Members past E_s are invalid and
  skipped as such.
- **Consistency with probe, auto-extend and `--history`.**
  - The probe calls are "the same descriptors", so the skip carries
    over.
  - The window rule extends only emitted descriptors.
  - The Core rescan's imports are covered by "no Core call".
  - The address-index list is covered in Build impact only (M-3).
  - The heir file's window rule is unaffected now that there are no
    `addr()` objects.
- **§7 `member` check order against the build.**
  `member --compromised` without `--for-spend` (`member.rs` L106-108),
  then in `Evaluator::member` (`eval.rs` L721-751):
  - slot out of range;
  - no-axis epoch;
  - epoch gone;
  - slot refusal, which maps a written-form failure to the per-member
    line for the epoch asked;
  - invalid member.

  Then `address --compromised` (`address.rs` L101-125), then
  `guard::row_check` (`member.rs` L142, `address.rs` L127). This matches
  the spec, apart from M-6. The claim that "an existing epoch past E_s
  on a slot whose written form fails prints the per-member line" holds.
- **The superseded marks** on the M11 entry (L2332, L2372) and the PR 41
  entry (L3917) read correctly.
- **Build impact (4).** The `plates.rs` L456 and L546 texts are still
  `--keys`-literal, as Build impact says.
