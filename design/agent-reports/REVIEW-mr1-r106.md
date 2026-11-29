# REVIEW-mr1-r106: the upgrade classic repeat-warning ruling

Scope: commit `46eecac5`, which folds the owner's ruling of 2026-10-04
21:37 UTC ("yes. Warn and explain why the warning is necessary") on
whether `mr upgrade --preset classic` should warn of repeated rows as
`mr create` does (`git diff d4ad6685 46eecac5`). The quoted warning was
compared with `classic_repeat_warning` in `crates/mr-cli/src/create/policy.rs`
at `f4076278` and at `origin/claude/project-thread-o0042a` (`65f45c0b`),
whose format strings are identical. The call sites were read at both
commits. The reason clause was checked against §5 (member derivation and
validity), §5a (evaluation), §5b, §6 (own-wallet rows, the open test)
and §7a's migration rule as stated in §6 and in the I1 "Same slot"
status entry. The build's behaviour was also checked by running it: a
scratch test added to `crates/mr-cli/tests/m13b_upgrade_guard.rs` in a
throwaway worktree at `f4076278` ran `mr upgrade` on the owner-heir md1
with `--preset classic`. Line numbers are those of the spec at
`46eecac5`.

Critical / Important / Minor / Nit: 0 / 1 / 1 / 1

## Checks that pass

- **The quoted text matches the build except for the new clause.** The
  build's format string is "`--preset classic` repeats rows on this
  template: {}; the heir scans every repeat like any other slot (the
  default scan: {} descriptors for {slots} slots, {}, of which {} slots
  are distinct rows); spec §5b keeps these rows as they are: `--preset
  none` gives one slot, and `--slots` a table whose rows differ"
  (`policy.rs:291` at `f4076278`). The spec's quote at 5979-5986 is
  this text word for word, with <ranges>, <D>, <S>, <time> and <n> in
  place of the five filled values, plus the reason clause inserted after
  the ranges, as the status entry says (3402-3405). The range examples
  at 5975-5976 ("slots 1-14 repeat slot 0, slot 16 repeats slot 15")
  match the build's grouping and its output on the owner-heir template.
- **The reason clause is true of the scripts at a given epoch.** By §5a's
  evaluation (5632-5650) member (e, s) is row s applied to the template,
  with every lock's value a function of the row and e alone, so two
  slots with equal rows have the same miniscript, the same locks, the
  same clamps and the same last valid epoch at every epoch. They differ
  only in the chain index `c = 2·(S·e + s)` (§5, 5438-5440), so the same
  seats sign with other derived keys and the addresses differ, which is
  what "looks like a different wallet" says. The open test compares a
  member with slot 0 at the same epoch (§6), so a repeat gets the same
  open verdict as the row it repeats.
- **No other place says only `create` warns, apart from history.** The
  only other statements are the E50 to E52 entry's Build impact (4) at
  3213-3216 and its "still open" list at 3387-3388. Both are earlier
  status entries, and the new entry supersedes (4) explicitly
  (3401-3402). §7 `create` and §7 `upgrade` do not list this warning
  (`upgrade`'s flags "work exactly as in `create`", 11090-11104), so
  they need no edit.
- **The status entry's other claims hold.** The owner's words and time
  match the brief. "The rest of the text is the build's `create`
  warning at `f407627` (`create/policy.rs` `classic_repeat_warning`)"
  is right. "No wire change" is right, since the warning is a print.
  The placeholders "rNN" and "REVIEWCOUNTS" are intended.

## Findings

### I-1 (Important): the build's `upgrade` already prints the warning

3402-3405 say the build impact is that "`upgrade --preset classic`
prints the warning, and both verbs' text gains the reason clause ...: a
build change". 5987-5989 likewise attribute "`upgrade`'s warning and
the reason clause" to the owner's ruling as "a build change". Only the
reason clause is a build change. `upgrade` already prints the warning
in the build.

Evidence. `upgrade::run` calls `create::run_upgrade`, which calls
`run_mapped(a, Some(raw), ...)`, which calls `run_numbered`, the same
function `create` uses (`create.rs:1315-1330` and 1386 at `f4076278`;
1248-1308 at `65f45c0b`). The warning is emitted inside `run_numbered`
(`create.rs:2349-2355` at `f4076278`, 2249-2255 at `65f45c0b`), gated
only on `a.preset` being `classic`, and `UpgradeArgs::split` passes
`preset` through (`upgrade.rs:241`). Nothing between that function's
start and the warning returns early for `upgrade`. Run at `f4076278`,
`mr upgrade` on the owner-heir md1 with `--delta-blocks 52560 --preset
classic` exits 0 and prints "warning: `--preset classic` repeats rows on
this template: slots 1-14 repeat slot 0, slot 16 repeats slot 15; the
heir scans every repeat like any other slot (the default scan: 272
descriptors for 17 slots, about 2 minutes, of which 2 slots are distinct
rows); spec §5b keeps these rows as they are: `--preset none` gives one
slot, and `--slots` a table whose rows differ". The premise of the E50
to E52 entry's Build impact (4) at 3213-3215 ("`upgrade --preset
classic` prints no R2-12 repeat warning: the spec states it for
`create` only, as the build does") was therefore already false at
`65f45c0`, and so was the old §5b parenthetical this commit removes.
The owner's "yes" is already met by the build for the warning itself.

Fix. In the status entry, replace the Build impact at 3402-3405 with:
"**Build impact**: `upgrade --preset classic` already prints the
warning at `f407627`, since `upgrade` runs `create`'s code
(`create.rs` `run_numbered`), so the E50 to E52 entry's Build impact
(4) rested on a misreading of the build; the one build change is the
reason clause after the ranges in both verbs, with the toolkit manual
`45-mr.md` in lockstep, and a test that `upgrade` prints the warning."
Also replace "Asked whether ... (the E50 to E52 entry's Build impact
(4), an open question)" at 3392-3394 by adding, after it, "(the build
already did)" or similar, so the record does not suggest `upgrade` was
silent. In §5b at 5987-5989, replace "`upgrade`'s warning and the reason
clause: owner, 2026-10-04 21:37 UTC, "Warn and explain why the warning
is necessary", a build change" with "`upgrade`'s warning and the reason
clause: owner, 2026-10-04 21:37 UTC, "Warn and explain why the warning
is necessary"; the reason clause is a build change, and `upgrade`
already warns in the build". The build has no test that `upgrade`
warns (`jf2_12_classic_without_older_warns_repeats` runs `create`
only); the build thread should add one with the reason clause.

### M-1 (Minor): the reason clause omits "at each epoch" and is not exact under own-wallet marks

5980-5982 read "a repeated slot spends exactly as the slot it repeats
(the same spending paths and locks), so moving funds to it changes
nothing about who can spend them or when". This is true of member
(e, s) against member (e, t) at one epoch e. It is not true of a slot
against "the slot" at another epoch, whose locks are later; a reader
who moves funds from slot 0 at an old epoch to a repeated slot at the
current epoch does change "when", exactly as a move to slot 0 at the
current epoch would. The text should say the comparison is at the same
epoch.

A second, narrower gap: the claim "changes nothing about who can spend
them or when" also holds only while the two slots are treated alike
later. The own-wallet mark and its open-consent bit are per slot number
(§3, 4099-4100; §6, 8819-8872), and the build's repeat test compares
rows only, not marks. A repeat of an open row (slot 16 repeating slot
15 on the owner-heir template, where row 15 opens the heir's lock)
whose slot is marked with its consent bit set keeps S′ = S at
migration, while the unmarked slot 15's funds go to slot 0 (§6,
8890-8896; the I1 "Same slot" entry at 740-748). After a migration the
funds therefore end at different spending paths and locks. The scripts
on chain still agree, and `--own-wallet` with `classic` is an unusual
combination, so this is Minor.

Fix. Reword the clause, in the spec and in the build together:
"a repeated slot has, at every epoch, the same spending paths and locks
as the slot it repeats at that epoch, on other keys of the same seats,
so moving funds to it at that epoch changes nothing about who can spend
them or when, though it looks like a different wallet". If marks should
be covered, append "(an own-wallet mark changes only how `mr` hands out
and migrates a slot, §6)". Mirror the shorter form in the status entry
at 3396-3399.

### n1 (Nit): one added line exceeds 78 characters

5981, "  spending paths and locks), so moving funds to it changes nothing
about who can", is 80 characters. Reflow 5980-5982, for example to end
5981 at "changes nothing" and start 5982 with "about who can spend them or
when, though it looks like a different wallet; the heir". No other line
the diff adds is over 78 characters.
