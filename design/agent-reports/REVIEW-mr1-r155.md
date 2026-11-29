# REVIEW-mr1-r155 — the four PR 40 build questions (§5a fold + status entry)

Scope: uncommitted `git diff` of `design/SPEC_refugium_mr1.md`: the status
entry "Four PR 40 build questions, §5a" (L3901–3920) and the new sentences in
§5a *Cheapest form of an added lock* after "r148 M-4, r149 N-2)." (L6529–6547).
Read-only review.

## C / I / M / N

**0 / 1 / 7 / 2**

## Verification of the core claim (types and sanity are lock-value-free)

Holds, for the reasons below (not the ones the fold cites):

- Each lock fragment's BIP 379 type (B z f m x for both `older(n)` and
  `after(n)`) is the same for every in-range n; nothing in the type system
  reads n.
- Non-malleability and "at least one spending path" read only types and tree
  shape. Timelock mixing reads only each lock's **kind** (rust-miniscript:
  `after` height iff n < 500,000,000; `older` time iff bit 1<<22).
- A lock never changes kind across epochs: §5 evaluation ("a lock's kind always
  comes from the lock ... never from the number"), step 3's clamp (a time
  `after` below 500,000,000 clamps up to 500,000,000, a height below 1 to 1),
  and §5's validity (a height at 500,000,000 or above, or a time above 2³¹ − 1,
  makes the member invalid, with no script; it is never re-read as the other
  kind). to-wait / to-deadline swap kind per *slot*, not per epoch.
- `older()` values do not vary with the epoch at all (scale, set-wait, add-wait,
  to-wait are epoch-free), scale clamps inside the 16-bit field keeping the type
  flag, and §4's D rule bars any template bit outside the value field and flag,
  so no value reaches bit 22 by arithmetic or bit 31 (disable).
- Script size is non-decreasing in e (every value non-decreasing, minimal
  CScriptNum push length non-decreasing for positive values); op count is
  value-free. The written form is never larger in bytes or ops than the checked
  form (each site's rewrite removes `VERIFY 1`/`NOTIF..ENDIF` or merges a
  `VERIFY`). So the row check at E_s on the checked form covers the written
  form's limits at every valid epoch.
- The lowering rule reads no lock value (X's last opcode is X's, never a push).

## Findings

### I-1 — (3)'s rationale fails exactly for the placeholder in question
- Location: status entry (3), L3911–3915; placeholder at L7223, L10466, L10493.
- Problem: the answer keeps `THEIR_KIT_MK1_PLATES_AND_DEVICE_RECORD` bare
  "like `THEIR_KIT_PLATES` and `EVERY_EXTRA_PLATE`". Verified: those two are
  bare list placeholders (L7220, L7715, L10481, L11999, L12310) and no spec text
  uses a `"KEY_1" "KEY_2"` placeholder (repo-wide grep: none outside a BIP 388
  source copy). But the analogy omits the one difference that matters: those
  two stand only for mk1 plate strings (one safe shell word each), while this
  one includes a **device record** `[fp/48'/0'/0'/2']xpub`, whose unquoted `'`
  opens a shell quote — the spec itself warns about this twice (L4421–4424,
  L10825–10827) and, for the same "a shell splits/mangles the replacement"
  reason, double-quotes every printed `--seeds` placeholder (L11158–11166).
  Spec text also already has per-value forms (`--keys @0=KEY @1=KEY @2=KEY`,
  L10820; `@0=PLATE_1 …`, L13798; `"SEED_1,SEED_2"`, L14571), so "no spec
  text uses that style" is true only literally. A cosigner pasting the printed
  checklist line with a `'`-form record gets a stripped path and the depth-check
  refusal (loud, with a hint), every time, at every kit.
- Fix: either adopt a quoted per-value form for this placeholder only, e.g.
  `--keys THEIR_KIT_MK1_PLATES "DEVICE_RECORD"` (plates stay bare as their
  analogues; the record quoted as `--seeds` placeholders are), or keep it bare
  but state the reason honestly in the status entry: "a record pasted in place
  of it must be quoted or use `h` (§7), as the refusal's hint says". Owner's
  call; the current justification should not stand as written.

### M-1 — "§4" is the wrong citation, and the parenthetical's first reason is beside the point
- Location: §5a L6530–6531 "(`after()` and `older()` share one type, and a lock keeps its kind at every epoch, §4)".
- Problem: §4 never says a lock keeps its kind across epochs (it has the
  older-bit D rule, the anchor ranges and the mixing D rule). Kind-keeping is
  §5's (evaluation preamble, step 3 clamp, per-member validity) and §5a
  *Minimum of each kind* (L6635). "`after()` and `older()` share one type"
  justifies the to-wait / to-deadline swaps, not value-independence; the
  relevant fact is that each fragment's type is the same for every in-range
  argument.
- Fix: "(each lock's type is the same for every in-range value, BIP 379, and a
  lock keeps its kind at every epoch it has a value: the clamp and per-member
  validity of §5, *Minimum of each kind* below; `older()` values do not move
  with the epoch at all)".

### M-2 — "sanity" includes script limits in rust-miniscript, so "neither depends on lock values" needs a scope
- Location: §5a L6529–6536; status (2) L3907–3909.
- Problem: rust-miniscript's `sanity_check` includes `within_resource_limits`
  (`Ctx::check_local_validity`: P2WSH script size 3,600 standardness / 10,000
  consensus, ops 201), which **does** depend on lock values via push length. A
  build that implements "type and sanity" by calling `sanity_check` at minimum
  values is still sound (limits are monotone and judged at E_s), but the text
  claims value-independence for a check that, as built, is not.
- Fix: "type and sanity checks other than the script limits (non-malleability,
  timelock mixing, a spending path) do not depend on lock values; where an
  implementation's sanity check also tests the limits, its result at smaller
  values implies nothing about E_s, which the row check covers".

### M-3 — "*Rows must yield valid members* (below)" is above
- Location: §5a L6534.
- Problem: that paragraph is at L6437; the new sentence is at L6533.
- Fix: "(above)".

### M-4 — `create`/`upgrade` "exit 1 with nothing issued" reads as a refusal beside "never a refusal of the row at `create`"
- Location: §5a L6521–6522 vs L6541–6542; status (1).
- Problem: refusals also exit 1 with nothing issued (§7), so the only
  difference is the message; the paragraph earlier says the written form is
  "never a refusal of the row at `create`" and "the set of refused rows does
  not change". Not a contradiction (a bug path aborting), but unstated: no
  override applies, it is not a P refusal, and `--slots` line naming (§4 D,
  E53 M-y) does not apply. Also unstated: what `create`/`upgrade` print when the
  implementation asserts per member rather than per slot (only `member`,
  `address` and recovery have a per-member line).
- Fix: "`create` and `upgrade` then exit 1 with nothing issued (a failure, as in
  `member`, not a refusal: no override, no `--slots` line); an implementation
  that asserts per member prints the per-member line above for the first
  member that fails".

### M-5 — Output text depends on the implementation's choice; `member --for-spend` and `verify` unplaced
- Location: §5a L6537–6543.
- Problem: (a) "may run once per slot" plus "a check run once per slot names the
  slot" makes recovery's note (slot line vs one per-member line per member) a
  function of an implementation choice, so two conforming builds print
  different stderr for the same card; fine for a bug path but say so, or fix
  one text. (b) `member --for-spend` is a recovery verb (L5798, L8050): it now
  matches both "`member` ... keep the line above" (mr:, exit 1) and "a recovery
  verb's note" (note:, derive the others) — pre-existing ambiguity widened by a
  third branch. (c) `verify`, which uses the written form (L6481), is not
  covered. (d) Status (2) also lets the **checked** form's checks run once per
  slot, but recovery's naming of a checked-form failure ("names the one it
  skipped", L6468) stays per member, unstated for the per-slot case.
- Fix: name `member --for-spend` explicitly (it asks one member: the `member`
  line, exit 1); give `verify` the `member` line; add "the lines differ by
  where the check runs; tests accept either" or pin one; say recovery names a
  checked-form failure found once per slot by slot too.

### M-6 — "one set of lock values" is unconstrained; "every epoch" should be "every valid epoch"
- Location: §5a L6532–6534.
- Problem: any set of values works only if each value is of its lock's kind and
  in range (an out-of-range or kind-crossing value would flip the mixing
  check, or be untypeable). Members at invalid epochs have no script.
- Fix: "at one set of in-range lock values, each of its lock's kind (each lock
  at its kind's minimum, or epoch 0's values), and the result holds at every
  valid epoch".

### M-7 — `mr units` mark: §7 verb text, exit status and manual not updated
- Location: §5a L6544–6547; §7 `mr units` L13535–13552; status Build impact L3916–3919.
- Problem: §7's `mr units` lists exactly what it marks (off / add-wait /
  add-deadline availability, internal-key notice) and does not gain the new
  mark; whether `mr units` exits 0 with the mark or 1 is unsaid; the Build
  impact asks for (1) and (4) "word for word, with tests" but, unlike the
  previous entry, not the toolkit manual `45-mr.md` (CLI-surface mirror rule).
  Also "would fail" (prose) vs "fails" (mark text) — trivial.
- Fix: add the mark to §7 `mr units` with its exit code (suggest: printed as a
  mark, run exits 1 after listing, as a failure); add "and the toolkit manual
  `45-mr.md` where it quotes them" to Build impact.

### N-1 — "whose length varies by kit"
- Location: status (3) L3914.
- Problem: `EVERY_EXTRA_PLATE` is per seed L (L10480), not per kit.
- Fix: "whose length varies by kit or seed".

### N-2 — Recovery's scope for a slot-level failure
- Location: §5a L6537–6540.
- Problem: says the note names the slot, not that recovery skips every member
  of that slot and derives the other slots (implied by "every member of slot
  <s>").
- Fix: "(recovery skips that slot's members and derives every other slot's)".

## Status entry vs §5a
Matches on (1)–(4): same line texts, same verbs, same "may ... once per slot",
same E_s limit reasoning. It omits "nothing issued" and the `mr units`
no-slot rationale (fine). It cites no review yet (expected pre-fold).
