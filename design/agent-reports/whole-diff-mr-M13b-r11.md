# Whole-diff review r11: M13b `mr upgrade`, the r10 fold (`814444e..e1dacd2` on `2ff145c`, toolkit `eb331a1`)

## Verdict: GREEN (0 Critical, 0 Important)

r10 I-1, m-1, m-2 and n-1 are all closed. None of my probes broke the fix. I tried other seat counts, three seats at one path, two groups at two paths, mixed bound and unbound keys, partial fingerprints, a partial Pubkeys TLV, both flags, hot seat @0 and @1, and the same md1 given twice. Every one gives the intended result.

The full workspace suite passes: **1,661 passed, 0 failed, 1 ignored** (the opt-in `m2_port_bch_sweep_full_two_error` sweep), across 96 test binaries, exit 0. That is r10's 1,652 plus the fold's 9 new rows, which matches the TRACE delta (M13b 160 → 169, Total 1,585 → 1,594).

## Critical

None.

## Important

None.

## Minor

None.

## Nit

**n-1: "fill its seats @0 or @1" reads as "one of them".**
- **Where:** the text of `crates/mr-codec/src/error.rs:698` `UpgradedMd1SeatsUndecided`, which is `seat_list(&group, "or")` at `crates/mr-cli/src/create/sibling.rs:769`. The same wording is in E48 (6) and the manual (`45-mr.md` ~L743).
- **Why it's off:** the keys fill all of those seats; only which key sits in which seat is undecided.
- **Reproduction (probe P6a):** `mr: \`--sibling\` md1 acab7114 has the payload of the md1 being upgraded, but its \`--sibling-keys\` fill its seats @0, @1 or @2 at m/48'/1'/7'/2' unbound, …`
- **Fix:** use `seat_list(&group, "and")`, and update the 6 r10 rows, E48 and the manual in lockstep. This is wording only and does not block.

**n-2: the strict refusal is broader than needed.**
- **Where:** `undecided_alike`, `sibling.rs:677-680`.
- **What:** a group of 2 where exactly one seat declares no fingerprint (`{None, H}`) is refused. An honest mirror of that card would declare `{H, None}`, which is a different payload, so these seats can in fact be told apart.
- **Acceptable as a deviation:**
  - it is conservative (the error is a refusal, not a guess);
  - the user loses nothing, since binding with `@i=` or leaving the card out gives the same result;
  - it is documented in E48 (6) and pinned by `m13b_fold_r10_declared_fingerprints_partial_refused`.
- **Fix:** none needed. Optionally, the spec thread could note that "tell apart" here means every seat declares a fingerprint and all differ.

**n-3: the manual's first set-aside sentence still reads as unconditional.**
- **Where:** `mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md:721-723`: "The md1 given back … is set aside with a note".
- **Why it's minor:** L469-472 and L739-748 now give the refusal correctly.
- **Fix (optional):** add "(or refused, below)".

## Status of the r10 findings

| r10 finding | Status | Evidence |
|---|---|---|
| I-1: a keyless md1 without fingerprints, its keys unbound at a shared path, set aside | **Closed** | Probes P5, P6a-c, P7, P9, P12a-c refused with the new text (exit 1). The bound forms are set aside (P2, P6d). The mirror-bound form is refused as a collision (P3). The r10 rows pass. |
| m-1: the `HotChildOnSiblingSeats` arm had no row | **Closed** | `m13b_fold_r10_upgrade_remedy_sibling_seats` pins the plural `mr1` text with the upgrade remedy, in both verbs and with both flags. |
| m-2: the set-aside note claimed identity | **Closed** | "it is the md1 card being upgraded" now appears only when every key is identified with its seat, or when distinct declared fingerprints place them (P2, P4, P6d). Unbound keys at a path no fingerprint distinguishes are refused instead. |
| n-1: `--hot-on` remedies in `upgrade` | **Closed** | See the notes below. |

Notes on the n-1 fix:
- `guard_failure` (`hotrun.rs:165-186`) swaps the tail only for `HotOnNewerChild` and `HotOnSharesIndex`, and only in `upgrade`.
- The head is `public_text`; the exit stays 1 via `Failure::fail`.
- `create` is unchanged, since `!upgrade` returns `Failure::from(e)`, the same as the old `?`.
- Two rows in `m13b_upgrade_hot.rs` show it is reachable in `upgrade` and pin the text.

## The fold's stated deviations

- **Strict refusal when a seat in a group lacks a fingerprint:** acceptable (n-2).
- **The new `UPGRADE_HOT_ON_REMEDY` tail:** acceptable. In `upgrade`, the `--hot-on` card's child is the md1's fixed hot child, so "let the search take a new child" was wrong, and "move its funds with `create`" is the honest remedy. The spec should carry the `upgrade` wording, as already noted for E48 (6).
- **m-1's sibling with no hot seat:** acceptable. The library text "none of them its hot seat" is true for a card with no hot seat, and the row exercises the `guard_failure` arm in question.
- **The artificial equal-fingerprint row:** acceptable. Two seats at one path declaring the same fingerprint (here `00000000`) is the only realistic equal case, and the row pins the second branch of `told`.

## Probes run

The probes ran as a test file in a scratch copy of the workspace, invoking the real `mr` binary. The copy is now deleted.

| # | Input | Result |
|---|---|---|
| P2 (hot @0 and @1) | the md1's own keys: hot seat bound `@h=`, cold key unbound | exit 0, "it is the md1 card being upgraded … set aside" (correct: the last open seat identifies the key) |
| P2b (hot @0 and @1) | cold seat bound, hot key unbound | exit 0, set aside (correct) |
| P3 (hot @0 and @1, `--bundle-card`) | mirror binding: `@hot=<cold key>`, hot child unbound | exit 1, "this card's seat @0 collides with md1 0aeaa2ea's seat @1 …" (correct: the binding says it is the mirror) |
| P3b | one unbound key at a path with 2 seats | exit 1, "may be the key of seat @0 or @1 …: give every key of that path, or bind each with `@i=`" (no single-key hole) |
| P4 (hot @0 and @1) | fingerprints declared, hot seat's undeclared; records with real fingerprints, unbound | exit 0, set aside (pass 1 identifies one key, the other takes the last seat) |
| P5 (hot @0 and @1) | same, with `00000000` records | exit 1, the new refusal, "@0 or @1" |
| P6a | 3 seats at one path, hot @0, `or_d(pk(@0),and_v(v:multi(2,@1,@2),after))`, keyless, all unbound | exit 1, refusal naming "@0, @1 or @2" |
| P6b | hot seat bound, two cold seats unbound | exit 1, refusal naming "@1 or @2" (the collision-only variant) |
| P6c (`--bundle-card`) | one cold seat bound, the hot and the other cold unbound | exit 1, refusal naming "@0 or @2" |
| P6d | all bound | exit 0, set aside |
| P6 hot @1 | — | not reachable: the template fails the hot-seat test (rule 3). Hot @1 is covered by the OH probes and rows. |
| P7a / P7b | the same md1 twice (`--sibling` unbound plus `--bundle-card` bound), both orders | exit 1, refused on the unbound copy, nothing issued |
| P9a / P9b | Pubkeys TLV on @0, 3 seats at one path, @1 and @2 unbound (with and without @0's key) | exit 1, refusal naming "@1 or @2" (the TLV seat is excluded correctly) |
| P12a | 4 seats, paths [P,P,Q,Q], group P bound, group Q unbound | exit 1, refusal naming "@2 or @3" at Q |
| P12b | both groups unbound | exit 1, names the first group, @0 or @1 at P |
| P12c | fingerprints on, @2 undeclared, every key unbound with `00000000` | exit 1: group P (distinct fingerprints) passes, group Q is refused |
| Mutation | `x.is_some() &&` dropped from `told` | `declared_fingerprints_partial_refused` fails; the keyless rows still refuse because `None == None` counts as equal (that row pins the branch) |

## Whole-diff re-review

- **Correctness.**
  - `Upgraded::Undecided` is computed after `Is` / `SamePayload` and takes precedence over both. It can only arise for md1 cards.
  - `mr1` cards keep the library's `HotChildSeatUndecided` path.
  - `seat_keys` refuses partial unbound sets, so every undecided group covers all open seats of its path. A group of 1 cannot occur; its `continue` is harmless.
  - `create` is untouched: `set_aside_upgraded` runs only under `if let Some(u) = up`.
- **No secrets.** The new error's fields are the flag, the md1's 8-hex prefix, the seat list and `show_path` of a parsed path, all bounded public values. `Upgraded`'s Debug carries only seat indices. No key, record text or fingerprint is quoted.
- **Allowlist and output.** All output goes through `Failure` → `out.rs`. No typed text is echoed.
- **Exit codes.** The new refusals exit 1 via `Failure::fail`. No new `Failure::usage`, so the exit-2 list is untouched.
- **Docs.**
  - E48 (6) drops r10's "stays open" paragraph and states the refusal, the remedy and the `--hot-on` tail.
  - FOLLOWUPS e47/e48 and the manual `eb331a1` agree with the code, apart from n-1 wording and the n-3 sentence.
  - The TRACE rows cite spec L8592, L8594, L6145, L6273 and L6274; each line holds its quoted text, the longer quotes beginning on the cited line and continuing onto the next.
  - The `SetAside` type alias is clippy-only and has no behavioural effect.

## Suite

- **Command:** `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`, at HEAD `e1dacd2`, run once in the background.
- **Log:** `/home/claude/scratch-m13b-r11/suite.log`.
- **Totals:** 1,661 passed, 0 failed, 1 ignored, 96 binaries, `EXIT=0`. No `FAILED` or `panicked` lines.

## Clean-up

- **The probe copy is deleted.** It shared the repo's `target/`, and its build re-pointed `target/debug/mr` at a binary built from the copy, which by then carried the mutation.
  - I deleted that binary and the stale link, and rebuilt `mr-cli` from the repo.
  - `target/debug/mr` is now built from repo source. `m13b_fold_r10` passes against it (6 of 6).
- **Leftovers:** the `zz_probe_r11` test binaries are removed. The copy's other workspace-crate artifacts (different hashes) remain under `target/debug/deps`, which is harmless. About 5.1 GB is free.
- **Repos:** `git status` is clean in both. Nothing was edited or committed.
- **Processes:** no background processes are running.
- **Probe logs:** `/home/claude/scratch-m13b-r11/probe*.txt` and `mutA.txt`.
