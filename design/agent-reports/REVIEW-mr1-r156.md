# REVIEW-mr1-r156: re-review of the r155 fold (four PR 40 build questions)

Scope: uncommitted `git diff` of `design/SPEC_refugium_mr1.md`: the status
entry "Four PR 40 build questions, §5a" (L3901–3926), the new text in §5a
*Cheapest form of an added lock* after "r148 M-4, r149 N-2)." (L6535–6565),
the §7 `mr units` paragraph (L13567–13570), and the placeholder
`THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"` (L7240, L10485, L10512).
Read-only.

## C / I / M / N

**0 / 0 / 6 / 3**

## r155 findings: fold check

- I-1 (placeholder rationale): fixed. The record is now double-quoted and
  the plates stay bare. Bare plates are safe: an unquoted grouped plate
  that the shell splits is rejoined by `--keys` (L10899–10904), and
  consecutive strings of one chunk set merge (L10904–10908). One residue
  is listed as M-3.
- M-1 (wrong citation): partly fixed. "§4" is gone, but the new citation
  points the wrong way (M-1 below).
- M-2 (sanity includes the limits): fixed ("the script limits aside", in
  both §5a and status (2)).
- M-3 ("below" should be "above"): fixed (L6547).
- M-4 (create/upgrade exit reads as a refusal): fixed ("a failure with no
  override and no row to change, not a P refusal"). The per-member case at
  `create` is covered by "A check run per member names its epoch, as
  above, in every verb".
- M-5: (b) `member --for-spend` and (c) `verify` are now placed; (a) is
  answered by the per-member/per-slot sentence. (d) is **not folded**
  (M-4 below).
- M-6 (in-range values, valid epochs): fixed.
- M-7 (`mr units` §7 text, exit code, manual): fixed. §7 gains the mark,
  the exit code is "unchanged", and Build impact names `45-mr.md`.
- N-1, N-2: fixed. The "varies by kit" phrase is gone, and recovery now
  "skip[s] every member of the slot, derive[s] the other slots".

The core claim, that types and sanity minus the limits do not depend on
lock values, still holds as r155 verified it. I found no new
Critical or Important issue. There is no contradiction with "never a
refusal of the row at `create`": the new `create`/`upgrade` exit is called
a failure, not a P refusal.

## Findings

### M-1: "*Minimum of each kind*, above" is below, and it does not say what is attributed to it
- Location: §5a L6539–6542, "(§5's evaluation and *Minimum of each kind*,
  above: a lock's kind comes from the lock, never its number, and a value
  outside its kind's range makes the member invalid, with no script)".
- Problem: *Minimum of each kind* is at L6652, after the new text at
  L6540, so it is below, not above. It also states only the minimum values
  and "keeping the kind avoids height/time mixing". Neither attributed
  claim is there. "A lock's kind always comes from the lock ..., never from
  the number" is the **Evaluation** paragraph (L6282–6284). That paragraph
  sits in §5a, not in §5's own text, though it is above. "A value above its
  kind's range makes that member invalid" is Evaluation step 3 (L6297–6299).
  "No script" is §5's member validity (L6116–6125).
- Fix: "(§5a *Evaluation* and its step 3, above, and §5's member validity:
  a lock's kind comes from the lock, never its number, and a value outside
  its kind's range makes the member invalid, with no script; the clamp to
  *Minimum of each kind*, below, keeps the kind)".

### M-2: §7's placeholder rule does not cover the new quoted `--keys` placeholder
- Location: §7 L11173–11185 (the "placeholders are words in capitals"
  rule), against L7240, L10485 and L10512.
- Problem: `THEIR_DEVICE_RECORD` is a word in capitals, so the capitals
  rule is met. But §7 states one quoting rule only: "A printed `--seeds`
  placeholder is also double-quoted ... while `MS1_PLATE`, one ms1 string
  and one shell word, stays bare". Until now every quoted placeholder was a
  `--seeds` placeholder. The new quoted `--keys` placeholder appears only
  in the three places it is used, plus the status entry. A build or manual
  author who works from §7's general rule sees no rule that quotes a
  `--keys` placeholder. A later printed record placeholder, such as the
  `RECORDS_OR_PLATES_FOR_EVERY_SEAT` line at L7260 and L10477 (bare, and it
  can hold records), stays unquoted with the same `'` hazard and no rule
  saying otherwise.
- Fix: add one sentence after the `MS1_PLATE` clause in §7: "a printed
  placeholder that a device record replaces is double-quoted too
  (`"THEIR_DEVICE_RECORD"`), since an unquoted `'` in its path opens a
  shell quote, while mk1 plate placeholders stay bare (a split plate is
  rejoined, *Keys*) (*default*, PR 40 build question)". Then either quote
  or explicitly exempt `RECORDS_OR_PLATES_FOR_EVERY_SEAT`. That last part
  is owner's call; it is pre-existing text, but the new rule decides it.

### M-3: One quoted `THEIR_DEVICE_RECORD` where the line says "seat(s) ... device record(s)"
- Location: L10509–10512 (and L10485 for a kit that holds several seats,
  such as Alice's kit holding A and C1, L7228).
- Problem: the passphrase clause says "confirm seat(s) @<i>… by its
  (their) device record(s) in `--keys`; its holder runs `mr verify ...
  --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"`". A holder with two
  such seats naturally puts both records inside the one pair of quotes.
  That makes a single `--keys` value with a `]` twice, which §7 refuses as
  "records a shell merged ... quote each record" (L10841–10846). The old
  bare placeholder had the same singular, but quoting now marks it as
  exactly one shell word. The failure is loud and comes with a hint, so
  this is Minor.
- Fix: say "quote each record" in the line, or print the placeholder in a
  form that shows one quoted value per record, such as
  `"THEIR_DEVICE_RECORD" …`, with a note in §7 that a printed `…` is
  repeated per record. Owner's call.

### M-4: r155 M-5(d) not folded: a checked-form failure found once per slot has no naming
- Location: §5a L6542–6545 ("an implementation may run the checked form's
  type and sanity checks ... once per slot") against L6468–6471 ("a
  recovery verb that meets a member failing them ... derives every other
  member, and names the one it skipped").
- Problem: the slot line covers only a **written-form** failure. With the
  checked-form checks allowed once per slot, a recovery verb that meets a
  card whose slot fails the checked-form type or sanity check (possible
  across releases) has only the per-member naming. It cannot name an epoch
  it never checked. At `create` this is a P refusal naming the row, which
  is fine; in recovery the text is unspecified.
- Fix: one clause: "a checked-form failure found once per slot is named by
  slot in the same way ("slot <s>: every member fails the row check; it is
  skipped"), and recovery derives the other slots".

### M-5: `verify`'s exit status when it skips a slot is unsaid
- Location: §5a L6556–6559 ("and `verify` skip every member of the slot,
  derive the other slots, and print the slot line with "note: "").
- Problem: `verify` is the check that the closing checklist requires to
  pass before the first deposit ("this set is unrecoverable until ... `mr
  verify` ... passes", L10474–10477). Grouping it with the recovery verbs
  (a note, then continue) suggests exit 0. In that case a verify run whose
  build cannot write a slot's members passes, and the owner deposits. The
  recovery verbs carry on because funds are at stake; `verify` has no such
  reason, and a bug path should fail it.
- Fix: "... and `verify` prints the slot line with "note: ", checks the
  rest, and exits 1" (or state exit 0 deliberately, with its reason).

### M-6: `mr units`' "a unit operation whose written form would fail" has no member to be written
- Location: §5a L6561–6565; §7 `mr units` L13569–13570.
- Problem: a written form is a member's (sites' needs are read from the
  root down on the checked form, and a removal elsewhere changes a parent's
  node, e.g. `or_d` → `and_n`, L6497–6501). `units` takes a template or a
  card and has no row, so "its written form" is undefined. For an mr1 card
  argument it is also unclear whether the card's rows or a lone operation
  are meant.
- Fix: "marks a unit operation (add-wait, add-deadline) whose member, the
  template with that one operation and keep elsewhere at each lock's
  kind's minimum, would have a written form that fails ...".

### N-1: "every member of slot <s>" / "in every verb" wording
- Location: L6551–6552, L6560.
- Problem: the slot line says "every member of slot <s>", but invalid
  members have no script (§5). "A check run per member names its epoch,
  as above, in every verb" includes `mr units`, which the next sentence
  says has no epoch.
- Fix: "every valid member of slot <s>"; "in every verb but `units`".

### N-2: `decode` also marks units but does not gain the mark
- Location: L6468 ("`mr units` and `decode` mark each unit where `off`,
  add-wait or add-deadline would be refused") against L6561.
- Problem: only `mr units` gets the internal-error mark, and the text does
  not say whether `decode`'s unit marks include it.
- Fix: "`mr units` (and `decode`, which marks units as `units` does)", or
  "`decode` does not".

### N-3: Status (3) conflates placeholders with plates
- Location: status L3917–3918, "mk1 plates are safe shell words like
  `THEIR_KIT_PLATES` and `EVERY_EXTRA_PLATE`".
- Problem: those are placeholders, not plates. An engraved plate typed in
  its display groups is several shell words; it is safe only because
  `--keys` rejoins groups (L10899).
- Fix: "while an mk1 plate, rejoined by `--keys` if the shell splits its
  groups (§7 *Keys*), needs no quotes, as the bare `THEIR_KIT_PLATES` and
  `EVERY_EXTRA_PLATE` show".

## Status entry vs body

(1)–(4) match §5a and §7 word for word on the slot line, the verbs (create,
upgrade → exit 1; member ± `--for-spend`, address → per-member line;
export, `--try-seatings`, verify → note and skip), the placeholder, and the
`units` mark text. The r155 count (0 / 1 / 7 / 2) is right. Build impact
includes `45-mr.md`. The entry does not mention `units`' "exit code
unchanged", which is fine.
