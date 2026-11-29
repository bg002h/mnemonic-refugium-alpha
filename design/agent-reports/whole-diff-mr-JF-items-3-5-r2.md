# Whole-diff review: journeys fix list items 3, 4, 5 (`export`), r2

**Verdict: GREEN** (0 Critical, 0 Important, 2 Minor, 4 Nit)

Scope: the r1 fold, mnemonic-refugium `fe6fbc7` (RED), `9b12e6b` (GREEN)
and `7e26b7f` (docs: E51 items 3-5, FOLLOWUPS, TRACE), plus toolkit
`61d2ec4` (`docs/manual/src/40-cli-reference/45-mr.md`). r1 report:
`whole-diff-mr-JF-items-3-5-r1.md` (RED 0C/2I/4M/3N). r1-M-3 (the
100 kB cap against `bitcoin-cli -stdin`) is waiting on the owner by
design and is not re-judged here.

Method:

- I read the fold diff and the spec text it cites (`SPEC_refugium_mr1.md`
  L318-332, L6286-6304, L10340-10356, L10400-10470, L10488-10500,
  L10530-10542, L10695-10735, L10826-10840).
- I ran behaviour probes from a detached worktree of `7e26b7f` under
  `/home/claude/wt/mr-r2`, with its own target directory and
  `CARGO_INCREMENTAL=0`. The probes were a throwaway test file using the
  `m11_common`/`m12_common` fixtures. The worktree and target have been
  removed. The shared checkout was not touched, apart from this report.
- I re-ran the `m12_*` and `jf_items` binaries of mr-cli, every other
  mr-cli test binary that invokes `export` (`flag_coverage`, `m11_cross`,
  `m13a_fold_r4`, `m13a_fold_r6`, `m13b_fold_r2`, `m13b_fold_review`,
  `m13b_upgrade_kits`, `m14_regtest` non-ignored, `m1_cli`), and mr-codec
  `jf_items` and `m9_guard`. All passed. `cargo fmt --check` is clean.
- nextest is not installed on this box, so `cargo test` was used.
- The `#[ignore]`d Core rows cannot run here. I read the four `export`
  call sites in `m14_regtest.rs`: they pass every owner seed (hot seat
  via parent A) through `RtCard::run`, so every seat is filled and the new
  refusal does not reach them.

## r1 findings: status

| r1 id | Status | Evidence |
|---|---|---|
| I-1 `--history` with discovery only exits 0 | **Fixed** | Probe: OH card, `--seeds A --history`, seat @1 lost. Result: exit 1, 0 scan lines, 0 import lines. The missing seat is named and stderr gives the account remedy. With `--heir-file` it also exits 1 and no file is written. The check now follows the `--history` retain (`export.rs` `run`, after `descs.retain(|d| !d.discovery)`). Row `jf3_export_history_discovery_only_exit_1` fails on the pre-fold build. |
| I-2 heir missing one plate, discovery on | **Fixed** | Probe: `--seeds A` (default discovery), with and without `--heir-file`. Result: exit 1, no calls, no footer, no heir file. Stdout has "card 1: seat @1 (letter B, fingerprint …, origin m/499'/1'/1') is missing …". Stderr has "nothing to export for card 1 … `--next 0:<entry>` …". |
| M-1 manual overclaims | **Fixed** | `45-mr.md` now says "even when it still has bundle or child discovery accounts (`--seeds` alone always brings discovery accounts)". It names the `--next 0:<entry>` route. |
| M-2 every seat of the child letter | **Fixed** | `hot_fp` reads `sc.hot` (parent, length, index, child letter), then that seat's fingerprint. On every decodable card this equals the old read (one child entry, its letter on one seat), as E51 states. |
| M-3 cap vs `-stdin` | Waiting on the owner (recorded in E51 item 4 and FOLLOWUPS) | — |
| M-4 zero-member card gets no cause | **Fixed for an empty run, partial otherwise** | See r2-M-2. |
| N-1 oversize object | **Fixed** | `call_batches` returns `Error::CallObjectTooLarge` when `2 + o.len() > MAX_CALL_ARG_BYTES`. That is exactly `call_array`'s length for one object, and the boundary rows sit at `MAX-2` (accepted) and `MAX-1` (refused, 100,001). It is in `m9_guard::every_error`. |
| N-2 letter-only text | **Fixed** | E51 item 5 and FOLLOWUPS name `--no-fingerprints` cards. |
| N-3 note drops "not this card's parent" | **Fixed** | The note now reads "seed <n> is not this card's parent, or its passphrase is wrong (…)". |

## Regression review of the fold

The refusal fires only when a card with members > 0 emitted none, or when
the run scans nothing. The probes below each match the spec.

| Case | Result |
|---|---|
| Every seat present: OH with seeds A+B, quick and `--history`; hot card with seed A + plates B, C; held entry with all seeds | exit 0 |
| A `--next` member target on card 1, with card 2 missing seat C | exit 0. `pairs` is empty for card 2, so it is not `unscanned`. |
| A `--next` member target on card 2 only (the card missing a seat) | exit 1, with the generic text and "(each card's missing seats are named above)" |
| Card 1's only target is an invalid member (slot 1 at epoch 21), card 2's target is valid | exit 0. The card is not refused (E51; L10538, "a card or `--next` target with no member to emit is never refused by it"). The cause is silent: r2-M-2. |
| Entry targets: `--next 0:A/24/0:86:0` (a discovery account on OH, and the hot entry on the HOT card), `--next 0:held:84:0`, `--history --next 0:A/24/0:86:0`, `--next 1:A/24/0:86:0` | all exit 0. The run narrows: 34 stdout lines against 1,082 for the full run, no `member (` lines, and under `--history` one import pair. |

**The remedy's syntax.** `--next 0:<entry>` is valid per the spec. L10702
says "k ≥ 0 with a target and k ≥ 1 without (erratum, E46: window 0 of
one target is the discovery hit's `--history` command)". L10731 says "The
child-entry form also names a discovery account". L10732 says "An entry
target emits no member of any card", so it is never `unscanned`.

**Multi-card runs** (P3: card 1 fully seated, card 2 missing C). The whole
run is refused with "nothing to export for card 2: … ; give the missing
seats, or leave that card out of the run". This is broader than the
accounts rationale (L10444-10445 concerns discovery accounts, not another
card's members). It matches r1's recommendation and is recorded in E51
item 3 as a *default* reading ("a run in which any card whose chosen
range or targets hold members emits none of them is refused … whatever
else it has"). The spec pins no exit code for a missing seat: L6299-6304
says the r26 M1 vector "pins the count and the report, not a scannable
seating". The manual does not mention the multi-card consequence:
r2-N-3.

**Zero-member text.** "no member is valid in epochs <lo> … <hi>" or "no
member the `--next` targets name is valid" prints on stdout before an
empty run's refusal, which adds "(each card's cause is named above)".
Row `jf3_export_zero_members_named` fails on the pre-fold build.

**`CallObjectTooLarge`.** It cannot be reached today (at most about
4.5 kB per object). Every caller (`quick_calls` twice, `history_calls`)
propagates it with `?`. The message prints only byte counts.

**The hot-seat fingerprint refactor (M-2).** `position` over
`seat_letters` finds the one seat of `h.child_letter`
(`BundleChildTwoSeats` keeps it to one seat). On a `--no-fingerprints`
card `sc.fingerprint` is `None`, so the check is letter-only, as
documented. A cheap-wallet-only entry gives `sc.hot = None`, which was
the old empty `fps`. I found no behavioural difference.

**The six changed M12 rows.** I read each one. None is weakened to hide
behaviour:

- `m12_export_child_parent_conflict_warn` and `m12_export_print_child_hint`
  add the missing seat's plate. Their own warnings are still asserted on a
  run that scans.
- `m12_export_lettered_held_entries` (the seed-P case) adds `p[2]`. Its
  assertions are unchanged, and its first case still pins the refusal.
- `m12_export_tlv_seating_factor` changes only the exit code (0 → 1) and
  keeps the count assertion.
- `m12_export_heir_file_undecided_reason` now pins exit 1, the reason on
  stdout and the absence of the file. The m-6 property ("the heir file
  says why a card has no members") can no longer be reached for a
  missing or undecided seat, because the run is refused. The head's rule
  lines are still covered by `m12_export_heir_file_rule_bound_and_discovery`.
  See r2-N-2 for the zero-member case.
- `m12_export_vec_parent_passphrase_mistyped` swaps
  `lacks("its passphrase is wrong")`, which the note now carries
  legitimately, for `lacks("its child 24/0 has letter")` and
  `has("its child 24/0 has fingerprint")`. That is the same intent (no
  drop warning) plus a stronger positive check.

**The allowlist (E47).** Every new text prints only public values: card
number, seat index, letter, declared fingerprint, origin path, epochs, an
entry's shape and byte counts. No seed words, passphrase, path argument
or heir-file path appear.

**CRLF.** The new rows use `has`/`lacks`/`contains` on single-line
needles, `lines_with` and `json_args`, all of which normalise `\r\n`. The
mr-codec row compares a `Display` string. Nothing is CRLF-sensitive.

## Findings

### r2-M-1: the refusal's remedy cannot be followed with `--heir-file`, and an accounts-only heir file has no route

`crates/mr-cli/src/export.rs` (the refusal in `run`, the `accounts`
branch) against `export.rs:209-211`
("the heir file covers the whole run: give --heir-file without a --next
target").

**Scenario:**

1. A heir has lost seat @1's plate and runs `export … --seeds A
   --heir-file h.txt`.
2. The refusal says "… to scan one of them alone, name it with `--next
   0:<entry>` …; no heir file is written (`--heir-file`)".
3. The heir follows it literally (`--seeds A --heir-file h.txt --next
   0:A/24/0:86:0`) and gets a second refusal, because `--heir-file` is
   refused with any `--next` target.

So a heir who wants the "fallback that needs no `mr` tool" for the hot
wallet or the bundle accounts now has no route at all while a seat is
missing. The r1 build wrote one, though misleading. This is consistent
with the refusal's purpose, so it is Minor. The message should not point
at a combination that the next run refuses.

**Fix:** when `a.heir_file.is_some()`, word the remedy as "… name it with
`--next 0:<entry>` (without `--heir-file`, which covers the whole run)".
Record in E51 item 3 that an accounts-only heir file is not available
while a card's seat is missing. Extend `jf3_export_unscanned_card_exit_1`
to pin the wording.

### r2-M-2: r1-M-4 only half-fixed: a zero-member card's cause is silent when the rest of the run scans

`crates/mr-cli/src/export.rs`: `no_member` is filled in the card loop
but printed only inside the refusal block.

**Scenario (probed):** two cards and two targets, `--next 0:<card1>:21/1
--next 0:<card2>:0/0`, where card 1's slot 1 ended at epoch 20. The run
exits 0 and scans card 2's member. Card 1's target produces nothing, and
nothing on stdout, on stderr or in the heir file says so.

The target passed the "off the card" check (L10731: "a member target off
the card is refused, naming the card's slots and epochs") because the
check compares against the *set's* last valid epoch, not the slot's.
The same silence applies to a non-narrowed card whose range holds no
valid member beside a card that scans.

The pre-fold build behaved the same, so this is not a regression. But
r1-M-4's intent ("say so") holds only when the whole run is empty.

**Fix:** after the refusal block, `r.warn` each `no_member` line ("card
<c>: no member the `--next` targets name is valid"). Also push it to
`head`, so the heir file says why that card has no descriptors (this
restores review M12 m-6 for the case still reachable). Optionally,
refuse a member target whose slot is not valid at that epoch, as "off
the card". Add a row.

### r2-N-1: the r1-M-2 row cannot fail on the pre-fold build

`crates/mr-cli/tests/jf_items.rs`, `jf5_export_cheap_wallet_hot_seat_fingerprint_only`.

On every decodable card the old read and the new one agree, as E51
concedes. So the row passes on `52a1ebf` too, and reverting to the
all-seats read would not fail it. It is a characterization row, not a
RED row. Either say so in TRACE, or drop the claim that it guards M-2.

### r2-N-2: the `--history` second-branch text is untested and nearly unreachable

`crates/mr-cli/src/export.rs`, refusal `else` branch:
"`--history` leaves the discovery accounts out: to scan one's history, …".

That branch with a non-empty `all_descs` needs every card to have zero
valid members in a non-narrowed range, plus seeds. The I-1 row hits the
*first* branch (a card is `unscanned`) and asserts only "mr: nothing to
export". Either add a row that reaches it, or fold the text into the
first branch's wording.

### r2-N-3: the manual does not say that one card's missing seat refuses a multi-card run

Toolkit `docs/manual/src/40-cli-reference/45-mr.md`, the "scans none of a
card's members" paragraph.

With `--card`, card 1's fully seated members are not scanned either. The
run is refused with "; give the missing seats, or leave that card out of
the run" (probe P3). E51 item 3 records this; the manual should carry the
sentence as well.

### r2-N-4: a refused run still prints the discovery count line and the account restore block

The refused `--seeds A` run (probe P2) prints "child discovery: 128
accounts, 256 descriptors, 256,000 scripts per window, about 68 s"
before refusing. The hot and cheap-wallet refusals (P6, P8) print the
"restore this wallet in any BIP 86 wallet …" block.

The restore lines are useful and public. The discovery line, though,
quotes a scan that the run does not print. Consider suppressing it on
refusal, or leave it as is. Cosmetic.
